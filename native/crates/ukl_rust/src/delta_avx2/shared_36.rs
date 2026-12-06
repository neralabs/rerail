//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib316279d2bc7f2a2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia4360e3f4d00b0d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia4360e3f4d00b0d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_enckeys_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib348964e7ebb1307(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib34ee0e574e03d83(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i71bb1b75f391f696(l, lid0, live, t4, x1);
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib352bf18e54ac6a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: *const u8, x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = splat(x6.wrapping_mul(776u32));
		let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
		let t2 = Z1;
		let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
		let t4 = splat((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t5 = words1(t3);
		stj_u32(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t6 = -2147483648i32;
		} else {
			t6 = 0i32;
		}
		let t7 = splat(x6.wrapping_mul(776u32));
		let t8: R<1> = R([vaddq_u32(x2[0], t7[0])]);
		let t9 = splat(4u32);
		let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
		let t11 = splat(t6 as u32);
		let t12 = words1(t10);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(8u32);
	let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
	let t16 = words1(t15);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t16[j] as usize * 1));
	let t17 = splat(20u32);
	let t18: R<1> = R([vaddq_u32(x1[0], t17[0])]);
	let t19 = splat(x4);
	let t20 = words1(t18);
	stj_u32(live, t19, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = splat(24u32);
	let t22: R<1> = R([vaddq_u32(x1[0], t21[0])]);
	let t23 = splat(x4);
	i2fda202160dbcb07(l, lid0, live, x0, t22, x2, t23, 8u32);
}

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3695e93cb82b5b4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ifef4c22690b11ebe(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifef4c22690b11ebe(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `phase_ixopen`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib37bb9af0327c48c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, arg5: *const u8) {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(220usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(228usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z1; 6];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = ia5efe7b374f5c47b(l, lid0, splat(u32::MAX), x0, x1, x3);
				t5[j] = t7;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			let t8 = ia5efe7b374f5c47b(l, lid0, t0, x0, x1, x3);
			t3 = splat(t8);
		}
		x4 = t3;
		x5 = (x1.wrapping_add(16usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t9 = Z1;
		let t10: R<1> = R([vaddq_u32(x4[0], t9[0])]);
		let t11 = splat(x5);
		let t12 = words1(t10);
		stj_u32(t0, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		x6 = 0u32;
		loop {
			if !(x6 < x5) { break; }
			let t13 = splat(((x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16) as u32);
			let t14 = words1(x4);
			stj_u16(t0, t13, |j| (x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u8).add(t14[j] as usize * 1));
			let t15 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if ((x3) >= (a1)) {
			x7 = (x1.wrapping_add(36usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t16: u32;
			if ((((x7) & (2u32))) != (0u32)) {
				t16 = a2.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			} else {
				t16 = 0u32;
			}
			x8 = t16;
			let t17: u32;
			if ((((x7) & (4u32))) != (0u32)) {
				t17 = a2;
			} else {
				t17 = 0u32;
			}
			x9 = t17;
			x10 = ifbf29e6a87ce9f48(l, lid0, t0, arg5, 1u32, 4u32.wrapping_mul(a2), 8u32);
			x11 = ifbf29e6a87ce9f48(l, lid0, t0, arg5, 1u32, 8u32.wrapping_mul(x8), 8u32);
			x12 = ifbf29e6a87ce9f48(l, lid0, t0, arg5, 1u32, x9, 8u32);
			let t18 = splat(4294967295u32);
			let t19: R<1> = R([vceqq_u32(x10[0], t18[0])]);
			let t20: R<1> = R([vceqq_u32(x11[0], t18[0])]);
			let t21: R<1> = R([vorrq_u32(t19[0], t20[0])]);
			let t22: R<1> = R([vceqq_u32(x12[0], t18[0])]);
			let t23: R<1> = R([vorrq_u32(t21[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t0[0], t23[0])]);
			{
				live = R([vbicq_u32(live[0], t24[0])]);
			}
			let t25: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
			if any(&t25) {
				let t26 = splat(4u32);
				let t27: R<1> = R([vaddq_u32(x4[0], t26[0])]);
				let t28 = splat(2u32);
				let t29 = words1(t27);
				stj_u32(t25, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
				let t30 = splat(40u32);
				let t31: R<1> = R([vaddq_u32(x4[0], t30[0])]);
				let t32 = bits(&t25);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
					let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], a2, 4u32);
					}
				} else {
					let t36 = splat(a2);
					i2fda202160dbcb07(l, lid0, t25, x0, t31, x10, t36, 4u32);
				}
				let t37 = splat(56u32);
				let t38: R<1> = R([vaddq_u32(x4[0], t37[0])]);
				let t39 = bits(&t25);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
					let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t40[j], t41[j], x8, 8u32);
					}
				} else {
					let t43 = splat(x8);
					i2fda202160dbcb07(l, lid0, t25, x0, t38, x11, t43, 8u32);
				}
				let t44 = splat(72u32);
				let t45: R<1> = R([vaddq_u32(x4[0], t44[0])]);
				let t46 = bits(&t25);
				if t46.count_ones() <= 2 {
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
					let mut t49 = t46;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t47[j], t48[j], x9, 1u32);
					}
				} else {
					let t50 = splat(x9);
					i2fda202160dbcb07(l, lid0, t25, x0, t45, x12, t50, 1u32);
				}
				t2 = R([vorrq_u32(t2[0], t25[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t51) {
			let mut t52: bool = x5 == 1u32;
			if t52 {
				t52 = (x0.wrapping_add((a3.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t53: bool = t52;
			if t53 {
				t53 = ((x0.wrapping_add((a3 as u64) as usize).wrapping_add(16usize) as *const u16).read_unaligned() as u32) == (x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			}
			if t53 {
				let t54 = splat(4u32);
				let t55: R<1> = R([vaddq_u32(x4[0], t54[0])]);
				let t56 = splat(1u32);
				let t57 = words1(t55);
				stj_u32(t51, t56, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
				t2 = R([vorrq_u32(t2[0], t51[0])]);
			}
			let t58: R<1> = R([vbicq_u32(vandq_u32(t51[0], live[0]), t2[0])]);
			if any(&t58) {
				x13 = ifbf29e6a87ce9f48(l, lid0, t51, arg5, 1u32, 4u32.wrapping_mul(a4.wrapping_add(1u32)), 8u32);
				let t59: u32;
				if ((a2) > (1u32)) {
					t59 = a2;
				} else {
					t59 = 1u32;
				}
				x14 = ifbf29e6a87ce9f48(l, lid0, t51, arg5, 1u32, 8u32.wrapping_mul(t59), 8u32);
				let t60 = splat(4294967295u32);
				let t61: R<1> = R([vceqq_u32(x13[0], t60[0])]);
				let t62: R<1> = R([vceqq_u32(x14[0], t60[0])]);
				let t63: R<1> = R([vorrq_u32(t61[0], t62[0])]);
				let t64: R<1> = R([vandq_u32(t51[0], t63[0])]);
				{
					live = R([vbicq_u32(live[0], t64[0])]);
				}
				let t65: R<1> = R([vbicq_u32(vandq_u32(t51[0], live[0]), t2[0])]);
				if any(&t65) {
					let t66 = splat(24u32);
					let t67: R<1> = R([vaddq_u32(x4[0], t66[0])]);
					let t68 = splat64(a4.wrapping_sub(1u32) as u64);
					let t69 = words1(t67);
					stj_u64(t65, t68, |j| (x0 as *mut u8).add(t69[j] as usize * 1));
					let t70 = splat(32u32);
					let t71: R<1> = R([vaddq_u32(x4[0], t70[0])]);
					let t72 = bits(&t65);
					if t72.count_ones() <= 2 {
						let t73 = core::mem::transmute::<R<1>, [u32; 8]>(t71);
						let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
						let mut t75 = t72;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t73[j], t74[j], a4.wrapping_add(1u32), 4u32);
						}
					} else {
						let t76 = splat(a4.wrapping_add(1u32));
						i2fda202160dbcb07(l, lid0, t65, x0, t71, x13, t76, 4u32);
					}
					let t77 = splat(40u32);
					let t78: R<1> = R([vaddq_u32(x4[0], t77[0])]);
					let t79 = bits(&t65);
					if t79.count_ones() <= 2 {
						let t80 = core::mem::transmute::<R<1>, [u32; 8]>(t78);
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
						let mut t82 = t79;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t80[j], t81[j], a2, 4u32);
						}
					} else {
						let t83 = splat(a2);
						i2fda202160dbcb07(l, lid0, t65, x0, t78, x14, t83, 4u32);
					}
					let t84 = splat(48u32);
					let t85: R<1> = R([vaddq_u32(x4[0], t84[0])]);
					let t86 = splat(4u32.wrapping_mul(a2));
					let t87: R<1> = R([vaddq_u32(x14[0], t86[0])]);
					let t88 = bits(&t65);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(t85);
						let t90 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t89[j], t90[j], a2, 4u32);
						}
					} else {
						let t92 = splat(a2);
						i2fda202160dbcb07(l, lid0, t65, x0, t85, t87, t92, 4u32);
					}
				}
			}
		}
		let t93: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t94 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
}

/// `clif_rows_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3a71fb5f5be7744(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x7 = lda_u32(t4, live);
	x8 = i4d811ae6bb673851(l, lid0, live, x0, x4, x6);
	let t5: R<2>;
	let t6 = bits(&live);
	let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
	let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
	let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
	let mut t11 = [0u32; 16];
	let mut t12 = t6;
	while t12 != 0 {
		let j = t12.trailing_zeros() as usize;
		t12 &= t12 - 1;
		let t13 = i1e345e2bc00b7dd2(l, lid0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], t9[j], t10[j]);
		t11[j] = vgetq_lane_u32::<0>(t13[0]);
		t11[8 + j] = vgetq_lane_u32::<0>(t13[1]);
	}
	t5 = core::mem::transmute::<[u32; 16], R<2>>(t11);
	x9 = t5;
	res = x9;
	return res;
}

/// `po_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3bb8d87e94e5a4f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>, x3: R<1>, x4: &mut R<2>, x5: &mut R<1>, x6: *const u8, x7: bool, x8: &mut R<1>) -> R<1> {
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let [mut x9, mut x13, mut x14, mut x17, mut x19, mut x21, mut x23, mut x24, mut x27, mut x29, mut x30, mut x31, mut x32, mut x22_40, mut x22_44] = [Z1; 15];
	let [mut x10, mut x11, mut x12, mut x15, mut x22_0, mut x22_8, mut x22_16, mut x22_24, mut x22_32] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x9 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	let t2 = splat64(0u64);
	x10 = t2;
	x11 = splat64(65536u64);
	x12 = t2;
	let t3 = Z1;
	x13 = t3;
	x14 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t4, 64);
	let t6 = splat(64u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11 = splat64(18446744073709551615u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t8[r])));
	}
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t12, 64);
		let t14: R<1> = R([t13[0]]);
		let t15 = shlv64(splat64(1u64), t14);
		let t16 = t15 - splat64(1u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t16[r], t8[r])));
	}
	x15 = t8;
	if x7 {
		x16 = 0u32;
		loop {
			if !(x16 < 64u32) { break; }
			let t17 = splat(88u32);
			let t18: R<1> = R([vaddq_u32(x9[0], t17[0])]);
			let t19 = splat(x16);
			let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
			let t21 = splat(0u8 as u32);
			let t22 = words1(t20);
			stj_u8(live, t21, |j| (x6 as *mut u8).add(t22[j] as usize * 1));
			let t23 = splat(152u32);
			let t24: R<1> = R([vaddq_u32(x9[0], t23[0])]);
			let t25 = splat(4u32.wrapping_mul(x16));
			let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
			let t27 = words1(t26);
			stj_u32(live, t3, |j| (x6 as *mut u8).add(t27[j] as usize * 1));
			let t28 = x16;
			x16 = x16.wrapping_add(1u32);
		}
	}
	let mut t29 = live;
	loop {
		let t30 = ne64(x2, x15);
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t31 = Z1;
		x17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x18 = 0u32;
		let mut t32 = t29;
		loop {
			let t33 = ix_on(t32, t0);
			let t34 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t33, 64);
			let t35 = splat(x18);
			let t36: R<1> = R([vcltq_u32(t35[0], t34[0])]);
			t32 = R([vandq_u32(t32[0], t36[0])]);
			if !any(&t32) { break; }
			let mut t37 = Z1;
			let t38 = shr64(x2, (x18 as u64) as u32);
			let t39 = splat(1u32);
			let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
			let t41 = ne64(cat_w(t40, Z1), splat64(0u64));
			let t42: R<1> = R([vandq_u32(t32[0], t41[0])]);
			if any(&t42) {
				t37 = R([vorrq_u32(t37[0], t42[0])]);
			}
			let t43: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t37[0])]);
			if any(&t43) {
				let t44 = splat(x18);
				let t45 = i79740274a9e0f328(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x19);
				let t46: R<1> = R([vceqq_u32(x19[0], t3[0])]);
				let t47: R<1> = R([vbicq_u32(t43[0], t46[0])]);
				let mut t48: R<1> = t46;
				if any(&t47) {
					let t49 = splat(x18);
					let t50 = ie31509c6f99b9206(l, lid0, t47, x0, x1b, x1i, t49, x2);
					let t51: R<1> = R([vmvnq_u32(t50[0])]);
					t48 = R([vbslq_u32(t47[0], t51[0], t48[0])]);
				}
				let t52: R<1> = R([vandq_u32(t43[0], t48[0])]);
				if any(&t52) {
					t37 = R([vorrq_u32(t37[0], t52[0])]);
				}
				let t53: R<1> = R([vbicq_u32(vandq_u32(t43[0], live[0]), t37[0])]);
				if any(&t53) {
					let t54 = splat(x18);
					let t55 = i66d02f7d5bec9ba8(l, lid0, t53, x0, x1b, x1i, t54, x2);
					let t56 = iota(0u32);
					let t57 = ix_on(t53, t56);
					let t58 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t57, 48);
					let t59: R<1> = R([vceqq_u32(t58[0], t3[0])]);
					let t60: R<1> = R([vandq_u32(t53[0], t59[0])]);
					{
						let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t60[0], t61[0], res[0])]);
						live = R([vbicq_u32(live[0], t60[0])]);
					}
					let t62: R<1> = R([vbicq_u32(vandq_u32(t53[0], live[0]), t37[0])]);
					if any(&t62) {
						let t63: R<2>;
						let t64 = bits(&t62);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t67 = [0u32; 16];
							let mut t68 = t64;
							while t68 != 0 {
								let j = t68.trailing_zeros() as usize;
								t68 &= t68 - 1;
								let t69: *const u8 = ((t55.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t70 = if970ca69a8884664(l, lid0, splat(u32::MAX), t69, (t65[8 + j] as u64) << 32 | t65[j] as u64, (t66[8 + j] as u64) << 32 | t66[j] as u64);
								let t71: u64 = t70;
								t67[j] = t71 as u32;
								t67[8 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 16], R<2>>(t67);
						} else {
							t63 = i85081aa5721dca26(l, lid0, t62, t55.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t63[r], x10[r])));
						let t72 = ix_on(t62, t56);
						let t73 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t72, 48);
						let t74: R<2>;
						let t75 = bits(&t62);
						if t75.count_ones() <= 2 {
							let t76 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
							let mut t78 = [0u32; 16];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t76[8 + j] as u64) << 32 | t76[j] as u64, (t77[8 + j] as u64) << 32 | t77[j] as u64);
								let t81: u64 = t80;
								t78[j] = t81 as u32;
								t78[8 + j] = (t81 >> 32) as u32;
							}
							t74 = core::mem::transmute::<[u32; 16], R<2>>(t78);
						} else {
							t74 = i20b42e3bc53d17de(l, lid0, t62, x11, t73);
						}
						x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t74[r], x11[r])));
						if x7 {
							let t82 = ix_on(t62, t56);
							let t83 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t82, 48);
							let t84: R<1> = R([vandq_u32(t83[0], vdupq_n_u32(255))]);
							let t85 = splat(88u32);
							let t86: R<1> = R([vaddq_u32(x9[0], t85[0])]);
							let t87 = splat(x18);
							let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
							let t89 = words1(t88);
							stj_u8(t62, t84, |j| (x6 as *mut u8).add(t89[j] as usize * 1));
							let t90 = ix_on(t62, t56);
							let t91 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t90, 48);
							let t92 = lt64(splat64(4294967295u64), t91);
							let mut t93 = Z1;
							let t94: R<1> = R([vandq_u32(t62[0], t92[0])]);
							let t95: R<1> = R([vbicq_u32(t62[0], t92[0])]);
							{
								let t96 = splat(4294967295u32);
								t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
							}
							if any(&t95) {
								let t97 = ix_on(t95, t56);
								let t98 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t97, 48);
								let t99: R<1> = R([t98[0]]);
								t93 = R([vbslq_u32(t95[0], t99[0], t93[0])]);
							}
							let t100 = splat(152u32);
							let t101: R<1> = R([vaddq_u32(x9[0], t100[0])]);
							let t102 = splat(4u32.wrapping_mul(x18));
							let t103: R<1> = R([vaddq_u32(t101[0], t102[0])]);
							let t104 = words1(t103);
							stj_u32(t62, t93, |j| (x6 as *mut u8).add(t104[j] as usize * 1));
						}
						let t105 = x2 | splat64(1u64.wrapping_shl((x18 as u64) as u32));
						x2 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t105[r], x2[r])));
						let t106 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x17 = R([vbslq_u32(t62[0], t106[0], x17[0])]);
					}
				}
			}
			let t107: R<1> = R([vandq_u32(t32[0], live[0])]);
			let t108 = x18;
			x18 = x18.wrapping_add(1u32);
			t32 = R([vandq_u32(t32[0], live[0])]);
		}
		let t109: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t31[0])]);
		if any(&t109) {
			let t110: R<1> = R([vandq_u32(t109[0], x17[0])]);
			if any(&t110) {
				t31 = R([vorrq_u32(t31[0], t110[0])]);
			}
			let t111: R<1> = R([vbicq_u32(vandq_u32(t109[0], live[0]), t31[0])]);
			if any(&t111) {
				let t112 = splat(4294967295u32);
				x21 = t112;
				x22_0 = t2;
				x22_8 = t2;
				x22_16 = t2;
				x22_24 = t2;
				x22_32 = t2;
				x22_40 = t3;
				x22_44 = t3;
				x23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x25 = 0u32;
				let mut t113 = t111;
				loop {
					let t114 = ix_on(t113, t0);
					let t115 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t114, 64);
					let t116 = splat(x25);
					let t117: R<1> = R([vcltq_u32(t116[0], t115[0])]);
					let t118: R<1> = R([vmvnq_u32(x24[0])]);
					let t119: R<1> = R([vandq_u32(t117[0], t118[0])]);
					t113 = R([vandq_u32(t113[0], t119[0])]);
					if !any(&t113) { break; }
					let t120 = shr64(x2, (x25 as u64) as u32);
					let t121 = splat(1u32);
					let t122: R<1> = R([vandq_u32(t120[0], t121[0])]);
					let t123 = eq64(cat_w(t122, Z1), splat64(0u64));
					let t124: R<1> = R([vandq_u32(t113[0], t123[0])]);
					let mut t125: R<1> = t123;
					if any(&t124) {
						let t126 = splat(x25);
						let t127 = ia9f97896ea8df07d(l, lid0, t124, x0, x1b, x1i, t126);
						t125 = R([vbslq_u32(t124[0], t127[0], t125[0])]);
					}
					let t128: R<1> = R([vandq_u32(t113[0], t125[0])]);
					let mut t129: R<1> = t125;
					if any(&t128) {
						let t130 = splat(x25);
						let t131 = ie31509c6f99b9206(l, lid0, t128, x0, x1b, x1i, t130, x2);
						t129 = R([vbslq_u32(t128[0], t131[0], t129[0])]);
					}
					let t132: R<1> = R([vandq_u32(t113[0], t129[0])]);
					{
						let t133 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x24 = R([vbslq_u32(t132[0], t133[0], x24[0])]);
					}
					let t134: R<1> = R([vandq_u32(t113[0], live[0])]);
					let t135 = x25;
					x25 = x25.wrapping_add(1u32);
				}
				x26 = 0u32;
				let mut t136 = t111;
				loop {
					let t137 = splat(if x26 < 64u32 { u32::MAX } else { 0 });
					t136 = R([vandq_u32(t136[0], t137[0])]);
					if !any(&t136) { break; }
					let mut t138 = Z1;
					let t139 = splat(2u32);
					let t140: R<1> = R([vceqq_u32(x3[0], t139[0])]);
					let mut t141 = Z1;
					let t142: R<1> = R([vandq_u32(t136[0], t140[0])]);
					let t143: R<1> = R([vbicq_u32(t136[0], t140[0])]);
					if any(&t142) {
						let t144 = ix_on(t142, t0);
						let t145 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t144, 64);
						let t146 = splat(24u32);
						let t147: R<1> = R([vaddq_u32(x9[0], t146[0])]);
						let t148 = splat(x26);
						let t149: R<1> = R([vaddq_u32(t147[0], t148[0])]);
						let t150: R<1> = R([t149[0]]);
						let t151 = t145 + cat_w(t150, Z1);
						let t152 = lda_u8(t151, t142);
						t141 = R([vbslq_u32(t142[0], t152[0], t141[0])]);
					}
					{
						let t153 = splat(x26);
						t141 = R([vbslq_u32(t143[0], t153[0], t141[0])]);
					}
					x27 = t141;
					let t154 = ix_on(t136, t0);
					let t155 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t154, 64);
					let t156: R<1> = R([vcgeq_u32(x27[0], t155[0])]);
					let t157: R<1> = R([x27[0]]);
					let t158 = shrv64(x2, t157);
					let t159 = splat(1u32);
					let t160: R<1> = R([vandq_u32(t158[0], t159[0])]);
					let t161 = ne64(cat_w(t160, Z1), splat64(0u64));
					let t162: R<1> = R([vorrq_u32(t156[0], t161[0])]);
					let t163: R<1> = R([vbicq_u32(t136[0], t162[0])]);
					let mut t164: R<1> = t162;
					if any(&t163) {
						let t165 = ia9f97896ea8df07d(l, lid0, t163, x0, x1b, x1i, x27);
						let t166: R<1> = R([vmvnq_u32(t165[0])]);
						t164 = R([vbslq_u32(t163[0], t166[0], t164[0])]);
					}
					let t167: R<1> = R([vandq_u32(t136[0], t164[0])]);
					if any(&t167) {
						t138 = R([vorrq_u32(t138[0], t167[0])]);
					}
					let t168: R<1> = R([vbicq_u32(vandq_u32(t136[0], live[0]), t138[0])]);
					if any(&t168) {
						let t169: R<1> = R([vandq_u32(t168[0], x24[0])]);
						let mut t170: R<1> = x24;
						if any(&t169) {
							let t171 = ie31509c6f99b9206(l, lid0, t169, x0, x1b, x1i, x27, x2);
							let t172: R<1> = R([vmvnq_u32(t171[0])]);
							t170 = R([vbslq_u32(t169[0], t172[0], t170[0])]);
						}
						let t173: R<1> = R([vandq_u32(t168[0], t170[0])]);
						if any(&t173) {
							t138 = R([vorrq_u32(t138[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(vandq_u32(t168[0], live[0]), t138[0])]);
						if any(&t174) {
							let t175 = i66d02f7d5bec9ba8(l, lid0, t174, x0, x1b, x1i, x27, x2);
							let t176 = iota(0u32);
							let t177 = ix_on(t174, t176);
							let t178 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t177, 48);
							let t179: R<1> = R([vceqq_u32(t178[0], t3[0])]);
							let t180: R<1> = R([vandq_u32(t174[0], t179[0])]);
							{
								let t181 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t180[0], t181[0], res[0])]);
								live = R([vbicq_u32(live[0], t180[0])]);
							}
							let t182: R<1> = R([vbicq_u32(vandq_u32(t174[0], live[0]), t138[0])]);
							if any(&t182) {
								let t183 = i79740274a9e0f328(l, lid0, t182, x0, x1b, x1i, x27, x2, &mut x29);
								x30 = R([vcneq_u32(t183[0], t3[0])]);
								let t184: R<1> = R([vceqq_u32(x21[0], t112[0])]);
								let mut t185 = Z1;
								let t186: R<1> = R([vandq_u32(t182[0], t184[0])]);
								let t187: R<1> = R([vbicq_u32(t182[0], t184[0])]);
								{
									let t188 = splat(1i32 as u32);
									t185 = R([vbslq_u32(t186[0], t188[0], t185[0])]);
								}
								if any(&t187) {
									let t189: R<1> = R([vcneq_u32(x3[0], t159[0])]);
									let mut t190 = Z1;
									let t191: R<1> = R([vandq_u32(t187[0], t189[0])]);
									let t192: R<1> = R([vbicq_u32(t187[0], t189[0])]);
									{
										let t193 = splat(0i32 as u32);
										t190 = R([vbslq_u32(t191[0], t193[0], t190[0])]);
									}
									if any(&t192) {
										let t194: R<1> = R([vmvnq_u32(x23[0])]);
										let t195: R<1> = R([vandq_u32(x30[0], t194[0])]);
										let t196: R<1> = R([vbicq_u32(t192[0], t195[0])]);
										let mut t197: R<1> = t195;
										if any(&t196) {
											let t198: R<1> = R([vshrq_n_u32::<31>(x30[0])]);
											let t199: R<1> = R([vshrq_n_u32::<31>(x23[0])]);
											let t200: R<1> = R([vceqq_u32(t198[0], t199[0])]);
											let t201: R<1> = R([vandq_u32(t196[0], t200[0])]);
											let mut t202: R<1> = t200;
											if any(&t201) {
												let t203: R<2>;
												let t204 = bits(&t201);
												if t204.count_ones() <= 2 {
													let mut t205 = [0u32; 16];
													let mut t206 = t204;
													while t206 != 0 {
														let j = t206.trailing_zeros() as usize;
														t206 &= t206 - 1;
														let t207: *const u8 = ((t175.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t208 = icdd56873006fd63e(l, lid0, splat(u32::MAX), t207);
														let t209: u64 = t208;
														t205[j] = t209 as u32;
														t205[8 + j] = (t209 >> 32) as u32;
													}
													t203 = core::mem::transmute::<[u32; 16], R<2>>(t205);
												} else {
													t203 = i8514cd365766357c(l, lid0, t201, t175.as_ptr() as *const u8, 0u32);
												}
												let mut t210 = [[0u8; 48]; 8];
												let t211 = core::mem::transmute::<R<2>, [u32; 16]>(x22_0);
												let t212 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
												let t213 = core::mem::transmute::<R<2>, [u32; 16]>(x22_16);
												let t214 = core::mem::transmute::<R<2>, [u32; 16]>(x22_24);
												let t215 = core::mem::transmute::<R<2>, [u32; 16]>(x22_32);
												let t216 = core::mem::transmute::<R<1>, [u32; 8]>(x22_40);
												let t217 = core::mem::transmute::<R<1>, [u32; 8]>(x22_44);
												for j in 0..8 { (t210[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t211[8 + j] as u64) << 32 | t211[j] as u64); (t210[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t212[8 + j] as u64) << 32 | t212[j] as u64); (t210[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t213[8 + j] as u64) << 32 | t213[j] as u64); (t210[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t214[8 + j] as u64) << 32 | t214[j] as u64); (t210[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t215[8 + j] as u64) << 32 | t215[j] as u64); (t210[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t216[j]); (t210[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t217[j]); }
												let t218: R<2>;
												let t219 = bits(&t201);
												if t219.count_ones() <= 2 {
													let mut t220 = [0u32; 16];
													let mut t221 = t219;
													while t221 != 0 {
														let j = t221.trailing_zeros() as usize;
														t221 &= t221 - 1;
														let t222: *const u8 = ((t210.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t223 = icdd56873006fd63e(l, lid0, splat(u32::MAX), t222);
														let t224: u64 = t223;
														t220[j] = t224 as u32;
														t220[8 + j] = (t224 >> 32) as u32;
													}
													t218 = core::mem::transmute::<[u32; 16], R<2>>(t220);
												} else {
													t218 = i8514cd365766357c(l, lid0, t201, t210.as_ptr() as *const u8, 0u32);
												}
												let t225 = lt64(t203, t218);
												t202 = R([vbslq_u32(t201[0], t225[0], t202[0])]);
											}
											t197 = R([vbslq_u32(t196[0], t202[0], t197[0])]);
										}
										let t226: R<1> = R([vshrq_n_u32::<31>(t197[0])]);
										t190 = R([vbslq_u32(t192[0], t226[0], t190[0])]);
									}
									t185 = R([vbslq_u32(t187[0], t190[0], t185[0])]);
								}
								x31 = R([vtstq_u32(t185[0], t185[0])]);
								let t227: R<1> = R([vandq_u32(t182[0], x31[0])]);
								if any(&t227) {
									x21 = R([vbslq_u32(t227[0], x27[0], x21[0])]);
									let t228 = ix_on(t227, t176);
									let t229 = ld_u64((t175.as_ptr() as *const u8) as *const u8, t228, 48);
									x22_0 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t229[r], x22_0[r])));
									let t230 = ix_on(t227, t176);
									let t231 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t230, 48);
									x22_8 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t231[r], x22_8[r])));
									let t232 = ix_on(t227, t176);
									let t233 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 48);
									x22_16 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t233[r], x22_16[r])));
									let t234 = ix_on(t227, t176);
									let t235 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t234, 48);
									x22_24 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t235[r], x22_24[r])));
									let t236 = ix_on(t227, t176);
									let t237 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t236, 48);
									x22_32 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t237[r], x22_32[r])));
									let t238 = ix_on(t227, t176);
									let t239 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t238, 48);
									x22_40 = R([vbslq_u32(t227[0], t239[0], x22_40[0])]);
									let t240 = ix_on(t227, t176);
									let t241 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t240, 48);
									x22_44 = R([vbslq_u32(t227[0], t241[0], x22_44[0])]);
									x23 = R([vbslq_u32(t227[0], x30[0], x23[0])]);
								}
							}
						}
					}
					let t242: R<1> = R([vandq_u32(t136[0], live[0])]);
					let t243 = x26;
					x26 = x26.wrapping_add(1u32);
					t136 = R([vandq_u32(t136[0], live[0])]);
				}
				let t244: R<1> = R([vbicq_u32(vandq_u32(t111[0], live[0]), t31[0])]);
				if any(&t244) {
					let t245: R<1> = R([vceqq_u32(x21[0], t112[0])]);
					let t246: R<1> = R([vandq_u32(t244[0], t245[0])]);
					{
						let t247 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t246[0], t247[0], res[0])]);
						live = R([vbicq_u32(live[0], t246[0])]);
					}
					let t248: R<1> = R([vbicq_u32(vandq_u32(t244[0], live[0]), t31[0])]);
					if any(&t248) {
						let t249: R<1> = R([vmvnq_u32(x23[0])]);
						let t250: R<1> = R([vandq_u32(t248[0], t249[0])]);
						{
							let t251 = x14;
							x14 = R([vsubq_u32(x14[0], t250[0])]);
						}
						let mut t252 = [[0u8; 48]; 8];
						let t253 = core::mem::transmute::<R<2>, [u32; 16]>(x22_0);
						let t254 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
						let t255 = core::mem::transmute::<R<2>, [u32; 16]>(x22_16);
						let t256 = core::mem::transmute::<R<2>, [u32; 16]>(x22_24);
						let t257 = core::mem::transmute::<R<2>, [u32; 16]>(x22_32);
						let t258 = core::mem::transmute::<R<1>, [u32; 8]>(x22_40);
						let t259 = core::mem::transmute::<R<1>, [u32; 8]>(x22_44);
						for j in 0..8 { (t252[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t253[8 + j] as u64) << 32 | t253[j] as u64); (t252[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t254[8 + j] as u64) << 32 | t254[j] as u64); (t252[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t255[8 + j] as u64) << 32 | t255[j] as u64); (t252[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t256[8 + j] as u64) << 32 | t256[j] as u64); (t252[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t257[8 + j] as u64) << 32 | t257[j] as u64); (t252[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t258[j]); (t252[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t259[j]); }
						let t260: R<2>;
						let t261 = bits(&t248);
						if t261.count_ones() <= 2 {
							let t262 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t263 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t264 = [0u32; 16];
							let mut t265 = t261;
							while t265 != 0 {
								let j = t265.trailing_zeros() as usize;
								t265 &= t265 - 1;
								let t266: *const u8 = ((t252.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t267 = if970ca69a8884664(l, lid0, splat(u32::MAX), t266, (t262[8 + j] as u64) << 32 | t262[j] as u64, (t263[8 + j] as u64) << 32 | t263[j] as u64);
								let t268: u64 = t267;
								t264[j] = t268 as u32;
								t264[8 + j] = (t268 >> 32) as u32;
							}
							t260 = core::mem::transmute::<[u32; 16], R<2>>(t264);
						} else {
							t260 = i85081aa5721dca26(l, lid0, t248, t252.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t260[r], x10[r])));
						let t269: R<2>;
						let t270 = bits(&t248);
						if t270.count_ones() <= 2 {
							let t271 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let t272 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
							let mut t273 = [0u32; 16];
							let mut t274 = t270;
							while t274 != 0 {
								let j = t274.trailing_zeros() as usize;
								t274 &= t274 - 1;
								let t275 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t271[8 + j] as u64) << 32 | t271[j] as u64, (t272[8 + j] as u64) << 32 | t272[j] as u64);
								let t276: u64 = t275;
								t273[j] = t276 as u32;
								t273[8 + j] = (t276 >> 32) as u32;
							}
							t269 = core::mem::transmute::<[u32; 16], R<2>>(t273);
						} else {
							t269 = i20b42e3bc53d17de(l, lid0, t248, x11, x22_8);
						}
						x11 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t269[r], x11[r])));
						if x7 {
							let t277: R<1> = R([vandq_u32(x22_40[0], vdupq_n_u32(255))]);
							let t278 = splat(88u32);
							let t279: R<1> = R([vaddq_u32(x9[0], t278[0])]);
							let t280: R<1> = R([vaddq_u32(t279[0], x21[0])]);
							let t281 = words1(t280);
							stj_u8(t248, t277, |j| (x6 as *mut u8).add(t281[j] as usize * 1));
							let t282 = lt64(splat64(4294967295u64), x22_24);
							let mut t283 = Z1;
							let t284: R<1> = R([vandq_u32(t248[0], t282[0])]);
							let t285: R<1> = R([vbicq_u32(t248[0], t282[0])]);
							{
								t283 = R([vbslq_u32(t284[0], t112[0], t283[0])]);
							}
							{
								let t286: R<1> = R([x22_24[0]]);
								t283 = R([vbslq_u32(t285[0], t286[0], t283[0])]);
							}
							let t287 = splat(152u32);
							let t288: R<1> = R([vaddq_u32(x9[0], t287[0])]);
							let t289 = splat(4u32);
							let t290: R<1> = R([vmulq_u32(t289[0], x21[0])]);
							let t291: R<1> = R([vaddq_u32(t288[0], t290[0])]);
							let t292 = words1(t291);
							stj_u32(t248, t283, |j| (x6 as *mut u8).add(t292[j] as usize * 1));
							let t293: R<1> = R([vandq_u32(x21[0], vdupq_n_u32(255))]);
							let t294 = splat(24u32);
							let t295: R<1> = R([vaddq_u32(x9[0], t294[0])]);
							let t296: R<1> = R([vaddq_u32(t295[0], x13[0])]);
							let t297 = words1(t296);
							stj_u8(t248, t293, |j| (x6 as *mut u8).add(t297[j] as usize * 1));
						}
						let t298: R<1> = R([x21[0]]);
						let t299 = shlv64(splat64(1u64), t298);
						let t300 = x12 | t299;
						x12 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t300[r], x12[r])));
						let t301: R<1> = R([x21[0]]);
						let t302 = shlv64(splat64(1u64), t301);
						let t303 = x2 | t302;
						x2 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t303[r], x2[r])));
						let t304 = x13;
						x13 = R([vsubq_u32(x13[0], t248[0])]);
					}
				}
			}
		}
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		if x7 {
			x32 = R([vbslq_u32(live[0], x13[0], x32[0])]);
			x33 = 0u32;
			loop {
				if !(x33 < 64u32) { break; }
				let t305 = shr64(x12, (x33 as u64) as u32);
				let t306 = splat(1u32);
				let t307: R<1> = R([vandq_u32(t305[0], t306[0])]);
				let t308 = eq64(cat_w(t307, Z1), splat64(0u64));
				let t309: R<1> = R([vandq_u32(live[0], t308[0])]);
				{
					let t310 = splat(24u32);
					let t311: R<1> = R([vaddq_u32(x9[0], t310[0])]);
					let t312: R<1> = R([vaddq_u32(t311[0], x32[0])]);
					let t313 = splat((x33 as u8) as u32);
					let t314 = words1(t312);
					stj_u8(t309, t313, |j| (x6 as *mut u8).add(t314[j] as usize * 1));
					let t315 = x32;
					x32 = R([vsubq_u32(x32[0], t309[0])]);
				}
				let t316 = x33;
				x33 = x33.wrapping_add(1u32);
			}
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x14[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x13[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		let t317 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t317[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `xt_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4277bccd8f0705b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> [[u8; 120]; 8] {
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z1;
	let t5 = i4592df7cc38dc953(l, lid0, live, t0, t1, x2, t2, x4, x5, t3, t3, t4, t4, t4, t3);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `probe_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib450a0b110bca58b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = eq64(t1, splat64(0u64));
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<2>;
		if ((x1) == (0u32)) {
			let t5 = x0 + splat64(96u64);
			t4 = lda_u64(t5, t3);
		} else {
			let t6 = x0 + splat64(104u64);
			t4 = lda_u64(t6, t3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t7 = x0 + splat64(132u64);
		let t8 = lda_u32(t7, live);
		let t9 = splat(4294967295u32);
		let t10: R<1> = R([vcneq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		{
			let t12 = x0 + splat64(8u64);
			let t13 = lda_u64(t12, t11);
			let t14 = x0 + splat64(132u64);
			let t15 = lda_u32(t14, t11);
			let t16 = splat(8u32.wrapping_mul(x1));
			let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([t17[0]]);
			let t19 = t13 + cat_w(t18, Z1);
			let t20 = lda_u64(t19, t11);
			res = R(core::array::from_fn(|r| vbslq_u32(t11[0], t20[r], res[r])));
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t21 = x0 + splat64(8u64);
			let t22 = lda_u64(t21, live);
			let t23 = x0 + splat64(128u64);
			let t24 = lda_u32(t23, live);
			let t25 = x0 + splat64(120u64);
			let t26 = lda_u64(t25, live);
			let t27 = shr64(t26, (4u32.wrapping_mul(x1) as u64) as u32);
			let t28: R<1> = R([t27[0]]);
			let t29 = splat(15u32);
			let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
			let t31: R<2>;
			let t32 = bits(&live);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t22);
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
				let mut t36 = [0u32; 16];
				let mut t37 = t32;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j]);
					let t39: u64 = t38 as u64;
					t36[j] = t39 as u32;
					t36[8 + j] = (t39 >> 32) as u32;
				}
				t31 = core::mem::transmute::<[u32; 16], R<2>>(t36);
			} else {
				t31 = ida10d64194e4ab8c(l, lid0, live, t22, t24, t30);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_chain_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib46858e26e0899ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(488usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `atoms_word`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4824771414547f4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib498828a634767f0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 120);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = id0b07d7c33c54756(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i520f3b4e29864296(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 120);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 8], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = i495a2a650d84a6ca(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 8], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 8], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib498fee022009f6d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = ibec2856a1e328437(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `consolidate_pscan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4ac19c3be073c01(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `bloom_word_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4adb661bec0d8ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9868e50c257ca2a9(l, lid0, live, x1, x3.checked_div(x2).unwrap_or(0));
	x4 = (x0.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(t0)) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = idbd574e8f70b9cd0(l, lid0, live, x0, x4, 8u32);
	res = t1.wrapping_add(8u32.wrapping_mul(x3.checked_rem(x2).unwrap_or(0)));
	return res;
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4bfce1b1ede9047(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}

/// `change_rows_change_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4efaab8c7934945(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4ce8aae76d67fdb1(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4ce8aae76d67fdb1(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `shape_ix_kind`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib506404988dba191(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `chunks_hold`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib50a5158d0793bd1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z2;
	x2 = R([vshlq_u32(x0[0], vdupq_n_s32(-2))]);
	let t0: R<1> = R([x2[0]]);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = t1 - splat64(1u64);
	let t3: R<1> = R([x1[0]]);
	let t4 = shlv64(t2, t3);
	let t5: R<1> = R([vandq_u32(x0[0], vdupq_n_u32(3u32))]);
	let t6 = i75b98f2d17020c08(l, lid0, live, x0, x1);
	let t7: R<1> = R([t5[0]]);
	let t8 = cat_w(t7, Z1) * t6;
	res = t4 + t8;
	return res;
}

/// `wv_rfits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5163ce11bbcc0c7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x4);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat(x4);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<1> = R([x5[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t32 = [0u32; 16];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t28 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				let t36 = splat(x4);
				t28 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 120);
			let t39 = splat(4u32);
			let t40: R<1> = R([vaddq_u32(x5[0], t39[0])]);
			let t41: R<1> = R([t40[0]]);
			let t42 = t38 + cat_w(t41, Z1);
			let t43 = lda_u32(t42, t27);
			let t44: R<1> = R([vshlq_u32(t43[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t45 = splat(255u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47: R<2>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 16], R<2>>(t52);
			} else {
				t47 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57: R<1> = R([vandq_u32(t27[0], t56[0])]);
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t57[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t57[0])]);
			}
		}
		let t59: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 120);
			let t62: R<1>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = core::mem::transmute::<[u32; 8], R<1>>(t66);
			} else {
				t62 = i8923314ba697ade8(l, lid0, t59, t61, x5);
			}
			let t69: R<1> = R([vandq_u32(t59[0], t62[0])]);
			let mut t70: R<1> = t62;
			if any(&t69) {
				let t71: R<2>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t75 = [0u32; 16];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[8 + j] = (t78 >> 32) as u32;
					}
					t71 = core::mem::transmute::<[u32; 16], R<2>>(t75);
				} else {
					let t79 = splat(x4);
					t71 = ida10d64194e4ab8c(l, lid0, t69, x2, x3, t79);
				}
				let t80 = ifb785ca69901dda2(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = R([vbslq_u32(t69[0], t81[0], t70[0])]);
			}
			let t82: R<1> = R([vandq_u32(t59[0], t70[0])]);
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t82[0], t83[0], res[0])]);
				live = R([vbicq_u32(live[0], t82[0])]);
			}
		}
		let t84: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t86[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5260a8b9d41cc80(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i40203ab05b57a920(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i40203ab05b57a920(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `enc_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib55dbc65de801c68(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x4 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = bits(&t3);
			if t4.count_ones() <= 2 {
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut x0_j: *const u8 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8;
					let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut x1_j: u32 = t7[j];
					let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut x2_j: u32 = t8[j];
					let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut x3_j: bool = t9[j] != 0;
					let mut x4_j: u32 = x4;
					loop {
						let t10: u32;
						if ((x1_j) < (8u32)) {
							t10 = x1_j;
						} else {
							t10 = 8u32;
						}
						if !(x4_j < t10) { break; }
						let mut t11: bool = x3_j;
						if !t11 {
							t11 = ((x0_j.wrapping_add((48u32.wrapping_add(x4_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x2_j;
						}
						x3_j = t11;
						let t12 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t13 = words1(x3);
					t13[j] = if x3_j { u32::MAX } else { 0 };
					x3 = regs1(t13);
				}
				break;
			}
			let t14 = splat(8u32);
			let t15: R<1> = R([vcltq_u32(x1[0], t14[0])]);
			let mut t16 = Z1;
			let t17: R<1> = R([vandq_u32(t3[0], t15[0])]);
			let t18: R<1> = R([vbicq_u32(t3[0], t15[0])]);
			{
				t16 = R([vbslq_u32(t17[0], x1[0], t16[0])]);
			}
			{
				t16 = R([vbslq_u32(t18[0], t14[0], t16[0])]);
			}
			let t19 = splat(x4);
			let t20: R<1> = R([vcltq_u32(t19[0], t16[0])]);
			t3 = R([vandq_u32(t3[0], t20[0])]);
			if !any(&t3) { break; }
			let t21 = x0 + splat64(48u32.wrapping_add(x4) as u64);
			let t22 = lda_u8(t21, t3);
			let t23: R<1> = R([vceqq_u32(t22[0], x2[0])]);
			let t24: R<1> = R([vorrq_u32(x3[0], t23[0])]);
			x3 = R([vbslq_u32(t3[0], t24[0], x3[0])]);
			let t25: R<1> = R([vandq_u32(t3[0], live[0])]);
			let t26 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t27: R<1> = R([vmvnq_u32(x3[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
		{
			let t31 = splat(2u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			let t32 = x0 + splat64(48u64);
			let t33 = lda_u8(t32, t30);
			let t34: R<1> = R([vceqq_u32(t33[0], t0[0])]);
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(t30[0], t34[0])]);
			let t37: R<1> = R([vbicq_u32(t30[0], t34[0])]);
			{
				let t38 = splat(1u32);
				t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
			}
			{
				t35 = R([vbslq_u32(t37[0], t0[0], t35[0])]);
			}
			t28 = R([vbslq_u32(t30[0], t35[0], t28[0])]);
		}
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib561f31ac89c0197(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib56d9c7a0af815c3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i6ef436b29395fdf9(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib57779e0cfac104c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = iae11448cf724180d(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64a245cad0a4117(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7: R<2> = R([t6[0], t6[0]]);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			idc328a181d061374(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `phase_pstarts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib68f5da431c4ed70(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = icb38245571dbff2c(l, lid0, t3, x0b, x0i, x1b, x1i, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = icb38245571dbff2c(l, lid0, t3, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t5, t7);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t15 + cat_w(t20, Z1);
	sta_u32(t21, live, t9);
}

/// `rr_sym_value`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6ac208a007de605(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = ie94bf0d23aeb4259(l, lid0, live, x0, x1);
	let t3 = t2 + splat64(4u64);
	let t4 = t1 + t3;
	res = lda_u32(t4, live);
	return res;
}

/// `wave_join_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6b6278c3368e3da(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
				x20 = i048d029c5a084ed8(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 2u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = if81b4b62ff32a01c(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 2u32, x18, x19);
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
					let t112 = i2f8c555001dd5ab4(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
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

/// `wv_held_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6b6333bebca9e92(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3: R<1>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t3 = ibd061457d81b382a(l, lid0, live, x1, x2);
		}
		let t9 = i22aa461a083dab99(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t11 = idbb6018b887d2e5d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6bcd47123af6601(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = ied1403fe4c287308(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `semi_change_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6dea6191f6242a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i242d55927d208821(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iedf8a56e6a84bc79(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iedf8a56e6a84bc79(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i244290106e8dfbac(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 0u32);
	x6 = i893fadc46710b1b4(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t0);
	let t1 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 1u32);
	x7 = i893fadc46710b1b4(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t1);
	x8 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x0, x5);
	if ((x8) == (0u32)) {
		res = eq64(x6, x7);
		return res;
	}
	if ((x8) == (1u32)) {
		res = ne64(x6, x7);
		return res;
	}
	if ((x8) == (2u32)) {
		res = lt64s(x6, x7);
		return res;
	}
	if ((x8) == (3u32)) {
		res = ge64s(x7, x6);
		return res;
	}
	if ((x8) == (4u32)) {
		res = lt64s(x7, x6);
		return res;
	}
	res = ge64s(x6, x7);
	return res;
}

/// `merge_sketch_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24a353961dbd38e6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		t4 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24aa7d4b7bcd03fe(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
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
		x12 = i3cbfdeff090b5baf(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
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

/// `wv_cout`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24dd3605024212de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x3);
	let t1 = id3ace252f9b26bff(l, lid0, live, x0, x1, x2, t0, x4);
	let t2 = splat64(x1 as usize as u64);
	let t3 = i5fc9e3d704c246fd(l, lid0, live, t2, t1, 4u32);
	res = R([vandq_u32(t3[0], vdupq_n_u32(7u32))]);
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e2a540df547c1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = idbd574e8f70b9cd0(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i69b7e33750a67faf(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `src_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25387e31e9d877d6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 48] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: *const u8 = core::ptr::null();
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		x4_44 = idb16c44b2d552bb4(l, lid0, live, x4_8);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t1 = [0u8; 48];
		(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
		(t1.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
		(t1.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t1.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24);
		(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
		(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
		res = (t1.as_ptr() as *const [u8; 48]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	let t4 = i9d717b69ec7f538a(l, lid0, live, t3);
	let t5: u32;
	if t4 {
		t5 = 344u32;
	} else {
		t5 = 432u32;
	}
	x4_24 = t2.wrapping_add((t5 as u64) as usize);
	x4_44 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t6 = iccf92246b536d40a(l, lid0, live, arg0, x6);
		let t7 = iee711960cdf35c4e(l, lid0, live, t6.as_ptr());
		x4_44 = x4_44.wrapping_add((t6.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub((t6.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()).wrapping_add(t7));
		x6 = (t6.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
		let t8 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t9 = [0u8; 48];
	(t9.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
	(t9.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
	(t9.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
	(t9.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24);
	(t9.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
	(t9.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
	(t9.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
	(t9.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
	res = (t9.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `wave_gate_gate_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2657f356fe5b2107(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: bool = false;
	let mut x16: bool = false;
	let mut x17: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 5];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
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
		let mut t11 = live;
		let mut t12 = Z1;
		loop {
			let mut t13 = Z1;
			x11 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x12 = (arg2 as *const u32).read_unaligned();
			let mut t14: bool = x12 == 4u32;
			if !t14 {
				t14 = x12 == 3u32;
			}
			if t14 {
				let t15: R<2>;
				let t16 = bits(&t11);
				if t16.count_ones() <= 2 {
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t20: u64 = t19 as usize as u64;
						t17[j] = t20 as u32;
						t17[8 + j] = (t20 >> 32) as u32;
					}
					t15 = core::mem::transmute::<[u32; 16], R<2>>(t17);
				} else {
					let t21 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t15 = splat64(t21 as usize as u64);
				}
				let t22: R<1>;
				let t23 = bits(&t11);
				if t23.count_ones() <= 2 {
					let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
					let mut t25 = [0u32; 8];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = i95883d5f5c3defea(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
						t25[j] = t27;
					}
					t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
				} else {
					t22 = i48d9789a765007c4(l, lid0, t11, t15);
				}
				let t28 = splat(4u32);
				let t29: R<1> = R([vmulq_u32(t28[0], t22[0])]);
				let t30 = splat(384u32);
				let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
				let t32 = cat_w(lo(t31), Z1);
				let t33 = i74908a7f52f26a19(l, lid0, t11, arg5, 10u32, t32);
				if !(t33) {
					t12 = R([vorrq_u32(t12[0], t11[0])]);
				}
				let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
				if any(&t34) {
					let t35: R<2>;
					let t36 = bits(&t11);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 16];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t35 = core::mem::transmute::<[u32; 16], R<2>>(t37);
					} else {
						let t41 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					let t42 = t35 + splat64(320u64);
					let t43 = Z1;
					sta_u32(t42, t11, t43);
					if ((x12) == (3u32)) {
						t12 = R([vorrq_u32(t12[0], t11[0])]);
					}
				}
			}
			let t44: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
			if any(&t44) {
				let t45: R<2>;
				let t46 = bits(&t11);
				if t46.count_ones() <= 2 {
					let mut t47 = [0u32; 16];
					let mut t48 = t46;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t50: u64 = t49 as usize as u64;
						t47[j] = t50 as u32;
						t47[8 + j] = (t50 >> 32) as u32;
					}
					t45 = core::mem::transmute::<[u32; 16], R<2>>(t47);
				} else {
					let t51 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t45 = splat64(t51 as usize as u64);
				}
				x13 = t45;
				let t52 = addrs_w(x13, t11);
				let t53: R<2>;
				let t54 = bits(&t11);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = core::mem::transmute::<[u32; 16], R<2>>(t55);
				} else {
					let t59 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t53 = splat64(t59 as usize as u64);
				}
				x14 = t53;
				let t60 = addrs_w(x14, t11);
				let t61 = x14 + splat64(352u64);
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
				let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
				let t64 = Z1;
				let t65: R<1> = R([vceqq_u32(t63[0], t64[0])]);
				let t66 = x14 + splat64(356u64);
				let t67: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
				let t68 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
				let t69: R<1> = R([vcneq_u32(t68[0], t64[0])]);
				let t70: R<1> = R([vorrq_u32(t65[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(t70[0], t11[0])]);
				if any(&t71) {
					t12 = R([vorrq_u32(t12[0], t11[0])]);
				}
				let t72: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
				if any(&t72) {
					let t73 = x14 + splat64(324u64);
					let t74: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(324u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76: R<1> = R([vcneq_u32(t75[0], t64[0])]);
					let t77: R<1> = R([vandq_u32(t76[0], t11[0])]);
					if any(&t77) {
						let t78 = x14 + splat64(356u64);
						let t79: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
						let t80 = splat(1u32);
						sta_u32(t78, t11, t80);
						t12 = R([vorrq_u32(t12[0], t11[0])]);
					}
					let t81: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
					if any(&t81) {
						x15 = 0i32 != 0;
						x16 = 0i32 != 0;
						x17 = 0u32;
						't82: loop {
							if !(x17 < 8u32) { break; }
							't83: {
								let t84: R<1>;
								let t85 = bits(&t11);
								if t85.count_ones() <= 2 {
									let t86 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
									let mut t87 = [0u32; 8];
									let mut t88 = t85;
									while t88 != 0 {
										let j = t88.trailing_zeros() as usize;
										t88 &= t88 - 1;
										let t89 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, x11.wrapping_mul(8u32).wrapping_add(x17));
										t87[j] = if t89 { u32::MAX } else { 0 };
									}
									t84 = core::mem::transmute::<[u32; 8], R<1>>(t87);
								} else {
									let t90 = splat(x11.wrapping_mul(8u32).wrapping_add(x17));
									t84 = i34384edc517d1117(l, lid0, t11, x13, t90);
								}
								let t91: R<1> = R([vmvnq_u32(t84[0])]);
								let t92: R<1> = R([vandq_u32(t91[0], t11[0])]);
								if any(&t92) {
									break 't83;
								}
								let t93: R<2>;
								let t94 = bits(&t11);
								if t94.count_ones() <= 2 {
									let mut t95 = [0u32; 16];
									let mut t96 = t94;
									while t96 != 0 {
										let j = t96.trailing_zeros() as usize;
										t96 &= t96 - 1;
										let t97: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t98 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t97);
										let t99: u64 = t98 as usize as u64;
										t95[j] = t99 as u32;
										t95[8 + j] = (t99 >> 32) as u32;
									}
									t93 = core::mem::transmute::<[u32; 16], R<2>>(t95);
								} else {
									let t100: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t101 = i23fa898e87babca6(l, lid0, t11, arg0, t100);
									t93 = splat64(t101 as usize as u64);
								}
								x18 = t93;
								let t102 = addrs_w(x18, t11);
								let t103: R<1>;
								let t104 = bits(&t11);
								if t104.count_ones() <= 2 {
									let t105 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
									let mut t106 = [0u32; 8];
									let mut t107 = t104;
									while t107 != 0 {
										let j = t107.trailing_zeros() as usize;
										t107 &= t107 - 1;
										let t108 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
										t106[j] = if t108 { u32::MAX } else { 0 };
									}
									t103 = core::mem::transmute::<[u32; 8], R<1>>(t106);
								} else {
									t103 = i4b7806d9e7fd4f05(l, lid0, t11, x18);
								}
								x19 = t103;
								let mut t109 = Z1;
								let t110: R<1> = R([vandq_u32(t11[0], x19[0])]);
								let t111: R<1> = R([vbicq_u32(t11[0], x19[0])]);
								if any(&t110) {
									let t112: R<1>;
									let t113 = bits(&t110);
									if t113.count_ones() <= 2 {
										let t114 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
										let mut t115 = [0u32; 8];
										let mut t116 = t113;
										while t116 != 0 {
											let j = t116.trailing_zeros() as usize;
											t116 &= t116 - 1;
											let t117 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8);
											t115[j] = t117;
										}
										t112 = core::mem::transmute::<[u32; 8], R<1>>(t115);
									} else {
										t112 = ifffd04008e69d207(l, lid0, t110, x18);
									}
									t109 = R([vbslq_u32(t110[0], t112[0], t109[0])]);
								}
								{
									t109 = R([vbslq_u32(t111[0], t64[0], t109[0])]);
								}
								x20 = t109;
								let mut t118 = Z1;
								let t119: R<1> = R([vandq_u32(t11[0], x19[0])]);
								let t120: R<1> = R([vbicq_u32(t11[0], x19[0])]);
								{
									let t121 = x18 + splat64(340u64);
									let t122: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(340u64 as u64 as usize));
									let t123 = ldj_u32(|j| (t122[j] as *const u8) as *const u8);
									t118 = R([vbslq_u32(t119[0], t123[0], t118[0])]);
								}
								{
									t118 = R([vbslq_u32(t120[0], t64[0], t118[0])]);
								}
								x21 = t118;
								x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
								let t124 = x14 + splat64(x22.wrapping_add(4u32) as u64);
								let t125: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
								x23 = ldj_u32(|j| (t125[j] as *const u8) as *const u8);
								let t126: R<1> = R([vcgtq_u32(x21[0], t64[0])]);
								let t127: R<1> = R([vandq_u32(t126[0], t11[0])]);
								if any(&t127) {
									x16 = 1i32 != 0;
								}
								let t128: R<1> = R([vcgtq_u32(x20[0], x23[0])]);
								let t129: R<1> = R([vandq_u32(t128[0], t11[0])]);
								if any(&t129) {
									x15 = 1i32 != 0;
								}
								if ((x12) == (2u32)) {
									let t130 = x14 + splat64(x22 as u64);
									let t131: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22 as u64) as u64 as usize));
									sta_u32(t130, t11, x23);
									let t132 = x14 + splat64(x22.wrapping_add(4u32) as u64);
									let t133: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t132, t11, x20);
								}
							}
							let t134 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						if ((x12) == (2u32)) {
							t12 = R([vorrq_u32(t12[0], t11[0])]);
						}
						let t135: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
						if any(&t135) {
							if x16 {
								let t136 = x14 + splat64(356u64);
								let t137: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
								let t138 = splat(2u32);
								sta_u32(t136, t11, t138);
								t12 = R([vorrq_u32(t12[0], t11[0])]);
							}
							let t139: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
							if any(&t139) {
								let t140 = x14 + splat64(364u64);
								let t141: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
								let t142 = ldj_u32(|j| (t141[j] as *const u8) as *const u8);
								let t143 = splat(1u32);
								let t144: R<1> = R([vceqq_u32(t142[0], t143[0])]);
								let t145: R<1> = R([vandq_u32(t144[0], t11[0])]);
								if any(&t145) {
									let t146 = x14 + splat64(372u64);
									let t147: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									x24 = ldj_u32(|j| (t147[j] as *const u8) as *const u8);
									let t148 = x14 + splat64(372u64);
									let t149: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t148, t11, t64);
									let t150: R<1> = R([vcneq_u32(x24[0], t64[0])]);
									let t151: R<1> = R([vandq_u32(t150[0], t11[0])]);
									if any(&t151) {
										let t152 = splat(4294967295u32);
										let t153: R<1> = R([vsubq_u32(t152[0], x24[0])]);
										let t154 = x14 + splat64(368u64);
										let t155: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t154, t11, t153);
									} else {
										let t156 = x14 + splat64(364u64);
										let t157: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
										let t158 = splat(2u32);
										sta_u32(t156, t11, t158);
									}
								} else {
									let t159 = x14 + splat64(364u64);
									let t160: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t159, t11, t64);
									if !(x15) {
										let t161 = x14 + splat64(356u64);
										let t162: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t161, t11, t143);
										t12 = R([vorrq_u32(t12[0], t11[0])]);
									}
								}
								let t163: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
								if any(&t163) {
									let t164 = x14 + splat64(352u64);
									let t165: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
									let t166 = ldj_u32(|j| (t165[j] as *const u8) as *const u8);
									let t167 = splat(1024u32);
									let t168: R<1> = R([vcgeq_u32(t166[0], t167[0])]);
									let t169: R<1> = R([vandq_u32(t168[0], t11[0])]);
									if any(&t169) {
										let t170 = x14 + splat64(356u64);
										let t171: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t170, t11, t143);
										ia4197ab82e416702(l, lid0, t11, x14, arg5, 6u32);
										t12 = R([vorrq_u32(t12[0], t11[0])]);
									}
									let t172: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
									if any(&t172) {
										let t173 = x14 + splat64(352u64);
										let t174: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										let t175 = ldj_u32(|j| (t174[j] as *const u8) as *const u8);
										let t176: R<1> = R([vaddq_u32(t175[0], t143[0])]);
										let t177 = x14 + splat64(352u64);
										let t178: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t177, t11, t176);
									}
								}
							}
						}
					}
				}
			}
			t11 = R([vbicq_u32(t11[0], t12[0])]);
			if any(&t11) {
				let t179 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t11 = R([vandq_u32(t11[0], t179[0])]);
			}
			if !any(&t11) { break; }
		}
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x26).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t180: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t180 {
				t180 = (x25.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t181: u32;
			if t180 {
				t181 = 1u32;
			} else {
				t181 = 0u32;
			}
			let t182 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add((x26 as u64) as usize) as *mut u32).write_unaligned(t181);
		}
	}
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a8d1968575724a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a900c89fcabc81(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		res = i4ea0ba58beddf592(l, lid0, live, x1);
		return res;
	}
	let t11 = i802454d4e888592b(l, lid0, live, x1);
	let t12 = x0 + splat64(392u64);
	let t13 = lda_u64(t12, live);
	let t14 = x0 + t13;
	let t15 = splat(2u32);
	let t16: R<1> = R([vceqq_u32(x2[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		let t20 = splat(4u32);
		t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
	}
	{
		let t21 = splat(4u32);
		t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
	}
	let t22: R<1> = R([t17[0]]);
	let t23 = t14 + cat_w(t22, Z1);
	let t24 = lda_u32(t23, live);
	res = R([vaddq_u32(t11[0], t24[0])]);
	return res;
}

/// `ch_agg_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26abf1004aef0cc2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vorrq_u32(t1[0], t0[0])]);
	let t3 = splat(3u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	res = R([vorrq_u32(t2[0], t5[0])]);
	return res;
}

/// `ukl_ctz64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26bf56edfd41bef0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = eq64(x0, splat64(0u64));
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		let t4 = splat(64u32);
		t1 = R([vbslq_u32(t2[0], t4[0], t1[0])]);
	}
	{
		let t5 = splat64(0u64) - x0;
		let t6 = x0 & t5;
		let t7: R<1> = R([vbslq_u32(vceqzq_u32(t6[1]), vaddq_u32(vclzq_u32(t6[0]), vdupq_n_u32(32)), vclzq_u32(t6[1]))]);
		let t8 = splat(63u32);
		let t9: R<1> = R([vsubq_u32(t8[0], t7[0])]);
		t1 = R([vbslq_u32(t3[0], t9[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `i128_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26eb9fbcfa37d8df(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = x0;
	x1_8 = sar64(x0, 63i64 as u32);
	let mut t0 = [[0u8; 16]; 8];
	let t1 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(x1_8);
	for j in 0..8 { (t0[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t1[8 + j] as u64) << 32 | t1[j] as u64); (t0[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `phase_parts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i270a8e758a5db72d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: *const u8, x4: u32) {
	let mut x6 = [[0u8; 48]; 8];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z1; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x4);
	let t1 = idb197bc63cf29f8d(l, lid0, live, x1b, x1i, t0);
	let t2 = iota(0u32);
	let t3 = ix_on(live, t2);
	x5_0 = ld_u32((t1.as_ptr() as *const u8) as *const u8, t3, 24);
	let t4 = ix_on(live, t2);
	x5_4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(4) as *const u8, t4, 24);
	let t5 = ix_on(live, t2);
	x5_8 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 24);
	let t6 = ix_on(live, t2);
	x5_12 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 24);
	let t7 = ix_on(live, t2);
	x5_16 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 24);
	let t8 = ix_on(live, t2);
	x5_20 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(20) as *const u8, t8, 24);
	let t9 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t10 = if887fe876c04e6f6(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t11 = words1(t2);
	stj_u64(live, t10, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t11[j] as usize * 48));
	let t12 = i04dc1a215280acfd(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t13 = i04dc1a215280acfd(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t14 = t12 - t13;
	let t15 = words1(t2);
	stj_u64(live, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 48));
	let t16 = cat_w(lo(x5_12), Z1);
	let t17 = words1(t2);
	stj_u64(live, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 48));
	let t18 = cat_w(lo(x5_16), Z1);
	let t19 = words1(t2);
	stj_u64(live, t18, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t19[j] as usize * 48));
	let t20 = cat_w(lo(x5_8), Z1);
	let t21 = words1(t2);
	stj_u64(live, t20, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t21[j] as usize * 48));
	let t22 = cat_w(lo(x5_20), Z1);
	let t23 = words1(t2);
	stj_u64(live, t22, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t23[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t24 = ib8f6ffb1bfcd4b89(l, lid0, live, x3);
		let t25 = ix_on(live, t2);
		let t26 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t25, 48);
		let t27 = splat(t24);
		i1e669210fcfff2be(l, lid0, live, x3, t27, t0, x7, t26);
		let t28 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `wv_adder`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2719a3e073455259(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i3efa102eeb2d1d20(l, lid0, live, x0, x1);
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x3 = lda_u32(t4, live);
	x4 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(x4);
		let t7: R<1> = R([vcleq_u32(t6[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t7[0])]);
		if !any(&t5) { break; }
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], x4);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat(x4);
			t8 = ibc0c30cbf3bd0e8e(l, lid0, t5, x0, x1, t15);
		}
		x5 = t8;
		let t16: R<1>;
		let t17 = bits(&t5);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t16 = iad5df55d7c5124bd(l, lid0, t5, x0, x5);
		}
		let t23: R<1> = R([vceqq_u32(t16[0], x2[0])]);
		let t24: R<1> = R([vandq_u32(t5[0], t23[0])]);
		{
			res = R([vbslq_u32(t24[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		let t25: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_raw`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2767ce6c0ca29164(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a6: u32 = (x0.wrapping_add(80usize).wrapping_add(56usize) as *const u32).read_unaligned();
    let a7: u32 = (x0.wrapping_add(80usize).wrapping_add(64usize) as *const u32).read_unaligned();
    let a8: u32 = (x0.wrapping_add(80usize).wrapping_add(52usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = i65e9edabd4d55458(l, lid0, live, x0, a1.wrapping_add(x2), a2);
		return res;
	}
	if ((a0) == (1u32)) {
		let t0 = i5214bf92d9ec2f69(l, lid0, live, x0, a3, x2);
		let t1 = i45ced1c6e7bab206(l, lid0, live, a4, a3);
		res = i65e9edabd4d55458(l, lid0, live, x0, t0, t1);
		return res;
	}
	if ((a0) == (2u32)) {
		let t2 = i5214bf92d9ec2f69(l, lid0, live, x0, a3, x2);
		res = t2 as i64;
		return res;
	}
	if ((a0) == (3u32)) {
		res = (a5.wrapping_add((a6.wrapping_add(8u32.wrapping_mul(a3.wrapping_mul(a7).wrapping_add(x2))) as u64) as usize) as *const i64).read_unaligned();
		return res;
	}
	res = (a5.wrapping_add((a8.wrapping_add(4u32.wrapping_mul(a3.wrapping_mul(a7.wrapping_add(1u32)).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i278d7c4ee0d6a800(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id22197b571ecb72b(l, lid0, live, x0, x1, x2);
	let t1 = i89cb8ce54b744ad9(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i279add497438af22(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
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
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i832571e07e236597(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_xknown`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27e77896c472f21b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ifc74e0efb45e3bd0(l, lid0, live, x1, x2);
	x4 = (a0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	if ((x4) == (1u32)) {
		let t0 = i88d618e5f0d8cef2(l, lid0, live, x0, x2);
		let t1 = splat(4294967295u32);
		res = R([vcneq_u32(t0[0], t1[0])]);
		return res;
	}
	let mut t2: bool = x4 == 2u32;
	if t2 {
		t2 = ((a0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == a1;
	}
	if t2 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = id042711a209e12bd(l, lid0, live, a0, x3);
	res = splat(if t3 { u32::MAX } else { 0 });
	return res;
}

/// `wv_head_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i281a538b25cf700f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9b: *const u8, x9i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = i6b371e870e33c626(l, lid0, live, t0, x8);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3: R<1> = R([vcltq_u32(t2[0], x10[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = i3cbfdeff090b5baf(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t5 = iota(x9i);
		let t6 = words1(t5);
		stj_u64(t1, t4, |j| (x9b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t6[j] as usize * 128));
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `ch_analyse`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28246c1cfa5f1c22(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x8 = [[0u8; 208]; 8];
	let mut x17 = [[0u8; 208]; 8];
	let mut x40 = [[0u8; 208]; 8];
	let mut x46 = [[0u8; 208]; 8];
	let mut x53 = [[0u8; 208]; 8];
	let mut x58 = [[0u8; 208]; 8];
	let mut x63 = [[0u8; 208]; 8];
	let mut x65 = [[0u8; 208]; 8];
	let mut x67 = [[0u8; 208]; 8];
	let mut x14: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x32: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x49: u32 = 0;
	let mut x55: u32 = 0;
	let mut x61: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x15, mut x18, mut x21, mut x23, mut x26, mut x27, mut x29, mut x33, mut x35, mut x37, mut x39, mut x41, mut x43, mut x44, mut x45, mut x47, mut x51, mut x52, mut x54, mut x56, mut x59, mut x62, mut x64, mut x66, mut x68] = [Z1; 30];
	let [mut x11, mut x12, mut x16, mut x19, mut x20, mut x24, mut x28, mut x30, mut x31, mut x34, mut x42, mut x48, mut x50, mut x57, mut x60] = [Z2; 15];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	let t0 = splat(32u32);
	let t1: R<1> = R([vcgtq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = Z1;
		x6 = t4;
		x7 = t4;
		let t5 = if744221f5e55cc53(l, lid0, live, x0, x4, x5);
		let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x9 = idbb6018b887d2e5d(l, lid0, live, x8.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9: R<1> = R([vcneq_u32(x9[0], t8[0])]);
			t7 = R([vandq_u32(t7[0], t9[0])]);
			if !any(&t7) { break; }
			let t10 = x7;
			x7 = R([vsubq_u32(x7[0], t7[0])]);
			let t11: R<1> = R([vandq_u32(t7[0], live[0])]);
			x9 = idbb6018b887d2e5d(l, lid0, t11, x8.as_mut_ptr() as *const u8, 0u32);
		}
		let t12 = splat(64u32);
		let t13: R<1> = R([vcgtq_u32(x7[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			let t15 = splat(1u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t16 = splat64(0i64 as u64);
			x10 = ifcf376b0e11d9b4f(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19: R<1> = R([vcneq_u32(x10[0], t18[0])]);
				t17 = R([vandq_u32(t17[0], t19[0])]);
				if !any(&t17) { break; }
				let mut t20 = Z1;
				x11 = i28f2cc2fe7408237(l, lid0, t17, x0, x10);
				x12 = ia88efc4e3f2d8073(l, lid0, t17, x0, x10);
				let t21 = lt64s(x11, splat64(0i64 as u64));
				let t22 = ge64s(x11, splat64(64i64 as u64));
				let t23: R<1> = R([vorrq_u32(t21[0], t22[0])]);
				let t24 = ge64s(x12, splat64(64i64 as u64));
				let t25: R<1> = R([vorrq_u32(t23[0], t24[0])]);
				let t26: R<1> = R([vandq_u32(t17[0], t25[0])]);
				{
					let t27 = splat(1u32);
					res = R([vbslq_u32(t26[0], t27[0], res[0])]);
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t28: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t20[0])]);
				if any(&t28) {
					let t29 = splat64(x1 as usize as u64);
					let t30 = i8b940927d6db7cbc(l, lid0, t28, x0, t29, x10);
					let t31: R<1> = R([vmvnq_u32(t30[0])]);
					let t32: R<1> = R([vandq_u32(t28[0], t31[0])]);
					if any(&t32) {
						t20 = R([vorrq_u32(t20[0], t32[0])]);
					}
					let t33: R<1> = R([vbicq_u32(vandq_u32(t28[0], live[0]), t20[0])]);
					if any(&t33) {
						x13 = t18;
						x14 = 0u32;
						let mut t34 = t33;
						loop {
							let t35: R<1> = R([vceqq_u32(x13[0], t18[0])]);
							let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x14 < 4u32 { u32::MAX } else { 0 }), t35[0])]);
							t34 = R([vandq_u32(t34[0], t36[0])]);
							if !any(&t34) { break; }
							let t37: R<2>;
							let t38 = bits(&t34);
							if t38.count_ones() <= 2 {
								let mut t39 = [0u32; 16];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x14));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[8 + j] = (t42 >> 32) as u32;
								}
								t37 = core::mem::transmute::<[u32; 16], R<2>>(t39);
							} else {
								let t43 = i33c18fc931fb820f(l, lid0, t34, x1, 29u32.wrapping_add(x14));
								t37 = splat64(t43 as u64);
							}
							let t44 = ne64(t37, splat64(0i64 as u64));
							let t45: R<1> = R([vandq_u32(t34[0], t44[0])]);
							let mut t46: R<1> = t44;
							if any(&t45) {
								let t47: R<2>;
								let t48 = bits(&t45);
								if t48.count_ones() <= 2 {
									let mut t49 = [0u32; 16];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x14));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[8 + j] = (t52 >> 32) as u32;
									}
									t47 = core::mem::transmute::<[u32; 16], R<2>>(t49);
								} else {
									let t53 = i33c18fc931fb820f(l, lid0, t45, x1, 29u32.wrapping_add(x14));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = ie66e47c31f67939d(l, lid0, t45, t54, t55, x10, t56);
								let t58 = eq64(t47, t57);
								t46 = R([vbslq_u32(t45[0], t58[0], t46[0])]);
							}
							let t59: R<1> = R([vandq_u32(t34[0], t46[0])]);
							{
								let t60 = splat(x14);
								x13 = R([vbslq_u32(t59[0], t60[0], x13[0])]);
							}
							let t61: R<1> = R([vandq_u32(t34[0], live[0])]);
							let t62 = x14;
							x14 = x14.wrapping_add(1u32);
						}
						let t63: R<1> = R([vceqq_u32(x13[0], t18[0])]);
						let t64: R<1> = R([vandq_u32(t33[0], t63[0])]);
						{
							let t65 = splat(14u32);
							res = R([vbslq_u32(t64[0], t65[0], res[0])]);
							live = R([vbicq_u32(live[0], t64[0])]);
						}
						let t66: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t20[0])]);
						if any(&t66) {
							let t67 = splat(168u32);
							let t68: R<1> = R([vmulq_u32(t67[0], x6[0])]);
							x15 = R([vaddq_u32(x2[0], t68[0])]);
							let t69: R<1> = R([x11[0]]);
							let t70: R<1> = R([vaddq_u32(x15[0], t4[0])]);
							let t71 = words1(t70);
							stj_u32(t66, t69, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
							let t72 = splat(1u32);
							let t73: R<1> = R([vaddq_u32(x13[0], t72[0])]);
							let t74 = splat(4u32);
							let t75: R<1> = R([vaddq_u32(x15[0], t74[0])]);
							let t76 = words1(t75);
							stj_u32(t66, t73, |j| (x1 as *mut u8).add(t76[j] as usize * 1));
							let t77 = splat(8u32);
							let t78: R<1> = R([vaddq_u32(x15[0], t77[0])]);
							let t79 = words1(t78);
							stj_u32(t66, x6, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
							let t80 = splat(12u32);
							let t81: R<1> = R([vaddq_u32(x15[0], t80[0])]);
							let t82 = words1(t81);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
							let t83 = splat(16u32);
							let t84: R<1> = R([vaddq_u32(x15[0], t83[0])]);
							let t85 = words1(t84);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
							let t86 = splat(20u32);
							let t87: R<1> = R([vaddq_u32(x15[0], t86[0])]);
							let t88 = words1(t87);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
							let t89: R<1> = R([vaddq_u32(x15[0], t0[0])]);
							let t90 = words1(t89);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
							let t91 = splat(36u32);
							let t92: R<1> = R([vaddq_u32(x15[0], t91[0])]);
							let t93 = words1(t92);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
							let t94 = splat(24u32);
							let t95: R<1> = R([vaddq_u32(x15[0], t94[0])]);
							let t96 = splat64(0u64);
							let t97 = words1(t95);
							stj_u64(t66, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
							let t98 = x6;
							x6 = R([vsubq_u32(x6[0], t66[0])]);
						}
					}
				}
				let t99: R<1> = R([vandq_u32(t17[0], live[0])]);
				let t100 = i28f2cc2fe7408237(l, lid0, t99, x0, x10);
				let t101 = ia88efc4e3f2d8073(l, lid0, t99, x0, x10);
				let t102 = ifcf376b0e11d9b4f(l, lid0, t99, x0, x4, x5, 0i32 != 0, t100, t101);
				x10 = R([vbslq_u32(t99[0], t102[0], x10[0])]);
				t17 = R([vandq_u32(t17[0], live[0])]);
			}
			if any(&live) {
				let t103 = splat64(0u64);
				x16 = R(core::array::from_fn(|r| vbslq_u32(live[0], t103[r], x16[r])));
				let t104 = if744221f5e55cc53(l, lid0, live, x0, x4, x5);
				let t105 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t105[j] != 0 { core::ptr::copy(((t104.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x17.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t106 = idbb6018b887d2e5d(l, lid0, live, x17.as_mut_ptr() as *const u8, 0u32);
				x18 = R([vbslq_u32(live[0], t106[0], x18[0])]);
				let mut t107 = live;
				loop {
					let t108 = splat(4294967295u32);
					let t109: R<1> = R([vcneq_u32(x18[0], t108[0])]);
					t107 = R([vandq_u32(t107[0], t109[0])]);
					if !any(&t107) { break; }
					let mut t110 = Z1;
					x19 = i28f2cc2fe7408237(l, lid0, t107, x0, x18);
					x20 = ia88efc4e3f2d8073(l, lid0, t107, x0, x18);
					let t111 = ge64s(x20, splat64(0i64 as u64));
					let t112: R<1> = R([vbicq_u32(t107[0], t111[0])]);
					let mut t113: R<1> = t111;
					if any(&t112) {
						let t114 = splat64(x1 as usize as u64);
						let t115 = i8b940927d6db7cbc(l, lid0, t112, x0, t114, x18);
						t113 = R([vbslq_u32(t112[0], t115[0], t113[0])]);
					}
					let t116: R<1> = R([vandq_u32(t107[0], t113[0])]);
					if any(&t116) {
						t110 = R([vorrq_u32(t110[0], t116[0])]);
					}
					let t117: R<1> = R([vbicq_u32(vandq_u32(t107[0], live[0]), t110[0])]);
					if any(&t117) {
						x21 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x22 = 0u32;
						x23 = ie8e949bf2fc88d66(l, lid0, t117, x0, x4, x5, x19, x20);
						let mut t118 = t117;
						loop {
							let t119 = splat(x22);
							let t120: R<1> = R([vcltq_u32(t119[0], x23[0])]);
							let t121: R<1> = R([vandq_u32(t120[0], x21[0])]);
							t118 = R([vandq_u32(t118[0], t121[0])]);
							if !any(&t118) { break; }
							let t122 = splat64(x1 as usize as u64);
							let t123 = splat(x22);
							let t124 = ifeac7376d74af133(l, lid0, t118, x0, t122, x4, x5, x18, t123, &mut x24);
							let t125 = splat(1u32);
							let t126: R<1> = R([vceqq_u32(t124[0], t125[0])]);
							let t127: R<1> = R([vandq_u32(t118[0], t126[0])]);
							let mut t128: R<1> = t126;
							if any(&t127) {
								let t129 = id4f3d1922b628de7(l, lid0, t127, x0, x1, x4, x5, x24);
								t128 = R([vbslq_u32(t127[0], t129[0], t128[0])]);
							}
							let t130: R<1> = R([vandq_u32(t118[0], t128[0])]);
							{
								let t131 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x21 = R([vbslq_u32(t130[0], t131[0], x21[0])]);
							}
							let t132: R<1> = R([vandq_u32(t118[0], live[0])]);
							let t133 = x22;
							x22 = x22.wrapping_add(1u32);
						}
						let t134: R<1> = R([vandq_u32(t117[0], x21[0])]);
						{
							let t135: R<1> = R([x19[0]]);
							let t136 = shlv64(splat64(1u64), t135);
							let t137 = x16 | t136;
							x16 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t137[r], x16[r])));
						}
					}
					let t138: R<1> = R([vandq_u32(t107[0], live[0])]);
					let t139 = idbb6018b887d2e5d(l, lid0, t138, x17.as_mut_ptr() as *const u8, 0u32);
					x18 = R([vbslq_u32(t138[0], t139[0], x18[0])]);
				}
				x25 = 0u32;
				let mut t140 = live;
				loop {
					let t141 = splat(x25);
					let t142: R<1> = R([vcltq_u32(t141[0], x3[0])]);
					t140 = R([vandq_u32(t140[0], t142[0])]);
					if !any(&t140) { break; }
					let mut t143 = Z1;
					let t144 = splat(168u32.wrapping_mul(x25));
					x26 = R([vaddq_u32(x2[0], t144[0])]);
					x27 = t4;
					let t145: R<2>;
					let t146 = bits(&t140);
					if t146.count_ones() <= 2 {
						let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let mut t148 = [0u32; 16];
						let mut t149 = t146;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), x1, t147[j]);
							let t151: u64 = t150 as u64;
							t148[j] = t151 as u32;
							t148[8 + j] = (t151 >> 32) as u32;
						}
						t145 = core::mem::transmute::<[u32; 16], R<2>>(t148);
					} else {
						let t152 = splat64(x1 as usize as u64);
						t145 = i8349fdfae9a40bd4(l, lid0, t140, t152, x26);
					}
					x28 = t145;
					x29 = ifcf376b0e11d9b4f(l, lid0, t140, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t153 = t140;
					loop {
						let t154 = splat(4294967295u32);
						let t155: R<1> = R([vcneq_u32(x29[0], t154[0])]);
						t153 = R([vandq_u32(t153[0], t155[0])]);
						if !any(&t153) { break; }
						let mut t156 = Z1;
						x30 = i28f2cc2fe7408237(l, lid0, t153, x0, x29);
						x31 = ia88efc4e3f2d8073(l, lid0, t153, x0, x29);
						let t157 = ne64(x30, x28);
						let t158 = lt64s(x31, splat64(0i64 as u64));
						let t159: R<1> = R([vorrq_u32(t157[0], t158[0])]);
						let t160: R<1> = R([vandq_u32(t153[0], t159[0])]);
						if any(&t160) {
							t156 = R([vorrq_u32(t156[0], t160[0])]);
						}
						let t161: R<1> = R([vbicq_u32(vandq_u32(t153[0], live[0]), t156[0])]);
						if any(&t161) {
							x32 = 0u32;
							x33 = ie8e949bf2fc88d66(l, lid0, t161, x0, x4, x5, x30, x31);
							let mut t162 = t161;
							loop {
								let t163 = splat(x32);
								let t164: R<1> = R([vcltq_u32(t163[0], x33[0])]);
								t162 = R([vandq_u32(t162[0], t164[0])]);
								if !any(&t162) { break; }
								let mut t165 = Z1;
								let t166 = splat64(x1 as usize as u64);
								let t167 = splat(x32);
								let t168 = ifeac7376d74af133(l, lid0, t162, x0, t166, x4, x5, x29, t167, &mut x34);
								let t169 = splat(1u32);
								let t170: R<1> = R([vcneq_u32(t168[0], t169[0])]);
								let t171: R<1> = R([vandq_u32(t162[0], t170[0])]);
								if any(&t171) {
									t165 = R([vorrq_u32(t165[0], t171[0])]);
								}
								let t172: R<1> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t165[0])]);
								if any(&t172) {
									x35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x36 = 0u32;
									let mut t173 = t172;
									loop {
										let t174 = splat(x36);
										let t175: R<1> = R([vcltq_u32(t174[0], x27[0])]);
										t173 = R([vandq_u32(t173[0], t175[0])]);
										if !any(&t173) { break; }
										let t176: R<1> = R([vbicq_u32(t173[0], x35[0])]);
										let mut t177: R<1> = x35;
										if any(&t176) {
											let t178: R<2>;
											let t179 = bits(&t176);
											if t179.count_ones() <= 2 {
												let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
												let mut t181 = [0u32; 16];
												let mut t182 = t179;
												while t182 != 0 {
													let j = t182.trailing_zeros() as usize;
													t182 &= t182 - 1;
													let t183 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t180[j], x36);
													let t184: u64 = t183 as u64;
													t181[j] = t184 as u32;
													t181[8 + j] = (t184 >> 32) as u32;
												}
												t178 = core::mem::transmute::<[u32; 16], R<2>>(t181);
											} else {
												let t185 = splat64(x1 as usize as u64);
												let t186 = splat(x36);
												t178 = ie2dd5800d7881037(l, lid0, t176, t185, x26, t186);
											}
											let t187 = eq64(t178, x34);
											t177 = R([vbslq_u32(t176[0], t187[0], t177[0])]);
										}
										x35 = R([vbslq_u32(t173[0], t177[0], x35[0])]);
										let t188: R<1> = R([vandq_u32(t173[0], live[0])]);
										let t189 = x36;
										x36 = x36.wrapping_add(1u32);
									}
									let t190: R<1> = R([vbicq_u32(t172[0], x35[0])]);
									let mut t191: R<1> = x35;
									if any(&t190) {
										let t192 = ia86517c652823539(l, lid0, t190, x0, x4, x5, x28, x34);
										let t193: R<1> = R([vmvnq_u32(t192[0])]);
										t191 = R([vbslq_u32(t190[0], t193[0], t191[0])]);
									}
									let t194: R<1> = R([vandq_u32(t172[0], t191[0])]);
									if any(&t194) {
										t165 = R([vorrq_u32(t165[0], t194[0])]);
									}
									let t195: R<1> = R([vbicq_u32(vandq_u32(t172[0], live[0]), t165[0])]);
									if any(&t195) {
										let t196: R<1> = R([vaddq_u32(x27[0], t169[0])]);
										let t197 = splat(16u32);
										let t198: R<1> = R([vcgeq_u32(t196[0], t197[0])]);
										let t199: R<1> = R([vandq_u32(t195[0], t198[0])]);
										{
											let t200 = splat(2u32);
											res = R([vbslq_u32(t199[0], t200[0], res[0])]);
											live = R([vbicq_u32(live[0], t199[0])]);
										}
										let t201: R<1> = R([vbicq_u32(vandq_u32(t195[0], live[0]), t165[0])]);
										if any(&t201) {
											let t202 = splat(40u32);
											let t203: R<1> = R([vaddq_u32(x26[0], t202[0])]);
											let t204 = splat(8u32);
											let t205: R<1> = R([vmulq_u32(t204[0], x27[0])]);
											let t206: R<1> = R([vaddq_u32(t203[0], t205[0])]);
											let t207 = words1(t206);
											stj_u64(t201, x34, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
											let t208 = x27;
											x27 = R([vsubq_u32(x27[0], t201[0])]);
										}
									}
								}
								let t209: R<1> = R([vandq_u32(t162[0], live[0])]);
								let t210 = x32;
								x32 = x32.wrapping_add(1u32);
								t162 = R([vandq_u32(t162[0], live[0])]);
							}
						}
						let t211: R<1> = R([vandq_u32(t153[0], live[0])]);
						let t212 = i28f2cc2fe7408237(l, lid0, t211, x0, x29);
						let t213 = ia88efc4e3f2d8073(l, lid0, t211, x0, x29);
						let t214 = ifcf376b0e11d9b4f(l, lid0, t211, x0, x4, x5, 0i32 != 0, t212, t213);
						x29 = R([vbslq_u32(t211[0], t214[0], x29[0])]);
						t153 = R([vandq_u32(t153[0], live[0])]);
					}
					let t215: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t143[0])]);
					if any(&t215) {
						x37 = t4;
						x38 = 0u32;
						let mut t216 = t215;
						loop {
							let t217 = splat(x38);
							let t218: R<1> = R([vcltq_u32(t217[0], x27[0])]);
							t216 = R([vandq_u32(t216[0], t218[0])]);
							if !any(&t216) { break; }
							x39 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t219 = if744221f5e55cc53(l, lid0, t216, x0, x4, x5);
							let t220 = core::mem::transmute::<R<1>, [u32; 8]>(t216);
							for j in 0..8 { if t220[j] != 0 { core::ptr::copy(((t219.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x40.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x41 = idbb6018b887d2e5d(l, lid0, t216, x40.as_mut_ptr() as *const u8, 0u32);
							let mut t221 = t216;
							loop {
								let t222 = splat(4294967295u32);
								let t223: R<1> = R([vcneq_u32(x41[0], t222[0])]);
								let t224: R<1> = R([vmvnq_u32(x39[0])]);
								let t225: R<1> = R([vandq_u32(t223[0], t224[0])]);
								t221 = R([vandq_u32(t221[0], t225[0])]);
								if !any(&t221) { break; }
								let t226 = i28f2cc2fe7408237(l, lid0, t221, x0, x41);
								let t227 = eq64(t226, x28);
								let t228: R<1> = R([vandq_u32(t221[0], t227[0])]);
								let mut t229: R<1> = t227;
								if any(&t228) {
									let t230 = ia88efc4e3f2d8073(l, lid0, t228, x0, x41);
									let t231 = ge64s(t230, splat64(0i64 as u64));
									t229 = R([vbslq_u32(t228[0], t231[0], t229[0])]);
								}
								let t232: R<1> = R([vandq_u32(t221[0], t229[0])]);
								let mut t233: R<1> = t229;
								if any(&t232) {
									let t234: R<2>;
									let t235 = bits(&t232);
									if t235.count_ones() <= 2 {
										let t236 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
										let mut t237 = [0u32; 16];
										let mut t238 = t235;
										while t238 != 0 {
											let j = t238.trailing_zeros() as usize;
											t238 &= t238 - 1;
											let t239 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t236[j], x38);
											let t240: u64 = t239 as u64;
											t237[j] = t240 as u32;
											t237[8 + j] = (t240 >> 32) as u32;
										}
										t234 = core::mem::transmute::<[u32; 16], R<2>>(t237);
									} else {
										let t241 = splat64(x1 as usize as u64);
										let t242 = splat(x38);
										t234 = ie2dd5800d7881037(l, lid0, t232, t241, x26, t242);
									}
									let t243 = splat64(x1 as usize as u64);
									let t244 = ib50f8edeeff91d75(l, lid0, t232, x0, t243, x4, x5, x41, t234);
									t233 = R([vbslq_u32(t232[0], t244[0], t233[0])]);
								}
								x39 = R([vbslq_u32(t221[0], t233[0], x39[0])]);
								let t245: R<1> = R([vandq_u32(t221[0], live[0])]);
								let t246 = idbb6018b887d2e5d(l, lid0, t245, x40.as_mut_ptr() as *const u8, 0u32);
								x41 = R([vbslq_u32(t245[0], t246[0], x41[0])]);
							}
							let t247: R<1> = R([vmvnq_u32(x39[0])]);
							let t248: R<1> = R([vandq_u32(t216[0], t247[0])]);
							{
								let t249 = splat(1u32.wrapping_shl(x38 as u32));
								let t250: R<1> = R([vorrq_u32(x37[0], t249[0])]);
								x37 = R([vbslq_u32(t248[0], t250[0], x37[0])]);
							}
							let t251: R<1> = R([vandq_u32(t216[0], live[0])]);
							let t252 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						x42 = t103;
						x43 = t4;
						x44 = t4;
						let t253: R<1> = R([vcneq_u32(x37[0], t4[0])]);
						let mut t254 = Z1;
						let t255: R<1> = R([vandq_u32(t215[0], t253[0])]);
						let t256: R<1> = R([vbicq_u32(t215[0], t253[0])]);
						{
							let t257 = splat(1u32);
							t254 = R([vbslq_u32(t255[0], t257[0], t254[0])]);
						}
						{
							t254 = R([vbslq_u32(t256[0], t4[0], t254[0])]);
						}
						let t258 = splat(1u32);
						x45 = R([vaddq_u32(t258[0], t254[0])]);
						let t259: R<1> = R([vcneq_u32(x37[0], t4[0])]);
						let t260: R<1> = R([vandq_u32(t215[0], t259[0])]);
						if any(&t260) {
							let t261 = if744221f5e55cc53(l, lid0, t260, x0, x4, x5);
							let t262 = core::mem::transmute::<R<1>, [u32; 8]>(t260);
							for j in 0..8 { if t262[j] != 0 { core::ptr::copy(((t261.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x46.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x47 = idbb6018b887d2e5d(l, lid0, t260, x46.as_mut_ptr() as *const u8, 0u32);
							let mut t263 = t260;
							loop {
								let t264 = splat(4294967295u32);
								let t265: R<1> = R([vcneq_u32(x47[0], t264[0])]);
								t263 = R([vandq_u32(t263[0], t265[0])]);
								if !any(&t263) { break; }
								let mut t266 = Z1;
								x48 = i28f2cc2fe7408237(l, lid0, t263, x0, x47);
								let t267: R<1> = R([x48[0]]);
								let t268 = shrv64(x16, t267);
								let t269: R<1> = R([vandq_u32(t268[0], t258[0])]);
								let t270 = eq64(cat_w(t269, Z1), splat64(0u64));
								let t271: R<1> = R([vandq_u32(t263[0], t270[0])]);
								if any(&t271) {
									t266 = R([vorrq_u32(t266[0], t271[0])]);
								}
								let t272: R<1> = R([vbicq_u32(vandq_u32(t263[0], live[0]), t266[0])]);
								if any(&t272) {
									x49 = 0u32;
									let mut t273 = t272;
									loop {
										let t274 = splat(x49);
										let t275: R<1> = R([vcltq_u32(t274[0], x27[0])]);
										t273 = R([vandq_u32(t273[0], t275[0])]);
										if !any(&t273) { break; }
										let t276: R<1> = R([vshlq_u32(x37[0], vnegq_s32(vdupq_n_s32((x49 & 31) as i32)))]);
										let t277: R<1> = R([vandq_u32(t276[0], t258[0])]);
										let t278: R<1> = R([vcneq_u32(t277[0], t4[0])]);
										let t279: R<1> = R([vandq_u32(t273[0], t278[0])]);
										let mut t280: R<1> = t278;
										if any(&t279) {
											let t281: R<2>;
											let t282 = bits(&t279);
											if t282.count_ones() <= 2 {
												let t283 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
												let mut t284 = [0u32; 16];
												let mut t285 = t282;
												while t285 != 0 {
													let j = t285.trailing_zeros() as usize;
													t285 &= t285 - 1;
													let t286 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t283[j], x49);
													let t287: u64 = t286 as u64;
													t284[j] = t287 as u32;
													t284[8 + j] = (t287 >> 32) as u32;
												}
												t281 = core::mem::transmute::<[u32; 16], R<2>>(t284);
											} else {
												let t288 = splat64(x1 as usize as u64);
												let t289 = splat(x49);
												t281 = ie2dd5800d7881037(l, lid0, t279, t288, x26, t289);
											}
											let t290 = splat64(x1 as usize as u64);
											let t291 = i3fa75f5a79b41341(l, lid0, t279, x0, t290, x4, x5, x47, t281);
											t280 = R([vbslq_u32(t279[0], t291[0], t280[0])]);
										}
										let t292: R<1> = R([vandq_u32(t273[0], t280[0])]);
										{
											let t293: R<1> = R([x48[0]]);
											let t294 = shlv64(splat64(1u64), t293);
											let t295 = x42 | t294;
											x42 = R(core::array::from_fn(|r| vbslq_u32(t292[0], t295[r], x42[r])));
										}
										let t296: R<1> = R([vandq_u32(t273[0], live[0])]);
										let t297 = x49;
										x49 = x49.wrapping_add(1u32);
									}
								}
								let t298: R<1> = R([vandq_u32(t263[0], live[0])]);
								let t299 = idbb6018b887d2e5d(l, lid0, t298, x46.as_mut_ptr() as *const u8, 0u32);
								x47 = R([vbslq_u32(t298[0], t299[0], x47[0])]);
							}
							x50 = t103;
							let mut t300 = t260;
							loop {
								let t301 = !x50;
								let t302 = x42 & t301;
								let t303 = ne64(t302, splat64(0u64));
								t300 = R([vandq_u32(t300[0], t303[0])]);
								if !any(&t300) { break; }
								let mut t304 = Z1;
								let t305 = !x50;
								let t306 = x42 & t305;
								let t307: R<1>;
								let t308 = bits(&t300);
								if t308.count_ones() <= 2 {
									let t309 = core::mem::transmute::<R<2>, [u32; 16]>(t306);
									let mut t310 = [0u32; 8];
									let mut t311 = t308;
									while t311 != 0 {
										let j = t311.trailing_zeros() as usize;
										t311 &= t311 - 1;
										let t312 = i5cdd584c9bcaa26f(l, lid0, splat(u32::MAX), (t309[8 + j] as u64) << 32 | t309[j] as u64);
										t310[j] = t312;
									}
									t307 = core::mem::transmute::<[u32; 8], R<1>>(t310);
								} else {
									t307 = i26bf56edfd41bef0(l, lid0, t300, t306);
								}
								x51 = t307;
								let t313: R<1> = R([x51[0]]);
								let t314 = shlv64(splat64(1u64), t313);
								let t315 = x50 | t314;
								x50 = R(core::array::from_fn(|r| vbslq_u32(t300[0], t315[r], x50[r])));
								let t316 = splat(4294967295u32);
								x52 = t316;
								let t317 = if744221f5e55cc53(l, lid0, t300, x0, x4, x5);
								let t318 = core::mem::transmute::<R<1>, [u32; 8]>(t300);
								for j in 0..8 { if t318[j] != 0 { core::ptr::copy(((t317.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x53.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x54 = idbb6018b887d2e5d(l, lid0, t300, x53.as_mut_ptr() as *const u8, 0u32);
								let mut t319 = t300;
								loop {
									let t320: R<1> = R([vcneq_u32(x54[0], t316[0])]);
									let t321: R<1> = R([vceqq_u32(x52[0], t316[0])]);
									let t322: R<1> = R([vandq_u32(t320[0], t321[0])]);
									t319 = R([vandq_u32(t319[0], t322[0])]);
									if !any(&t319) { break; }
									let t323 = i28f2cc2fe7408237(l, lid0, t319, x0, x54);
									let t324: R<1> = R([x51[0]]);
									let t325 = eq64(t323, cat_w(t324, Z1));
									let t326: R<1> = R([vandq_u32(t319[0], t325[0])]);
									let mut t327: R<1> = t325;
									if any(&t326) {
										let t328 = ia88efc4e3f2d8073(l, lid0, t326, x0, x54);
										let t329 = eq64(t328, splat64(((-1i32) as i64) as u64));
										t327 = R([vbslq_u32(t326[0], t329[0], t327[0])]);
									}
									let t330: R<1> = R([vandq_u32(t319[0], t327[0])]);
									{
										x52 = R([vbslq_u32(t330[0], x54[0], x52[0])]);
									}
									let t331: R<1> = R([vandq_u32(t319[0], live[0])]);
									let t332 = idbb6018b887d2e5d(l, lid0, t331, x53.as_mut_ptr() as *const u8, 0u32);
									x54 = R([vbslq_u32(t331[0], t332[0], x54[0])]);
								}
								let t333: R<1> = R([vceqq_u32(x52[0], t316[0])]);
								let t334: R<1> = R([vandq_u32(t300[0], t333[0])]);
								if any(&t334) {
									t304 = R([vorrq_u32(t304[0], t334[0])]);
								}
								let t335: R<1> = R([vbicq_u32(vandq_u32(t300[0], live[0]), t304[0])]);
								if any(&t335) {
									x55 = 0u32;
									let t336 = cat_w(lo(x51), Z1);
									let t337 = splat64(((-1i32) as i64) as u64);
									x56 = ie8e949bf2fc88d66(l, lid0, t335, x0, x4, x5, t336, t337);
									let mut t338 = t335;
									loop {
										let t339 = splat(x55);
										let t340: R<1> = R([vcltq_u32(t339[0], x56[0])]);
										t338 = R([vandq_u32(t338[0], t340[0])]);
										if !any(&t338) { break; }
										let mut t341 = Z1;
										let t342 = splat64(x1 as usize as u64);
										let t343 = splat(x55);
										let t344 = ifeac7376d74af133(l, lid0, t338, x0, t342, x4, x5, x52, t343, &mut x57);
										let t345: R<1> = R([vcneq_u32(t344[0], t258[0])]);
										let t346: R<1> = R([vandq_u32(t338[0], t345[0])]);
										if any(&t346) {
											t341 = R([vorrq_u32(t341[0], t346[0])]);
										}
										let t347: R<1> = R([vbicq_u32(vandq_u32(t338[0], live[0]), t341[0])]);
										if any(&t347) {
											let t348 = if744221f5e55cc53(l, lid0, t347, x0, x4, x5);
											let t349 = core::mem::transmute::<R<1>, [u32; 8]>(t347);
											for j in 0..8 { if t349[j] != 0 { core::ptr::copy(((t348.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x58.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x59 = idbb6018b887d2e5d(l, lid0, t347, x58.as_mut_ptr() as *const u8, 0u32);
											let mut t350 = t347;
											loop {
												let t351: R<1> = R([vcneq_u32(x59[0], t316[0])]);
												t350 = R([vandq_u32(t350[0], t351[0])]);
												if !any(&t350) { break; }
												x60 = i28f2cc2fe7408237(l, lid0, t350, x0, x59);
												let t352: R<1> = R([x60[0]]);
												let t353 = shrv64(x16, t352);
												let t354: R<1> = R([vandq_u32(t353[0], t258[0])]);
												let t355 = ne64(cat_w(t354, Z1), splat64(0u64));
												let t356: R<1> = R([x60[0]]);
												let t357 = shrv64(x42, t356);
												let t358: R<1> = R([vandq_u32(t357[0], t258[0])]);
												let t359 = eq64(cat_w(t358, Z1), splat64(0u64));
												let t360: R<1> = R([vandq_u32(t355[0], t359[0])]);
												let t361: R<1> = R([vandq_u32(t350[0], t360[0])]);
												let mut t362: R<1> = t360;
												if any(&t361) {
													let t363 = splat64(x1 as usize as u64);
													let t364 = i3fa75f5a79b41341(l, lid0, t361, x0, t363, x4, x5, x59, x57);
													t362 = R([vbslq_u32(t361[0], t364[0], t362[0])]);
												}
												let t365: R<1> = R([vandq_u32(t350[0], t362[0])]);
												{
													let t366: R<1> = R([x60[0]]);
													let t367 = shlv64(splat64(1u64), t366);
													let t368 = x42 | t367;
													x42 = R(core::array::from_fn(|r| vbslq_u32(t365[0], t368[r], x42[r])));
												}
												let t369: R<1> = R([vandq_u32(t350[0], live[0])]);
												let t370 = idbb6018b887d2e5d(l, lid0, t369, x58.as_mut_ptr() as *const u8, 0u32);
												x59 = R([vbslq_u32(t369[0], t370[0], x59[0])]);
											}
										}
										let t371: R<1> = R([vandq_u32(t338[0], live[0])]);
										let t372 = x55;
										x55 = x55.wrapping_add(1u32);
									}
								}
							}
							x61 = 0u32;
							let mut t373 = t260;
							loop {
								let t374 = splat(x61);
								let t375: R<1> = R([vcltq_u32(t374[0], x27[0])]);
								t373 = R([vandq_u32(t373[0], t375[0])]);
								if !any(&t373) { break; }
								x62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t376 = if744221f5e55cc53(l, lid0, t373, x0, x4, x5);
								let t377 = core::mem::transmute::<R<1>, [u32; 8]>(t373);
								for j in 0..8 { if t377[j] != 0 { core::ptr::copy(((t376.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x63.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x64 = idbb6018b887d2e5d(l, lid0, t373, x63.as_mut_ptr() as *const u8, 0u32);
								let mut t378 = t373;
								loop {
									let t379 = splat(4294967295u32);
									let t380: R<1> = R([vcneq_u32(x64[0], t379[0])]);
									let t381: R<1> = R([vmvnq_u32(x62[0])]);
									let t382: R<1> = R([vandq_u32(t380[0], t381[0])]);
									t378 = R([vandq_u32(t378[0], t382[0])]);
									if !any(&t378) { break; }
									let t383 = ia88efc4e3f2d8073(l, lid0, t378, x0, x64);
									let t384 = lt64s(t383, splat64(0i64 as u64));
									let t385: R<1> = R([vandq_u32(t378[0], t384[0])]);
									let mut t386: R<1> = t384;
									if any(&t385) {
										let t387 = i28f2cc2fe7408237(l, lid0, t385, x0, x64);
										let t388: R<1> = R([t387[0]]);
										let t389 = shrv64(x42, t388);
										let t390: R<1> = R([vandq_u32(t389[0], t258[0])]);
										let t391 = ne64(cat_w(t390, Z1), splat64(0u64));
										t386 = R([vbslq_u32(t385[0], t391[0], t386[0])]);
									}
									let t392: R<1> = R([vandq_u32(t378[0], t386[0])]);
									let mut t393: R<1> = t386;
									if any(&t392) {
										let t394: R<2>;
										let t395 = bits(&t392);
										if t395.count_ones() <= 2 {
											let t396 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
											let mut t397 = [0u32; 16];
											let mut t398 = t395;
											while t398 != 0 {
												let j = t398.trailing_zeros() as usize;
												t398 &= t398 - 1;
												let t399 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t396[j], x61);
												let t400: u64 = t399 as u64;
												t397[j] = t400 as u32;
												t397[8 + j] = (t400 >> 32) as u32;
											}
											t394 = core::mem::transmute::<[u32; 16], R<2>>(t397);
										} else {
											let t401 = splat64(x1 as usize as u64);
											let t402 = splat(x61);
											t394 = ie2dd5800d7881037(l, lid0, t392, t401, x26, t402);
										}
										let t403 = splat64(x1 as usize as u64);
										let t404 = ib50f8edeeff91d75(l, lid0, t392, x0, t403, x4, x5, x64, t394);
										t393 = R([vbslq_u32(t392[0], t404[0], t393[0])]);
									}
									x62 = R([vbslq_u32(t378[0], t393[0], x62[0])]);
									let t405: R<1> = R([vandq_u32(t378[0], live[0])]);
									let t406 = idbb6018b887d2e5d(l, lid0, t405, x63.as_mut_ptr() as *const u8, 0u32);
									x64 = R([vbslq_u32(t405[0], t406[0], x64[0])]);
								}
								let t407: R<1> = R([vandq_u32(t373[0], x62[0])]);
								{
									let t408 = splat(1u32.wrapping_shl(x61 as u32));
									let t409: R<1> = R([vorrq_u32(x43[0], t408[0])]);
									x43 = R([vbslq_u32(t407[0], t409[0], x43[0])]);
								}
								let t410: R<1> = R([vandq_u32(t373[0], live[0])]);
								let t411 = x61;
								x61 = x61.wrapping_add(1u32);
							}
							let t412: R<1> = R([vmvnq_u32(x43[0])]);
							let t413: R<1> = R([vandq_u32(x37[0], t412[0])]);
							let t414: R<1> = R([vcneq_u32(t413[0], t4[0])]);
							let t415: R<1> = R([vandq_u32(t260[0], t414[0])]);
							{
								let t416 = splat(15u32);
								res = R([vbslq_u32(t415[0], t416[0], res[0])]);
								live = R([vbicq_u32(live[0], t415[0])]);
							}
							let t417: R<1> = R([vbicq_u32(vandq_u32(t260[0], live[0]), t143[0])]);
							if any(&t417) {
								x44 = R([vbslq_u32(t417[0], t258[0], x44[0])]);
								let t418 = if744221f5e55cc53(l, lid0, t417, x0, x4, x5);
								let t419 = core::mem::transmute::<R<1>, [u32; 8]>(t417);
								for j in 0..8 { if t419[j] != 0 { core::ptr::copy(((t418.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x65.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x66 = idbb6018b887d2e5d(l, lid0, t417, x65.as_mut_ptr() as *const u8, 0u32);
								let mut t420 = t417;
								loop {
									let t421 = splat(4294967295u32);
									let t422: R<1> = R([vcneq_u32(x66[0], t421[0])]);
									t420 = R([vandq_u32(t420[0], t422[0])]);
									if !any(&t420) { break; }
									let t423 = ia88efc4e3f2d8073(l, lid0, t420, x0, x66);
									let t424 = lt64s(t423, splat64(0i64 as u64));
									let t425: R<1> = R([vandq_u32(t420[0], t424[0])]);
									let mut t426: R<1> = t424;
									if any(&t425) {
										let t427 = i28f2cc2fe7408237(l, lid0, t425, x0, x66);
										let t428: R<1> = R([t427[0]]);
										let t429 = shrv64(x42, t428);
										let t430: R<1> = R([vandq_u32(t429[0], t258[0])]);
										let t431 = ne64(cat_w(t430, Z1), splat64(0u64));
										t426 = R([vbslq_u32(t425[0], t431[0], t426[0])]);
									}
									let t432: R<1> = R([vandq_u32(t420[0], t426[0])]);
									let mut t433: R<1> = t426;
									if any(&t432) {
										let t434 = splat64(a1 as usize as u64);
										let t435 = splat(a0);
										let t436 = splat(4u32);
										let t437 = ie66e47c31f67939d(l, lid0, t432, t434, t435, x66, t436);
										let t438: R<1>;
										let t439 = bits(&t432);
										if t439.count_ones() <= 2 {
											let t440 = core::mem::transmute::<R<2>, [u32; 16]>(t437);
											let mut t441 = [0u32; 8];
											let mut t442 = t439;
											while t442 != 0 {
												let j = t442.trailing_zeros() as usize;
												t442 &= t442 - 1;
												let t443 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t440[8 + j] as u64) << 32 | t440[j] as u64) as i64);
												t441[j] = if t443 { u32::MAX } else { 0 };
											}
											t438 = core::mem::transmute::<[u32; 8], R<1>>(t441);
										} else {
											let t444 = splat64(x1 as usize as u64);
											t438 = idc24d06265ef9807(l, lid0, t432, t444, t437);
										}
										let t445: R<1> = R([vmvnq_u32(t438[0])]);
										t433 = R([vbslq_u32(t432[0], t445[0], t433[0])]);
									}
									let t446: R<1> = R([vandq_u32(t420[0], t433[0])]);
									{
										let t447 = x44;
										x44 = R([vsubq_u32(x44[0], t446[0])]);
									}
									let t448: R<1> = R([vandq_u32(t420[0], live[0])]);
									let t449 = idbb6018b887d2e5d(l, lid0, t448, x65.as_mut_ptr() as *const u8, 0u32);
									x66 = R([vbslq_u32(t448[0], t449[0], x66[0])]);
								}
							}
						}
						let t450: R<1> = R([vbicq_u32(vandq_u32(t215[0], live[0]), t143[0])]);
						if any(&t450) {
							let t451 = if744221f5e55cc53(l, lid0, t450, x0, x4, x5);
							let t452 = core::mem::transmute::<R<1>, [u32; 8]>(t450);
							for j in 0..8 { if t452[j] != 0 { core::ptr::copy(((t451.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x67.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x68 = idbb6018b887d2e5d(l, lid0, t450, x67.as_mut_ptr() as *const u8, 0u32);
							let mut t453 = t450;
							loop {
								let t454 = splat(4294967295u32);
								let t455: R<1> = R([vcneq_u32(x68[0], t454[0])]);
								t453 = R([vandq_u32(t453[0], t455[0])]);
								if !any(&t453) { break; }
								let t456 = i28f2cc2fe7408237(l, lid0, t453, x0, x68);
								let t457 = eq64(t456, x28);
								let t458: R<1> = R([vandq_u32(t453[0], t457[0])]);
								let mut t459: R<1> = t457;
								if any(&t458) {
									let t460 = ia88efc4e3f2d8073(l, lid0, t458, x0, x68);
									let t461 = ge64s(t460, splat64(0i64 as u64));
									t459 = R([vbslq_u32(t458[0], t461[0], t459[0])]);
								}
								let t462: R<1> = R([vandq_u32(t453[0], t459[0])]);
								let mut t463: R<1> = t459;
								if any(&t462) {
									let t464 = splat64(a1 as usize as u64);
									let t465 = splat(a0);
									let t466 = splat(4u32);
									let t467 = ie66e47c31f67939d(l, lid0, t462, t464, t465, x68, t466);
									let t468: R<1>;
									let t469 = bits(&t462);
									if t469.count_ones() <= 2 {
										let t470 = core::mem::transmute::<R<2>, [u32; 16]>(t467);
										let mut t471 = [0u32; 8];
										let mut t472 = t469;
										while t472 != 0 {
											let j = t472.trailing_zeros() as usize;
											t472 &= t472 - 1;
											let t473 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t470[8 + j] as u64) << 32 | t470[j] as u64) as i64);
											t471[j] = if t473 { u32::MAX } else { 0 };
										}
										t468 = core::mem::transmute::<[u32; 8], R<1>>(t471);
									} else {
										let t474 = splat64(x1 as usize as u64);
										t468 = idc24d06265ef9807(l, lid0, t462, t474, t467);
									}
									let t475: R<1> = R([vmvnq_u32(t468[0])]);
									t463 = R([vbslq_u32(t462[0], t475[0], t463[0])]);
								}
								let t476: R<1> = R([vandq_u32(t453[0], t463[0])]);
								{
									let t477 = x45;
									x45 = R([vsubq_u32(x45[0], t476[0])]);
								}
								let t478: R<1> = R([vandq_u32(t453[0], live[0])]);
								let t479 = idbb6018b887d2e5d(l, lid0, t478, x67.as_mut_ptr() as *const u8, 0u32);
								x68 = R([vbslq_u32(t478[0], t479[0], x68[0])]);
							}
							let t480 = splat(12u32);
							let t481: R<1> = R([vaddq_u32(x26[0], t480[0])]);
							let t482 = words1(t481);
							stj_u32(t450, x27, |j| (x1 as *mut u8).add(t482[j] as usize * 1));
							let t483 = splat(16u32);
							let t484: R<1> = R([vaddq_u32(x26[0], t483[0])]);
							let t485 = words1(t484);
							stj_u32(t450, x43, |j| (x1 as *mut u8).add(t485[j] as usize * 1));
							let t486 = splat(20u32);
							let t487: R<1> = R([vaddq_u32(x26[0], t486[0])]);
							let t488 = words1(t487);
							stj_u32(t450, x37, |j| (x1 as *mut u8).add(t488[j] as usize * 1));
							let t489: R<1> = R([vaddq_u32(x26[0], t0[0])]);
							let t490 = words1(t489);
							stj_u32(t450, x44, |j| (x1 as *mut u8).add(t490[j] as usize * 1));
							let t491 = splat(36u32);
							let t492: R<1> = R([vaddq_u32(x26[0], t491[0])]);
							let t493 = words1(t492);
							stj_u32(t450, x45, |j| (x1 as *mut u8).add(t493[j] as usize * 1));
							let t494 = splat(24u32);
							let t495: R<1> = R([vaddq_u32(x26[0], t494[0])]);
							let t496 = words1(t495);
							stj_u64(t450, x42, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
						}
					}
					let t497: R<1> = R([vandq_u32(t140[0], live[0])]);
					let t498 = x25;
					x25 = x25.wrapping_add(1u32);
					t140 = R([vandq_u32(t140[0], live[0])]);
				}
				if any(&live) {
					res = R([vbslq_u32(live[0], t4[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `atoms_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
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

/// `ix_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28b4b36f2b7215b3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x7[0])]);
	let t2: R<1> = R([vaddq_u32(x8[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x3 + cat_w(t3, Z1);
	let t5 = lda_u32(t4, live);
	let t6 = x1 + splat64(x2 as u64);
	let t7 = lda_u32(t6, live);
	let t8 = i77212fed344a4206(l, lid0, live, x0b, x0i, x3, x8, x6, t7, x7);
	let t9: R<1> = R([vmulq_u32(t0[0], t8[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t5);
}

/// `ch_sk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28f2cc2fe7408237(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(2u32);
	res = ie66e47c31f67939d(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `sk_rho`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29557fe04999b2a7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z1;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				t7[8 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs2(t7);
				let mut t8 = words1(x2);
				t8[j] = x2_j as u32;
				x2 = regs1(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = R([vsubq_u32(x2[0], t1[0])]);
	}
	let t12 = splat(1u32);
	res = R([vaddq_u32(x2[0], t12[0])]);
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i295c6991b10672d2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8febe6eb7063e3f2(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t22 = splat(5u32);
			t15 = i8662c43f4e55a1aa(l, lid0, live, t14, x3, t22);
		}
		let t23: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t23[0])]);
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[1]);
			}
			t26 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			let t33 = splat(3u32);
			t26 = i8662c43f4e55a1aa(l, lid0, live, t25, x3, t33);
		}
		x5 = R([t26[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t34 = live;
		loop {
			let t35: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let t36: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t36[0], vdupq_n_s32(-1))]);
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			i7027bd2a5f43b330(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<2>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[1]);
				}
				t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
			} else {
				let t48 = splat(1u32);
				t41 = i8662c43f4e55a1aa(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<1> = R([t41[0]]);
			let t50: R<1> = R([vcltq_u32(t49[0], x2[0])]);
			let t51: R<1> = R([vandq_u32(t34[0], t50[0])]);
			{
				let t52 = splat(1u32);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				x6 = R([vbslq_u32(t51[0], t53[0], x6[0])]);
			}
			let t54: R<1> = R([vbicq_u32(t34[0], t50[0])]);
			{
				x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
			}
		}
		let t55: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t56: R<1> = R([vcltq_u32(x6[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
		let mut t58: R<1> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<2>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[1]);
				}
				t61 = core::mem::transmute::<[u32; 16], R<2>>(t65);
			} else {
				let t68 = splat(1u32);
				t61 = i8662c43f4e55a1aa(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<1> = R([t61[0]]);
			let t70: R<1> = R([vceqq_u32(t69[0], x2[0])]);
			t58 = R([vbslq_u32(t57[0], t70[0], t58[0])]);
		}
		res = R([vbslq_u32(live[0], t58[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_run_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29677c6a69bb7984(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x4 = i520f3b4e29864296(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 120);
		let t6: R<1>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t5);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t6 = i6b371e870e33c626(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14: R<1> = R([vcltq_u32(t13[0], t6[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], t15[0])]);
		if !any(&t3) { break; }
		let t16: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))]);
		let t17 = splat(1u32);
		let t18: R<1> = R([vandq_u32(t16[0], t17[0])]);
		let t19 = Z1;
		let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t3[0], t20[0])]);
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t22 = core::mem::transmute::<[u32; 16], R<2>>(t26);
			} else {
				let t30 = splat(x6);
				t22 = ida10d64194e4ab8c(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<1>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
			} else {
				let t37 = splat(x6);
				t31 = i76407ef7fb0397e1(l, lid0, t21, x1, t37);
			}
			let t38 = i5084ed37c136b86c(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = R([vbslq_u32(t21[0], t39[0], x5[0])]);
		}
		let t40: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29748e4104ce3d49(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ibe217721c28e2e56(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ibe217721c28e2e56(l, lid0, t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29dfa8ef7b602867(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z1;
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z1;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `merge_count_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29f883b640016010(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `delta_batch_in_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a21cc93444b1078(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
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
			x4 = (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				(arg2.wrapping_add((8u32.wrapping_add((x0.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			} else {
				(arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
			}
			x5 = 0u32;
			loop {
				if !(x5 < (x0 as *const u32).read_unaligned()) { break; }
				x6 = arg1.wrapping_add((x5.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < (x0.wrapping_add(4usize) as *const u32).read_unaligned()) { break; }
					x8 = (arg2.wrapping_add(((x0.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(x5.wrapping_mul((x0.wrapping_add(4usize) as *const u32).read_unaligned())).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add((72u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t4 = x7;
					x7 = x7.wrapping_add(1u32);
				}
				let t5 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
	}
}

/// `ch_maps_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ade6d11fee12c5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_add(48u32);
	x3 = 0u32;
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	loop {
		if !(x4 < x5) { break; }
		if (((x0.wrapping_add(((x2) as u64) as usize) as *const u32).read_unaligned()) == (9u32)) {
			let t0 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		x2 = x2.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `runs_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2af5ae17bf97d19d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t1 = i115fef5e94801565(l, lid0, live, x0, x1);
	let t2: R<1> = R([vshlq_n_u32::<2>(t1[0])]);
	let t3: R<1> = R([vshrq_n_u32::<30>(t1[0])]);
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = i37864869d0862691(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
	res = R([vceqq_u32(t6[0], t8[0])]);
	return res;
}


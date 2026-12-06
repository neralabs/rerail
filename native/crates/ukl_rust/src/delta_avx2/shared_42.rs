//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_source_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic15986c5605d588b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib8ac136404b55f68(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ac136404b55f68(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `intern_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1abf1badf47cabd(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = if4f8b1f886891105(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		icfec4711ccae5f52(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 56u32, x4.wrapping_add(x3));
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 40u32, x5.wrapping_add(x6));
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 32u32, x2.wrapping_add(x3));
}

/// `wv_writes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1ed42fd1b467e8a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x0[0], t0[0])]);
	let t2 = splat(4294967294u32);
	let t3: R<1> = R([vcneq_u32(x0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t1[0], t3[0])]);
	let t5 = splat(4294967293u32);
	let t6: R<1> = R([vcneq_u32(x0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
	let t8 = splat(4294967292u32);
	let t9: R<1> = R([vcneq_u32(x0[0], t8[0])]);
	res = R([vandq_u32(t7[0], t9[0])]);
	return res;
}

/// `ch_rule_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1fe778c3b70f869(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = splat(if a0 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((a0) == (4294967295u32))) {
		let t1 = iee0e3351c6cb8711(l, lid0, live, a1, a0);
		let t2 = splat(t1);
		t0 = R([vcgeq_u32(x1[0], t2[0])]);
	}
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t4: R<1> = t0;
	if any(&t3) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = ieedd5193a72b7b26(l, lid0, t3, t5, t6, x1);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t10 = splat(4294967295u32);
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x1[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic202f9fc7bf23fdb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i0cb93759d5b3583c(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t0[0]))]);
	let t2: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t3: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	res = R([vorrq_u32(t1[0], t4[0])]);
	return res;
}

/// `ord_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2162f4df4cdfd21(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [u8; 144] {
	let mut x5 = [0u8; 144];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	x4 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t0 = iccf92246b536d40a(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 80); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(x3_8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t1: u32;
		if ((x6) < (x3_8)) {
			t1 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t1 = 0u32;
		}
		((x5.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(x3_12);
	let t3 = ie7fef533ff36bfe2(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut bool).write_unaligned(t3 != 4294967295u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x5.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned()));
	((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(384u32.wrapping_add((x4.wrapping_add(352usize) as *const u64).read_unaligned() as u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(32u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)));
	((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned())));
	((x5.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned().wrapping_add(16u32));
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 144]).read_unaligned();
	return res;
}

/// `ic_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic222c997abfacc75(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `wave_gate_gate_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic231b790186eee6d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_lang_fns_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic23796f2525c91f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = 336u32.wrapping_add(4u32.wrapping_mul(x1));
	res = x3.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x2.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(3u32) & (!3u32);
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27d7adb93d375ca(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: u32, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = R([vaddq_u32(x14[0], t4[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `chains_place_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d0a0315839dc95(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `consolidate_xpasses_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d653d93a94d122(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z1;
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
		let t11 = ifbbe90139f8bcd0b(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = i6531413071c4047c(l, lid0, live, t21, 24u32, t22);
		let t23: R<1> = R([vcltq_u32(t0[0], x15[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = i86bfd904adce98a5(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<1>;
			let t35 = bits(&t24);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
				let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t29);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(t33);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					ic391731326a70e7b(l, lid0, t47, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i6d2ac677a6df5281(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48: R<1> = R([vbicq_u32(live[0], t23[0])]);
		if any(&t48) {
			let t49 = id5ea74a56baa53b1(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = idbc23eb20085591f(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = i0dde794b64ee3e35(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = i0dde794b64ee3e35(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65: R<1> = R([vaddq_u32(t61[0], t64[0])]);
			let t66: R<1>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = ibb398414e703c345(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				t66 = iea67eccbc5506dda(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72: R<1> = R([vmulq_u32(t65[0], t66[0])]);
			let t73: R<1> = R([vsubq_u32(t0[0], x15[0])]);
			i114637ca6266d971(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d8924b544e69e4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x20: u32 = 0;
	let mut x21: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x45, mut x48, mut x49, mut x50, mut x43_0, mut x44_0, mut x43_4, mut x44_4] = [Z1; 17];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x15.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x21);
		x23 = ib1eeaabb4e1a2d3f(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t17 = iota(x27);
			let t18 = splat(x22);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20: R<1> = t19;
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 16];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t26: u64 = t25 as u64;
						t23[j] = t26 as u32;
						t23[8 + j] = (t26 >> 32) as u32;
					}
					t21 = core::mem::transmute::<[u32; 16], R<2>>(t23);
				} else {
					let t27 = splat64(x21 as usize as u64);
					t21 = i075147a08bfd61a8(l, lid0, t19, t27, t17);
				}
				let t28: R<1> = R([t21[0]]);
				let t29: R<1>;
				let t30 = bits(&t19);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t31[j]);
						t32[j] = t34;
					}
					t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
				} else {
					t29 = i8f7fc333fa525334(l, lid0, t19, x16, t28);
				}
				let t35 = splat(4294967295u32);
				let t36: R<1> = R([vceqq_u32(t29[0], t35[0])]);
				t20 = R([vbslq_u32(t19[0], t36[0], t20[0])]);
			}
			x28 = t20;
			let mut t37 = Z1;
			let t38: R<1> = R([vmvnq_u32(x28[0])]);
			{
				let t39 = splat(1u32);
				t37 = R([vbslq_u32(x28[0], t39[0], t37[0])]);
			}
			{
				let t40 = Z1;
				t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
			}
			let t41 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
			x25 = x25.wrapping_add(t41);
			x26 = x26.wrapping_add(x10);
		}
		let t42 = splat(x25);
		x25 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t42, x9, arg8);
		let t43 = Z1;
		x29 = t43;
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t44 = iota(x9);
			let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			{
				let t47: R<1>;
				let t48 = bits(&t46);
				let mut t49 = [0u32; 8];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = i1423e850b4f1c39f(l, lid0, x16, x25);
					t49[j] = t51;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t49);
				x29 = R([vbslq_u32(t46[0], t47[0], x29[0])]);
			}
		}
		x30 = ia87517d7e8824567(l, lid0, splat(u32::MAX), x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x16, x25);
		let t52 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x16);
		let t53: u32;
		if ((x31) != (t52)) {
			t53 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t53 = 0u32;
		}
		x32 = t53;
		let t54: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 13u32, t54);
		let t55: u32;
		if x33 {
			t55 = 1u32;
		} else {
			t55 = 0u32;
		}
		let t56 = splat(t55);
		let t57 = i6bb0a54df7032608(l, lid0, splat(u32::MAX), t56, x9, x10, arg8);
		let t58 = splat(t57);
		let t59 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t58, x9, arg8);
		if ((t59) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i6fa9f335634c6eae(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t43;
		x36 = t43;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t43;
			let t60 = splat(4294967295u32);
			x40 = t60;
			x41 = t43;
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				let t61 = splat64(x21 as usize as u64);
				let t62 = iota(x38);
				let t63 = i075147a08bfd61a8(l, lid0, splat(u32::MAX), t61, t62);
				x39 = R([t63[0]]);
				x40 = i8f7fc333fa525334(l, lid0, splat(u32::MAX), x16, x39);
				let t64: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
					t64 = R(core::array::from_fn(|r| vld1q_u32((t65 as *const u32).add(8 * r))));
				} else {
					let mut t66 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t67 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
						let t68 = (4u32 as usize) * 1;
						t66 = ldj_u32(|j| t67.add(j * t68) as *const u8);
					} else {
						let t69: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(436u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t66 = ld_u32(x15 as *const u8, t69, 1);
					}
					t64 = t66;
				}
				x41 = t64;
			} else {
				let t70 = iota(x38);
				let t71 = splat(x22);
				let t72: R<1> = R([vcltq_u32(t70[0], t71[0])]);
				let t73: R<1> = R([vandq_u32(live[0], t72[0])]);
				if any(&t73) {
					let t74: R<2>;
					let t75 = bits(&t73);
					if t75.count_ones() <= 2 {
						let mut t76 = [0u32; 16];
						let mut t77 = t75;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t79: u64 = t78 as u64;
							t76[j] = t79 as u32;
							t76[8 + j] = (t79 >> 32) as u32;
						}
						t74 = core::mem::transmute::<[u32; 16], R<2>>(t76);
					} else {
						let t80 = splat64(x21 as usize as u64);
						t74 = i075147a08bfd61a8(l, lid0, t73, t80, t70);
					}
					let t81: R<1> = R([t74[0]]);
					x39 = R([vbslq_u32(t73[0], t81[0], x39[0])]);
					let t82: R<1>;
					let t83 = bits(&t73);
					if t83.count_ones() <= 2 {
						let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
						let mut t85 = [0u32; 8];
						let mut t86 = t83;
						while t86 != 0 {
							let j = t86.trailing_zeros() as usize;
							t86 &= t86 - 1;
							let t87 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t84[j]);
							t85[j] = t87;
						}
						t82 = core::mem::transmute::<[u32; 8], R<1>>(t85);
					} else {
						t82 = i8f7fc333fa525334(l, lid0, t73, x16, x39);
					}
					x40 = R([vbslq_u32(t73[0], t82[0], x40[0])]);
					let t88: R<1>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t73) {
						let t89 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
						t88 = R(core::array::from_fn(|r| vld1q_u32((t89 as *const u32).add(8 * r))));
					} else {
						let mut t90 = Z1;
						if ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t73) {
							let t91 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
							let t92 = (4u32 as usize) * 1;
							t90 = ldj_u32(|j| t91.add(j * t92) as *const u8);
						} else {
							let t93: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(436u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t94 = ix_on(t73, t93);
							t90 = ld_u32(x15 as *const u8, t94, 1);
						}
						t88 = t90;
					}
					x41 = R([vbslq_u32(t73[0], t88[0], x41[0])]);
				}
			}
			let t95: R<1> = R([vceqq_u32(x40[0], t60[0])]);
			let t96 = iota(x38);
			let t97 = splat(x22);
			let t98: R<1> = R([vcltq_u32(t96[0], t97[0])]);
			x42 = R([vandq_u32(t98[0], t95[0])]);
			let mut t99 = Z1;
			let t100: R<1> = R([vmvnq_u32(x42[0])]);
			{
				let t101 = splat(1u32);
				t99 = R([vbslq_u32(x42[0], t101[0], t99[0])]);
			}
			{
				t99 = R([vbslq_u32(t100[0], t43[0], t99[0])]);
			}
			let t102 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t99, x9, x10, arg8);
			let t103 = iota(0u32);
			x43_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t103, 8);
			x43_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t103, 8);
			let t104 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
			x44_0 = ld_u32((t104.as_ptr() as *const u8) as *const u8, t103, 8);
			x44_4 = ld_u32((t104.as_ptr() as *const u8).wrapping_add(4) as *const u8, t103, 8);
			let t105 = splat(x30);
			let t106: R<1> = R([vcltq_u32(x36[0], t105[0])]);
			let mut t107 = Z1;
			let t108: R<1> = R([vmvnq_u32(t106[0])]);
			{
				let t109 = splat(x30);
				let t110: R<1> = R([vsubq_u32(t109[0], x36[0])]);
				let t111: R<1> = R([vcltq_u32(t110[0], x43_4[0])]);
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(t106[0], t111[0])]);
				let t114: R<1> = R([vbicq_u32(t106[0], t111[0])]);
				{
					let t115 = splat(x30);
					let t116: R<1> = R([vsubq_u32(t115[0], x36[0])]);
					t112 = R([vbslq_u32(t113[0], t116[0], t112[0])]);
				}
				{
					t112 = R([vbslq_u32(t114[0], x43_4[0], t112[0])]);
				}
				t107 = R([vbslq_u32(t106[0], t112[0], t107[0])]);
			}
			{
				t107 = R([vbslq_u32(t108[0], t43[0], t107[0])]);
			}
			x45 = t107;
			if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
			} else {
				let t117 = iota(x9);
				let t118: R<1> = R([vceqq_u32(t117[0], t43[0])]);
				let t119: R<1> = R([vandq_u32(live[0], t118[0])]);
				{
					x46 = 0u32;
					let mut t120 = t119;
					loop {
						let t121 = splat(x46);
						let t122: R<1> = R([vcltq_u32(t121[0], x45[0])]);
						t120 = R([vandq_u32(t120[0], t122[0])]);
						if !any(&t120) { break; }
						x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t120) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
						if any(&t120) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t123: R<1> = R([vandq_u32(t120[0], live[0])]);
						let t124 = x46;
						x46 = x46.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t125: R<1> = R([vcneq_u32(x40[0], t60[0])]);
				let mut t126 = Z1;
				let t127: R<1> = R([vmvnq_u32(t125[0])]);
				{
					t126 = R([vbslq_u32(t125[0], x40[0], t126[0])]);
				}
				if any(&t127) {
					let t128 = splat(x30);
					let t129: R<1> = R([vcltq_u32(x48[0], t128[0])]);
					let mut t130 = Z1;
					let t131: R<1> = R([vandq_u32(t127[0], t129[0])]);
					let t132: R<1> = R([vbicq_u32(t127[0], t129[0])]);
					if any(&t131) {
						let t133 = splat(1u32);
						let t134: R<1> = R([vaddq_u32(t133[0], x43_0[0])]);
						let t135 = ix_on(t131, t134);
						let t136 = arg8_x7 as *const u32;
						let mut t137 = Z1;
						let t138 = words1(t135);
						t137 = ldj_u32(|j| t136.add(t138[j] as usize) as *const u8);
						t130 = R([vbslq_u32(t131[0], t137[0], t130[0])]);
					}
					{
						let t139 = splat(x30);
						let t140: R<1> = R([vsubq_u32(x48[0], t139[0])]);
						let t141 = splat(x24);
						let t142: R<1> = R([vmulq_u32(t140[0], t141[0])]);
						let t143 = splat(x34);
						let t144: R<1> = R([vaddq_u32(t143[0], t142[0])]);
						t130 = R([vbslq_u32(t132[0], t144[0], t130[0])]);
					}
					t126 = R([vbslq_u32(t127[0], t130[0], t126[0])]);
				}
				x49 = t126;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t145 = splat(4u32);
				let t146: R<1> = R([vaddq_u32(x49[0], t145[0])]);
				let t147 = words1(t146);
				stjf_u32(t43, |j| (x16 as *mut u8).add(t147[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t148 = splat(0u16 as u32);
					let t149 = words1(x49);
					stjf_u16(t148, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t149[j] as usize * 1));
					let t150 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t151 = splat(24u32);
				let t152: R<1> = R([vaddq_u32(x49[0], t151[0])]);
				let t153 = splat(9u32);
				let t154 = words1(t152);
				stjf_u32(t153, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				let t155 = splat(28u32);
				let t156: R<1> = R([vaddq_u32(x49[0], t155[0])]);
				let t157 = words1(t156);
				stjf_u32(t43, |j| (x16 as *mut u8).add(t157[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t158: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t159 = i7cdc0186191e32a0(l, lid0, splat(u32::MAX), x15, x22, x23, t158, x52);
					let t160 = i7cdc0186191e32a0(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
					let t161: R<1> = R([vsubq_u32(t159[0], t160[0])]);
					let t162 = splat(32u32);
					let t163: R<1> = R([vaddq_u32(x49[0], t162[0])]);
					let t164 = splat(4u32.wrapping_mul(x52));
					let t165: R<1> = R([vaddq_u32(t163[0], t164[0])]);
					let t166 = words1(t165);
					stjf_u32(t161, |j| (x16 as *mut u8).add(t166[j] as usize * 1));
					let t167 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t168 = words1(x49);
				stjf_u32(x39, |j| (x16 as *mut u8).add(t168[j] as usize * 1));
				if any(&x42) {
					ie8f8128b357cb2d3(l, lid0, x42, x16, x49);
				}
			} else {
				let t169 = splat(x22);
				let t170: R<1> = R([vcltq_u32(t96[0], t169[0])]);
				let t171: R<1> = R([vandq_u32(live[0], t170[0])]);
				if any(&t171) {
					x48 = R([vaddq_u32(x36[0], x43_0[0])]);
					let t172: R<1> = R([vcneq_u32(x40[0], t60[0])]);
					let mut t173 = Z1;
					let t174: R<1> = R([vandq_u32(t171[0], t172[0])]);
					let t175: R<1> = R([vbicq_u32(t171[0], t172[0])]);
					{
						t173 = R([vbslq_u32(t174[0], x40[0], t173[0])]);
					}
					if any(&t175) {
						let t176 = splat(x30);
						let t177: R<1> = R([vcltq_u32(x48[0], t176[0])]);
						let mut t178 = Z1;
						let t179: R<1> = R([vandq_u32(t175[0], t177[0])]);
						let t180: R<1> = R([vbicq_u32(t175[0], t177[0])]);
						if any(&t179) {
							let t181 = splat(1u32);
							let t182: R<1> = R([vaddq_u32(t181[0], x43_0[0])]);
							let t183 = ix_on(t179, t182);
							let t184 = arg8_x7 as *const u32;
							let mut t185 = Z1;
							let t186 = words1(t183);
							t185 = ldj_u32(|j| t184.add(t186[j] as usize) as *const u8);
							t178 = R([vbslq_u32(t179[0], t185[0], t178[0])]);
						}
						{
							let t187 = splat(x30);
							let t188: R<1> = R([vsubq_u32(x48[0], t187[0])]);
							let t189 = splat(x24);
							let t190: R<1> = R([vmulq_u32(t188[0], t189[0])]);
							let t191 = splat(x34);
							let t192: R<1> = R([vaddq_u32(t191[0], t190[0])]);
							t178 = R([vbslq_u32(t180[0], t192[0], t178[0])]);
						}
						t173 = R([vbslq_u32(t175[0], t178[0], t173[0])]);
					}
					x49 = t173;
					x50 = R([vaddq_u32(x35[0], x44_0[0])]);
					let t193 = splat(4u32);
					let t194: R<1> = R([vaddq_u32(x49[0], t193[0])]);
					let t195 = words1(t194);
					stj_u32(t171, t43, |j| (x16 as *mut u8).add(t195[j] as usize * 1));
					x51 = 0u32;
					loop {
						if !(x51 < 4u32) { break; }
						let t196 = splat(0u16 as u32);
						let t197 = words1(x49);
						stj_u16(t171, t196, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t197[j] as usize * 1));
						let t198 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t199 = splat(24u32);
					let t200: R<1> = R([vaddq_u32(x49[0], t199[0])]);
					let t201 = splat(9u32);
					let t202 = words1(t200);
					stj_u32(t171, t201, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					let t203 = splat(28u32);
					let t204: R<1> = R([vaddq_u32(x49[0], t203[0])]);
					let t205 = words1(t204);
					stj_u32(t171, t43, |j| (x16 as *mut u8).add(t205[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 9u32) { break; }
						let t206: R<1> = R([vaddq_u32(x50[0], x41[0])]);
						let t207: R<1>;
						let t208 = bits(&t171);
						if t208.count_ones() <= 2 {
							let t209 = core::mem::transmute::<R<1>, [u32; 8]>(t206);
							let mut t210 = [0u32; 8];
							let mut t211 = t208;
							while t211 != 0 {
								let j = t211.trailing_zeros() as usize;
								t211 &= t211 - 1;
								let t212 = i267b7eb609285a80(l, lid0, splat(u32::MAX), x15, x22, x23, t209[j], x52);
								t210[j] = t212;
							}
							t207 = core::mem::transmute::<[u32; 8], R<1>>(t210);
						} else {
							t207 = i7cdc0186191e32a0(l, lid0, t171, x15, x22, x23, t206, x52);
						}
						let t213: R<1>;
						let t214 = bits(&t171);
						if t214.count_ones() <= 2 {
							let t215 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
							let mut t216 = [0u32; 8];
							let mut t217 = t214;
							while t217 != 0 {
								let j = t217.trailing_zeros() as usize;
								t217 &= t217 - 1;
								let t218 = i267b7eb609285a80(l, lid0, splat(u32::MAX), x15, x22, x23, t215[j], x52);
								t216[j] = t218;
							}
							t213 = core::mem::transmute::<[u32; 8], R<1>>(t216);
						} else {
							t213 = i7cdc0186191e32a0(l, lid0, t171, x15, x22, x23, x50, x52);
						}
						let t219: R<1> = R([vsubq_u32(t207[0], t213[0])]);
						let t220 = splat(32u32);
						let t221: R<1> = R([vaddq_u32(x49[0], t220[0])]);
						let t222 = splat(4u32.wrapping_mul(x52));
						let t223: R<1> = R([vaddq_u32(t221[0], t222[0])]);
						let t224 = words1(t223);
						stj_u32(t171, t219, |j| (x16 as *mut u8).add(t224[j] as usize * 1));
						let t225 = x52;
						x52 = x52.wrapping_add(1u32);
					}
					let t226 = words1(x49);
					stj_u32(t171, x39, |j| (x16 as *mut u8).add(t226[j] as usize * 1));
					let t227: R<1> = R([vandq_u32(t171[0], x42[0])]);
					if any(&t227) {
						ie8f8128b357cb2d3(l, lid0, t227, x16, x49);
					}
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x37 = x37.wrapping_add(x10);
		}
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t228 = iota(x9);
			let t229: R<1> = R([vceqq_u32(t228[0], t43[0])]);
			let t230: R<1> = R([vandq_u32(live[0], t229[0])]);
			{
				if any(&t230) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
				if ((x25) > (x30)) {
					if any(&t230) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t231 = iota(x9);
		let t232 = Z1;
		let t233: R<1> = R([vceqq_u32(t231[0], t232[0])]);
		let t234: R<1> = R([vandq_u32(live[0], t233[0])]);
		if any(&t234) {
			x18 = 0u32;
			let mut t235 = t234;
			loop {
				let t236: R<1>;
				let t237 = bits(&t235);
				let mut t238 = [0u32; 8];
				let mut t239 = t237;
				while t239 != 0 {
					let j = t239.trailing_zeros() as usize;
					t239 &= t239 - 1;
					let t240 = i2f8ba3661375c634(l, lid0, x17);
					t238[j] = t240;
				}
				t236 = core::mem::transmute::<[u32; 8], R<1>>(t238);
				let t241 = splat(x18);
				let t242: R<1> = R([vcltq_u32(t241[0], t236[0])]);
				t235 = R([vandq_u32(t235[0], t242[0])]);
				if !any(&t235) { break; }
				let mut t243 = Z1;
				let t244: R<2>;
				let t245 = bits(&t235);
				let mut t246 = [0u32; 16];
				let mut t247 = t245;
				while t247 != 0 {
					let j = t247.trailing_zeros() as usize;
					t247 &= t247 - 1;
					let t248 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t249: u64 = t248 as u64;
					t246[j] = t249 as u32;
					t246[8 + j] = (t249 >> 32) as u32;
				}
				t244 = core::mem::transmute::<[u32; 16], R<2>>(t246);
				let t250: R<1> = R([t244[0]]);
				let t251: R<1>;
				let t252 = bits(&t235);
				let t253 = core::mem::transmute::<R<1>, [u32; 8]>(t250);
				let mut t254 = [0u32; 8];
				let mut t255 = t252;
				while t255 != 0 {
					let j = t255.trailing_zeros() as usize;
					t255 &= t255 - 1;
					let t256 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x16, t253[j]);
					t254[j] = t256;
				}
				t251 = core::mem::transmute::<[u32; 8], R<1>>(t254);
				x19 = t251;
				let t257 = splat(4294967295u32);
				let t258: R<1> = R([vceqq_u32(x19[0], t257[0])]);
				let t259: R<1> = R([vandq_u32(t235[0], t258[0])]);
				if any(&t259) {
					t243 = R([vorrq_u32(t243[0], t259[0])]);
				}
				let t260: R<1> = R([vbicq_u32(vandq_u32(t235[0], live[0]), t243[0])]);
				if any(&t260) {
					let t261 = words1(x19);
					stj_u32(t260, t257, |j| (x16 as *mut u8).add(t261[j] as usize * 1));
					let t262 = splat(8u32);
					let t263: R<1> = R([vaddq_u32(x19[0], t262[0])]);
					let t264 = splat((x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t265 = words1(t263);
					stj_u32(t260, t264, |j| (x16 as *mut u8).add(t265[j] as usize * 1));
					let t266 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let t267 = bits(&t260);
					if t267 != 0 { let j = 31 - t267.leading_zeros() as usize; (x16.wrapping_add(376usize) as *mut u64).write_unaligned((t266[j] as usize).wrapping_mul(1) as u64); }
				}
				let t268: R<1> = R([vandq_u32(t235[0], live[0])]);
				let t269 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x20 = 0u32;
		't270: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t271 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, live, x21);
		x23 = ib1eeaabb4e1a2d3f(l, lid0, live, x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t272 = iota(x27);
			let t273 = splat(x22);
			let t274: R<1> = R([vcltq_u32(t272[0], t273[0])]);
			let t275: R<1> = R([vandq_u32(live[0], t274[0])]);
			let mut t276: R<1> = t274;
			if any(&t275) {
				let t277: R<2>;
				let t278 = bits(&t275);
				if t278.count_ones() <= 2 {
					let mut t279 = [0u32; 16];
					let mut t280 = t278;
					while t280 != 0 {
						let j = t280.trailing_zeros() as usize;
						t280 &= t280 - 1;
						let t281 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t282: u64 = t281 as u64;
						t279[j] = t282 as u32;
						t279[8 + j] = (t282 >> 32) as u32;
					}
					t277 = core::mem::transmute::<[u32; 16], R<2>>(t279);
				} else {
					let t283 = splat64(x21 as usize as u64);
					t277 = i075147a08bfd61a8(l, lid0, t275, t283, t272);
				}
				let t284: R<1> = R([t277[0]]);
				let t285: R<1>;
				let t286 = bits(&t275);
				if t286.count_ones() <= 2 {
					let t287 = core::mem::transmute::<R<1>, [u32; 8]>(t284);
					let mut t288 = [0u32; 8];
					let mut t289 = t286;
					while t289 != 0 {
						let j = t289.trailing_zeros() as usize;
						t289 &= t289 - 1;
						let t290 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t287[j]);
						t288[j] = t290;
					}
					t285 = core::mem::transmute::<[u32; 8], R<1>>(t288);
				} else {
					t285 = i8f7fc333fa525334(l, lid0, t275, x16, t284);
				}
				let t291 = splat(4294967295u32);
				let t292: R<1> = R([vceqq_u32(t285[0], t291[0])]);
				t276 = R([vbslq_u32(t275[0], t292[0], t276[0])]);
			}
			x28 = t276;
			let mut t293 = Z1;
			let t294: R<1> = R([vandq_u32(live[0], x28[0])]);
			let t295: R<1> = R([vbicq_u32(live[0], x28[0])]);
			{
				let t296 = splat(1u32);
				t293 = R([vbslq_u32(t294[0], t296[0], t293[0])]);
			}
			{
				t293 = R([vbslq_u32(t295[0], t232[0], t293[0])]);
			}
			let t297 = i6223205258cc3a4b(l, lid0, live, t293, x9, x10, arg8);
			x25 = x25.wrapping_add(t297);
			x26 = x26.wrapping_add(x10);
		}
		let t298 = splat(x25);
		x25 = ia87517d7e8824567(l, lid0, live, t298, x9, arg8);
		x29 = t232;
		let t299: R<1> = R([vceqq_u32(t231[0], t232[0])]);
		let t300: R<1> = R([vandq_u32(live[0], t299[0])]);
		{
			let t301: R<1>;
			let t302 = bits(&t300);
			let mut t303 = [0u32; 8];
			let mut t304 = t302;
			while t304 != 0 {
				let j = t304.trailing_zeros() as usize;
				t304 &= t304 - 1;
				let t305 = i1423e850b4f1c39f(l, lid0, x16, x25);
				t303[j] = t305;
			}
			t301 = core::mem::transmute::<[u32; 8], R<1>>(t303);
			x29 = R([vbslq_u32(t300[0], t301[0], x29[0])]);
		}
		x30 = ia87517d7e8824567(l, lid0, live, x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, live, x16, x25);
		let t306 = icdebbcf750390b4c(l, lid0, live, x16);
		let t307: u32;
		if ((x31) != (t306)) {
			t307 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t307 = 0u32;
		}
		x32 = t307;
		let t308: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = ia847df80af381a4b(l, lid0, live, arg5, 13u32, t308);
		let t309: u32;
		if x33 {
			t309 = 1u32;
		} else {
			t309 = 0u32;
		}
		let t310 = splat(t309);
		let t311 = i6bb0a54df7032608(l, lid0, live, t310, x9, x10, arg8);
		let t312 = splat(t311);
		let t313 = ia87517d7e8824567(l, lid0, live, t312, x9, arg8);
		if ((t313) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i6fa9f335634c6eae(l, lid0, live, x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t232;
		x36 = t232;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t232;
			let t314 = splat(4294967295u32);
			x40 = t314;
			x41 = t232;
			let t315 = iota(x38);
			let t316 = splat(x22);
			let t317: R<1> = R([vcltq_u32(t315[0], t316[0])]);
			let t318: R<1> = R([vandq_u32(live[0], t317[0])]);
			if any(&t318) {
				let t319: R<2>;
				let t320 = bits(&t318);
				if t320.count_ones() <= 2 {
					let mut t321 = [0u32; 16];
					let mut t322 = t320;
					while t322 != 0 {
						let j = t322.trailing_zeros() as usize;
						t322 &= t322 - 1;
						let t323 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t324: u64 = t323 as u64;
						t321[j] = t324 as u32;
						t321[8 + j] = (t324 >> 32) as u32;
					}
					t319 = core::mem::transmute::<[u32; 16], R<2>>(t321);
				} else {
					let t325 = splat64(x21 as usize as u64);
					t319 = i075147a08bfd61a8(l, lid0, t318, t325, t315);
				}
				let t326: R<1> = R([t319[0]]);
				x39 = R([vbslq_u32(t318[0], t326[0], x39[0])]);
				let t327: R<1>;
				let t328 = bits(&t318);
				if t328.count_ones() <= 2 {
					let t329 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
					let mut t330 = [0u32; 8];
					let mut t331 = t328;
					while t331 != 0 {
						let j = t331.trailing_zeros() as usize;
						t331 &= t331 - 1;
						let t332 = ifcde96c37288530d(l, lid0, splat(u32::MAX), x16, t329[j]);
						t330[j] = t332;
					}
					t327 = core::mem::transmute::<[u32; 8], R<1>>(t330);
				} else {
					t327 = i8f7fc333fa525334(l, lid0, t318, x16, x39);
				}
				x40 = R([vbslq_u32(t318[0], t327[0], x40[0])]);
				let t333: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t318) {
					let t334 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
					t333 = R(core::array::from_fn(|r| vld1q_u32((t334 as *const u32).add(8 * r))));
				} else {
					let mut t335 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t318) {
						let t336 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
						let t337 = (4u32 as usize) * 1;
						t335 = ldj_u32(|j| t336.add(j * t337) as *const u8);
					} else {
						let t338: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(436u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t339 = ix_on(t318, t338);
						t335 = ld_u32(x15 as *const u8, t339, 1);
					}
					t333 = t335;
				}
				x41 = R([vbslq_u32(t318[0], t333[0], x41[0])]);
			}
			let t340: R<1> = R([vceqq_u32(x40[0], t314[0])]);
			let t341 = splat(x22);
			let t342: R<1> = R([vcltq_u32(t315[0], t341[0])]);
			x42 = R([vandq_u32(t342[0], t340[0])]);
			let mut t343 = Z1;
			let t344: R<1> = R([vandq_u32(live[0], x42[0])]);
			let t345: R<1> = R([vbicq_u32(live[0], x42[0])]);
			{
				let t346 = splat(1u32);
				t343 = R([vbslq_u32(t344[0], t346[0], t343[0])]);
			}
			{
				t343 = R([vbslq_u32(t345[0], t232[0], t343[0])]);
			}
			let t347 = ib959f363e7329cc2(l, lid0, live, t343, x9, x10, arg8);
			let t348 = iota(0u32);
			let t349 = ix_on(live, t348);
			x43_0 = ld_u32((t347.as_ptr() as *const u8) as *const u8, t349, 8);
			let t350 = ix_on(live, t348);
			x43_4 = ld_u32((t347.as_ptr() as *const u8).wrapping_add(4) as *const u8, t350, 8);
			let t351 = ib959f363e7329cc2(l, lid0, live, x41, x9, x10, arg8);
			let t352 = ix_on(live, t348);
			x44_0 = ld_u32((t351.as_ptr() as *const u8) as *const u8, t352, 8);
			let t353 = ix_on(live, t348);
			x44_4 = ld_u32((t351.as_ptr() as *const u8).wrapping_add(4) as *const u8, t353, 8);
			let t354 = splat(x30);
			let t355: R<1> = R([vcltq_u32(x36[0], t354[0])]);
			let mut t356 = Z1;
			let t357: R<1> = R([vandq_u32(live[0], t355[0])]);
			let t358: R<1> = R([vbicq_u32(live[0], t355[0])]);
			{
				let t359 = splat(x30);
				let t360: R<1> = R([vsubq_u32(t359[0], x36[0])]);
				let t361: R<1> = R([vcltq_u32(t360[0], x43_4[0])]);
				let mut t362 = Z1;
				let t363: R<1> = R([vandq_u32(t357[0], t361[0])]);
				let t364: R<1> = R([vbicq_u32(t357[0], t361[0])]);
				{
					let t365 = splat(x30);
					let t366: R<1> = R([vsubq_u32(t365[0], x36[0])]);
					t362 = R([vbslq_u32(t363[0], t366[0], t362[0])]);
				}
				{
					t362 = R([vbslq_u32(t364[0], x43_4[0], t362[0])]);
				}
				t356 = R([vbslq_u32(t357[0], t362[0], t356[0])]);
			}
			{
				t356 = R([vbslq_u32(t358[0], t232[0], t356[0])]);
			}
			x45 = t356;
			let t367: R<1> = R([vceqq_u32(t231[0], t232[0])]);
			let t368: R<1> = R([vandq_u32(live[0], t367[0])]);
			{
				x46 = 0u32;
				let mut t369 = t368;
				loop {
					let t370 = splat(x46);
					let t371: R<1> = R([vcltq_u32(t370[0], x45[0])]);
					t369 = R([vandq_u32(t369[0], t371[0])]);
					if !any(&t369) { break; }
					x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t369) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
					if any(&t369) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t372: R<1> = R([vandq_u32(t369[0], live[0])]);
					let t373 = x46;
					x46 = x46.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t374 = splat(x22);
			let t375: R<1> = R([vcltq_u32(t315[0], t374[0])]);
			let t376: R<1> = R([vandq_u32(live[0], t375[0])]);
			if any(&t376) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t377: R<1> = R([vcneq_u32(x40[0], t314[0])]);
				let mut t378 = Z1;
				let t379: R<1> = R([vandq_u32(t376[0], t377[0])]);
				let t380: R<1> = R([vbicq_u32(t376[0], t377[0])]);
				{
					t378 = R([vbslq_u32(t379[0], x40[0], t378[0])]);
				}
				if any(&t380) {
					let t381 = splat(x30);
					let t382: R<1> = R([vcltq_u32(x48[0], t381[0])]);
					let mut t383 = Z1;
					let t384: R<1> = R([vandq_u32(t380[0], t382[0])]);
					let t385: R<1> = R([vbicq_u32(t380[0], t382[0])]);
					if any(&t384) {
						let t386 = splat(1u32);
						let t387: R<1> = R([vaddq_u32(t386[0], x43_0[0])]);
						let t388 = ix_on(t384, t387);
						let t389 = arg8_x7 as *const u32;
						let mut t390 = Z1;
						let t391 = words1(t388);
						t390 = ldj_u32(|j| t389.add(t391[j] as usize) as *const u8);
						t383 = R([vbslq_u32(t384[0], t390[0], t383[0])]);
					}
					{
						let t392 = splat(x30);
						let t393: R<1> = R([vsubq_u32(x48[0], t392[0])]);
						let t394 = splat(x24);
						let t395: R<1> = R([vmulq_u32(t393[0], t394[0])]);
						let t396 = splat(x34);
						let t397: R<1> = R([vaddq_u32(t396[0], t395[0])]);
						t383 = R([vbslq_u32(t385[0], t397[0], t383[0])]);
					}
					t378 = R([vbslq_u32(t380[0], t383[0], t378[0])]);
				}
				x49 = t378;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t398 = splat(4u32);
				let t399: R<1> = R([vaddq_u32(x49[0], t398[0])]);
				let t400 = words1(t399);
				stj_u32(t376, t232, |j| (x16 as *mut u8).add(t400[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t401 = splat(0u16 as u32);
					let t402 = words1(x49);
					stj_u16(t376, t401, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t402[j] as usize * 1));
					let t403 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t404 = splat(24u32);
				let t405: R<1> = R([vaddq_u32(x49[0], t404[0])]);
				let t406 = splat(9u32);
				let t407 = words1(t405);
				stj_u32(t376, t406, |j| (x16 as *mut u8).add(t407[j] as usize * 1));
				let t408 = splat(28u32);
				let t409: R<1> = R([vaddq_u32(x49[0], t408[0])]);
				let t410 = words1(t409);
				stj_u32(t376, t232, |j| (x16 as *mut u8).add(t410[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t411: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t412: R<1>;
					let t413 = bits(&t376);
					if t413.count_ones() <= 2 {
						let t414 = core::mem::transmute::<R<1>, [u32; 8]>(t411);
						let mut t415 = [0u32; 8];
						let mut t416 = t413;
						while t416 != 0 {
							let j = t416.trailing_zeros() as usize;
							t416 &= t416 - 1;
							let t417 = i267b7eb609285a80(l, lid0, splat(u32::MAX), x15, x22, x23, t414[j], x52);
							t415[j] = t417;
						}
						t412 = core::mem::transmute::<[u32; 8], R<1>>(t415);
					} else {
						t412 = i7cdc0186191e32a0(l, lid0, t376, x15, x22, x23, t411, x52);
					}
					let t418: R<1>;
					let t419 = bits(&t376);
					if t419.count_ones() <= 2 {
						let t420 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
						let mut t421 = [0u32; 8];
						let mut t422 = t419;
						while t422 != 0 {
							let j = t422.trailing_zeros() as usize;
							t422 &= t422 - 1;
							let t423 = i267b7eb609285a80(l, lid0, splat(u32::MAX), x15, x22, x23, t420[j], x52);
							t421[j] = t423;
						}
						t418 = core::mem::transmute::<[u32; 8], R<1>>(t421);
					} else {
						t418 = i7cdc0186191e32a0(l, lid0, t376, x15, x22, x23, x50, x52);
					}
					let t424: R<1> = R([vsubq_u32(t412[0], t418[0])]);
					let t425 = splat(32u32);
					let t426: R<1> = R([vaddq_u32(x49[0], t425[0])]);
					let t427 = splat(4u32.wrapping_mul(x52));
					let t428: R<1> = R([vaddq_u32(t426[0], t427[0])]);
					let t429 = words1(t428);
					stj_u32(t376, t424, |j| (x16 as *mut u8).add(t429[j] as usize * 1));
					let t430 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t431 = words1(x49);
				stj_u32(t376, x39, |j| (x16 as *mut u8).add(t431[j] as usize * 1));
				let t432: R<1> = R([vandq_u32(t376[0], x42[0])]);
				if any(&t432) {
					ie8f8128b357cb2d3(l, lid0, t432, x16, x49);
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x37 = x37.wrapping_add(x10);
		}
		let t433: R<1> = R([vceqq_u32(t231[0], t232[0])]);
		let t434: R<1> = R([vandq_u32(live[0], t433[0])]);
		{
			if any(&t434) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
			if ((x25) > (x30)) {
				if any(&t434) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `blooms_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2fb3db72f4cba9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `enc_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic319977bace5dce7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t9, 32);
		let t11: R<1> = R([vaddq_u32(t10[0], x2[0])]);
		let t12 = i94928a5bf67f75a9(l, lid0, t7, x0b, x0i, t11, t3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t12[r], t6[r])));
	}
	{
		let t13 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t13[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `ch_rows_ready`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic31f06d0ebcbced6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x10, mut x12] = [Z1; 2];
	let [mut x7, mut x8, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	x7 = i06075312dc75a2e4(l, lid0, live, x0, x6);
	x8 = i42f483990c06e008(l, lid0, live, x0, x6);
	x9 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x9 < 2u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat64((x9 as i64) as u64);
		x10 = i44b1a49fa3207243(l, lid0, t0, x0, x4, x5, x7, x8, t2);
		x11 = splat64(0i64 as u64);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vceqq_u32(x10[0], t3[0])]);
		let mut t5 = Z1;
		let t6: R<1> = R([vandq_u32(t0[0], t4[0])]);
		let t7: R<1> = R([vbicq_u32(t0[0], t4[0])]);
		{
			let t8 = Z1;
			t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
		}
		if any(&t7) {
			let t9 = cat_w(lo(x10), Z1);
			let t10 = i4b76c1719a32b096(l, lid0, t7, x0, x4, t9, &mut x11);
			t5 = R([vbslq_u32(t7[0], t10[0], t5[0])]);
		}
		x12 = t5;
		let t11 = splat(1u32);
		let t12: R<1> = R([vceqq_u32(x12[0], t11[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(t0[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(t0[0], t12[0])]);
		if any(&t14) {
			let t16: R<1>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], ((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64);
					t21[j] = t23;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t16 = i942dc814623c258a(l, lid0, t14, x1, x2, x3, x11);
			}
			let t24: R<1> = R([vceqq_u32(t16[0], t3[0])]);
			let t25: R<1> = R([vshrq_n_u32::<31>(t24[0])]);
			t13 = R([vbslq_u32(t14[0], t25[0], t13[0])]);
		}
		{
			let t26 = splat(4u32);
			let t27: R<1> = R([vcneq_u32(x12[0], t26[0])]);
			let t28 = splat(5u32);
			let t29: R<1> = R([vcneq_u32(x12[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vshrq_n_u32::<31>(t30[0])]);
			t13 = R([vbslq_u32(t15[0], t31[0], t13[0])]);
		}
		let t32: R<1> = R([vtstq_u32(t13[0], t13[0])]);
		let t33: R<1> = R([vandq_u32(t0[0], t32[0])]);
		{
			let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t33[0], t34[0], res[0])]);
			live = R([vbicq_u32(live[0], t33[0])]);
		}
		let t35: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t36 = x9;
		x9 = x9.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic35c51273f281402(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ib5260a8b9d41cc80(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i80bbb10da8387740(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `order_seal_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic38a66f70d26360e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i945306a10887187f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i945306a10887187f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `stats_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic38f217fa0734f66(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 120]; 8] {
	let mut x2 = [[0u8; 120]; 8];
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	x3 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let t0 = i7f67053ae8df059c(l, lid0, live, x0b, x0i, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 80); } }
	let t2 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	let t7 = splat(t6);
	let t8 = words1(t4);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = i5f24ed675e925d7d(l, lid0, live, x1);
	let t10 = splat(t9);
	let t11 = words1(t4);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t4);
	stj_u32(live, x3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 120));
	let t13 = splat(6u32);
	let t14 = words1(t4);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 120));
	let t15 = splat(2u32);
	let t16 = words1(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t16[j] as usize * 120));
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t17: R<1>;
		if ((x4) == (0u32)) {
			t17 = i88ff56e119611bbf(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32);
		} else {
			let t18 = ix_on(live, t4);
			let t19 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 120);
			let t20 = splat64(x1 as usize as u64);
			t17 = i3f17f166ad8bc938(l, lid0, live, t20, t19);
		}
		let t21 = splat(1024u32);
		let t22: R<1> = R([vaddq_u32(t17[0], t21[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vsubq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vshlq_u32(t24[0], vdupq_n_s32(-10))]);
		let t26 = words1(t4);
		stj_u32(live, t25, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t26[j] as usize * 120));
		let t27 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `kill_place_pass`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic391731326a70e7b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = i0e2a76dc9c2b1481(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3c5c2a3ce208a54(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: &mut [R<1>; 4]) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = x4 as usize;
		let t1: R<1> = R([(*x2)[t0][0]]);
		let t2 = shl64(cat_w(t1, Z1), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7: R<1> = R([veorq_u32(x0[0], t5[0])]);
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = R([t11[0]]);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ca8016af313954(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = ib56d9c7a0af815c3(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: i64;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		let t8 = iffeb2d142d338bd9(l, lid0, live, t7, t6, x2);
		let t9 = (bits(&live).trailing_zeros() as usize).min(7);
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
		t4 = { let j = t9; (((t10[8 + j] as u64) << 32 | t10[j] as u64) as i64) };
	} else {
		let t11 = splat(a3);
		let t12: R<1> = R([vsubq_u32(x1[0], t11[0])]);
		let t13 = splat64(a4 as usize as u64);
		let t14 = ibc739953c5838145(l, lid0, live, t13, t12, x2);
		let t15 = (bits(&live).trailing_zeros() as usize).min(7);
		let t16 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
		t4 = { let j = t15; (((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64) };
	}
	res = splat64(t4 as u64);
	return res;
}

/// `src_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic407d526e7502f24(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z1; 4];
	let mut x4_0 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 48);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13 as u32;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t7 = i1c16358baa90b734(l, lid0, t4, t6, x1);
		}
		res = R([vbslq_u32(t4[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t14 = i7013d89035f4575f(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		x4_0 = ld_u64((t14.as_ptr() as *const u8) as *const u8, t16, 80);
		let t17 = addrs_w(x4_0, live);
		let t18 = ix_on(live, t15);
		x4_44 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 80);
		let t19 = ix_on(live, t15);
		let t20 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(64) as *const u8, t19, 80);
		x4_64 = R([vtstq_u32(t20[0], t20[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(live[0], x3[0])]);
		let t23: R<1> = R([vbicq_u32(live[0], x3[0])]);
		{
			let t24 = splat((-1i32) as u32);
			t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
		}
		if any(&t23) {
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t23[0], x4_64[0])]);
			let t27: R<1> = R([vbicq_u32(t23[0], x4_64[0])]);
			if any(&t26) {
				let t28: R<1> = R([vsubq_u32(x2[0], x4_44[0])]);
				let t29: R<1>;
				let t30 = bits(&t26);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
					let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
					let mut t33 = [0u32; 8];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = t35 as u32;
					}
					t29 = core::mem::transmute::<[u32; 8], R<1>>(t33);
				} else {
					t29 = i1c16358baa90b734(l, lid0, t26, x4_0, t28);
				}
				t25 = R([vbslq_u32(t26[0], t29[0], t25[0])]);
			}
			{
				let t36 = splat(1i32 as u32);
				t25 = R([vbslq_u32(t27[0], t36[0], t25[0])]);
			}
			t21 = R([vbslq_u32(t23[0], t25[0], t21[0])]);
		}
		res = R([vbslq_u32(live[0], t21[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4129425cb16892e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i437823b8bce0df02(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = ib8c1577fa9db923f(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12: R<1> = R([vcltq_u32(t4[0], t11[0])]);
		t3 = R([vbslq_u32(t2[0], t12[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `merge_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic41e4cae8f18065e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i43865b7f32500065(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i43865b7f32500065(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_sat_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48619a771d6bc6f(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if (((x0).wrapping_add(x1)) < (x0)) {
		t0 = 18446744073709551615u64;
	} else {
		t0 = x0.wrapping_add(x1);
	}
	res = t0;
	return res;
}

/// `delta_runs_cap`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48bd467b4119623(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	x3 = 0u64;
	x4 = x1;
	loop {
		if !(x3 < x4) { break; }
		x5 = x3.wrapping_add(x4.wrapping_sub(x3).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
		let t0 = i2d39d3493fc836ce(l, lid0, live, x0, x2, x5);
		if (((320u64).wrapping_add((t0).wrapping_sub(320u64))) <= (x1)) {
			x3 = x5;
		} else {
			x4 = x5.wrapping_sub(1u64);
		}
	}
	res = x3 as u32;
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a59347cfdac6b3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iccf92246b536d40a(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t3: R<1>;
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), x4.as_mut_ptr() as *const u8);
				t5[j] = t7;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			let t8 = iee711960cdf35c4e(l, lid0, t1, x4.as_mut_ptr() as *const u8);
			t3 = splat(t8);
		}
		x7 = t3;
		let t9 = splat(x6);
		let t10: R<1> = R([vaddq_u32(t9[0], x7[0])]);
		let t11: R<1> = R([vcltq_u32(x1[0], t10[0])]);
		let t12: R<1> = R([vbicq_u32(t1[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t1[0], t13[0])]);
		if any(&t15) {
			let t16 = splat(x6);
			let t17: R<1> = R([vcgeq_u32(x1[0], t16[0])]);
			(*x3) = R([vbslq_u32(t15[0], t17[0], (*x3)[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(t15[0], (*x3)[0])]);
			let t20: R<1> = R([vbicq_u32(t15[0], (*x3)[0])]);
			if any(&t19) {
				let t21: R<1>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t26 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), t25);
						t23[j] = t26;
					}
					t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
				} else {
					let t27: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t28 = ie713fe6cb41d6eb5(l, lid0, t19, t27);
					t21 = splat(t28);
				}
				let t29: R<1> = R([vaddq_u32(t21[0], x1[0])]);
				let t30 = splat(x6);
				let t31: R<1> = R([vsubq_u32(t29[0], t30[0])]);
				let t32: R<2>;
				let t33 = bits(&t19);
				if t33.count_ones() <= 2 {
					let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
					let mut t35 = [0u32; 16];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t38 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), t37, t34[j], 1u32);
						t35[j] = vgetq_lane_u32::<0>(t38[0]);
						t35[8 + j] = vgetq_lane_u32::<0>(t38[1]);
					}
					t32 = core::mem::transmute::<[u32; 16], R<2>>(t35);
				} else {
					let t39: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t40 = splat64(t39 as usize as u64);
					let t41 = splat(1u32);
					t32 = i8662c43f4e55a1aa(l, lid0, t19, t40, t31, t41);
				}
				let t42: R<1> = R([t32[0]]);
				t18 = R([vbslq_u32(t19[0], t42[0], t18[0])]);
			}
			{
				let t43 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t44: R<1> = R([vaddq_u32(t43[0], x1[0])]);
				t18 = R([vbslq_u32(t20[0], t44[0], t18[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t15[0], t18[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			for j in 0..8 { if t45[j] != 0 { res[j] = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		let t46: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t46) {
			let t47 = splat(x6);
			let t48: R<1> = R([vaddq_u32(t47[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t48[0])]);
			let t49 = iccf92246b536d40a(l, lid0, t46, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			if any(&t46) { core::ptr::copy(t49.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		}
		let t50: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t51 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	res
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4cea1b766a37e5c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = id29635c653196f5d(l, lid0, live, x0, x1, x2);
	let t0 = i278d7c4ee0d6a800(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `ch_lower_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4d2151a9244ea62(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: R<1>, x8: R<1>, x9: &mut R<1>, x10: &mut R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x18: u32 = 0;
	let [mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 10];
	let [mut x11, mut x12, mut x22] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x11 = i06075312dc75a2e4(l, lid0, live, x0, x6);
	x12 = i42f483990c06e008(l, lid0, live, x0, x6);
	x13 = i23ee88446a617d1d(l, lid0, live, x0, x4, x5, x11, x12);
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x13[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(8u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4: R<1> = R([vmvnq_u32(x8[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		let mut t6: R<1> = t4;
		if any(&t5) {
			let t7 = i069c4fc21e3982e1(l, lid0, t5, x0, x1, x2, x3, x4, x5, x6);
			t6 = R([vbslq_u32(t5[0], t7[0], t6[0])]);
		}
		x14 = t6;
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(live[0], x14[0])]);
		let t10: R<1> = R([vbicq_u32(live[0], x14[0])]);
		{
			t8 = R([vbslq_u32(t9[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t8[0])]);
		}
		{
			let t11 = splat(4294967295u32);
			t8 = R([vbslq_u32(t10[0], t11[0], t8[0])]);
		}
		x15 = t8;
		let t12: R<1> = R([vandq_u32(live[0], x14[0])]);
		{
			let t13 = splat(1u32);
			let t14: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0], t13[0])]);
			(*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t12[0], t14[0], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<1>; 1]))[0].0[0])]);
		}
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x3[0])]);
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(10u32);
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x1 as *mut u8).add(t19[j] as usize * 1));
		let t20 = splat64(a0 as usize as u64);
		let t21 = splat(a1);
		let t22 = splat(5u32);
		let t23 = ie26c776c012e6ba3(l, lid0, live, t20, t21, x6, t22);
		let t24: R<1> = R([t23[0]]);
		let t25 = splat(1u32);
		let t26: R<1> = R([vaddq_u32(x3[0], t25[0])]);
		let t27: R<1> = R([vmulq_u32(t15[0], t26[0])]);
		let t28: R<1> = R([vaddq_u32(x2[0], t27[0])]);
		let t29 = words1(t28);
		stj_u32(live, t24, |j| (x1 as *mut u8).add(t29[j] as usize * 1));
		let t30: R<1> = R([vaddq_u32(x3[0], t0[0])]);
		let t31: R<1> = R([vmulq_u32(t15[0], t30[0])]);
		let t32: R<1> = R([vaddq_u32(x2[0], t31[0])]);
		let t33 = words1(t32);
		stj_u32(live, x13, |j| (x1 as *mut u8).add(t33[j] as usize * 1));
		let mut t34 = Z1;
		let t35: R<1> = R([vandq_u32(live[0], x7[0])]);
		let t36: R<1> = R([vbicq_u32(live[0], x7[0])]);
		{
			t34 = R([vbslq_u32(t35[0], t25[0], t34[0])]);
		}
		{
			let t37 = Z1;
			t34 = R([vbslq_u32(t36[0], t37[0], t34[0])]);
		}
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t40: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t38 = R([vbslq_u32(t39[0], t25[0], t38[0])]);
		}
		{
			let t41 = Z1;
			t38 = R([vbslq_u32(t40[0], t41[0], t38[0])]);
		}
		let t42: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((16u32 & 31) as i32))]);
		let t43: R<1> = R([vorrq_u32(t34[0], t42[0])]);
		let t44 = splat(3u32);
		let t45: R<1> = R([vaddq_u32(x3[0], t44[0])]);
		let t46: R<1> = R([vmulq_u32(t15[0], t45[0])]);
		let t47: R<1> = R([vaddq_u32(x2[0], t46[0])]);
		let t48 = words1(t47);
		stj_u32(live, t43, |j| (x1 as *mut u8).add(t48[j] as usize * 1));
		let t49: R<1> = R([x11[0]]);
		let t50: R<1> = R([vaddq_u32(x3[0], t15[0])]);
		let t51: R<1> = R([vmulq_u32(t15[0], t50[0])]);
		let t52: R<1> = R([vaddq_u32(x2[0], t51[0])]);
		let t53 = words1(t52);
		stj_u32(live, t49, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54: R<1> = R([x12[0]]);
		let t55: R<1> = R([vaddq_u32(x3[0], t22[0])]);
		let t56: R<1> = R([vmulq_u32(t15[0], t55[0])]);
		let t57: R<1> = R([vaddq_u32(x2[0], t56[0])]);
		let t58 = words1(t57);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = splat(6u32);
		let t60: R<1> = R([vaddq_u32(x3[0], t59[0])]);
		let t61: R<1> = R([vmulq_u32(t15[0], t60[0])]);
		let t62: R<1> = R([vaddq_u32(x2[0], t61[0])]);
		let t63 = words1(t62);
		stj_u32(live, x15, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let t64 = splat(7u32);
		let t65: R<1> = R([vaddq_u32(x3[0], t64[0])]);
		let t66: R<1> = R([vmulq_u32(t15[0], t65[0])]);
		let t67: R<1> = R([vaddq_u32(x2[0], t66[0])]);
		let t68 = Z1;
		let t69 = words1(t67);
		stj_u32(live, t68, |j| (x1 as *mut u8).add(t69[j] as usize * 1));
		x16 = t68;
		x17 = t68;
		x18 = 0u32;
		let mut t70 = live;
		loop {
			let t71 = splat(x18);
			let t72: R<1> = R([vcltq_u32(t71[0], x13[0])]);
			t70 = R([vandq_u32(t70[0], t72[0])]);
			if !any(&t70) { break; }
			let t73 = splat(8u32);
			let t74: R<1> = R([vaddq_u32(x3[0], t73[0])]);
			let t75 = splat(4u32.wrapping_mul(x18));
			x19 = R([vaddq_u32(t74[0], t75[0])]);
			let t76: R<1> = R([vmulq_u32(t15[0], x19[0])]);
			let t77: R<1> = R([vaddq_u32(x2[0], t76[0])]);
			let t78 = words1(t77);
			stj_u32(t70, t68, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
			let t79 = splat64((x18 as i64) as u64);
			x20 = i44b1a49fa3207243(l, lid0, t70, x0, x4, x5, x11, x12, t79);
			x21 = t68;
			x22 = splat64(0i64 as u64);
			let t80 = splat(4294967295u32);
			let t81: R<1> = R([vceqq_u32(x20[0], t80[0])]);
			let mut t82 = Z1;
			let t83: R<1> = R([vandq_u32(t70[0], t81[0])]);
			let t84: R<1> = R([vbicq_u32(t70[0], t81[0])]);
			{
				t82 = R([vbslq_u32(t83[0], t59[0], t82[0])]);
			}
			if any(&t84) {
				let t85 = cat_w(lo(x20), Z1);
				let t86 = i4b76c1719a32b096(l, lid0, t84, x0, x4, t85, &mut x22);
				t82 = R([vbslq_u32(t84[0], t86[0], t82[0])]);
			}
			x23 = t82;
			let t87: R<1> = R([vceqq_u32(x23[0], t25[0])]);
			let t88: R<1> = R([vandq_u32(t70[0], t87[0])]);
			if any(&t88) {
				let t89: R<1>;
				let t90 = bits(&t88);
				if t90.count_ones() <= 2 {
					let t91 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t92 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let t93 = core::mem::transmute::<R<2>, [u32; 16]>(x22);
					let mut t94 = [0u32; 8];
					let mut t95 = t90;
					while t95 != 0 {
						let j = t95.trailing_zeros() as usize;
						t95 &= t95 - 1;
						let t96 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t91[j], t92[j], ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64);
						t94[j] = t96;
					}
					t89 = core::mem::transmute::<[u32; 8], R<1>>(t94);
				} else {
					t89 = i942dc814623c258a(l, lid0, t88, x1, x2, x19, x22);
				}
				x24 = t89;
				let t97: R<1> = R([vcneq_u32(x24[0], t80[0])]);
				let t98: R<1> = R([vcgeq_u32(x24[0], x3[0])]);
				let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
				let t100: R<1> = R([vandq_u32(t88[0], t99[0])]);
				if any(&t100) {
					x23 = R([vbslq_u32(t100[0], t44[0], x23[0])]);
					let t101: R<1> = R([vaddq_u32(x24[0], t25[0])]);
					let t102: R<1> = R([vmulq_u32(t15[0], t101[0])]);
					let t103: R<1> = R([vaddq_u32(x2[0], t102[0])]);
					let t104 = ix_on(t100, t103);
					let t105 = ld_u32(x1 as *const u8, t104, 1);
					x21 = R([vbslq_u32(t100[0], t105[0], x21[0])]);
				}
				let t106: R<1> = R([vbicq_u32(t88[0], t99[0])]);
				if any(&t106) {
					let t107: R<1> = R([vcneq_u32(x24[0], t80[0])]);
					let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
					if any(&t108) {
						x23 = R([vbslq_u32(t108[0], t0[0], x23[0])]);
						let t109: R<1> = R([vaddq_u32(x24[0], t25[0])]);
						let t110: R<1> = R([vmulq_u32(t15[0], t109[0])]);
						let t111: R<1> = R([vaddq_u32(x2[0], t110[0])]);
						let t112 = ix_on(t108, t111);
						let t113 = ld_u32(x1 as *const u8, t112, 1);
						x21 = R([vbslq_u32(t108[0], t113[0], x21[0])]);
					}
					let t114: R<1> = R([vbicq_u32(t106[0], t107[0])]);
					if any(&t114) {
						let t115: R<1> = R([vmvnq_u32(x8[0])]);
						let t116: R<1> = R([vandq_u32(vdupq_n_u32(if x18 >= 2u32 { u32::MAX } else { 0 }), t115[0])]);
						let t117: R<1> = R([vandq_u32(t114[0], t116[0])]);
						if any(&t117) {
							let t118: R<1>;
							let t119 = bits(&t117);
							if t119.count_ones() <= 2 {
								let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
								let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
								let mut t122 = [0u32; 8];
								let mut t123 = t119;
								while t123 != 0 {
									let j = t123.trailing_zeros() as usize;
									t123 &= t123 - 1;
									let t124 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t120[j], 253u32, t121[j]);
									t122[j] = t124;
								}
								t118 = core::mem::transmute::<[u32; 8], R<1>>(t122);
							} else {
								let t125 = splat(253u32);
								t118 = i935f4daf2796e405(l, lid0, t117, x15, t125, x17);
							}
							x21 = R([vbslq_u32(t117[0], t118[0], x21[0])]);
							let t126 = x17;
							x17 = R([vsubq_u32(x17[0], t117[0])]);
						}
						let t127: R<1> = R([vbicq_u32(t114[0], t116[0])]);
						{
							let mut t128 = Z1;
							let t129: R<1> = R([vandq_u32(t127[0], x8[0])]);
							let t130: R<1> = R([vbicq_u32(t127[0], x8[0])]);
							{
								t128 = R([vbslq_u32(t129[0], t15[0], t128[0])]);
							}
							{
								let t131 = splat(11u32);
								t128 = R([vbslq_u32(t130[0], t131[0], t128[0])]);
							}
							res = R([vbslq_u32(t127[0], t128[0], res[0])]);
							live = R([vbicq_u32(live[0], t127[0])]);
						}
					}
				}
			}
			let t132: R<1> = R([vbicq_u32(t70[0], t87[0])]);
			if any(&t132) {
				let t133: R<1> = R([vceqq_u32(x23[0], t59[0])]);
				let t134: R<1> = R([vandq_u32(t132[0], t133[0])]);
				if any(&t134) {
					if ((x18) < (2u32)) {
						let t135 = splat(11u32);
						res = R([vbslq_u32(t134[0], t135[0], res[0])]);
						live = R([vbicq_u32(live[0], t134[0])]);
					}
				}
				let t136: R<1> = R([vbicq_u32(t132[0], t133[0])]);
				if any(&t136) {
					let t137: R<1> = R([vcneq_u32(x23[0], t15[0])]);
					let t138: R<1> = R([vcneq_u32(x23[0], t22[0])]);
					let t139: R<1> = R([vandq_u32(t137[0], t138[0])]);
					let t140: R<1> = R([vandq_u32(t136[0], t139[0])]);
					{
						res = R([vbslq_u32(t140[0], t73[0], res[0])]);
						live = R([vbicq_u32(live[0], t140[0])]);
					}
				}
			}
			let t141: R<1> = R([vandq_u32(t70[0], live[0])]);
			if any(&t141) {
				let t142: R<1> = R([vceqq_u32(x23[0], t0[0])]);
				let t143: R<1> = R([vceqq_u32(x23[0], t15[0])]);
				let t144: R<1> = R([vorrq_u32(t142[0], t143[0])]);
				let t145: R<1> = R([vceqq_u32(x23[0], t22[0])]);
				let t146: R<1> = R([vorrq_u32(t144[0], t145[0])]);
				let t147: R<1> = R([vandq_u32(t141[0], t146[0])]);
				{
					let t148 = splat(1u32.wrapping_shl(x18 as u32));
					let t149: R<1> = R([vorrq_u32(x16[0], t148[0])]);
					x16 = R([vbslq_u32(t147[0], t149[0], x16[0])]);
				}
				let t150: R<1> = R([vmulq_u32(t15[0], x19[0])]);
				let t151: R<1> = R([vaddq_u32(x2[0], t150[0])]);
				let t152 = words1(t151);
				stj_u32(t141, x23, |j| (x1 as *mut u8).add(t152[j] as usize * 1));
				let t153: R<1> = R([vaddq_u32(x19[0], t25[0])]);
				let t154: R<1> = R([vmulq_u32(t15[0], t153[0])]);
				let t155: R<1> = R([vaddq_u32(x2[0], t154[0])]);
				let t156 = words1(t155);
				stj_u32(t141, x21, |j| (x1 as *mut u8).add(t156[j] as usize * 1));
				let t157: R<1> = R([x22[0]]);
				let t158: R<1> = R([vaddq_u32(x19[0], t0[0])]);
				let t159: R<1> = R([vmulq_u32(t15[0], t158[0])]);
				let t160: R<1> = R([vaddq_u32(x2[0], t159[0])]);
				let t161 = words1(t160);
				stj_u32(t141, t157, |j| (x1 as *mut u8).add(t161[j] as usize * 1));
				let t162 = shr64(x22, 32u64 as u32);
				let t163: R<1> = R([t162[0]]);
				let t164: R<1> = R([vaddq_u32(x19[0], t44[0])]);
				let t165: R<1> = R([vmulq_u32(t15[0], t164[0])]);
				let t166: R<1> = R([vaddq_u32(x2[0], t165[0])]);
				let t167 = words1(t166);
				stj_u32(t141, t163, |j| (x1 as *mut u8).add(t167[j] as usize * 1));
			}
			let t168: R<1> = R([vandq_u32(t70[0], live[0])]);
			let t169 = x18;
			x18 = x18.wrapping_add(1u32);
			t70 = R([vandq_u32(t70[0], live[0])]);
		}
		if any(&live) {
			let t170: R<1> = R([vaddq_u32(x3[0], t64[0])]);
			let t171: R<1> = R([vmulq_u32(t15[0], t170[0])]);
			let t172: R<1> = R([vaddq_u32(x2[0], t171[0])]);
			let t173 = words1(t172);
			stj_u32(live, x16, |j| (x1 as *mut u8).add(t173[j] as usize * 1));
			let t174 = splat(8u32);
			let t175: R<1> = R([vaddq_u32(x3[0], t174[0])]);
			let t176: R<1> = R([vmulq_u32(t15[0], x13[0])]);
			let t177: R<1> = R([vaddq_u32(t175[0], t176[0])]);
			(*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t177[0], (*(core::ptr::addr_of_mut!(*x10) as *mut [R<1>; 1]))[0].0[0])]);
			res = R([vbslq_u32(live[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4e8f11043595ce3(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `sk_clear_form`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic51006b3beebfbb2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
			if !all(&t3) { break; }
			let t4 = Z1;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9: R<1> = R([vcltq_u32(t7[0], t8[0])]);
			t6 = R([vandq_u32(t6[0], t9[0])]);
			if !any(&t6) { break; }
			let t10 = Z1;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15: R<1> = R([vcltq_u32(t13[0], t14[0])]);
			if !all(&t15) { break; }
			let t16 = Z1;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
			t18 = R([vandq_u32(t18[0], t21[0])]);
			if !any(&t18) { break; }
			let t22 = Z1;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24: R<1> = R([vandq_u32(t18[0], live[0])]);
			x8 = x8.wrapping_add(x5);
		}
	}
}


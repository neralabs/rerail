//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20fdf11b68c7cc01(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: *const u8) -> R<1> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t1: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t2 = splat(t1 as u32);
	let t3 = splat((t1 >> 32) as u32);
	let t4: R<1> = R([veorq_u32(x0[0], t2[0])]);
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = R([t7[0]]);
	return res;
}

/// `wv_map_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2102e19d101450c4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>, x7: R<1>, x8: R<1>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z1; 3];
	let mut x12 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i2f97b9ecdb8f40d5(l, lid0, live, x4, &mut (*x5), x6);
	let t1 = splat(x9);
	x10 = R([vandq_u32(t0[0], t1[0])]);
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let mut t4 = Z1;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x10[0])]);
		let t8: R<1> = R([t7[0]]);
		x12 = t5 + cat_w(t8, Z1);
		let t9 = addrs_w(x12, t2);
		let t10: R<1> = R([vandq_u32(x7[0], t2[0])]);
		if any(&t10) {
			let t11: R<1>;
			let t12 = bits(&t2);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
			} else {
				t11 = i37864869d0862691(l, lid0, t2, x12);
			}
			x13 = t11;
			let t17: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t18 = splat(7u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20: R<1> = R([vceqq_u32(t19[0], x4[0])]);
			let t21: R<1> = R([vandq_u32(t2[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i835b6713ae52c913(l, lid0, t21, t23, t24, x2, x4, x13, &mut (*x5), x6);
				t22 = R([vbslq_u32(t21[0], t25[0], t22[0])]);
			}
			let t26: R<1> = R([vandq_u32(t2[0], t22[0])]);
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i71baa845be572bd0(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					icd6747b5aa9dac9c(l, lid0, t26, x12, x8);
				}
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		} else {
			let t31 = Z1;
			x14 = ifa235788f3a6c942(l, lid0, t2, x12, t31, x8);
			let t32 = splat(4294967295u32);
			let t33: R<1> = R([vceqq_u32(x14[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t2[0], t33[0])]);
			if any(&t34) {
				t4 = R([vorrq_u32(t4[0], t34[0])]);
			}
			let t35: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
			if any(&t35) {
				let t36: R<1> = R([vceqq_u32(x14[0], t31[0])]);
				let t37: R<1> = R([vandq_u32(t35[0], t36[0])]);
				{
					live = R([vbicq_u32(live[0], t37[0])]);
				}
			}
		}
		let t38: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
		if any(&t38) {
			let t39 = splat(1u32);
			let t40: R<1> = R([vaddq_u32(x10[0], t39[0])]);
			let t41 = splat(x9);
			let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
			x10 = R([vbslq_u32(t38[0], t42[0], x10[0])]);
		}
		let t43: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t44 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
}

/// `wv_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2112c1ee03e41010(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 0u32);
	x6 = i5be08ecf2d074d8e(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t0);
	let t1 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 1u32);
	x7 = i5be08ecf2d074d8e(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t1);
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

/// `runs_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21437ad219764e5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(608usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_pass_docs_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i218e47d579d6662d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4e4e09772ec9ec45(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4e4e09772ec9ec45(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ix_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i224b40db9777a11f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 312] {
	let mut x2 = [0u8; 312];
	let mut live = k;
	let mut res: [u8; 312] = [0u8; 312];
	if !any(&live) { return res; }
	let t0 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8) as *mut u8, 216); }
	let t1 = i5d1e6755a9f85b05(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u32).write_unaligned(t1);
	let t2 = ide03f4a4ce2de1df(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u8, 80); }
	let t3 = i089732c819d78a5d(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u32).write_unaligned((x1.wrapping_add((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(1u32);
	loop {
		if !(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned() < ((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *const u32).read_unaligned()) { break; }
		((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned().wrapping_mul(2u32));
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 312]).read_unaligned();
	return res;
}

/// `clif_bloom_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2254014b8aca3c04(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x25, mut x28, mut x29] = [Z1; 18];
	let [mut x4, mut x5, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	let t1 = splat64(0u64);
	x4 = t1;
	x5 = t1;
	x6 = t0;
	x3 = x1;
	x4 = x2;
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x7 = lda_u32(t5, live);
	x5 = cat_w(lo(x7), Z1);
	let t6 = eq64(x5, splat64(0u64));
	x8 = R([vshrq_n_u32::<31>(t6[0])]);
	let t7 = splat(0i32 as u32);
	let t8: R<1> = R([vcneq_u32(x8[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		x9 = 1u32;
		x10 = x9;
		let t10 = splat(x10);
		x6 = R([vbslq_u32(t9[0], t10[0], x6[0])]);
	}
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = shr64(x4, 32u64 as u32);
		x11 = R([t12[0]]);
		let t13: R<1> = R([x5[0]]);
		let t14 = splat(18446744073709551615u64 as u32);
		x12 = R([vaddq_u32(t13[0], t14[0])]);
		x13 = R([vandq_u32(x11[0], x12[0])]);
		let t15: R<1> = R([x3[0]]);
		let t16 = x0 + cat_w(t15, Z1);
		x14 = lda_u32(t16, t11);
		x15 = x14;
		x16 = R([vaddq_u32(x3[0], t0[0])]);
		let t17 = splat(18446744073709551608u64 as u32);
		x17 = R([vandq_u32(x16[0], t17[0])]);
		let t18 = splat(8u32);
		x18 = R([vmulq_u32(x15[0], t18[0])]);
		x19 = R([vaddq_u32(x17[0], x18[0])]);
		let t19: R<1>;
		if ((3u32) < (32u32)) {
			t19 = R([vshlq_u32(x13[0], vdupq_n_s32((3u32 & 31) as i32))]);
		} else {
			t19 = t0;
		}
		x20 = t19;
		x21 = R([vaddq_u32(x19[0], x20[0])]);
		let t20: R<1> = R([x21[0]]);
		let t21 = x0 + cat_w(t20, Z1);
		x22 = lda_u64(t21, t11);
		let t22: R<2>;
		let t23 = bits(&t11);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t26 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let mut t27 = [0u32; 16];
			let mut t28 = t23;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i1338ada4d665977c(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], (t26[8 + j] as u64) << 32 | t26[j] as u64);
				let t30: u64 = t29;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t22 = i4a2018214846db0e(l, lid0, t11, x0, x3, x4);
		}
		x23 = t22;
		x24 = x22 & x23;
		let t31 = eq64(x24, x23);
		x25 = R([vshrq_n_u32::<31>(t31[0])]);
		x26 = 1u32;
		x27 = 0u32;
		let t32: R<1> = R([vcneq_u32(x25[0], t7[0])]);
		let mut t33 = Z1;
		let t34: R<1> = R([vandq_u32(t11[0], t32[0])]);
		let t35: R<1> = R([vbicq_u32(t11[0], t32[0])]);
		{
			let t36 = splat(x26);
			t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
		}
		{
			let t37 = splat(x27);
			t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
		}
		x28 = t33;
		x29 = x28;
		x6 = R([vbslq_u32(t11[0], x29[0], x6[0])]);
	}
	res = x6;
	return res;
}

/// `wv_present`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22b8e7ebdef3b164(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) -> R<1> {
	let mut x11: [R<2>; 16] = [Z2; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = R([vsubq_u32(t0[0], t1[0])]);
	x9 = i87c11cc810f7b933(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = ib2ae4c5d92e03411(l, lid0, live, x2b, x2i);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = iota(x2i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t6, 120);
		let t8: R<1> = R([t7[0]]);
		let t9 = lt64s(cat_w(t8, Z1), x9);
		t4 = R([vbslq_u32(t3[0], t9[0], t4[0])]);
	}
	let t10: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i007c3db79376a3eb(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t12 = ib2ae4c5d92e03411(l, lid0, live, x2b, x2i);
		}
		let t17: R<1> = R([vandq_u32(live[0], t12[0])]);
		let mut t18: R<1> = t12;
		if any(&t17) {
			let t19 = iota(x2i);
			let t20 = ix_on(t17, t19);
			let t21 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t20, 120);
			let t22: R<1> = R([t21[0]]);
			let t23 = eq64(x9, cat_w(t22, Z1));
			t18 = R([vbslq_u32(t17[0], t23[0], t18[0])]);
		}
		x10 = t18;
		x12 = 0u32;
		let mut t24 = live;
		loop {
			let t25 = splat(x12);
			let t26: R<1> = R([vcltq_u32(t25[0], x8[0])]);
			t24 = R([vandq_u32(t24[0], t26[0])]);
			if !any(&t24) { break; }
			let t27 = splat(x12);
			let t28 = i87c11cc810f7b933(l, lid0, t24, x0, x1, x3, x5, x6, t27);
			let t29 = x12 as usize;
			x11[t29] = R(core::array::from_fn(|r| vbslq_u32(t24[0], t28[r], x11[t29][r])));
			let t30: R<1> = R([vandq_u32(t24[0], live[0])]);
			let t31 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = i31e02a7e27e5f0de(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t32 = Z1;
		let t33: R<1> = R([vceqq_u32(x13[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t34[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t36 = splat(2147483648u32);
			let t37: R<1> = R([vandq_u32(x13[0], t36[0])]);
			let t38: R<1> = R([vcneq_u32(t37[0], t32[0])]);
			let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
			{
				let t40: R<1> = R([vmvnq_u32(x10[0])]);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			if any(&live) {
				let t41 = splat(268435455u32);
				let t42: R<1> = R([vandq_u32(x13[0], t41[0])]);
				x14 = R([vsubq_u32(t42[0], t1[0])]);
				let t43: R<1> = R([vandq_u32(live[0], x7[0])]);
				let mut t44: R<1> = x7;
				if any(&t43) {
					let t45: R<1>;
					let t46 = bits(&t43);
					if t46.count_ones() <= 2 {
						let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t48 = [0u32; 8];
						let mut t49 = t46;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							let t50 = i652e6620f433241a(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t47[j]);
							t48[j] = t50;
						}
						t45 = core::mem::transmute::<[u32; 8], R<1>>(t48);
					} else {
						t45 = i91ca01abcac2a8ea(l, lid0, t43, x2b, x2i, x4);
					}
					let t51: R<1> = R([vcgeq_u32(x14[0], t45[0])]);
					t44 = R([vbslq_u32(t43[0], t51[0], t44[0])]);
				}
				let t52: R<1> = R([vandq_u32(live[0], t44[0])]);
				let mut t53: R<1> = t44;
				if any(&t52) {
					let t54: R<1>;
					let t55 = bits(&t52);
					if t55.count_ones() <= 2 {
						let t56 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t57 = [0u32; 8];
						let mut t58 = t55;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t56[j]);
							t57[j] = t59;
						}
						t54 = core::mem::transmute::<[u32; 8], R<1>>(t57);
					} else {
						t54 = i2c74bbbd1347262e(l, lid0, t52, x2b, x2i, x4);
					}
					let t60: R<1> = R([vcltq_u32(x14[0], t54[0])]);
					t53 = R([vbslq_u32(t52[0], t60[0], t53[0])]);
				}
				let t61: R<1> = R([vandq_u32(live[0], t53[0])]);
				let mut t62: R<1> = t53;
				if any(&t61) {
					let t63: R<1>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 8];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = ia35c1c522885adbd(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t65[j] = if t67 { u32::MAX } else { 0 };
						}
						t63 = core::mem::transmute::<[u32; 8], R<1>>(t65);
					} else {
						t63 = ie4f68b8f1cf223b4(l, lid0, t61, x2b, x2i);
					}
					let t68: R<1> = R([vbicq_u32(t61[0], t63[0])]);
					let mut t69: R<1> = t63;
					if any(&t68) {
						let t70: R<2>;
						let t71 = bits(&t68);
						if t71.count_ones() <= 2 {
							let t72 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let mut t74 = [0u32; 16];
							let mut t75 = t71;
							while t75 != 0 {
								let j = t75.trailing_zeros() as usize;
								t75 &= t75 - 1;
								let t76 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t73[j]);
								let t77: u64 = t76 as usize as u64;
								t74[j] = t77 as u32;
								t74[8 + j] = (t77 >> 32) as u32;
							}
							t70 = core::mem::transmute::<[u32; 16], R<2>>(t74);
						} else {
							t70 = ic53d5b3159084c5f(l, lid0, t68, x0, x2b, x2i, x4);
						}
						let t78: R<1>;
						let t79 = bits(&t68);
						if t79.count_ones() <= 2 {
							let t80 = core::mem::transmute::<R<2>, [u32; 16]>(t70);
							let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
							let mut t82 = [0u32; 8];
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								let t84 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j]);
								t82[j] = t84 as u32;
							}
							t78 = core::mem::transmute::<[u32; 8], R<1>>(t82);
						} else {
							t78 = i1c16358baa90b734(l, lid0, t68, t70, x14);
						}
						let t85 = splat(0i32 as u32);
						let t86: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t78[0]), vreinterpretq_s32_u32(t85[0]))]);
						t69 = R([vbslq_u32(t68[0], t86[0], t69[0])]);
					}
					t62 = R([vbslq_u32(t61[0], t69[0], t62[0])]);
				}
				res = R([vbslq_u32(live[0], t62[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `member_kill`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22be33295879ead6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = [[0u8; 200]; 8];
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t4, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&t4);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t9 = i802454d4e888592b(l, lid0, t4, t8);
		}
		let t15: R<1> = R([vaddq_u32(t9[0], x2[0])]);
		let t16: R<2>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t22[1]);
			}
			t16 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i8662c43f4e55a1aa(l, lid0, t4, t6, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		res = R([vbslq_u32(t4[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x1b as *const u8, t25, 80);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = if t33 { u32::MAX } else { 0 };
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			t27 = i2af5ae17bf97d19d(l, lid0, live, t26, x2);
		}
		let t34: R<1> = R([vmvnq_u32(t27[0])]);
		let t35: R<1> = R([vbicq_u32(live[0], t34[0])]);
		let mut t36: R<1> = t34;
		if any(&t35) {
			let t37 = ix_on(t35, t0);
			let t38 = ld_u64(x1b as *const u8, t37, 80);
			let t39: R<1>;
			let t40 = bits(&t35);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t43 = [0u32; 8];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
					t43[j] = t45 as u32;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				t39 = i04388703f7e34912(l, lid0, t35, t38, x2);
			}
			let t46 = splat(0i32 as u32);
			let t47: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t39[0]), vreinterpretq_s32_u32(t46[0]))]);
			t36 = R([vbslq_u32(t35[0], t47[0], t36[0])]);
		}
		let t48: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t49 = splat(4294967295u32);
			res = R([vbslq_u32(t48[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t48[0])]);
		}
		if any(&live) {
			let t50 = ix_on(live, t0);
			let t51 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t50, 80);
			let t52 = ix_on(live, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 80);
			let t54 = ix_on(live, t0);
			let t55 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t54, 80);
			let t56 = i8892372932e0ca6b(l, lid0, live, x0, t51, t53, x2, t55);
			let t57 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
			x4 = iec79562c089aacee(l, lid0, live, x3.as_mut_ptr() as *const u8, 0u32);
			let mut t58 = live;
			loop {
				let t59 = splat(4294967295u32);
				let t60: R<1> = R([vcneq_u32(x4[0], t59[0])]);
				t58 = R([vandq_u32(t58[0], t60[0])]);
				if !any(&t58) { break; }
				x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x6 = 0u32;
				let mut t61 = t58;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t62, 80);
					let t64 = splat(x6);
					let t65: R<1> = R([vcltq_u32(t64[0], t63[0])]);
					let t66: R<1> = R([vandq_u32(t65[0], x5[0])]);
					t61 = R([vandq_u32(t61[0], t66[0])]);
					if !any(&t61) { break; }
					let t67 = splat(x6);
					let t68 = i35defc4da4cbaf50(l, lid0, t61, (x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t67);
					let t69 = ix_on(t61, t0);
					let t70 = ld_u64(x1b as *const u8, t69, 80);
					let t71: R<2>;
					let t72 = bits(&t61);
					if t72.count_ones() <= 2 {
						let t73 = core::mem::transmute::<R<2>, [u32; 16]>(t70);
						let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t75 = [0u32; 16];
						let mut t76 = t72;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x6);
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[8 + j] = (t78 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 16], R<2>>(t75);
					} else {
						let t79 = splat(x6);
						t71 = ida10d64194e4ab8c(l, lid0, t61, t70, x2, t79);
					}
					let t80 = eq64(t68, t71);
					x5 = R([vbslq_u32(t61[0], t80[0], x5[0])]);
					let t81: R<1> = R([vandq_u32(t61[0], live[0])]);
					let t82 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t83: R<1> = R([vandq_u32(t58[0], x5[0])]);
				{
					res = R([vbslq_u32(t83[0], x4[0], res[0])]);
					live = R([vbicq_u32(live[0], t83[0])]);
				}
				let t84: R<1> = R([vandq_u32(t58[0], live[0])]);
				x4 = iec79562c089aacee(l, lid0, t84, x3.as_mut_ptr() as *const u8, 0u32);
				t58 = R([vandq_u32(t58[0], live[0])]);
			}
			if any(&live) {
				let t85 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t85[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `k0_relation`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22c0714e30222ab7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i37e09437ae8703eb(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t9[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t10 = splat(3u32);
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
			t9 = R([vandq_u32(t9[0], live[0])]);
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = R([vandq_u32(t9[0], t11[0])]);
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t15);
		} else {
			let t19: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
			let t20: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
			let t21 = cat_w(lo(t19), lo(t20));
			let t22 = splat64(x0b as usize as u64) + t21;
			let t23 = cat_w(lo(t22), hi(t22));
			t12 = i2e36442fbb214c05(l, lid0, live, t23, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ranged_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22e1dc45614ecf98(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 4u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(24u32);
	let t5: R<1> = R([vmulq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x3 = t3 + cat_w(t6, Z1);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i9b1c3f4b861184ea(l, lid0, live, x3, t8, 8u32);
	let t10: R<1> = R([t9[0]]);
	x4 = x3 + cat_w(t10, Z1);
	let t11 = addrs_w(x4, live);
	x5 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t12 = splat(4095u32);
	x6 = R([vandq_u32(x1[0], t12[0])]);
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<2>, [u32; 16]>(t22);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t23 = i2cab3e7538638aa3(l, lid0, t18, t22, x6);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t18[0], t23[r], res[r])));
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32: R<1> = R([vmulq_u32(t31[0], x5[0])]);
		let t33 = splat(64u32);
		let t34: R<1> = R([vmulq_u32(t32[0], t33[0])]);
		let t35: R<1> = R([t34[0]]);
		let t36 = x4 + cat_w(t35, Z1);
		let t37: R<2>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t36);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[8 + j] = (t44 >> 32) as u32;
			}
			t37 = core::mem::transmute::<[u32; 16], R<2>>(t41);
		} else {
			t37 = i2cab3e7538638aa3(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45: R<1> = R([vmulq_u32(t31[0], x5[0])]);
		let t46: R<1> = R([vaddq_u32(t45[0], t16[0])]);
		let t47: R<1> = R([vmulq_u32(t46[0], t33[0])]);
		let t48: R<1> = R([t47[0]]);
		let t49 = x4 + cat_w(t48, Z1);
		let t50: R<2>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = core::mem::transmute::<R<2>, [u32; 16]>(t49);
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t54 = [0u32; 16];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[8 + j] = (t57 >> 32) as u32;
			}
			t50 = core::mem::transmute::<[u32; 16], R<2>>(t54);
		} else {
			t50 = i2cab3e7538638aa3(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<1> = R([t60[0]]);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t63[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `pl_kf`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i230c7944570ccdf1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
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
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = if6753cef51633a2d(l, lid0, live, a0);
	x2_12 = if6753cef51633a2d(l, lid0, live, a1);
	x2_16 = if6753cef51633a2d(l, lid0, live, a2);
	x2_20 = if6753cef51633a2d(l, lid0, live, a3);
	x2_24 = if6753cef51633a2d(l, lid0, live, a4);
	x2_28 = if6753cef51633a2d(l, lid0, live, a5);
	x2_32 = if6753cef51633a2d(l, lid0, live, a6);
	x2_36 = if6753cef51633a2d(l, lid0, live, a7);
	x2_40 = if6753cef51633a2d(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `unheld_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i231eeb9f0ebb1d08(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z1; 3];
	let [mut x8, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = i8baf9fbbaf53e8ca(l, lid0, live, t0, t1, t2);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(x1);
		let t9 = splat(x5);
		x8 = if51983b66f5be3e4(l, lid0, live, t7, t8, t2, t9);
		let t10 = Z1;
		x9 = t10;
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x3);
				t13[j] = t15;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = idb16c44b2d552bb4(l, lid0, live, x3);
			t11 = splat(t16);
		}
		x10 = t11;
		let mut t17 = live;
		let mut t18 = Z1;
		loop {
			let t19: R<1> = R([vcltq_u32(x9[0], x10[0])]);
			t17 = R([vandq_u32(vbicq_u32(t17[0], t18[0]), t19[0])]);
			if !any(&t17) { break; }
			let t20: R<1> = R([vaddq_u32(x9[0], x10[0])]);
			x11 = R([vshlq_u32(t20[0], vdupq_n_s32(-1))]);
			let t21: R<2>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, t23[j], 0u32);
					let t27: u64 = t26 as u64;
					t24[j] = t27 as u32;
					t24[8 + j] = (t27 >> 32) as u32;
				}
				t21 = core::mem::transmute::<[u32; 16], R<2>>(t24);
			} else {
				let t28 = splat64(x3 as usize as u64);
				t21 = ida10d64194e4ab8c(l, lid0, t17, t28, x11, t10);
			}
			x12 = t21;
			let t29 = eq64(x12, x8);
			let t30: R<1> = R([vandq_u32(t17[0], t29[0])]);
			if any(&t30) {
				let t31: R<1>;
				let t32 = bits(&t30);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t34 = [0u32; 8];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x3, t33[j]);
						t34[j] = t36 as u32;
					}
					t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
				} else {
					let t37 = splat64(x3 as usize as u64);
					t31 = i1c16358baa90b734(l, lid0, t30, t37, x11);
				}
				let t38 = splat(0i32 as u32);
				let t39: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t31[0]), vreinterpretq_s32_u32(t38[0]))]);
				let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
				{
					res = R([vbslq_u32(t40[0], t10[0], res[0])]);
					live = R([vbicq_u32(live[0], t40[0])]);
				}
				let t41: R<1> = R([vbicq_u32(vandq_u32(t30[0], live[0]), t18[0])]);
				if any(&t41) {
					t18 = R([vorrq_u32(t18[0], t41[0])]);
				}
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t18[0])]);
			if any(&t42) {
				let t43 = lt64s(x12, x8);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				{
					let t45 = splat(1u32);
					let t46: R<1> = R([vaddq_u32(x11[0], t45[0])]);
					x9 = R([vbslq_u32(t44[0], t46[0], x9[0])]);
				}
				let t47: R<1> = R([vbicq_u32(t42[0], t43[0])]);
				{
					x10 = R([vbslq_u32(t47[0], x11[0], x10[0])]);
				}
			}
			t17 = R([vandq_u32(t17[0], live[0])]);
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t48 = splat64(arg0 as usize as u64);
					let t49 = splat(x1);
					let t50 = splat(x13);
					let t51 = if51983b66f5be3e4(l, lid0, live, t48, t49, t2, t50);
					let t52 = bits(&live);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t53[j], x13, ((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64);
						}
					} else {
						let t56 = splat64(x6 as usize as u64);
						let t57 = splat(x13);
						ieada0311f9031904(l, lid0, live, t56, x7, t57, t51);
					}
					let t58 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t59 = splat64(x6 as usize as u64);
				let t60 = splat((-1i32) as u32);
				i1795bd3a2d78c4bf(l, lid0, live, t59, x7, t60);
			}
			let t61 = splat(1u32);
			res = R([vbslq_u32(live[0], t61[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232915115eac4db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 40u32);
	let t1 = icf82ceb38bc2948b(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 4u32);
	x5 = i5a8e63d4f8652547(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = icf82ceb38bc2948b(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2359ab7ea0ed9f54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `k0_pass_stmts_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i236b7ef8c02afba6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z1; 4];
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
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = ib1eeaabb4e1a2d3f(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = i794954fa85863b28(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(44u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z1;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((436u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = R([vaddq_u32(x20[0], t19[0])]);
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = i6ff23ecfa78ca21a(l, lid0, arg0, x16, x17, x13);
	x23 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let mut t25: R<1> = t24;
		if any(&t24) {
			let t26: R<1>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = id9b4969f93a71fd3(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t26 = i7eaf2568c14935ad(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = R([vbslq_u32(t24[0], t26[0], t25[0])]);
		}
		x26 = t25;
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(x26[0])]);
		{
			let t33 = splat(1u32);
			t31 = R([vbslq_u32(x26[0], t33[0], t31[0])]);
		}
		{
			t31 = R([vbslq_u32(t32[0], t18[0], t31[0])]);
		}
		let t34 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<1>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i794954fa85863b28(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41 = i794954fa85863b28(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<1>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = ib1eeaabb4e1a2d3f(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				let t47 = ib1eeaabb4e1a2d3f(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(36u32);
			let t49: R<1> = R([vmulq_u32(t48[0], t42[0])]);
			let t50: R<1> = R([vaddq_u32(t36[0], t49[0])]);
			let t51: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t52 = splat(2u32);
			let t53: R<1> = R([vmulq_u32(t52[0], t51[0])]);
			let t54: R<1> = R([vaddq_u32(t53[0], t18[0])]);
			let t55 = splat(4u32);
			let t56: R<1> = R([vmulq_u32(t55[0], t54[0])]);
			let t57: R<1> = R([vaddq_u32(t50[0], t56[0])]);
			let t58 = splat(x13);
			let t59 = words1(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<1>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i794954fa85863b28(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
			} else {
				let t65 = i794954fa85863b28(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<1>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ib1eeaabb4e1a2d3f(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				let t71 = ib1eeaabb4e1a2d3f(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72: R<1> = R([vmulq_u32(t48[0], t66[0])]);
			let t73: R<1> = R([vaddq_u32(t60[0], t72[0])]);
			let t74: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t75: R<1> = R([vmulq_u32(t52[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(t75[0], t76[0])]);
			let t78: R<1> = R([vmulq_u32(t55[0], t77[0])]);
			let t79: R<1> = R([vaddq_u32(t73[0], t78[0])]);
			let t80 = words1(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = R([vaddq_u32(x20[0], x27_4[0])]);
		x24 = x24.wrapping_add(x10);
	}
}

/// `plan_lines_fold_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2376dcdc992f10f2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if (((arg2.wrapping_add(72usize) as *const u64).read_unaligned()) != (0u64)) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i3d7f4ce18a0168fa(l, lid0, live, t11, x10.wrapping_mul(1704u32).wrapping_add(336u32), 1704u32);
			return;
		}
		let t12 = i230c7944570ccdf1(l, lid0, live, arg0, arg2);
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		iae49cb09f5c75075(l, lid0, live, t12.as_ptr(), t13, t14, t15, x10);
	}
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i237ac2d8a1809d1a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i3689790c05109b74(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 16], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23c6c47a69bc744d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 5200];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z1; 5];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i1a47a14b5a70c5b7(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z1;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = id58c46b49e6c4cec(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = if706b010b66f0600(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = R([vaddq_u32(x21[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		t21 = R([vandq_u32(t21[0], t24[0])]);
		if !any(&t21) { break; }
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t25 = id58c46b49e6c4cec(l, lid0, t21, x16, x22);
		}
		let t31 = if706b010b66f0600(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32: R<1> = R([vaddq_u32(x21[0], t31[0])]);
		x21 = R([vbslq_u32(t21[0], t32[0], x21[0])]);
		let t33: R<1> = R([vandq_u32(t21[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = i5e3ec8b09dba24e5(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		if any(&t43) {
			let t46: R<2>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = core::mem::transmute::<[u32; 16], R<2>>(t48);
			} else {
				t46 = id58c46b49e6c4cec(l, lid0, t43, x16, x26);
			}
			let t52 = if706b010b66f0600(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = R([vbslq_u32(t43[0], t52[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		x27 = t44;
		let t53 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		if any(&t55) {
			let t56: R<2>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
			} else {
				t56 = id58c46b49e6c4cec(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63: R<1> = R([vaddq_u32(t62[0], x24[0])]);
			let t64: R<1> = R([vaddq_u32(t63[0], x28_0[0])]);
			let t65 = if706b010b66f0600(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `enc_field_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23cab893f6e9a37b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_n_u32::<6>(x3[0])]);
	let t1: R<1> = R([vshrq_n_u32::<26>(x3[0])]);
	x4 = cat_w(t0, t1);
	let t2 = x4 + splat64(64u64);
	let t3 = ge64(x0, t2);
	let t4: R<1> = R([x1[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	let t6 = ge64(x4, t5);
	let t7: R<1> = R([vorrq_u32(t3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t8[0], t9[r], res[r])));
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ge64(x0, x4);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = x0 - x4;
			let t15: R<1> = R([t14[0]]);
			let t16: R<1> = R([t15[0]]);
			let t17 = shlv64(x2, t16);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], t11[r])));
		}
		{
			let t18 = x4 - x0;
			let t19: R<1> = R([t18[0]]);
			let t20: R<1> = R([t19[0]]);
			let t21 = shrv64(x2, t20);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t21[r], t11[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_t_mask`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d466352d98c3fc(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23de7ee9987d4a24(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t0, 80);
	let t2: R<1> = R([vceqzq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = ix_on(live, x0i);
		let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 80);
		x2 = R([vsubq_u32(x1[0], t6[0])]);
		let t7 = ix_on(live, x0i);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = i2af5ae17bf97d19d(l, lid0, live, t8, x2);
		}
		let t16: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t17: R<1> = t9;
		if any(&t16) {
			let t18 = ix_on(t16, x0i);
			let t19 = ld_u64(x0b as *const u8, t18, 80);
			let t20: R<1>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t24 = [0u32; 8];
				let mut t25 = t21;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
					t24[j] = t26 as u32;
				}
				t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t20 = i04388703f7e34912(l, lid0, t16, t19, x2);
			}
			let t27 = splat(0i32 as u32);
			let t28: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t20[0]), vreinterpretq_s32_u32(t27[0]))]);
			t17 = R([vbslq_u32(t16[0], t28[0], t17[0])]);
		}
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_span`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23ee88446a617d1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6 = [[0u8; 200]; 8];
	let [mut x5, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	x5 = Z1;
	let t0 = i0bb36eb2c6e11139(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x7 = ie47044fa25510567(l, lid0, live, x6.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x7[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(4u32);
		x8 = ie26c776c012e6ba3(l, lid0, t2, t5, t6, x7, t7);
		let t8 = splat(2u32);
		let t9 = ie26c776c012e6ba3(l, lid0, t2, t5, t6, x7, t8);
		let t10 = eq64(t9, x3);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		let mut t12: R<1> = t10;
		if any(&t11) {
			let t13 = splat(3u32);
			let t14 = ie26c776c012e6ba3(l, lid0, t11, t5, t6, x7, t13);
			let t15 = eq64(t14, x4);
			t12 = R([vbslq_u32(t11[0], t15[0], t12[0])]);
		}
		let t16 = ge64s(x8, splat64(0i64 as u64));
		let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
		let t18: R<1> = R([x8[0]]);
		let t19 = splat(1u32);
		let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
		let t21: R<1> = R([vcgtq_u32(t20[0], x5[0])]);
		let t22: R<1> = R([vandq_u32(t17[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(t2[0], t22[0])]);
		{
			let t24: R<1> = R([x8[0]]);
			let t25: R<1> = R([vaddq_u32(t24[0], t19[0])]);
			x5 = R([vbslq_u32(t23[0], t25[0], x5[0])]);
		}
		let t26: R<1> = R([vandq_u32(t2[0], live[0])]);
		x7 = ie47044fa25510567(l, lid0, t26, x6.as_mut_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23fa898e87babca6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i063dfadfd87d1465(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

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

/// `phase_ixmarks`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2524d194fb31d5c1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z1; 8];
	let mut x9 = Z2;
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
		let t12 = i72ab192a562ec65d(l, lid0, live, x0, x2b, x2i, x5);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
			let t19: R<1> = R([t18[0]]);
			let t20 = t16 + cat_w(t19, Z1);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26: R<1> = R([vmulq_u32(t25[0], x8[0])]);
			let t27: R<1> = R([vaddq_u32(t24[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t22 + cat_w(t28, Z1);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31: R<1> = R([vaddq_u32(x7[0], t30[0])]);
			let t32 = splat64(x0 as usize as u64);
			let t33 = i9b1c3f4b861184ea(l, lid0, live, t32, t31, 4u32);
			let t34: R<1> = R([x9[0]]);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 312);
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(t36[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t34[0], t38[0])]);
			let t40 = splat(4u32);
			let t41: R<1> = R([vmulq_u32(t40[0], t39[0])]);
			let t42: R<1> = R([vaddq_u32(t33[0], t41[0])]);
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<1> = R([t44[0]]);
			let t46 = splat(!1u32);
			x11 = R([vandq_u32(t45[0], t46[0])]);
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z1;
			loop {
				let t49: R<1> = R([vcgtq_u32(x12[0], x10[0])]);
				let t50: R<1> = R([vaddq_u32(x12[0], t25[0])]);
				let t51: R<1> = R([vcgtq_u32(t50[0], x6[0])]);
				let t52: R<1> = R([vandq_u32(t49[0], t51[0])]);
				t47 = R([vandq_u32(vbicq_u32(t47[0], t48[0]), t52[0])]);
				if !any(&t47) { break; }
				let mut t53 = Z1;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 312);
				let t58: R<1> = R([vmulq_u32(x5[0], t57[0])]);
				let t59: R<1> = R([vaddq_u32(t58[0], x12[0])]);
				let t60: R<1> = R([vsubq_u32(t59[0], t37[0])]);
				let t61: R<1> = R([vmulq_u32(t40[0], t60[0])]);
				let t62: R<1> = R([vaddq_u32(x3[0], t61[0])]);
				let t63: R<1> = R([t62[0]]);
				let t64 = t55 + cat_w(t63, Z1);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69: R<1> = R([vmulq_u32(t25[0], x13[0])]);
				let t70: R<1> = R([vaddq_u32(t68[0], t69[0])]);
				let t71: R<1> = R([t70[0]]);
				let t72 = t66 + cat_w(t71, Z1);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<1> = R([t74[0]]);
				let t76 = splat(!1u32);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				let t78: R<1> = R([vcneq_u32(t77[0], x11[0])]);
				let t79: R<1> = R([vandq_u32(t47[0], t78[0])]);
				if any(&t79) {
					t53 = R([vorrq_u32(t53[0], t79[0])]);
				}
				let t80: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t47[0], live[0]), t48[0]), t53[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 312);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t83x.as_mut_ptr().add(8 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(8 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<1> = R([vld1q_u32(t83x.as_ptr().add(0))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 312);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t87x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(8 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<1> = R([vld1q_u32(t87x.as_ptr().add(0))]);
					let t89: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
					let t90: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
					let t95: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
					let t99: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<1> = R([vshlq_n_u32::<2>(x5[0])]);
					let t104: R<1> = R([vshrq_n_u32::<30>(x5[0])]);
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = i0fd1a57ed6a9ea7e(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109: R<1> = R([vandq_u32(t80[0], t108[0])]);
					if any(&t109) {
						let t110 = splat(48u32);
						let t111: R<1> = R([vaddq_u32(x7[0], t110[0])]);
						let t112: R<1>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 8]>(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = core::mem::transmute::<[u32; 8], R<1>>(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i9b1c3f4b861184ea(l, lid0, t109, t118, t111, 4u32);
						}
						let t119: R<1> = R([vmulq_u32(t40[0], x6[0])]);
						let t120: R<1> = R([vaddq_u32(t112[0], t119[0])]);
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123: R<1> = R([vorrq_u32(t122[0], t37[0])]);
						let t124 = words1(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = R([vorrq_u32(t48[0], t80[0])]);
				}
				let t125: R<1> = R([vbicq_u32(vandq_u32(t47[0], live[0]), t48[0])]);
				let t126 = x12;
				x12 = R([vaddq_u32(x12[0], t125[0])]);
			}
		}
	}
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i252624852e633b37(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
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
					let t86 = i65cc6459e811a284(l, lid0, t78, x0b, x0i, t79);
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


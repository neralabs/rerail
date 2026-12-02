//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_ixmarks`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id40f3938f6666319(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(212usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
    let a4: u32 = (x2.wrapping_add(208usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0).unwrap_or(0);
	x6 = x4.checked_rem(a0).unwrap_or(0);
	x7 = i5636de7399881a06(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = i46309ce9bbe91818(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	x9 = (a1.wrapping_add((a2.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u64).read_unaligned();
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	x10 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul((x9 as u32) & a3.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
	x11 = (x9.wrapping_shr(32u64 as u32) as u32) & (!1u32);
	x12 = x6;
	't2: loop {
		let mut t3: bool = x12 > x10;
		if t3 {
			t3 = x12.wrapping_add(8u32) > x6;
		}
		if !t3 { break; }
		't4: {
			x13 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a0).wrapping_add(x12).wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned();
			if ((((((((a1.wrapping_add((((a2).wrapping_add((8u32).wrapping_mul(x13))) as u64) as usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32)) & (!(1u32)))) != (x11)) {
				break 't4;
			}
			let t5: u32 = (x2.wrapping_add(8usize).wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t6 = ibd3faaeea963d9a4(l, lid0, splat(u32::MAX), x0, a4, x13.checked_rem(a0).unwrap_or(0), x8.checked_rem(a0).unwrap_or(0), x2.wrapping_add(48usize).wrapping_add((x5 as u64).wrapping_mul(32u64) as usize), t5);
			if any(&t6) {
				let t7: R<1>;
				let t8 = bits(&t6);
				if t8.count_ones() <= 2 {
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(48u32), 4u32);
						t9[j] = t11;
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
				} else {
					let t12 = idbd574e8f70b9cd0(l, lid0, t6, x0, x7.wrapping_add(48u32), 4u32);
					t7 = splat(t12);
				}
				let t13 = splat(4u32.wrapping_mul(x6));
				let t14: R<1> = R([vaddq_u32(t7[0], t13[0])]);
				let t15 = ix_on(t6, t14);
				let t16 = ld_u32(x0 as *const u8, t15, 1);
				let t17 = splat(1u32);
				let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
				let t19 = words1(t14);
				stj_u32(t6, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
			}
			break 't2;
		}
		let t20 = x12;
		x12 = x12.wrapping_sub(1u32);
	}
}

/// `consolidate_seal_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id41f28e28c819cc4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = ie8e9c04db039ddb3(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8e9c04db039ddb3(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id427c868e3ca71e2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i6376ff2a2d72a460(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ia7e9b29f6274bd94(l, lid0, live, t1, t0);
	res = i25b5b1defda0f836(l, lid0, live, t2.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `k0_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4852f5a57736384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = ifaeaa7447b81b56f(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e36aed394043d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	loop {
		let t4: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
		if !any(&t5) { break; }
		let t6: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t6[0], vdupq_n_s32(-1))]);
		let t7: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12: R<1> = R([vcltq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = R([vaddq_u32(x6[0], t14[0])]);
		} else {
			x5 = x6;
		}
	}
	let t15: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t16: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t17: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21: R<1> = R([vceqq_u32(t20[0], x1[0])]);
	let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
	let mut t23 = Z2;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t27: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t29[r], t23[r])));
	}
	{
		let t30 = splat64(0u64);
		t23 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t30[r], t23[r])));
	}
	res = t23;
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id54357cdfcf8d192(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = if247f00e12432f3f(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5600cd83245ccad(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8acf57bc1134448a(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `parts_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58c46b49e6c4cec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t5 = (8u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5fca817e27ac488(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = ibec2856a1e328437(l, lid0, live, x0, x1, 40u32);
	let t1: R<1> = R([vmulq_u32(x3[0], t0[0])]);
	let t2 = ib498fee022009f6d(l, lid0, live, x0, x1, 0u32);
	x4 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ibec2856a1e328437(l, lid0, live, x0, x1, 4u32);
	let t4: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	let t6 = splat(1024u32);
	x5 = idac1e0f63776b4cc(l, lid0, live, t5, t6);
	let t7 = ib498fee022009f6d(l, lid0, live, x0, x1, x2);
	let t8: R<1> = R([vmulq_u32(x5[0], t7[0])]);
	res = R([vaddq_u32(x4[0], t8[0])]);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id60255e2188474b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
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
		let t14 = i40fa696889852631(l, lid0, t13, x2, &mut x6, &mut x7);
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
			let t32: R<1> = R([vandq_u32(t19[0], t31[0])]);
			{
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t32[0], t33[0], res[0])]);
				live = R([vbicq_u32(live[0], t32[0])]);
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
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_index_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6889acb74cad66e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x5: [R<1>; 4] = [Z1; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = iedeb92724043aa38(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = R([vbslq_u32(live[0], t2[0], x5[t1][0])]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i80d297bd6c8e7a1c(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t5[0], t6[0])]);
	loop {
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], x7[0])]);
		let t9 = splat(x3);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = R([vandq_u32(t17[0], t18[0])]);
	}
	let t19 = splat(4u32);
	let t20: R<1> = R([vmulq_u32(t19[0], x7[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(t21[0], t20[0])]);
	let t23 = splat(x1);
	let t24 = words1(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `sk_ranks_made`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id69a61805849c379(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = i2f6b5b8a9d68cfaf(l, lid0, live, x0, x1);
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(t0);
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `merge_count_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a1bf566b892d03(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8d374ed90ec60160(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, live, t1, x6_36);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `house_places`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6cb6480bc2e3961(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg0: *const u8, x2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = t0.wrapping_add((x2 as *const u64).read_unaligned() as usize);
	return res;
}

/// `clif_f16_size`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7315d13f6bff8b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = ib6bcd47123af6601(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id751f9dbcc1f8373(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i5d05aeab48c00782(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t10[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t11 = splat(4u32);
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
			t10 = R([vandq_u32(t10[0], live[0])]);
			if any(&t10) {
				let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t10 = R([vandq_u32(t10[0], t12[0])]);
			}
			if !any(&t10) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = Z1;
		x6 = t14;
		let t15: R<1>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i4340704f39043bdc(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t15 = i2089b3824962714d(l, lid0, live, x4, x2);
		}
		x7 = t15;
		let mut t22 = live;
		loop {
			let t23: R<1> = R([vcneq_u32(x7[0], t13[0])]);
			t22 = R([vandq_u32(t22[0], t23[0])]);
			if !any(&t22) { break; }
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = iafd2418960552b15(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = idbde928f9b9e775c(l, lid0, t22, x4, x7);
			}
			let t31 = splat(26u32);
			let t32: R<1> = R([vceqq_u32(t24[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t22[0], t32[0])]);
			{
				let t34: R<1> = R([vceqq_u32(x6[0], t14[0])]);
				let mut t35 = Z1;
				let t36: R<1> = R([vandq_u32(t33[0], t34[0])]);
				let t37: R<1> = R([vbicq_u32(t33[0], t34[0])]);
				{
					t35 = R([vbslq_u32(t36[0], x7[0], t35[0])]);
				}
				{
					t35 = R([vbslq_u32(t37[0], x5[0], t35[0])]);
				}
				x5 = R([vbslq_u32(t33[0], t35[0], x5[0])]);
				let t38 = x6;
				x6 = R([vsubq_u32(x6[0], t33[0])]);
			}
			let t39: R<1> = R([vandq_u32(t22[0], live[0])]);
			let t40: R<1>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t45 = [0u32; 8];
				let mut t46 = t41;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i8ebc453f0db6e1bb(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j]);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
				}
				t40 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				t40 = i3ebe48fc856acef7(l, lid0, t39, x4, x2, x7);
			}
			x7 = t40;
		}
		let t48 = splat(1u32);
		let t49: R<1> = R([vcneq_u32(x6[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
		if any(&t50) {
			let mut t51 = t50;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t51[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t52 = splat(5u32);
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
				t51 = R([vandq_u32(t51[0], live[0])]);
				if any(&t51) {
					let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t51 = R([vandq_u32(t51[0], t53[0])]);
				}
				if !any(&t51) { break; }
			}
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t58 = [0u32; 8];
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = iaae5ffe804bb2e46(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 29u32);
					t58[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t58);
			} else {
				t54 = i2f77d4d6f25d474c(l, lid0, live, x4, x5, 29u32);
			}
			let t61: R<1> = R([vcneq_u32(t54[0], t13[0])]);
			let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
			if any(&t62) {
				let mut t63 = t62;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t63[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t64 = splat(6u32);
					res = R([vbslq_u32(t63[0], t64[0], res[0])]);
					live = R([vbicq_u32(live[0], t63[0])]);
					t63 = R([vandq_u32(t63[0], live[0])]);
					if any(&t63) {
						let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t63 = R([vandq_u32(t63[0], t65[0])]);
					}
					if !any(&t63) { break; }
				}
			}
			if any(&live) {
				let t66: R<1>;
				let t67 = bits(&live);
				if t67.count_ones() <= 2 {
					let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t70 = [0u32; 8];
					let mut t71 = t67;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = iaae5ffe804bb2e46(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], 28u32);
						t70[j] = vgetq_lane_u32::<0>(t72[0]);
					}
					t66 = core::mem::transmute::<[u32; 8], R<1>>(t70);
				} else {
					t66 = i2f77d4d6f25d474c(l, lid0, live, x4, x2, 28u32);
				}
				let t73: R<1> = R([vcneq_u32(t66[0], t13[0])]);
				let t74: R<1> = R([vandq_u32(live[0], t73[0])]);
				if any(&t74) {
					let mut t75 = t74;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t75[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t76 = splat(7u32);
						res = R([vbslq_u32(t75[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t75[0])]);
						t75 = R([vandq_u32(t75[0], live[0])]);
						if any(&t75) {
							let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t75 = R([vandq_u32(t75[0], t77[0])]);
						}
						if !any(&t75) { break; }
					}
				}
				if any(&live) {
					let mut t78 = live;
					loop {
						x9 = ic0a94249de06d7e8(l, lid0, t78, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t79: R<1> = R([vcneq_u32(x9[0], t13[0])]);
						let t80: R<1> = R([vandq_u32(t78[0], t79[0])]);
						{
							res = R([vbslq_u32(t80[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t80[0])]);
						}
						t78 = R([vandq_u32(t78[0], live[0])]);
						if any(&t78) {
							let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t78 = R([vandq_u32(t78[0], t81[0])]);
						}
						if !any(&t78) { break; }
					}
					if any(&live) {
						let t82 = ix_on(live, t0);
						let t83 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t82, 200);
						let t84 = cat_w(lo(x2), Z1);
						let t85 = splat64(0i64 as u64);
						i92e0c9e468d6c446(l, lid0, live, x1b, x1i, 0u32, t83, t84, x8, 0i64, t85, t85);
						let t86: R<1>;
						let t87 = bits(&live);
						if t87.count_ones() <= 2 {
							let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
							let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
							let mut t90 = [0u32; 8];
							let mut t91 = t87;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = iaae5ffe804bb2e46(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], 30u32);
								t90[j] = vgetq_lane_u32::<0>(t92[0]);
							}
							t86 = core::mem::transmute::<[u32; 8], R<1>>(t90);
						} else {
							t86 = i2f77d4d6f25d474c(l, lid0, live, x4, x5, 30u32);
						}
						x10 = t86;
						let t93: R<1> = R([vcneq_u32(x10[0], t13[0])]);
						let t94: R<1> = R([vandq_u32(live[0], t93[0])]);
						if any(&t94) {
							let mut t95 = t94;
							loop {
								let t96 = splat((-1i32) as u32);
								x11 = i6582874b5c81b09b(l, lid0, t95, x0b, x0i, x1b, x1i, x2, t96, x10, &mut (*x3));
								let t97: R<1> = R([vcneq_u32(x11[0], t13[0])]);
								let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
								{
									res = R([vbslq_u32(t98[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t98[0])]);
								}
								t95 = R([vandq_u32(t95[0], live[0])]);
								if any(&t95) {
									let t99 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t95 = R([vandq_u32(t95[0], t99[0])]);
								}
								if !any(&t95) { break; }
							}
						}
						if any(&live) {
							let t100: R<1>;
							let t101 = bits(&live);
							if t101.count_ones() <= 2 {
								let t102 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
								let mut t104 = [0u32; 8];
								let mut t105 = t101;
								while t105 != 0 {
									let j = t105.trailing_zeros() as usize;
									t105 &= t105 - 1;
									let t106 = iaae5ffe804bb2e46(l, lid0, splat(u32::MAX), ((t102[8 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t103[j], 27u32);
									t104[j] = vgetq_lane_u32::<0>(t106[0]);
								}
								t100 = core::mem::transmute::<[u32; 8], R<1>>(t104);
							} else {
								t100 = i2f77d4d6f25d474c(l, lid0, live, x4, x2, 27u32);
							}
							x12 = t100;
							let t107: R<1> = R([vceqq_u32(x12[0], t13[0])]);
							let t108: R<1> = R([vandq_u32(live[0], t107[0])]);
							{
								res = R([vbslq_u32(t108[0], t13[0], res[0])]);
								live = R([vbicq_u32(live[0], t108[0])]);
							}
							if any(&live) {
								let t109: R<1>;
								let t110 = bits(&live);
								if t110.count_ones() <= 2 {
									let t111 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
									let t112 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
									let mut t113 = [0u32; 8];
									let mut t114 = t110;
									while t114 != 0 {
										let j = t114.trailing_zeros() as usize;
										t114 &= t114 - 1;
										let t115 = i2b2f8c7926160f8b(l, lid0, splat(u32::MAX), ((t111[8 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j]);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = core::mem::transmute::<[u32; 8], R<1>>(t113);
								} else {
									t109 = i5d05aeab48c00782(l, lid0, live, x4, x12);
								}
								let t116 = splat(23u32);
								let t117: R<1> = R([vcneq_u32(t109[0], t116[0])]);
								let t118: R<1> = R([vandq_u32(live[0], t117[0])]);
								if any(&t118) {
									let mut t119 = t118;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t119[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t120 = splat(8u32);
										res = R([vbslq_u32(t119[0], t120[0], res[0])]);
										live = R([vbicq_u32(live[0], t119[0])]);
										t119 = R([vandq_u32(t119[0], live[0])]);
										if any(&t119) {
											let t121 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t119 = R([vandq_u32(t119[0], t121[0])]);
										}
										if !any(&t119) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									let t122: R<1>;
									let t123 = bits(&live);
									if t123.count_ones() <= 2 {
										let t124 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
										let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
										let mut t126 = [0u32; 8];
										let mut t127 = t123;
										while t127 != 0 {
											let j = t127.trailing_zeros() as usize;
											t127 &= t127 - 1;
											let t128 = i4340704f39043bdc(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j]);
											t126[j] = vgetq_lane_u32::<0>(t128[0]);
										}
										t122 = core::mem::transmute::<[u32; 8], R<1>>(t126);
									} else {
										t122 = i2089b3824962714d(l, lid0, live, x4, x12);
									}
									x14 = t122;
									let mut t129 = live;
									loop {
										let t130: R<1> = R([vcneq_u32(x14[0], t13[0])]);
										t129 = R([vandq_u32(t129[0], t130[0])]);
										if !any(&t129) { break; }
										let mut t131 = Z1;
										let t132: R<1>;
										let t133 = bits(&t129);
										if t133.count_ones() <= 2 {
											let t134 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
											let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
											let mut t136 = [0u32; 8];
											let mut t137 = t133;
											while t137 != 0 {
												let j = t137.trailing_zeros() as usize;
												t137 &= t137 - 1;
												let t138 = i158451c689b16b66(l, lid0, splat(u32::MAX), ((t134[8 + j] as u64) << 32 | t134[j] as u64) as usize as *const u8, t135[j]);
												t136[j] = vgetq_lane_u32::<0>(t138[0]);
											}
											t132 = core::mem::transmute::<[u32; 8], R<1>>(t136);
										} else {
											t132 = ib7b113c1d8f6cff5(l, lid0, t129, x4, x14);
										}
										let t139: R<1> = R([vmvnq_u32(t132[0])]);
										let t140: R<1> = R([vandq_u32(t129[0], t139[0])]);
										if any(&t140) {
											t131 = R([vorrq_u32(t131[0], t140[0])]);
										}
										let t141: R<1> = R([vbicq_u32(vandq_u32(t129[0], live[0]), t131[0])]);
										if any(&t141) {
											let t142: R<1>;
											let t143 = bits(&t141);
											if t143.count_ones() <= 2 {
												let t144 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
												let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
												let mut t146 = [0u32; 8];
												let mut t147 = t143;
												while t147 != 0 {
													let j = t147.trailing_zeros() as usize;
													t147 &= t147 - 1;
													let t148 = i2b2f8c7926160f8b(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
													t146[j] = vgetq_lane_u32::<0>(t148[0]);
												}
												t142 = core::mem::transmute::<[u32; 8], R<1>>(t146);
											} else {
												t142 = i5d05aeab48c00782(l, lid0, t141, x4, x14);
											}
											x15 = t142;
											let t149 = splat(25u32);
											let t150: R<1> = R([vceqq_u32(x15[0], t149[0])]);
											let t151: R<1> = R([vandq_u32(t141[0], t150[0])]);
											if any(&t151) {
												let mut t152 = t151;
												loop {
													let t153 = ix_on(t152, t0);
													let t154 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t153, 200);
													x16 = ib00fd995c7c93b81(l, lid0, t152, x0b, x0i, x1b, x1i, x2, x13, t154, x14, &mut (*x3));
													let t155: R<1> = R([vcneq_u32(x16[0], t13[0])]);
													let t156: R<1> = R([vandq_u32(t152[0], t155[0])]);
													{
														res = R([vbslq_u32(t156[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t156[0])]);
													}
													t152 = R([vandq_u32(t152[0], live[0])]);
													if any(&t152) {
														let t157 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t152 = R([vandq_u32(t152[0], t157[0])]);
													}
													if !any(&t152) { break; }
												}
											}
											let t158: R<1> = R([vbicq_u32(t141[0], t150[0])]);
											if any(&t158) {
												let t159 = splat(26u32);
												let t160: R<1> = R([vceqq_u32(x15[0], t159[0])]);
												let t161: R<1> = R([vandq_u32(t158[0], t160[0])]);
												if any(&t161) {
													let t162: R<1>;
													let t163 = bits(&t161);
													if t163.count_ones() <= 2 {
														let t164 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
														let t165 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
														let mut t166 = [0u32; 8];
														let mut t167 = t163;
														while t167 != 0 {
															let j = t167.trailing_zeros() as usize;
															t167 &= t167 - 1;
															let t168 = iaae5ffe804bb2e46(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j], 33u32);
															t166[j] = vgetq_lane_u32::<0>(t168[0]);
														}
														t162 = core::mem::transmute::<[u32; 8], R<1>>(t166);
													} else {
														t162 = i2f77d4d6f25d474c(l, lid0, t161, x4, x14, 33u32);
													}
													x17 = t162;
													let t169: R<1> = R([vceqq_u32(x17[0], t13[0])]);
													let t170: R<1> = R([vandq_u32(t161[0], t169[0])]);
													if any(&t170) {
														let mut t171 = t170;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t171[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t172 = splat(9u32);
															res = R([vbslq_u32(t171[0], t172[0], res[0])]);
															live = R([vbicq_u32(live[0], t171[0])]);
															t171 = R([vandq_u32(t171[0], live[0])]);
															if any(&t171) {
																let t173 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t171 = R([vandq_u32(t171[0], t173[0])]);
															}
															if !any(&t171) { break; }
														}
													}
													let t174: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t131[0])]);
													if any(&t174) {
														let t175: R<1>;
														let t176 = bits(&t174);
														if t176.count_ones() <= 2 {
															let t177 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
															let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
															let mut t179 = [0u32; 8];
															let mut t180 = t176;
															while t180 != 0 {
																let j = t180.trailing_zeros() as usize;
																t180 &= t180 - 1;
																let t181 = i2b2f8c7926160f8b(l, lid0, splat(u32::MAX), ((t177[8 + j] as u64) << 32 | t177[j] as u64) as usize as *const u8, t178[j]);
																t179[j] = vgetq_lane_u32::<0>(t181[0]);
															}
															t175 = core::mem::transmute::<[u32; 8], R<1>>(t179);
														} else {
															t175 = i5d05aeab48c00782(l, lid0, t174, x4, x17);
														}
														let t182: R<1> = R([vcneq_u32(t175[0], t149[0])]);
														let t183: R<1> = R([vandq_u32(t174[0], t182[0])]);
														if any(&t183) {
															let mut t184 = t183;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t184[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t185 = splat(10u32);
																res = R([vbslq_u32(t184[0], t185[0], res[0])]);
																live = R([vbicq_u32(live[0], t184[0])]);
																t184 = R([vandq_u32(t184[0], live[0])]);
																if any(&t184) {
																	let t186 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t184 = R([vandq_u32(t184[0], t186[0])]);
																}
																if !any(&t184) { break; }
															}
														}
														let t187: R<1> = R([vbicq_u32(vandq_u32(t174[0], live[0]), t131[0])]);
														if any(&t187) {
															let mut t188 = t187;
															loop {
																let t189 = ix_on(t188, t0);
																let t190 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t189, 200);
																x18 = ib00fd995c7c93b81(l, lid0, t188, x0b, x0i, x1b, x1i, x2, x13, t190, x17, &mut (*x3));
																let t191: R<1> = R([vcneq_u32(x18[0], t13[0])]);
																let t192: R<1> = R([vandq_u32(t188[0], t191[0])]);
																{
																	res = R([vbslq_u32(t192[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t192[0])]);
																}
																t188 = R([vandq_u32(t188[0], live[0])]);
																if any(&t188) {
																	let t193 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t188 = R([vandq_u32(t188[0], t193[0])]);
																}
																if !any(&t188) { break; }
															}
														}
													}
												}
												let t194: R<1> = R([vbicq_u32(t158[0], t160[0])]);
												if any(&t194) {
													let t195 = splat(27u32);
													let t196: R<1> = R([vceqq_u32(x15[0], t195[0])]);
													let t197: R<1> = R([vandq_u32(t194[0], t196[0])]);
													if any(&t197) {
														let t198: R<1>;
														let t199 = bits(&t197);
														if t199.count_ones() <= 2 {
															let t200 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
															let t201 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
															let mut t202 = [0u32; 8];
															let mut t203 = t199;
															while t203 != 0 {
																let j = t203.trailing_zeros() as usize;
																t203 &= t203 - 1;
																let t204 = iaae5ffe804bb2e46(l, lid0, splat(u32::MAX), ((t200[8 + j] as u64) << 32 | t200[j] as u64) as usize as *const u8, t201[j], 35u32);
																t202[j] = vgetq_lane_u32::<0>(t204[0]);
															}
															t198 = core::mem::transmute::<[u32; 8], R<1>>(t202);
														} else {
															t198 = i2f77d4d6f25d474c(l, lid0, t197, x4, x14, 35u32);
														}
														x19 = t198;
														let t205: R<1> = R([vceqq_u32(x19[0], t13[0])]);
														let t206: R<1> = R([vandq_u32(t197[0], t205[0])]);
														if any(&t206) {
															let mut t207 = t206;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t207[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t208 = splat(11u32);
																res = R([vbslq_u32(t207[0], t208[0], res[0])]);
																live = R([vbicq_u32(live[0], t207[0])]);
																t207 = R([vandq_u32(t207[0], live[0])]);
																if any(&t207) {
																	let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t207 = R([vandq_u32(t207[0], t209[0])]);
																}
																if !any(&t207) { break; }
															}
														}
														let t210: R<1> = R([vbicq_u32(vandq_u32(t197[0], live[0]), t131[0])]);
														if any(&t210) {
															let t211 = ix_on(t210, t0);
															let t212 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t211, 200);
															let t213 = sx64(x13);
															let t214 = ix_on(t210, t0);
															let t215 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t214, 200);
															let t216: R<2>;
															let t217 = bits(&t210);
															if t217.count_ones() <= 2 {
																let t218 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
																let mut t219 = [0u32; 16];
																let mut t220 = t217;
																while t220 != 0 {
																	let j = t220.trailing_zeros() as usize;
																	t220 &= t220 - 1;
																	let t221 = i01c0be4ab55ad97d(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t218[j]);
																	let t222: u64 = t221 as u64;
																	t219[j] = t222 as u32;
																	t219[8 + j] = (t222 >> 32) as u32;
																}
																t216 = core::mem::transmute::<[u32; 16], R<2>>(t219);
															} else {
																t216 = i2a12c2a15bb67c8c(l, lid0, t210, x0b, x0i, x19);
															}
															let t223 = cat_w(lo(x2), Z1);
															i92e0c9e468d6c446(l, lid0, t210, x1b, x1i, 1u32, t212, t223, t213, (-1i32) as i64, t215, t216);
															x20 = 0u32;
															let mut t224 = t210;
															loop {
																let t225 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t224 = R([vandq_u32(t224[0], t225[0])]);
																if !any(&t224) { break; }
																let t226: u32;
																if ((x20) == (0u32)) {
																	t226 = 34u32;
																} else {
																	t226 = 36u32;
																}
																let t227: R<1>;
																let t228 = bits(&t224);
																if t228.count_ones() <= 2 {
																	let t229 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																	let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
																	let mut t231 = [0u32; 8];
																	let mut t232 = t228;
																	while t232 != 0 {
																		let j = t232.trailing_zeros() as usize;
																		t232 &= t232 - 1;
																		let t233 = iaae5ffe804bb2e46(l, lid0, splat(u32::MAX), ((t229[8 + j] as u64) << 32 | t229[j] as u64) as usize as *const u8, t230[j], t226);
																		t231[j] = vgetq_lane_u32::<0>(t233[0]);
																	}
																	t227 = core::mem::transmute::<[u32; 8], R<1>>(t231);
																} else {
																	t227 = i2f77d4d6f25d474c(l, lid0, t224, x4, x14, t226);
																}
																x21 = t227;
																let t234: R<1> = R([vceqq_u32(x21[0], t13[0])]);
																let t235: R<1> = R([vandq_u32(t224[0], t234[0])]);
																if any(&t235) {
																	let mut t236 = t235;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t236[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t237 = splat(12u32);
																		res = R([vbslq_u32(t236[0], t237[0], res[0])]);
																		live = R([vbicq_u32(live[0], t236[0])]);
																		t236 = R([vandq_u32(t236[0], live[0])]);
																		if any(&t236) {
																			let t238 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t236 = R([vandq_u32(t236[0], t238[0])]);
																		}
																		if !any(&t236) { break; }
																	}
																}
																let t239: R<1> = R([vandq_u32(t224[0], live[0])]);
																if any(&t239) {
																	let t240 = ix_on(t239, t0);
																	let t241 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t240, 200);
																	let t242 = sx64(x13);
																	let t243 = cat_w(lo(x2), Z1);
																	let t244 = splat64((x20 as i64) as u64);
																	let t245 = cat_w(lo(x21), Z1);
																	i92e0c9e468d6c446(l, lid0, t239, x1b, x1i, 2u32, t241, t243, t242, (-1i32) as i64, t244, t245);
																	let mut t246 = t239;
																	loop {
																		x22 = id3f5c633f9817943(l, lid0, t246, x0b, x0i, x1b, x1i, x21, &mut (*x3));
																		let t247: R<1> = R([vcneq_u32(x22[0], t13[0])]);
																		let t248: R<1> = R([vandq_u32(t246[0], t247[0])]);
																		{
																			res = R([vbslq_u32(t248[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t248[0])]);
																		}
																		t246 = R([vandq_u32(t246[0], live[0])]);
																		if any(&t246) {
																			let t249 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t246 = R([vandq_u32(t246[0], t249[0])]);
																		}
																		if !any(&t246) { break; }
																	}
																}
																let t250: R<1> = R([vandq_u32(t224[0], live[0])]);
																let t251 = x20;
																x20 = x20.wrapping_add(1u32);
																t224 = R([vandq_u32(t224[0], live[0])]);
															}
														}
													}
													let t252: R<1> = R([vbicq_u32(t194[0], t196[0])]);
													if any(&t252) {
														let mut t253 = t252;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t253[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t254 = splat(13u32);
															res = R([vbslq_u32(t253[0], t254[0], res[0])]);
															live = R([vbicq_u32(live[0], t253[0])]);
															t253 = R([vandq_u32(t253[0], live[0])]);
															if any(&t253) {
																let t255 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t253 = R([vandq_u32(t253[0], t255[0])]);
															}
															if !any(&t253) { break; }
														}
													}
												}
											}
											let t256: R<1> = R([vbicq_u32(vandq_u32(t141[0], live[0]), t131[0])]);
											if any(&t256) {
												let t257 = x13;
												x13 = R([vsubq_u32(x13[0], t256[0])]);
											}
										}
										let t258: R<1> = R([vandq_u32(t129[0], live[0])]);
										let t259: R<1>;
										let t260 = bits(&t258);
										if t260.count_ones() <= 2 {
											let t261 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
											let t262 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
											let t263 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
											let mut t264 = [0u32; 8];
											let mut t265 = t260;
											while t265 != 0 {
												let j = t265.trailing_zeros() as usize;
												t265 &= t265 - 1;
												let t266 = i8ebc453f0db6e1bb(l, lid0, splat(u32::MAX), ((t261[8 + j] as u64) << 32 | t261[j] as u64) as usize as *const u8, t262[j], t263[j]);
												t264[j] = vgetq_lane_u32::<0>(t266[0]);
											}
											t259 = core::mem::transmute::<[u32; 8], R<1>>(t264);
										} else {
											t259 = i3ebe48fc856acef7(l, lid0, t258, x4, x12, x14);
										}
										x14 = R([vbslq_u32(t258[0], t259[0], x14[0])]);
										t129 = R([vandq_u32(t129[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t13[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id784ef1eaf21fd18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: *const u8) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = i20fdf11b68c7cc01(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = R([vandq_u32(t0[0], t1[0])]);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x6[0])]);
		let t6 = splat(x5);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x7[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			let t12 = splat(4294967295u32);
			res = R([vbslq_u32(t11[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t13: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t13) {
			let t14: R<1>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i811c2976aac694ba(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				t14 = i5fdcc3a4e723e22d(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21: R<1> = R([vandq_u32(t13[0], t14[0])]);
			{
				res = R([vbslq_u32(t21[0], x7[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
		}
		let t22: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vaddq_u32(x6[0], t23[0])]);
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = R([vandq_u32(t24[0], t25[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `text_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id83049e4b6fbd206(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: i32 = 0;
	let mut x5: i32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ie66b65b1283b46b7(l, lid0, live, x0);
	let t1 = ie66b65b1283b46b7(l, lid0, live, x1);
	't2: loop {
		if !true { break; }
		x4 = i2f52beb2f64fcf7d(l, lid0, live, t0.as_ptr());
		x5 = i2f52beb2f64fcf7d(l, lid0, live, t1.as_ptr());
		if ((x4) != (x5)) {
			res = 0i32 != 0;
			return res;
		}
		if ((x4) < (0i32)) {
			res = x4 == (-1i32);
			return res;
		}
	}
	res
}

/// `ix_ordered`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8b3d14f1e6e1342(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i7c81137562a3e568(l, lid0, live, x0, x1, x2);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z1;
	res = R([vcneq_u32(t4[0], t5[0])]);
	return res;
}

/// `k0_reindex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8bbda7a653c0f6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = Z1;
		let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t6 = words1(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x5 = x5.wrapping_add(x3);
	}
	i1524a186ede64168(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z1;
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14: R<1> = R([vcltq_u32(x7[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], t11[0])]);
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20: R<1> = R([vcleq_u32(t19[0], t16[0])]);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24: R<1> = R([vcneq_u32(t22[0], t23[0])]);
			let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], t11[0])]);
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					icf96c2d4c774a9d8(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<1>;
			let t31 = bits(&t11);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = icfbf9a2ce19e136f(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			x7 = t30;
		}
	}
	i1524a186ede64168(l, lid0, live);
}

/// `consolidate_segments_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8eb6344d6d9d90a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i8d374ed90ec60160(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i93afe40a8b0d7907(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x10);
	}
}

/// `order_fences_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id941eb1ac4a38edb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_96: u32 = 0;
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i97f7710cbab7ed0c(l, lid0, live, arg0, x1, x2);
	x6_96 = (t0.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = x6_96;
	}
	res = t1;
	return res;
}

/// `room_of_room_of_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id94c0b6beb7f40fc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i85c291d689c0386b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i85c291d689c0386b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id96c45255dbd2c14(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(52usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	let t0: R<2>;
	if a1 {
		let t1 = splat(a3);
		let t2: R<1> = R([vsubq_u32(x1[0], t1[0])]);
		let t3 = splat64(a2 as usize as u64);
		t0 = ida10d64194e4ab8c(l, lid0, live, t3, t2, x2);
	} else {
		let t4 = splat64(a2 as usize as u64);
		t0 = i8662c43f4e55a1aa(l, lid0, live, t4, x1, x2);
	}
	res = t0;
	return res;
}

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9d1fe0afaa2a619(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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

/// `consolidate_xpasses_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9d8e1c2da7e951b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15: u32 = 0;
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
		let t11 = i8d374ed90ec60160(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i261e1876d75e3f4c(l, lid0, live, t11.as_ptr());
		let t16 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t17 = if0f919d1e21f7900(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = i31094903b6b44f74(l, lid0, live, t13.as_ptr());
		x15 = ia4a1ab86f8177c7b(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, t18);
		let t19 = splat(x15);
		let t20: R<1> = R([vcltq_u32(t0[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = i8193aa3baa35a18f(l, lid0, t21, t13.as_ptr());
			let t23: R<1>;
			let t24 = bits(&t21);
			if t24.count_ones() <= 2 {
				let mut t25 = [0u32; 8];
				let mut t26 = t24;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t13.as_ptr());
					t25[j] = t27;
				}
				t23 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				let t28 = i31094903b6b44f74(l, lid0, t21, t13.as_ptr());
				t23 = splat(t28);
			}
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					ic391731326a70e7b(l, lid0, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t30[j], x10.wrapping_add(j as u32));
				}
			} else {
				i3cf24734489fa67e(l, lid0, t21, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t23, x10);
			}
		}
		let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
		if any(&t32) {
			let t33 = i0c7f7446332c4747(l, lid0, t32, t11.as_ptr(), x13);
			let t34 = i1566f2b4cae441af(l, lid0, t32, t17.as_ptr(), t33.as_ptr(), x13);
			let t35 = i261e1876d75e3f4c(l, lid0, t32, t11.as_ptr());
			let t36: R<1>;
			let t37 = bits(&t32);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ibb398414e703c345(l, lid0, splat(u32::MAX), t13.as_ptr());
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41 = ibb398414e703c345(l, lid0, t32, t13.as_ptr());
				t36 = splat(t41);
			}
			let t42 = splat((t35.as_ptr() as *const u32).read_unaligned());
			let t43: R<1> = R([vmulq_u32(t42[0], t36[0])]);
			let t44 = bits(&t32);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					i9586d3351af8ee2d(l, lid0, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t45[j], x10.wrapping_sub(x15).wrapping_add(j as u32));
				}
			} else {
				ib1c739af55fe984e(l, lid0, t32, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t43, x10.wrapping_sub(x15));
			}
		}
	}
}

/// `runs_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida10d64194e4ab8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let mut t13 = Z2;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		let t16: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x3 + cat_w(t17, Z1);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t20[r], t13[r])));
	}
	{
		let t21 = splat(4u32);
		let t22: R<1> = R([vmulq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = x3 + cat_w(t23, Z1);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t27[r], t13[r])));
	}
	res = t13;
	return res;
}

/// `state_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida50e172e3cd2b54(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i60a9ff06d8ea9dd8(l, lid0, live, arg0, x1, x2, x3);
	res = i3084813c6357bdf3(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida58100b7d8436d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i190e9ae4ce8c7bf1(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `own_print`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idab9157a2ed0d3f0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = splat64(2685821657736338717u64);
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = i7a883994139c7412(l, lid0, live, x0, x1, x2, (x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t1 = x5 ^ t0;
		x5 = t1 * splat64(15485907386658061715u64);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t3 = shr64(x5, 56u64 as u32);
	res = R([t3[0]]);
	return res;
}

/// `ukl_min`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac1e0f63776b4cc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `phase_sketch`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac53ed6c3451512(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z1;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = i23fa898e87babca6(l, lid0, splat(u32::MAX), a1, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		ic51006b3beebfbb2(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x15 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x1);
	x16 = i5f24ed675e925d7d(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z1;
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<1>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ibf0c11b4d563f5fb(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
				t10 = R([vmvnq_u32(t11[0])]);
			}
			let t16: R<1> = R([vandq_u32(t10[0], t7[0])]);
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	ib8d007d71babdc06(l, lid0, x9, x1, x15, x3, x4, x5, arg8);
	i43599cc9639b5617(l, lid0, x9, a1, a0, x1, x16, x3, x4, x5, arg8);
	x17 = ic48fcf99ce2b09a1(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t19 = iota(x4);
		let t20 = Z1;
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		{
			let t23 = splat(8u32);
			let t24 = i54fb8c1b97ac96db(l, lid0, t22, arg5, 1u32, x17, t23);
			let t25 = bits(&t22);
			if t25 != 0 {
			    let j = 31 - t25.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x18 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t26 = ic48fcf99ce2b09a1(l, lid0, x9, x1, x18, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t27 = iota(x4);
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31: R<1>;
			let t32 = bits(&t30);
			let mut t33 = [0u32; 8];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t33[j] = t35;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			let t36 = splat(8u32.wrapping_mul(x3));
			let t37: R<1> = R([vaddq_u32(t31[0], t36[0])]);
			let t38 = bits(&t30);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
			let mut t41 = t38;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t39[j], x18, t40[j], 1u32);
			}
		}
	}
}

/// `runs_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb16c44b2d552bb4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(336usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = x1;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `ukl_sg_shuffle`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb2b372f05ad580c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(7u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2 = bits(&live);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(t1);
	let mut t5 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some(t4[j] as usize & 7) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = core::mem::transmute::<[u32; 8], R<1>>(t5);
	return res;
}

/// `span_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbd574e8f70b9cd0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbde928f9b9e775c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8acf57bc1134448a(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `rr_sym_value`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc180c11ec9ead05(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8fda428490c5036f(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `ukl_stc_window`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc328a181d061374(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: R<2>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([live[0], live[0]]);
	let t1 = x1 & t0;
	let t2 = splat64(x0 as usize as u64) + t1;
	let t3 = splat64(x0 as usize as u64) + x1;
	let t4 = splat(7u32);
	let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x4 = t2 - cat_w(t6, Z1);
	let t7 = addrs_w(x4, live);
	let t8 = splat64(x0 as usize as u64) + x1;
	let t9: R<1> = R([vandq_u32(t8[0], t4[0])]);
	let t10 = splat(8u32);
	x5 = R([vmulq_u32(t9[0], t10[0])]);
	x6 = iff8cac079a8055fb(l, lid0, live, x3);
	x2 = x2 & splat64(x6);
	let t11 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
	let t12: R<1> = R([x5[0]]);
	let t13 = shlv64(splat64(x6), t12);
	let t14 = !t13;
	let t15 = t11 & t14;
	let t16: R<1> = R([x5[0]]);
	let t17 = shlv64(x2, t16);
	let t18 = t15 | t17;
	sta_u64(x4, live, t18);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(x5[0], t19[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(x5[0], t21[0])]);
	let t23 = splat(64u32);
	let t24: R<1> = R([vcgtq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		x7 = R([vsubq_u32(t23[0], x5[0])]);
		let t27 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t28: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t29 = ldj_u64(|j| (t28[j] as *const u8) as *const u8);
		let t30: R<1> = R([x7[0]]);
		let t31 = shrv64(splat64(x6), t30);
		let t32 = !t31;
		let t33 = t29 & t32;
		let t34: R<1> = R([x7[0]]);
		let t35 = shrv64(x2, t34);
		let t36 = t33 | t35;
		let t37 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t38: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t37, t26, t36);
	}
}

/// `rr_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc587d40ce488aea(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie25ff1a8c290d453(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i4a277d8b419d237e(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([x4[0]]);
		let t13 = x3_0 + cat_w(t12, Z1);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		x5 = R([vandq_u32(t11[0], t16[0])]);
		let t17: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t18: R<1> = R([x4[0]]);
		let t19 = x3_0 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		let t21: R<1> = R([vceqq_u32(t20[0], t15[0])]);
		let t22: R<1> = R([x4[0]]);
		let t23 = x3_0 + cat_w(t22, Z1);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t17[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			let t30 = x4;
			x4 = R([vsubq_u32(x4[0], t29[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z2;
			let t35: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t36: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([x4[0]]);
				let t42 = x3_0 + cat_w(t41, Z1);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = R([vsubq_u32(t43[0], t44[0])]);
				let t45 = splat(9u32);
				let t46: R<1> = R([vcgtq_u32(x8[0], t45[0])]);
				let t47: R<1> = R([x8[0]]);
				let t48 = x7 - cat_w(t47, Z1);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..8 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<1> = R([vld1q_u32(t50xl.as_ptr().add(0))]);
				let t52: R<1> = R([vld1q_u32(t50xh.as_ptr().add(0))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55: R<1> = R([vorrq_u32(t46[0], t54[0])]);
				let t56: R<1> = R([vandq_u32(t39[0], t55[0])]);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t56[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], t56[0])]);
				}
				let t58: R<1> = R([vandq_u32(t39[0], live[0])]);
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<1> = R([x8[0]]);
					let t61 = t59 + cat_w(t60, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t61[r], x6[r])));
				}
				let t62: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t63 = splat(1u32);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = x4;
				x4 = t64;
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let mut t66 = Z2;
				let t67: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t68: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t69 = splat64(0u64) - x6;
					t66 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t69[r], t66[r])));
				}
				{
					t66 = R(core::array::from_fn(|r| vbslq_u32(t68[0], x6[r], t66[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ukl_sg_inclusive_sum`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcc264b50ac979e0(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = iaea1e11abd58ac4f(l, lid0, live, x0, x1);
	return res;
}

/// `anti_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idce2665280f603ee(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd72bf3c478e7af9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
		x3 = R([vbslq_u32(t7[0], t9[0], x3[0])]);
		x4 = R([vbslq_u32(t7[0], x3[0], x4[0])]);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words1(x4);
					t16[j] = x4_j as u32;
					x4 = regs1(t16);
				}
				break;
			}
			let t17: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21: R<1> = R([vcneq_u32(t19[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t17[0], t21[0])]);
			t10 = R([vandq_u32(t10[0], t22[0])]);
			if !any(&t10) { break; }
			let t23: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t24 = x4;
			x4 = R([vsubq_u32(x4[0], t23[0])]);
		}
		let t25: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(t7[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(t7[0], t25[0])]);
		{
			let t29: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t26 = R([vbslq_u32(t27[0], t29[0], t26[0])]);
		}
		{
			t26 = R([vbslq_u32(t28[0], x4[0], t26[0])]);
		}
		x5 = R([vbslq_u32(t7[0], t26[0], x5[0])]);
	}
	let t30: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t30) {
		x3 = R([vbslq_u32(t30[0], x2[0], x3[0])]);
		let t31: R<1>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = i10dfb54ebaf6a1b2(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = R([vbslq_u32(t30[0], t31[0], x5[0])]);
		x4 = R([vbslq_u32(t30[0], t31[0], x4[0])]);
		let t38 = splat(4294967295u32);
		let t39: R<1> = R([vceqq_u32(x4[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
		{
			res = R([vbslq_u32(t40[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
	}
	if any(&live) {
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i44b6451f94dd9343(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t49 = splat(4294967295u32);
		let t50: R<1> = R([vceqq_u32(x6[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			res = R([vbslq_u32(t51[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t51[0])]);
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53: R<1> = R([vcgeq_u32(x6[0], t52[0])]);
			let t54 = splat(56320u32);
			let t55: R<1> = R([vcltq_u32(x6[0], t54[0])]);
			let t56: R<1> = R([vandq_u32(t53[0], t55[0])]);
			let t57 = splat(1u32);
			let t58: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t59: R<1> = R([vcltq_u32(t58[0], t0[0])]);
			let t60: R<1> = R([vandq_u32(t56[0], t59[0])]);
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64: R<1> = R([vceqq_u32(t62[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t60[0], t64[0])]);
			let t66: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
			let t71: R<1> = R([vandq_u32(t65[0], t70[0])]);
			let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
			if any(&t72) {
				let t73 = splat(2u32);
				let t74: R<1> = R([vaddq_u32(x5[0], t73[0])]);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = i10dfb54ebaf6a1b2(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82: R<1> = R([vceqq_u32(x7[0], t49[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t72[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t72[0], t82[0])]);
				{
					t83 = R([vbslq_u32(t84[0], t49[0], t83[0])]);
				}
				if any(&t85) {
					let t86: R<1> = R([vaddq_u32(x5[0], t73[0])]);
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(t86);
						let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i44b6451f94dd9343(l, lid0, t85, t94, t86, x7);
					}
					t83 = R([vbslq_u32(t85[0], t87[0], t83[0])]);
				}
				x8 = t83;
				let t95: R<1> = R([vcgeq_u32(x8[0], t54[0])]);
				let t96 = splat(57344u32);
				let t97: R<1> = R([vcltq_u32(x8[0], t96[0])]);
				let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t72[0], t98[0])]);
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t100: R<1> = R([vsubq_u32(x6[0], t52[0])]);
					let t101: R<1> = R([vshlq_u32(t100[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t102 = splat(65536u32);
					let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
					let t104: R<1> = R([vsubq_u32(x8[0], t54[0])]);
					let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
					res = R([vbslq_u32(t99[0], t105[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
			}
			if any(&live) {
				let t106: R<1>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
				} else {
					t106 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(live[0], t106[0])]);
				let t114: R<1> = R([vbicq_u32(live[0], t106[0])]);
				{
					t112 = R([vbslq_u32(t113[0], x6[0], t112[0])]);
				}
				{
					t112 = R([vbslq_u32(t114[0], t49[0], t112[0])]);
				}
				res = R([vbslq_u32(live[0], t112[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd78f41517331159(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(336u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = words1(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `merge_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda42c9f496b118e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i8d374ed90ec60160(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i44d0312f3f0ca9ca(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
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
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i261e1876d75e3f4c(l, lid0, live, t15.as_ptr());
		let t31 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t32 = if0f919d1e21f7900(l, lid0, live, t29, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t30.as_ptr() as *const u32).read_unaligned().wrapping_mul(t31));
		i70d3930e990bdd98(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t32.as_ptr(), 2u32, arg5);
		let t33 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t33) {
			let t34 = i0c7f7446332c4747(l, lid0, live, t15.as_ptr(), x17);
			i3a059b22ddc3505a(l, lid0, live, x17, t34.as_ptr(), arg5);
		}
		let t35 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t35) {
			let t36 = i0c7f7446332c4747(l, lid0, live, t15.as_ptr(), x17);
			i2e18f4159879ae7f(l, lid0, live, t15.as_ptr(), x17, t36.as_ptr(), arg5);
		}
	}
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddb7ead6323897e6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(52u64 as usize) as *const u8, t1, 64);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ic8a858791d76dd34(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i5c8eecf8f6d5c1c1(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `stats_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddf32ab631c1516c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 36] {
	let mut x2 = [0u8; 36];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [u8; 36] = [0u8; 36];
	if !any(&live) { return res; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	let t1 = ib8f6ffb1bfcd4b89(l, lid0, live, x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = i5f24ed675e925d7d(l, lid0, live, x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x3 = 0u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t4: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = iae1f517d99912b43(l, lid0, live, x0, t4);
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t5.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 36]).read_unaligned();
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide9609e8fea1c079(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x3 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 3u32);
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x4 = id5fca817e27ac488(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = id54357cdfcf8d192(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}


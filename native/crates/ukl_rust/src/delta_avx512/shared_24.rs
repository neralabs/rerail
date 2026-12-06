//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `chains_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66b479a2b845a1a9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [[0u8; 208]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let [mut x13, mut x17] = [Z1; 2];
	let [mut x14, mut x15] = [Z2; 2];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(24u32))]);
		let t12 = cat_w(lo(t11), Z1);
		let t13 = i33e515bd44c9eac0(l, lid0, live, arg5, 11u32, t12);
		let t14: R<1> = R([vmvnq_u32(t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
			x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = Z1;
			x13 = t17;
			let t18 = i2808d25ae45363b9(l, lid0, live, t16.as_ptr(), t0);
			let t19 = splat(4294967295u32);
			let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			if any(&t21) {
				let t22 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t23 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				x14 = i35c2d45e0abb7129(l, lid0, t21, t22, t23, t0, t17);
				let t24 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				let t26 = splat(1u32);
				x15 = i35c2d45e0abb7129(l, lid0, t21, t24, t25, t0, t26);
				let t27 = i9e732bb0c433a34c(l, lid0, t21, t16.as_ptr(), x14, x15);
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
				for j in 0..16 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x17 = i73db4e1a9f328985(l, lid0, t21, x16.as_mut_ptr() as *const u8, 0u32);
				let mut t29 = t21;
				loop {
					let t30: R<1> = R([vcneq_u32(x17[0], t19[0])]);
					t29 = R([vandq_u32(t29[0], t30[0])]);
					if !any(&t29) { break; }
					let t31 = splat64(x12 as usize as u64);
					let t32 = ibb1f684c5def415d(l, lid0, t29, t16.as_ptr(), t31, x17);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						t33 = R([vbslq_u32(t34[0], t26[0], t33[0])]);
					}
					{
						t33 = R([vbslq_u32(t35[0], t17[0], t33[0])]);
					}
					let t36: R<1> = R([vaddq_u32(x13[0], t33[0])]);
					x13 = R([vbslq_u32(t29[0], t36[0], x13[0])]);
					let t37: R<1> = R([vandq_u32(t29[0], live[0])]);
					x17 = i73db4e1a9f328985(l, lid0, t37, x16.as_mut_ptr() as *const u8, 0u32);
				}
			}
			let t38: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(24u32).wrapping_add(2560u32).wrapping_add(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(24u32))]);
			let t39 = words1(t38);
			stj_u32(live, x13, |j| (x12 as *mut u8).add(t39[j] as usize * 1));
		}
	}
}

/// `ch_rules`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66cbcdea38c251b5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> u32 {
    let a0: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6753cef51633a2d(l, lid0, live, a0);
	let t1: u32;
	if ((t0) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		let t2 = if6753cef51633a2d(l, lid0, live, a0);
		t1 = i79a67b89af92e6ed(l, lid0, live, arg0, t2);
	}
	res = t1;
	return res;
}

/// `fx_wants`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66fbb463a08bfaf3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 144);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t7, 144);
		let t9 = splat(1u32);
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12: R<1> = R([vmvnq_u32(x2[0])]);
			let t13 = ix_on(t11, t0);
			let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 144);
			let t15: R<1> = R([vcneq_u32(t14[0], t9[0])]);
			let t16: R<1> = R([vorrq_u32(t12[0], t15[0])]);
			let t17 = splat(0i32 as u32);
			let t18: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x1[0]), vreinterpretq_s32_u32(t17[0]))]);
			let t19: R<1> = R([vorrq_u32(t16[0], t18[0])]);
			res = R([vbslq_u32(t11[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t20 = ix_on(live, t0);
			let t21 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t20, 144);
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(x2[0], t23[0])]);
			let t25 = splat(0i32 as u32);
			let t26: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x1[0]), vreinterpretq_s32_u32(t25[0]))]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_settled`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6703dce0e501dc3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i096e30986a79374c(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x5 == 4294967295u32;
	if !t1 {
		t1 = x5.checked_div(8u32).unwrap_or(0) != x3;
	}
	if t1 {
		res = 4294967295u32;
		return res;
	}
	let t2: i32;
	if ((x4) == (4u32)) {
		let mut t3: bool = x6 == 5u32;
		if !t3 {
			t3 = x6 == 6u32;
		}
		let mut t4: bool = t3;
		if !t4 {
			t4 = x6 == 7u32;
		}
		t2 = t4 as i32;
	} else {
		let mut t5: bool = x4 == 3u32;
		if t5 {
			t5 = x6 == 0u32;
		}
		let mut t6: bool = t5;
		if t6 {
			t6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t6 as i32;
	}
	x7 = t2 != 0;
	let t7: u32;
	if x7 {
		t7 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t7 = 4294967295u32;
	}
	res = t7;
	return res;
}

/// `delta_key_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67207689baed5b99(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `wn_vfind`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i673b64811a02beb8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<2>) -> R<1> {
	let mut x6 = [[0u8; 136]; 16];
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = ie183ab45b5b0188a(l, lid0, live, x0);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t7 = [0u32; 16];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, 0u32);
				t7[j] = t9;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			t4 = i5f297755dbfa6683(l, lid0, t2, x0, 0u32);
		}
		let t10: R<1> = R([vcgtq_u32(x4[0], t4[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t12 = splat(4294967295u32);
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t13: R<1>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
			let mut t19 = [0u32; 16];
			let mut t20 = t14;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21: *const u8 = ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136));
				let t22 = i4efa26a845fecaf2(l, lid0, ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x1, t16[j], t17[j], 1i32 != 0, ((t18[16 + j] as u64) << 32 | t18[j] as u64) as i64, t21);
				t19[j] = t22;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t13 = ia4a83651cf6a2e51(l, lid0, live, x0, x1, x2, x4, 1i32 != 0, x5, x6.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t13;
		let t23: R<1>;
		let t24 = bits(&live);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t28 = [0u32; 16];
			let mut t29 = t24;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30: *const u8 = ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136));
				let t31 = i2d6e439a1cf63473(l, lid0, ((t25[16 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8, 1u32, t26[j], t30, t27[j]);
				t28[j] = t31;
			}
			t23 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			t23 = i52717e0422e25639(l, lid0, live, x0, 1u32, x3, x6.as_mut_ptr() as *const u8, 0u32, x7);
		}
		res = R([vbslq_u32(live[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i673f6d7ea0c50633(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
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
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 208);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = ic4134684a6deac3e(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t12 = [0u32; 32];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[16 + j] as u64) << 32 | t10[j] as u64, (t11[16 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 32], R<2>>(t12);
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
			let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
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
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 208);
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
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
					let mut t61 = [0u32; 32];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[16 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = ic4134684a6deac3e(l, lid0, t46, x1b, x1i, x2, t66);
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
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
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

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i675c70e02f16f571(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x3 = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x4 = i5fef7174443644d6(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = R([vmulq_u32(x3[0], t0[0])]);
	x6 = R([vsubq_u32(x2[0], x5[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x6[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x4[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i52e2ee69e4207cd0(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t10 = i3a77205150eec9cd(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12: R<1> = R([vandq_u32(x5[0], t11[0])]);
			x7 = i405ef4b22f35df6b(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14: R<1> = R([vsubq_u32(t13[0], x6[0])]);
			let t15: R<1> = R([vmulq_u32(t14[0], t0[0])]);
			let t16: R<1> = R([t15[0]]);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24: R<1> = R([vandq_u32(t8[0], t23[0])]);
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t28[r], x7[r])));
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t32[r], x7[r])));
				let t33 = splat(4294967295u32);
				let t34: R<1> = R([vandq_u32(x7[0], t33[0])]);
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z1) + t35;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t36[r], x7[r])));
				let t37 = x4 + x7;
				let t38: R<1> = R([t37[0]]);
				res = R([vbslq_u32(t24[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = R([vaddq_u32(x5[0], t6[0])]);
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcleq_u32(x12[0], x2[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41 = i5f77f6d797fbcc68(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t42[r], x11[r])));
				let t43: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t44: R<1> = R([vaddq_u32(x12[0], t6[0])]);
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<1> = R([x11[0]]);
			res = R([vbslq_u32(live[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `change_rows_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i679d4f36288c7fd6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ifa758b5c08dc570e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifa758b5c08dc570e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `sk_add_shared`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67a33d1755c73771(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = ie4bbd2ef4cb219d2(l, lid0, live, x2);
	ie3d0a506c9f3ffaf(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i78d3567123ae05ac(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		i4cd57f57ba400b85(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5: R<1> = R([vshlq_n_u32::<2>(t4[0])]);
	let t6: R<1> = R([vshrq_n_u32::<30>(t4[0])]);
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i0ea53484ad1218db(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z1);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `po_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67c2478c65729145(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>, x4: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7, mut x9] = [Z1; 3];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = i30aa23f4c62f9355(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = iota(x1i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x1b as *const u8, t2, 128);
	let t4 = ibf8e5319919cdf3e(l, lid0, live, x0, x1b, x1i, x2);
	let t5 = i038018cbe473ba35(l, lid0, live, t3, x5, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t0[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		res = R([vbslq_u32(t7[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		x6 = t0;
		x7 = R([x5[0]]);
		x8 = 0u32;
		let t8 = ix_on(live, t1);
		let t9 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 128);
		let t10 = t9 + splat64(320u64);
		x9 = lda_u32(t10, live);
		let mut t11 = live;
		loop {
			let t12 = bits(&t11);
			if t12.count_ones() <= 2 {
				let mut t13 = t12;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut x6_j: u32 = t14[j];
					let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut x7_j: u32 = t15[j];
					let mut x8_j: u32 = x8;
					let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut x9_j: u32 = t16[j];
					loop {
						let mut t17: bool = x8_j < x9_j;
						if t17 {
							t17 = x6_j == 4294967295u32;
						}
						if !t17 { break; }
						let mut t18: bool = x7_j != 0u32;
						if t18 {
							t18 = (((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)) as usize as u64) as u64).wrapping_add(8u64) as *const *const u8).read_unaligned().wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x8_j).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned() == x7_j;
						}
						if t18 {
							x6_j = x8_j;
						}
						let t19 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t20 = words1(x6);
					t20[j] = x6_j as u32;
					x6 = regs1(t20);
				}
				break;
			}
			let t21 = splat(x8);
			let t22: R<1> = R([vcltq_u32(t21[0], x9[0])]);
			let t23: R<1> = R([vceqq_u32(x6[0], t0[0])]);
			let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
			t11 = R([vandq_u32(t11[0], t24[0])]);
			if !any(&t11) { break; }
			let t25 = Z1;
			let t26: R<1> = R([vcneq_u32(x7[0], t25[0])]);
			let t27 = ix_on(t11, t1);
			let t28 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t27, 128);
			let t29 = t28 + splat64(384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x8).wrapping_add(0u32))) as u64);
			let t30 = lda_u32(t29, t11);
			let t31: R<1> = R([vceqq_u32(t30[0], x7[0])]);
			let t32: R<1> = R([vandq_u32(t26[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t11[0], t32[0])]);
			{
				let t34 = splat(x8);
				x6 = R([vbslq_u32(t33[0], t34[0], x6[0])]);
			}
			let t35: R<1> = R([vandq_u32(t11[0], live[0])]);
			let t36 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t37: R<1> = R([vceqq_u32(x6[0], t0[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			res = R([vbslq_u32(t38[0], t0[0], res[0])]);
			live = R([vbicq_u32(live[0], t38[0])]);
		}
		if any(&live) {
			let t39 = ix_on(live, t1);
			let t40 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t39, 128);
			let t41 = splat(8u32);
			let t42: R<1> = R([vmulq_u32(t41[0], x6[0])]);
			let t43 = splat(3u32);
			let t44: R<1> = R([vaddq_u32(t42[0], t43[0])]);
			let t45 = splat(4u32);
			let t46: R<1> = R([vmulq_u32(t45[0], t44[0])]);
			let t47 = splat(384u32);
			let t48: R<1> = R([vaddq_u32(t47[0], t46[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t40 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, live);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t51[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let t52 = ix_on(live, t1);
			let t53 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t52, 128);
			let t54: R<1> = R([vmulq_u32(t41[0], x6[0])]);
			let t55 = splat(2u32);
			let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
			let t57: R<1> = R([vmulq_u32(t45[0], t56[0])]);
			let t58: R<1> = R([vaddq_u32(t47[0], t57[0])]);
			let t59: R<1> = R([t58[0]]);
			let t60 = t53 + cat_w(t59, Z1);
			let t61 = lda_u32(t60, live);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t61[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			res = R([vbslq_u32(live[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_add64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e7875b22669271(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) {
	let mut x3 = Z1;
	let mut live = k;
	let t0 = x0 + splat64(x1 as u64);
	x3 = i0ea53484ad1218db(l, lid0, live, t0, x2);
	let t1: R<1> = R([vaddq_u32(x3[0], x2[0])]);
	let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = x0 + splat64(x1 as u64);
		let t5 = t4 + splat64(4u64);
		let t6 = splat(1u32);
		let t7 = i0ea53484ad1218db(l, lid0, t3, t5, t6);
	}
}

/// `phase_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67f4e8863449ba63(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, arg5: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x3.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x10: [R<1>; 16] = [Z1; 16];
	let mut x12 = [0u8; 24];
	let mut x13 = [0u8; 8];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x17_48: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x20] = [Z1; 4];
	let mut live = k;
	if !any(&live) { return; }
	x6 = icc6aaa53443cdadb(l, lid0, live, x0);
	x7 = i31094903b6b44f74(l, lid0, live, x1);
	x8 = ibb398414e703c345(l, lid0, live, x1);
	x9 = x7.wrapping_sub(x8);
	x11 = 0u32;
	loop {
		if !(x11 < x6) { break; }
		let t0: u32;
		if (((((a0.wrapping_add((((32u32).wrapping_add(x11)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 65540u32;
		}
		let t1 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x10[t1] = R([vbslq_u32(live[0], t2[0], x10[t1][0])]);
		let t3 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	if any(&live) { core::ptr::write_bytes((x12.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x12.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(8u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(4u32);
	((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(4u32);
	if any(&live) { core::ptr::write_bytes((x13.as_mut_ptr() as *const u8) as *mut u8, 0, 8); }
	((x13.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(65540u32);
	((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32);
	let t4 = (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32;
	x14 = i3cede4d3b72c3629(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t4, x8);
	x15 = icc75d240d0822501(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 6u32, 0u32, x7);
	x16 = icc75d240d0822501(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 2u32, 0u32, x9);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vceqq_u32(x14[0], t5[0])]);
	let t7: R<1> = R([vceqq_u32(x15[0], t5[0])]);
	let t8: R<1> = R([vorrq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vceqq_u32(x16[0], t5[0])]);
	let t10: R<1> = R([vorrq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		if ((a1) != (4294967295u32)) {
			let t12 = iccf92246b536d40a(l, lid0, live, a2, a1);
			x17_48 = (t12.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			let t13 = i23fa898e87babca6(l, lid0, live, a2, a1);
			ic7a97ec65ebd02c0(l, lid0, live, x2, x14, a1, (t13.wrapping_add(336usize) as *const u64).read_unaligned() as u32, x17_48);
		}
		let t14 = i7e18a80d14e51ea7(l, lid0, live, x0);
		let t15 = i7b338fba2b1669bf(l, lid0, live, x2, arg5, 1u32, x14, (t14.as_ptr() as *const u32).read_unaligned(), 1i32 != 0);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vbicq_u32(live[0], t16[0])]);
		let mut t18: R<1> = t16;
		if any(&t17) {
			let t19 = i7b338fba2b1669bf(l, lid0, t17, x2, arg5, 1u32, x15, 0u32, 0i32 != 0);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
		}
		let t21: R<1> = R([vbicq_u32(live[0], t18[0])]);
		let mut t22: R<1> = t18;
		if any(&t21) {
			let t23 = i7b338fba2b1669bf(l, lid0, t21, x2, arg5, 1u32, x16, 0u32, 0i32 != 0);
			let t24: R<1> = R([vmvnq_u32(t23[0])]);
			t22 = R([vbslq_u32(t21[0], t24[0], t22[0])]);
		}
		let t25: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			x18 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
			let mut t26 = splat(if !x18 { u32::MAX } else { 0 });
			if (!(x18)) {
				let t27 = splat(x8);
				let t28 = i02d7e72dc89d77a3(l, lid0, live, x2, arg5, 1u32, x14, t27);
				t26 = R([vmvnq_u32(t28[0])]);
			}
			let t29: R<1> = R([vbicq_u32(live[0], t26[0])]);
			let mut t30: R<1> = t26;
			if any(&t29) {
				let t31 = splat(x9);
				let t32 = i02d7e72dc89d77a3(l, lid0, t29, x2, arg5, 1u32, x16, t31);
				let t33: R<1> = R([vmvnq_u32(t32[0])]);
				t30 = R([vbslq_u32(t29[0], t33[0], t30[0])]);
			}
			let t34: R<1> = R([vandq_u32(live[0], t30[0])]);
			{
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			if any(&live) {
				(x2.wrapping_add(320usize) as *mut u64).write_unaligned(240u64);
				(x2.wrapping_add(328usize) as *mut u32).write_unaligned(811155788u32);
				(x2.wrapping_add(332usize) as *mut u32).write_unaligned(1u32);
				let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
				let t36 = bits(&live);
				if t36 != 0 { let j = 31 - t36.leading_zeros() as usize; (x2.wrapping_add(336usize) as *mut u64).write_unaligned((t35[j] as usize).wrapping_mul(1) as u64); }
				let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let t38 = bits(&live);
				if t38 != 0 { let j = 31 - t38.leading_zeros() as usize; (x2.wrapping_add(344usize) as *mut u64).write_unaligned((t37[j] as usize).wrapping_mul(1) as u64); }
				let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let t40 = bits(&live);
				if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; (x2.wrapping_add(352usize) as *mut u64).write_unaligned((t39[j] as usize).wrapping_mul(1) as u64); }
				x19 = 360u32;
				loop {
					if !(x19 < 432u32) { break; }
					(x2.wrapping_add((x19 as u64) as usize) as *mut u32).write_unaligned(0u32);
					x19 = x19.wrapping_add(4u32);
				}
				if x18 {
					x20 = i9245b2e305742275(l, lid0, live, x0, x2, x8, arg5);
					let t41: R<1> = R([vceqq_u32(x20[0], t5[0])]);
					let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
					{
						live = R([vbicq_u32(live[0], t42[0])]);
					}
					if any(&live) {
						let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t44 = bits(&live);
						if t44 != 0 { let j = 31 - t44.leading_zeros() as usize; (x2.wrapping_add(392usize) as *mut u64).write_unaligned((t43[j] as usize).wrapping_mul(1) as u64); }
					}
				}
				if any(&live) {
					let t45 = i13d2d51d43a9d28e(l, lid0, live, arg5, x4, a3 as u64);
				}
			}
		}
	}
}

/// `wv_xwalk`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i680a929e0e7927f6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = splat(12u32);
	let t4: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t2 + cat_w(t5, Z1);
	let t7 = lda_u32(t6, live);
	let t8 = splat(536870912u32);
	let t9: R<1> = R([vandq_u32(t7[0], t8[0])]);
	let t10 = Z1;
	let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = i236db7bf596fcc8a(l, lid0, t12, x0b, x0i, x1, x2, x3, x4, 0i32 != 0);
		res = R([vbslq_u32(t12[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t14 = ix_on(live, t0);
		let t15 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t14, 144);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i4e7f85ed6c92bde8(l, lid0, live, t15, x1);
		}
		x5 = t16;
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 144);
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 144);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t31 = [0u32; 16];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = t33;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t31);
		} else {
			t27 = i7c06c1558ed043dc(l, lid0, live, t26, x1);
		}
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t24);
			let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			let mut t38 = [0u32; 16];
			let mut t39 = t35;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j]);
				t38[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t34 = id498eff907f92423(l, lid0, live, t24, t27);
		}
		x6 = t34;
		let t41 = splat(4294967295u32);
		let t42: R<1> = R([vceqq_u32(x6[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		{
			res = R([vbslq_u32(t43[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		if any(&live) {
			let t44 = splat(2u32);
			let t45: R<1> = R([vceqq_u32(x5[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			if any(&t46) {
				let t47 = i236db7bf596fcc8a(l, lid0, t46, x0b, x0i, x1, x2, x3, x4, 1i32 != 0);
				res = R([vbslq_u32(t46[0], t47[0], res[0])]);
				live = R([vbicq_u32(live[0], t46[0])]);
			}
			if any(&live) {
				x7 = i236db7bf596fcc8a(l, lid0, live, x0b, x0i, x1, x2, x3, x4, 0i32 != 0);
				let t48: R<1> = R([vcgtq_u32(x7[0], t10[0])]);
				let t49: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t48[0])]);
				let t50: R<1> = R([vbicq_u32(live[0], t49[0])]);
				let mut t51: R<1> = t49;
				if any(&t50) {
					let t52 = i7e59cb02d0cd7ac8(l, lid0, t50, x0b, x0i, x1);
					let t53: R<1> = R([vmvnq_u32(t52[0])]);
					t51 = R([vbslq_u32(t50[0], t53[0], t51[0])]);
				}
				let t54: R<1> = R([vandq_u32(live[0], t51[0])]);
				{
					res = R([vbslq_u32(t54[0], x7[0], res[0])]);
					live = R([vbicq_u32(live[0], t54[0])]);
				}
				if any(&live) {
					let t55 = splat(4u32);
					let t56: R<1> = R([vceqq_u32(x5[0], t55[0])]);
					let mut t57 = Z1;
					let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
					let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
					if any(&t58) {
						let t60: R<1>;
						let t61 = bits(&t58);
						if t61.count_ones() <= 2 {
							let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let mut t63 = [0u32; 16];
							let mut t64 = t61;
							while t64 != 0 {
								let j = t64.trailing_zeros() as usize;
								t64 &= t64 - 1;
								let t65 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t62[j], 1u32, 1i32);
								t63[j] = t65;
							}
							t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
						} else {
							let t66 = splat(1u32);
							let t67 = splat(1i32 as u32);
							t60 = ifb2ef948ef033061(l, lid0, t58, x0b, x0i, x6, t66, t67);
						}
						let t68 = i66a68d552a39bd99(l, lid0, t58, x0b, x0i, x1, x6, t60, t41, t41);
						let t69: R<1> = R([vmvnq_u32(t68[0])]);
						let t70: R<1> = R([vandq_u32(t58[0], t69[0])]);
						let mut t71: R<1> = t69;
						if any(&t70) {
							let t72: R<1>;
							let t73 = bits(&t70);
							if t73.count_ones() <= 2 {
								let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t75 = [0u32; 16];
								let mut t76 = t73;
								while t76 != 0 {
									let j = t76.trailing_zeros() as usize;
									t76 &= t76 - 1;
									let t77 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t74[j], 0u32, 1i32);
									t75[j] = t77;
								}
								t72 = core::mem::transmute::<[u32; 16], R<1>>(t75);
							} else {
								let t78 = splat(1i32 as u32);
								t72 = ifb2ef948ef033061(l, lid0, t70, x0b, x0i, x6, t10, t78);
							}
							let t79 = i66a68d552a39bd99(l, lid0, t70, x0b, x0i, x1, x6, t72, t41, t41);
							let t80: R<1> = R([vmvnq_u32(t79[0])]);
							t71 = R([vbslq_u32(t70[0], t80[0], t71[0])]);
						}
						let t81: R<1> = R([vshrq_n_u32::<31>(t71[0])]);
						t57 = R([vbslq_u32(t58[0], t81[0], t57[0])]);
					}
					if any(&t59) {
						let t82 = ix_on(t59, t0);
						let t83 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t82, 144);
						let t84 = ix_on(t59, t0);
						let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 144);
						let t86 = ix_on(t59, t0);
						let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 144);
						let t88: R<1>;
						let t89 = bits(&t59);
						if t89.count_ones() <= 2 {
							let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
							let t91 = core::mem::transmute::<R<1>, [u32; 16]>(t87);
							let mut t92 = [0u32; 16];
							let mut t93 = t89;
							while t93 != 0 {
								let j = t93.trailing_zeros() as usize;
								t93 &= t93 - 1;
								let t94 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t90[16 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, t91[j], 2u32);
								t92[j] = t94;
							}
							t88 = core::mem::transmute::<[u32; 16], R<1>>(t92);
						} else {
							t88 = i5eb6b67aede8ef98(l, lid0, t59, t85, t87, t44);
						}
						let t95: R<1> = R([t88[0]]);
						let t96 = t83 + cat_w(t95, Z1);
						let t97 = lda_u32(t96, t59);
						let t98: R<1>;
						let t99 = bits(&t59);
						if t99.count_ones() <= 2 {
							let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let t102 = core::mem::transmute::<R<1>, [u32; 16]>(t97);
							let mut t103 = [0u32; 16];
							let mut t104 = t99;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t100[j], t101[j], t102[j] as i32);
								t103[j] = t105;
							}
							t98 = core::mem::transmute::<[u32; 16], R<1>>(t103);
						} else {
							t98 = ifb2ef948ef033061(l, lid0, t59, x0b, x0i, x6, x5, t97);
						}
						let t106 = i66a68d552a39bd99(l, lid0, t59, x0b, x0i, x1, x6, t98, t41, t41);
						let t107: R<1> = R([vmvnq_u32(t106[0])]);
						let t108: R<1> = R([vshrq_n_u32::<31>(t107[0])]);
						t57 = R([vbslq_u32(t59[0], t108[0], t57[0])]);
					}
					x8 = R([vtstq_u32(t57[0], t57[0])]);
					let mut t109 = Z1;
					let t110: R<1> = R([vandq_u32(live[0], x8[0])]);
					let t111: R<1> = R([vbicq_u32(live[0], x8[0])]);
					if any(&t110) {
						let t112: R<1>;
						let t113 = bits(&t110);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
							let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
							let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t118 = [0u32; 16];
							let mut t119 = t113;
							while t119 != 0 {
								let j = t119.trailing_zeros() as usize;
								t119 &= t119 - 1;
								let t120 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t114[j], 2147483647u32, 1i32, ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j]);
								t118[j] = t120;
							}
							t112 = core::mem::transmute::<[u32; 16], R<1>>(t118);
						} else {
							let t121 = splat(2147483647u32);
							let t122 = splat(1i32 as u32);
							t112 = i4f478a473be8b1f3(l, lid0, t110, x0b, x0i, x1, t121, t122, x3, x4, x7);
						}
						t109 = R([vbslq_u32(t110[0], t112[0], t109[0])]);
					}
					{
						t109 = R([vbslq_u32(t111[0], x7[0], t109[0])]);
					}
					res = R([vbslq_u32(live[0], t109[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wn_nearer`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i683642ad3f58906b(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0: i32;
	if ((x0) == (3u32)) {
		t0 = (x1 < x2) as i32;
	} else {
		t0 = (x1 > x2) as i32;
	}
	res = t0 != 0;
	return res;
}

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68446ea52726e040(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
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
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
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
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `wv_xtrace`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68680edc55fe8170(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = splat(253u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = iota(x0i);
		let t8 = ix_on(t6, t7);
		let t9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t8, 144);
		let t10 = ix_on(t6, t7);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 144);
		let t12 = ix_on(t6, t7);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 144);
		let t14 = ix_on(t6, t7);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 144);
		let t16 = splat(4u32);
		let t17: R<1> = R([vaddq_u32(t16[0], x2[0])]);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
			let mut t23 = [0u32; 16];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t18 = i5eb6b67aede8ef98(l, lid0, t6, t13, t15, t17);
		}
		let t26: R<1> = R([t18[0]]);
		let t27 = t11 + cat_w(t26, Z1);
		let t28 = lda_u32(t27, t6);
		let t29: R<2>;
		let t30 = bits(&t6);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
			let mut t33 = [0u32; 32];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[16 + j] = (t36 >> 32) as u32;
			}
			t29 = core::mem::transmute::<[u32; 32], R<2>>(t33);
		} else {
			t29 = i161679ae21517bdb(l, lid0, t6, t9, t28);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t29[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t37 = iota(x0i);
		let t38 = ix_on(live, t37);
		let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 144);
		let t40 = ix_on(live, t37);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 144);
		let t42 = ix_on(live, t37);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 144);
		let t44 = ix_on(live, t37);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 144);
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
			let mut t50 = [0u32; 16];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 0u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
		} else {
			let t53 = Z1;
			t46 = i5eb6b67aede8ef98(l, lid0, live, t43, t45, t53);
		}
		let t54: R<1> = R([t46[0]]);
		let t55 = t41 + cat_w(t54, Z1);
		let t56 = lda_u32(t55, live);
		let t57: R<1>;
		let t58 = bits(&live);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
			let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t62 = [0u32; 16];
			let mut t63 = t58;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = ia06e5af14cd1ace5(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], t61[j]);
				t62[j] = t64;
			}
			t57 = core::mem::transmute::<[u32; 16], R<1>>(t62);
		} else {
			t57 = ib74f3c9ac866c9c7(l, lid0, live, t39, t56, x2);
		}
		x4 = t57;
		let t65 = ix_on(live, t37);
		let t66 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t65, 144);
		let t67 = ix_on(live, t37);
		let t68 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t67, 144);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t73 = [0u32; 16];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t71[16 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j]);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t69 = i7c06c1558ed043dc(l, lid0, live, t68, x4);
		}
		let t76: R<1>;
		let t77 = bits(&live);
		if t77.count_ones() <= 2 {
			let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
			let t79 = core::mem::transmute::<R<1>, [u32; 16]>(t69);
			let mut t80 = [0u32; 16];
			let mut t81 = t77;
			while t81 != 0 {
				let j = t81.trailing_zeros() as usize;
				t81 &= t81 - 1;
				let t82 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as usize as *const u8, t79[j]);
				t80[j] = vgetq_lane_u32::<0>(t82[0]);
			}
			t76 = core::mem::transmute::<[u32; 16], R<1>>(t80);
		} else {
			t76 = id498eff907f92423(l, lid0, live, t66, t69);
		}
		x5 = t76;
		let t83 = ix_on(live, t37);
		let t84 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t83, 144);
		let t85: R<1>;
		let t86 = bits(&live);
		if t86.count_ones() <= 2 {
			let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
			let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t89 = [0u32; 16];
			let mut t90 = t86;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
				t89[j] = t91;
			}
			t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
		} else {
			t85 = i4e7f85ed6c92bde8(l, lid0, live, t84, x4);
		}
		let t92 = splat(2u32);
		let t93: R<1> = R([vceqq_u32(t85[0], t92[0])]);
		let mut t94 = Z1;
		let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
		let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
		if any(&t95) {
			let t97 = ix_on(t95, t37);
			let t98 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t97, 144);
			let t99: R<1>;
			let t100 = bits(&t95);
			if t100.count_ones() <= 2 {
				let t101 = core::mem::transmute::<R<2>, [u32; 32]>(t98);
				let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t103 = [0u32; 16];
				let mut t104 = t100;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t106 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t101[16 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t105, t102[j]);
					t103[j] = t106;
				}
				t99 = core::mem::transmute::<[u32; 16], R<1>>(t103);
			} else {
				t99 = i9de3ebb6eb66c3a8(l, lid0, t95, t98, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			t94 = R([vbslq_u32(t95[0], t99[0], t94[0])]);
		}
		{
			let t107 = splat(4294967295u32);
			t94 = R([vbslq_u32(t96[0], t107[0], t94[0])]);
		}
		x6 = t94;
		let t108 = splat(4294967295u32);
		let t109: R<1> = R([vcneq_u32(x6[0], t108[0])]);
		let t110: R<1> = R([vandq_u32(live[0], t109[0])]);
		if any(&t110) {
			let t111 = ix_on(t110, t37);
			let t112 = ld_u64(x0b as *const u8, t111, 144);
			let t113: R<2>;
			let t114 = bits(&t110);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(t112);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t117 = [0u32; 32];
				let mut t118 = t114;
				while t118 != 0 {
					let j = t118.trailing_zeros() as usize;
					t118 &= t118 - 1;
					let t119: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t120 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t119, t116[j]);
					let t121: u64 = t120 as usize as u64;
					t117[j] = t121 as u32;
					t117[16 + j] = (t121 >> 32) as u32;
				}
				t113 = core::mem::transmute::<[u32; 32], R<2>>(t117);
			} else {
				t113 = i60f36124f4439fa2(l, lid0, t110, t112, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			let t122 = ix_on(t110, t37);
			let t123 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t122, 144);
			let t124 = ix_on(t110, t37);
			let t125 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t124, 144);
			let t126 = ix_on(t110, t37);
			let t127 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t126, 144);
			let t128 = splat(4u32);
			let t129: R<1> = R([vaddq_u32(t128[0], x2[0])]);
			let t130: R<1>;
			let t131 = bits(&t110);
			if t131.count_ones() <= 2 {
				let t132 = core::mem::transmute::<R<2>, [u32; 32]>(t125);
				let t133 = core::mem::transmute::<R<1>, [u32; 16]>(t127);
				let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t129);
				let mut t135 = [0u32; 16];
				let mut t136 = t131;
				while t136 != 0 {
					let j = t136.trailing_zeros() as usize;
					t136 &= t136 - 1;
					let t137 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t132[16 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, t133[j], t134[j]);
					t135[j] = t137;
				}
				t130 = core::mem::transmute::<[u32; 16], R<1>>(t135);
			} else {
				t130 = i5eb6b67aede8ef98(l, lid0, t110, t125, t127, t129);
			}
			let t138: R<1> = R([t130[0]]);
			let t139 = t123 + cat_w(t138, Z1);
			let t140 = lda_u32(t139, t110);
			let t141: R<2>;
			let t142 = bits(&t110);
			if t142.count_ones() <= 2 {
				let t143 = core::mem::transmute::<R<2>, [u32; 32]>(t113);
				let t144 = core::mem::transmute::<R<1>, [u32; 16]>(t140);
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t146 = [0u32; 32];
				let mut t147 = t142;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t143[16 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j], t145[j]);
					let t149: u64 = t148 as u64;
					t146[j] = t149 as u32;
					t146[16 + j] = (t149 >> 32) as u32;
				}
				t141 = core::mem::transmute::<[u32; 32], R<2>>(t146);
			} else {
				t141 = ida10d64194e4ab8c(l, lid0, t110, t113, t140, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t110[0], t141[r], res[r])));
			live = R([vbicq_u32(live[0], t110[0])]);
		}
		if any(&live) {
			let t150 = ix_on(live, t37);
			let t151 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t150, 144);
			let t152 = ix_on(live, t37);
			let t153 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t152, 144);
			let t154 = ix_on(live, t37);
			let t155 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t154, 144);
			let t156: R<1>;
			let t157 = bits(&live);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 32]>(t153);
				let t159 = core::mem::transmute::<R<1>, [u32; 16]>(t155);
				let mut t160 = [0u32; 16];
				let mut t161 = t157;
				while t161 != 0 {
					let j = t161.trailing_zeros() as usize;
					t161 &= t161 - 1;
					let t162 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t158[16 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j], 2u32);
					t160[j] = t162;
				}
				t156 = core::mem::transmute::<[u32; 16], R<1>>(t160);
			} else {
				t156 = i5eb6b67aede8ef98(l, lid0, live, t153, t155, t92);
			}
			let t163: R<1> = R([t156[0]]);
			let t164 = t151 + cat_w(t163, Z1);
			x7 = lda_u32(t164, live);
			let t165 = ix_on(live, t37);
			let t166 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t165, 144);
			let t167: R<1>;
			let t168 = bits(&live);
			if t168.count_ones() <= 2 {
				let t169 = core::mem::transmute::<R<2>, [u32; 32]>(t166);
				let t170 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t171 = [0u32; 16];
				let mut t172 = t168;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t169[16 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j]);
					t171[j] = t173;
				}
				t167 = core::mem::transmute::<[u32; 16], R<1>>(t171);
			} else {
				t167 = i4e7f85ed6c92bde8(l, lid0, live, t166, x4);
			}
			let t174: R<1> = R([vceqq_u32(t167[0], t92[0])]);
			let t175: R<1> = R([vandq_u32(live[0], t174[0])]);
			let mut t176: R<1> = t174;
			if any(&t175) {
				let t177 = ix_on(t175, t37);
				let t178 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t177, 144);
				let t179: R<1>;
				let t180 = bits(&t175);
				if t180.count_ones() <= 2 {
					let t181 = core::mem::transmute::<R<2>, [u32; 32]>(t178);
					let t182 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t183 = [0u32; 16];
					let mut t184 = t180;
					while t184 != 0 {
						let j = t184.trailing_zeros() as usize;
						t184 &= t184 - 1;
						let t185 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t181[16 + j] as u64) << 32 | t181[j] as u64) as usize as *const u8, t182[j]);
						t183[j] = if t185 { u32::MAX } else { 0 };
					}
					t179 = core::mem::transmute::<[u32; 16], R<1>>(t183);
				} else {
					t179 = i9b718872bf565273(l, lid0, t175, t178, x4);
				}
				t176 = R([vbslq_u32(t175[0], t179[0], t176[0])]);
			}
			let t186: R<1> = R([vandq_u32(live[0], t176[0])]);
			{
				let t187: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t186[0], t187[0], x7[0])]);
			}
			let t188 = ix_on(live, t37);
			let t189 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t188, 144);
			let t190 = ix_on(live, t37);
			let t191 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t190, 144);
			let t192 = ix_on(live, t37);
			let t193 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t192, 144);
			let t194 = splat(4u32);
			let t195: R<1> = R([vaddq_u32(t194[0], x2[0])]);
			let t196: R<1>;
			let t197 = bits(&live);
			if t197.count_ones() <= 2 {
				let t198 = core::mem::transmute::<R<2>, [u32; 32]>(t191);
				let t199 = core::mem::transmute::<R<1>, [u32; 16]>(t193);
				let t200 = core::mem::transmute::<R<1>, [u32; 16]>(t195);
				let mut t201 = [0u32; 16];
				let mut t202 = t197;
				while t202 != 0 {
					let j = t202.trailing_zeros() as usize;
					t202 &= t202 - 1;
					let t203 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t198[16 + j] as u64) << 32 | t198[j] as u64) as usize as *const u8, t199[j], t200[j]);
					t201[j] = t203;
				}
				t196 = core::mem::transmute::<[u32; 16], R<1>>(t201);
			} else {
				t196 = i5eb6b67aede8ef98(l, lid0, live, t191, t193, t195);
			}
			let t204: R<1> = R([t196[0]]);
			let t205 = t189 + cat_w(t204, Z1);
			x8 = lda_u32(t205, live);
			let t206 = ix_on(live, t37);
			let t207 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t206, 144);
			let t208: R<1>;
			let t209 = bits(&live);
			if t209.count_ones() <= 2 {
				let t210 = core::mem::transmute::<R<2>, [u32; 32]>(t207);
				let t211 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t212 = [0u32; 16];
				let mut t213 = t209;
				while t213 != 0 {
					let j = t213.trailing_zeros() as usize;
					t213 &= t213 - 1;
					let t214: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t215 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t210[16 + j] as u64) << 32 | t210[j] as u64) as usize as *const u8, t214, t211[j]);
					t212[j] = t215;
				}
				t208 = core::mem::transmute::<[u32; 16], R<1>>(t212);
			} else {
				t208 = ia3586671335efce3(l, lid0, live, t207, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x9 = t208;
			let t216 = splat(2147483648u32);
			let t217: R<1> = R([vandq_u32(x8[0], t216[0])]);
			let t218 = Z1;
			let t219: R<1> = R([vcneq_u32(t217[0], t218[0])]);
			let t220: R<1> = R([vcneq_u32(x9[0], t108[0])]);
			let t221: R<1> = R([vandq_u32(t219[0], t220[0])]);
			let t222: R<1> = R([vandq_u32(live[0], t221[0])]);
			if any(&t222) {
				let t223 = ix_on(t222, t37);
				let t224 = ld_u64(x0b as *const u8, t223, 144);
				let t225: R<2>;
				let t226 = bits(&t222);
				if t226.count_ones() <= 2 {
					let t227 = core::mem::transmute::<R<2>, [u32; 32]>(t224);
					let t228 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t231 = [0u32; 32];
					let mut t232 = t226;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t234 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t227[16 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8, t233, t228[j], t229[j], t230[j]);
						let t235: u64 = t234 as u64;
						t231[j] = t235 as u32;
						t231[16 + j] = (t235 >> 32) as u32;
					}
					t225 = core::mem::transmute::<[u32; 32], R<2>>(t231);
				} else {
					t225 = ice0e6d5702059444(l, lid0, t222, t224, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t222[0], t225[r], res[r])));
				live = R([vbicq_u32(live[0], t222[0])]);
			}
			if any(&live) {
				let t236 = ix_on(live, t37);
				let t237 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t236, 144);
				let t238 = splat(12u32);
				let t239: R<1> = R([vaddq_u32(x4[0], t238[0])]);
				let t240: R<1> = R([t239[0]]);
				let t241 = t237 + cat_w(t240, Z1);
				let t242 = lda_u32(t241, live);
				let t243 = splat(536870912u32);
				let t244: R<1> = R([vandq_u32(t242[0], t243[0])]);
				let t245: R<1> = R([vcneq_u32(t244[0], t218[0])]);
				let t246 = splat(1073741824u32);
				let t247: R<1> = R([vandq_u32(x8[0], t246[0])]);
				let t248: R<1> = R([vcneq_u32(t247[0], t218[0])]);
				let t249: R<1> = R([vandq_u32(t245[0], t248[0])]);
				let t250: R<1> = R([vandq_u32(live[0], t249[0])]);
				if any(&t250) {
					let t251 = ix_on(t250, t37);
					let t252 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t251, 144);
					let t253: R<1>;
					let t254 = bits(&t250);
					if t254.count_ones() <= 2 {
						let t255 = core::mem::transmute::<R<2>, [u32; 32]>(t252);
						let t256 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t257 = [0u32; 16];
						let mut t258 = t254;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t255[16 + j] as u64) << 32 | t255[j] as u64) as usize as *const u8, t256[j]);
							t257[j] = t259;
						}
						t253 = core::mem::transmute::<[u32; 16], R<1>>(t257);
					} else {
						t253 = i6b371e870e33c626(l, lid0, t250, t252, x4);
					}
					let t260 = splat(1u32);
					let t261: R<1> = R([vsubq_u32(t253[0], t260[0])]);
					let t262: R<1> = R([vceqq_u32(x3[0], t261[0])]);
					let t263 = splat(2147483647u32);
					let t264: R<1> = R([vceqq_u32(x8[0], t263[0])]);
					let t265: R<1> = R([vorrq_u32(t262[0], t264[0])]);
					let t266: R<1> = R([vandq_u32(t250[0], t265[0])]);
					{
						let t267 = splat64(0i64 as u64);
						res = R(core::array::from_fn(|r| vbslq_u32(t266[0], t267[r], res[r])));
						live = R([vbicq_u32(live[0], t266[0])]);
					}
					let t268: R<1> = R([vandq_u32(t250[0], live[0])]);
					if any(&t268) {
						let t269: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
						x7 = R([vbslq_u32(t268[0], t269[0], x7[0])]);
						let t270 = splat(1073741823u32);
						let t271: R<1> = R([vandq_u32(x8[0], t270[0])]);
						x8 = R([vbslq_u32(t268[0], t271[0], x8[0])]);
					}
				}
				if any(&live) {
					let t272 = ix_on(live, t37);
					let t273 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t272, 144);
					let t274: R<1>;
					let t275 = bits(&live);
					if t275.count_ones() <= 2 {
						let t276 = core::mem::transmute::<R<2>, [u32; 32]>(t273);
						let t277 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t278 = [0u32; 16];
						let mut t279 = t275;
						while t279 != 0 {
							let j = t279.trailing_zeros() as usize;
							t279 &= t279 - 1;
							let t280 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t276[16 + j] as u64) << 32 | t276[j] as u64) as usize as *const u8, t277[j]);
							t278[j] = t280;
						}
						t274 = core::mem::transmute::<[u32; 16], R<1>>(t278);
					} else {
						t274 = i4e7f85ed6c92bde8(l, lid0, live, t273, x4);
					}
					let t281: R<1>;
					let t282 = bits(&live);
					if t282.count_ones() <= 2 {
						let t283 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let t284 = core::mem::transmute::<R<1>, [u32; 16]>(t274);
						let t285 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t286 = [0u32; 16];
						let mut t287 = t282;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t283[j], t284[j], t285[j] as i32);
							t286[j] = t288;
						}
						t281 = core::mem::transmute::<[u32; 16], R<1>>(t286);
					} else {
						t281 = ifb2ef948ef033061(l, lid0, live, x0b, x0i, x5, t274, x7);
					}
					x10 = t281;
					let t289 = ix_on(live, t37);
					let t290 = ld_u64(x0b as *const u8, t289, 144);
					let t291 = ix_on(live, t37);
					let t292 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t291, 144);
					let t293 = i207e83a83be27c4a(l, lid0, live, t290, t292, x5, x10, x8, x3);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t293[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `sk_page_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6872a027d986fbe8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i59dd0bb06de017a5(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `po_search`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68914ae9e66e00ef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> R<1> {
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
		let t4 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t3, 128);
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
			let t15 = ic3bcbd9097c69576(l, lid0, t12, x0, x1b, x1i, t14);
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
			let t47 = i3c3bd254541eab3d(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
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
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let t55 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
					let mut t56 = [0u32; 16];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[16 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = core::mem::transmute::<[u32; 16], R<1>>(t56);
				} else {
					t51 = i1374f4bac2504a9d(l, lid0, live, x3, x4, x6, x10);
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
								let t110 = id76add4bafb6ca73(l, lid0, t108, x0, x1b, x1i, x22, x18);
								t109 = R([vbslq_u32(t108[0], t110[0], t109[0])]);
							}
							let t111: R<1> = R([vandq_u32(t92[0], t109[0])]);
							{
								let t112 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x19 = R([vbslq_u32(t111[0], t112[0], x19[0])]);
							}
							let t113: R<1> = R([vandq_u32(t92[0], live[0])]);
							let t114 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t115 = t87;
						loop {
							let t116 = splat(x23);
							let t117: R<1> = R([vcltq_u32(t116[0], x6[0])]);
							t115 = R([vandq_u32(t115[0], t117[0])]);
							if !any(&t115) { break; }
							let mut t118 = Z1;
							let t119 = splat(114688u32);
							let t120: R<1> = R([vaddq_u32(x4[0], t119[0])]);
							let t121 = splat(x23);
							let t122: R<1> = R([vaddq_u32(t120[0], t121[0])]);
							let t123 = ix_on(t115, t122);
							x24 = ld_u8(x3 as *const u8, t123, 1);
							let t124: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))]);
							let t125: R<1> = R([vandq_u32(t124[0], t36[0])]);
							let t126: R<1> = R([vcneq_u32(t125[0], t0[0])]);
							let t127: R<1> = R([x24[0]]);
							let t128 = shrv64(x18, t127);
							let t129: R<1> = R([vandq_u32(t128[0], t36[0])]);
							let t130 = ne64(cat_w(t129, Z1), splat64(0u64));
							let t131: R<1> = R([vorrq_u32(t126[0], t130[0])]);
							let t132: R<1> = R([vandq_u32(t115[0], t131[0])]);
							if any(&t132) {
								t118 = R([vorrq_u32(t118[0], t132[0])]);
							}
							let t133: R<1> = R([vbicq_u32(vandq_u32(t115[0], live[0]), t118[0])]);
							if any(&t133) {
								let t134: R<1> = R([vandq_u32(t133[0], x19[0])]);
								let mut t135: R<1> = x19;
								if any(&t134) {
									let t136 = id76add4bafb6ca73(l, lid0, t134, x0, x1b, x1i, x24, x18);
									let t137: R<1> = R([vmvnq_u32(t136[0])]);
									t135 = R([vbslq_u32(t134[0], t137[0], t135[0])]);
								}
								let t138: R<1> = R([vandq_u32(t133[0], t135[0])]);
								if any(&t138) {
									t118 = R([vorrq_u32(t118[0], t138[0])]);
								}
								let t139: R<1> = R([vbicq_u32(vandq_u32(t133[0], live[0]), t118[0])]);
								if any(&t139) {
									let t140 = i569da5beb552cc80(l, lid0, t139, x0, x1b, x1i, x24, x18, &mut x25);
									let t141: R<1> = R([vcneq_u32(t140[0], t0[0])]);
									let t142: R<1> = R([vandq_u32(t139[0], t141[0])]);
									{
										let t143 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x20 = R([vbslq_u32(t142[0], t143[0], x20[0])]);
									}
								}
							}
							let t144: R<1> = R([vandq_u32(t115[0], live[0])]);
							let t145 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						x26 = 0u32;
						let mut t146 = t87;
						loop {
							let t147 = splat(x26);
							let t148: R<1> = R([vcltq_u32(t147[0], x6[0])]);
							t146 = R([vandq_u32(t146[0], t148[0])]);
							if !any(&t146) { break; }
							let mut t149 = Z1;
							let t150 = splat(114688u32);
							let t151: R<1> = R([vaddq_u32(x4[0], t150[0])]);
							let t152 = splat(x26);
							let t153: R<1> = R([vaddq_u32(t151[0], t152[0])]);
							let t154 = ix_on(t146, t153);
							x27 = ld_u8(x3 as *const u8, t154, 1);
							let t155: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x26 & 31) as i32)))]);
							let t156: R<1> = R([vandq_u32(t155[0], t36[0])]);
							let t157: R<1> = R([vcneq_u32(t156[0], t0[0])]);
							let t158: R<1> = R([x27[0]]);
							let t159 = shrv64(x18, t158);
							let t160: R<1> = R([vandq_u32(t159[0], t36[0])]);
							let t161 = ne64(cat_w(t160, Z1), splat64(0u64));
							let t162: R<1> = R([vorrq_u32(t157[0], t161[0])]);
							let t163: R<1> = R([vandq_u32(t146[0], t162[0])]);
							if any(&t163) {
								t149 = R([vorrq_u32(t149[0], t163[0])]);
							}
							let t164: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t149[0])]);
							if any(&t164) {
								let t165: R<1> = R([vandq_u32(t164[0], x19[0])]);
								let mut t166: R<1> = x19;
								if any(&t165) {
									let t167 = id76add4bafb6ca73(l, lid0, t165, x0, x1b, x1i, x27, x18);
									let t168: R<1> = R([vmvnq_u32(t167[0])]);
									t166 = R([vbslq_u32(t165[0], t168[0], t166[0])]);
								}
								let t169: R<1> = R([vandq_u32(t164[0], t166[0])]);
								if any(&t169) {
									t149 = R([vorrq_u32(t149[0], t169[0])]);
								}
								let t170: R<1> = R([vbicq_u32(vandq_u32(t164[0], live[0]), t149[0])]);
								if any(&t170) {
									let t171: R<1> = R([vandq_u32(t170[0], x20[0])]);
									let mut t172: R<1> = x20;
									if any(&t171) {
										let t173 = i569da5beb552cc80(l, lid0, t171, x0, x1b, x1i, x27, x18, &mut x28);
										let t174: R<1> = R([vceqq_u32(t173[0], t0[0])]);
										t172 = R([vbslq_u32(t171[0], t174[0], t172[0])]);
									}
									let t175: R<1> = R([vandq_u32(t170[0], t172[0])]);
									if any(&t175) {
										t149 = R([vorrq_u32(t149[0], t175[0])]);
									}
									let t176: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t149[0])]);
									if any(&t176) {
										let t177 = if56b4f8ccdbd3dd1(l, lid0, t176, x0, x1b, x1i, x27, x18);
										let t178 = iota(0u32);
										let t179 = ix_on(t176, t178);
										let t180 = ld_u32((t177.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t179, 48);
										let t181: R<1> = R([vceqq_u32(t180[0], t0[0])]);
										let t182: R<1> = R([vandq_u32(t176[0], t181[0])]);
										{
											let t183 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = R([vbslq_u32(t182[0], t183[0], res[0])]);
											live = R([vbicq_u32(live[0], t182[0])]);
										}
										let t184: R<1> = R([vbicq_u32(vandq_u32(t176[0], live[0]), t149[0])]);
										if any(&t184) {
											let t185: R<2>;
											let t186 = bits(&t184);
											if t186.count_ones() <= 2 {
												let t187 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
												let t188 = core::mem::transmute::<R<2>, [u32; 32]>(x17);
												let mut t189 = [0u32; 32];
												let mut t190 = t186;
												while t190 != 0 {
													let j = t190.trailing_zeros() as usize;
													t190 &= t190 - 1;
													let t191: *const u8 = ((t177.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t192 = if970ca69a8884664(l, lid0, splat(u32::MAX), t191, (t187[16 + j] as u64) << 32 | t187[j] as u64, (t188[16 + j] as u64) << 32 | t188[j] as u64);
													let t193: u64 = t192;
													t189[j] = t193 as u32;
													t189[16 + j] = (t193 >> 32) as u32;
												}
												t185 = core::mem::transmute::<[u32; 32], R<2>>(t189);
											} else {
												t185 = ib96c0cc276989e1c(l, lid0, t184, t177.as_ptr() as *const u8, 0u32, x16, x17);
											}
											x30 = t185;
											let t194 = ix_on(t184, t178);
											let t195 = ld_u64((t177.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t194, 48);
											let t196: R<2>;
											let t197 = bits(&t184);
											if t197.count_ones() <= 2 {
												let t198 = core::mem::transmute::<R<2>, [u32; 32]>(x17);
												let t199 = core::mem::transmute::<R<2>, [u32; 32]>(t195);
												let mut t200 = [0u32; 32];
												let mut t201 = t197;
												while t201 != 0 {
													let j = t201.trailing_zeros() as usize;
													t201 &= t201 - 1;
													let t202 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t198[16 + j] as u64) << 32 | t198[j] as u64, (t199[16 + j] as u64) << 32 | t199[j] as u64);
													let t203: u64 = t202;
													t200[j] = t203 as u32;
													t200[16 + j] = (t203 >> 32) as u32;
												}
												t196 = core::mem::transmute::<[u32; 32], R<2>>(t200);
											} else {
												t196 = ia210ed33ad3fda8d(l, lid0, t184, x17, t195);
											}
											x31 = t196;
											let t204: R<1> = R([x27[0]]);
											let t205 = shlv64(splat64(1u64), t204);
											x32 = x18 | t205;
											let t206 = i3c3bd254541eab3d(l, lid0, t184, x0, x1b, x1i, &mut x32, &mut x30, &mut x31);
											let t207: R<1> = R([vmvnq_u32(t206[0])]);
											let t208: R<1> = R([vandq_u32(t184[0], t207[0])]);
											{
												let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												res = R([vbslq_u32(t208[0], t209[0], res[0])]);
												live = R([vbicq_u32(live[0], t208[0])]);
											}
											let t210: R<1> = R([vbicq_u32(vandq_u32(t184[0], live[0]), t149[0])]);
											if any(&t210) {
												let t211: R<1>;
												let t212 = bits(&t210);
												if t212.count_ones() <= 2 {
													let t213 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t214 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let t215 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
													let mut t216 = [0u32; 16];
													let mut t217 = t212;
													while t217 != 0 {
														let j = t217.trailing_zeros() as usize;
														t217 &= t217 - 1;
														let t218 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t213[j], t214[j], (t215[16 + j] as u64) << 32 | t215[j] as u64);
														t216[j] = t218;
													}
													t211 = core::mem::transmute::<[u32; 16], R<1>>(t216);
												} else {
													t211 = i1374f4bac2504a9d(l, lid0, t210, x3, x4, x6, x32);
												}
												x33 = t211;
												let t219: R<1> = R([vmulq_u32(t59[0], x33[0])]);
												x34 = R([vaddq_u32(x4[0], t219[0])]);
												let t220 = ix_on(t210, x34);
												let t221 = ld_u64(x3 as *const u8, t220, 1);
												let t222 = lt64(x30, t221);
												let t223: R<1> = R([vandq_u32(t210[0], t222[0])]);
												{
													let t224 = words1(x34);
													stj_u64(t223, x30, |j| (x3 as *mut u8).add(t224[j] as usize * 1));
													let t225: R<1> = R([vaddq_u32(x34[0], t65[0])]);
													let t226 = words1(t225);
													stj_u64(t223, x31, |j| (x3 as *mut u8).add(t226[j] as usize * 1));
													let t227: R<1> = R([vaddq_u32(x34[0], t70[0])]);
													let t228 = words1(t227);
													stj_u64(t223, x32, |j| (x3 as *mut u8).add(t228[j] as usize * 1));
													let t229 = splat(x26.wrapping_shl(16u32 as u32));
													let t230: R<1> = R([vorrq_u32(x14[0], t229[0])]);
													let t231: R<1> = R([vaddq_u32(x4[0], t73[0])]);
													let t232: R<1> = R([vmulq_u32(t75[0], x33[0])]);
													let t233: R<1> = R([vaddq_u32(t231[0], t232[0])]);
													let t234 = words1(t233);
													stj_u32(t223, t230, |j| (x3 as *mut u8).add(t234[j] as usize * 1));
												}
											}
										}
									}
								}
							}
							let t235: R<1> = R([vandq_u32(t146[0], live[0])]);
							let t236 = x26;
							x26 = x26.wrapping_add(1u32);
							t146 = R([vandq_u32(t146[0], live[0])]);
						}
					}
					let t237: R<1> = R([vandq_u32(t80[0], live[0])]);
					let t238 = x14;
					x14 = R([vsubq_u32(x14[0], t237[0])]);
					t80 = R([vandq_u32(t80[0], live[0])]);
				}
				if any(&live) {
					x35 = R([vsubq_u32(x8[0], t36[0])]);
					let t239: R<1> = R([vmulq_u32(t59[0], x35[0])]);
					let t240: R<1> = R([vaddq_u32(x4[0], t239[0])]);
					let t241 = ix_on(live, t240);
					let t242 = ld_u64(x3 as *const u8, t241, 1);
					let t243 = eq64(t242, splat64(18446744073709551615u64));
					let t244: R<1> = R([vandq_u32(live[0], t243[0])]);
					{
						let t245 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t244[0], t245[0], res[0])]);
						live = R([vbicq_u32(live[0], t244[0])]);
					}
					if any(&live) {
						x36 = R([vbslq_u32(live[0], t0[0], x36[0])]);
						x37 = R([vbslq_u32(live[0], x35[0], x37[0])]);
						let mut t246 = live;
						loop {
							let t247 = bits(&t246);
							if t247.count_ones() <= 2 {
								let mut t248 = t247;
								while t248 != 0 {
									let j = t248.trailing_zeros() as usize;
									t248 &= t248 - 1;
									let t249 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let mut x4_j: u32 = t249[j];
									let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
									let mut x36_j: u32 = t250[j];
									let t251 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
									let mut x37_j: u32 = t251[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t252 = x36_j;
										x36_j = x36_j.wrapping_add(1u32);
										x37_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t253 = words1(x36);
									t253[j] = x36_j as u32;
									x36 = regs1(t253);
									let mut t254 = words1(x37);
									t254[j] = x37_j as u32;
									x37 = regs1(t254);
								}
								break;
							}
							let t255: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t256: R<1> = R([vmulq_u32(t75[0], x37[0])]);
							let t257: R<1> = R([vaddq_u32(t255[0], t256[0])]);
							let t258 = ix_on(t246, t257);
							let t259 = ld_u32(x3 as *const u8, t258, 1);
							let t260: R<1> = R([vcneq_u32(t259[0], t78[0])]);
							t246 = R([vandq_u32(t246[0], t260[0])]);
							if !any(&t246) { break; }
							let t261 = x36;
							x36 = R([vsubq_u32(x36[0], t246[0])]);
							let t262: R<1> = R([vandq_u32(t246[0], live[0])]);
							if any(&t262) {
								let t263: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t264: R<1> = R([vmulq_u32(t75[0], x37[0])]);
								let t265: R<1> = R([vaddq_u32(t263[0], t264[0])]);
								let t266 = ix_on(t262, t265);
								let t267 = ld_u32(x3 as *const u8, t266, 1);
								let t268 = splat(65535u32);
								x37 = R([vandq_u32(t267[0], t268[0])]);
							}
						}
						x38 = R(core::array::from_fn(|r| vbslq_u32(live[0], t46[r], x38[r])));
						x39 = R([vbslq_u32(live[0], x36[0], x39[0])]);
						x40 = R([vbslq_u32(live[0], x35[0], x40[0])]);
						let mut t269 = live;
						loop {
							let t270: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t271: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t272: R<1> = R([vaddq_u32(t270[0], t271[0])]);
							let t273 = ix_on(t269, t272);
							let t274 = ld_u32(x3 as *const u8, t273, 1);
							let t275: R<1> = R([vcneq_u32(t274[0], t78[0])]);
							t269 = R([vandq_u32(t269[0], t275[0])]);
							if !any(&t269) { break; }
							let t276 = splat(114688u32);
							let t277: R<1> = R([vaddq_u32(x4[0], t276[0])]);
							let t278: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t279: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t280: R<1> = R([vaddq_u32(t278[0], t279[0])]);
							let t281 = ix_on(t269, t280);
							let t282 = ld_u32(x3 as *const u8, t281, 1);
							let t283: R<1> = R([vshlq_u32(t282[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
							let t284: R<1> = R([vaddq_u32(t277[0], t283[0])]);
							let t285 = ix_on(t269, t284);
							x41 = ld_u8(x3 as *const u8, t285, 1);
							let t286: R<1> = R([vsubq_u32(x39[0], t36[0])]);
							let t287 = x39;
							x39 = t286;
							let t288: R<1> = R([vandq_u32(x41[0], vdupq_n_u32(255))]);
							let t289 = iota(x1i);
							let t290 = ix_on(t269, t289);
							let t291 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t290, 128);
							let t292: R<1> = R([vaddq_u32(t291[0], t59[0])]);
							let t293: R<1> = R([vaddq_u32(t292[0], x39[0])]);
							let t294 = words1(t293);
							stj_u8(t269, t288, |j| (x5 as *mut u8).add(t294[j] as usize * 1));
							let t295: R<1> = R([x41[0]]);
							let t296 = shlv64(splat64(1u64), t295);
							let t297 = x38 | t296;
							x38 = R(core::array::from_fn(|r| vbslq_u32(t269[0], t297[r], x38[r])));
							let t298: R<1> = R([vandq_u32(t269[0], live[0])]);
							if any(&t298) {
								let t299: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t300: R<1> = R([vmulq_u32(t75[0], x40[0])]);
								let t301: R<1> = R([vaddq_u32(t299[0], t300[0])]);
								let t302 = ix_on(t298, t301);
								let t303 = ld_u32(x3 as *const u8, t302, 1);
								let t304 = splat(65535u32);
								x40 = R([vandq_u32(t303[0], t304[0])]);
							}
						}
						x42 = R([vbslq_u32(live[0], x36[0], x42[0])]);
						x43 = 0u32;
						loop {
							if !(x43 < 64u32) { break; }
							let t305 = shr64(x38, (x43 as u64) as u32);
							let t306: R<1> = R([vandq_u32(t305[0], t36[0])]);
							let t307 = eq64(cat_w(t306, Z1), splat64(0u64));
							let t308: R<1> = R([vandq_u32(live[0], t307[0])]);
							if any(&t308) {
								let t309 = iota(x1i);
								let t310 = ix_on(t308, t309);
								let t311 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t310, 128);
								let t312: R<1> = R([vaddq_u32(t311[0], t59[0])]);
								let t313: R<1> = R([vaddq_u32(t312[0], x42[0])]);
								let t314 = splat((x43 as u8) as u32);
								let t315 = words1(t313);
								stj_u8(t308, t314, |j| (x5 as *mut u8).add(t315[j] as usize * 1));
								let t316 = x42;
								x42 = R([vsubq_u32(x42[0], t308[0])]);
							}
							let t317 = x43;
							x43 = x43.wrapping_add(1u32);
						}
						let t318 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(live[0], t318[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wave_head_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68c5bfd9c0ca28a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i694e1522b53c85dd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i322688e35896253d(l, lid0, live, x0, x1, x2);
	let t1 = i134db8613b1ab0de(l, lid0, live, x0, t0);
	res = i034dcc8d62770ea2(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}


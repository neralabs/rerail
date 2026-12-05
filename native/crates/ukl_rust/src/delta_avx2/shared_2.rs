//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `square_map_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06340991c8c21469(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u64 = 0;
	let mut x36 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = (x33.wrapping_add(328usize) as *const u64).read_unaligned();
		(x34.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x35)));
		(x34.wrapping_add(328usize) as *mut u64).write_unaligned(x35);
		let t12 = (x33.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		let mut t13: R<2>;
		if all(&live) {
			let t14 = vld2q_u32((t12 as *const u32).add(0));
			t13 = R([t14.0, t14.1]);
		} else {
			let t15 = ix_on(live, t1);
			t13 = ld_u64(x33.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x36 = t13;
		let t16 = x36 * x36;
		let t17 = (x34.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), Reg2(t16[0], t16[1]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i063dfadfd87d1465(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `clif_f16_columns`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0678b266823c81a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i038efe0b189c8eaa(l, lid0, live, x0, x1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// `wv_end_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0693096afc36626d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32) -> R<1> {
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x5 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = ie87b9e27d1fb4d24(l, lid0, live, x0, x5);
	let t5: R<1> = R([vceqq_u32(t4[0], t1[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat(4294967295u32);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	if any(&t8) {
		let t10: R<1>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = iefafc038501827ae(l, lid0, splat(u32::MAX), x0, t12[j], x4);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = splat64(x0 as usize as u64);
			let t17 = splat(x4);
			t10 = i71e0454f40234285(l, lid0, t8, t16, x5, t17);
		}
		let t18: R<1>;
		let t19 = bits(&t8);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			let t24 = splat64(x0 as usize as u64);
			t18 = i7c06c1558ed043dc(l, lid0, t8, t24, t10);
		}
		let t25: R<1>;
		let t26 = bits(&t8);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = id5731f759ce68c43(l, lid0, t8, t31, t18);
		}
		t6 = R([vbslq_u32(t8[0], t25[0], t6[0])]);
	}
	res = t6;
	return res;
}

/// `wave_gate_pick_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06d0393c994c0526(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x35 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i556270d6317fc0ac(l, lid0, live, arg1, t12, 0u64 as u64 as usize as *const u8, 2u32, (arg2.wrapping_add(4usize) as *const u32).read_unaligned(), (arg2 as *const u32).read_unaligned());
		let t14 = i00230f7bb1e0d1f8(l, lid0, live, t13.as_ptr(), t1);
		let t15: R<1> = R([vmvnq_u32(t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		{
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		if any(&live) {
			x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x35 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x34.wrapping_add(320usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
			let t17 = splat(4u32);
			let t18: R<1> = R([vmulq_u32(t17[0], x35[0])]);
			let t19 = splat(384u32);
			let t20: R<1> = R([vaddq_u32(t19[0], t18[0])]);
			let t21 = words1(t20);
			stj_u32(live, t1, |j| (x34 as *mut u8).add(t21[j] as usize * 1));
		}
	}
}

/// `clif_tape_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06ea23ad160019b3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = i2d5a0ddb69daaaa8(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i163a5a1b34b4e629(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `i128_sub`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f9887af9339b8b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x1 as *const u64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x2_0: u64 = 0;
	let mut x2_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x2_0 = a0.wrapping_sub(a1);
	let t0: u32;
	if ((a0) < (a1)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	x2_8 = (a2 as u64).wrapping_sub(a3 as u64).wrapping_sub(t0 as u64) as i64;
	let mut t1 = [0u8; 16];
	(t1.as_mut_ptr().add(0) as *mut u64).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut i64).write_unaligned(x2_8);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `ch_round_chain`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i076f1104b8605280(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x3.wrapping_add(48u32).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 == x5;
	if !t0 {
		t0 = i64636761eb6ea6c8(l, lid0, live, x0, x1, x2, x4, x5);
	}
	res = t0;
	return res;
}

/// `runs_net_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i079795d72707e7ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibe37619447d73233(l, lid0, live, x0);
	res = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(t0.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as usize))));
	return res;
}

/// `wv_level`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07e6d6efb48d61c2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3b: *const u8, x3i: u32, x4: *const u8, x5: u32) -> R<2> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z1; 6];
	let [mut x9, mut x15, mut x16] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i8b008846a4031683(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = icc9becc11837d33d(l, lid0, live, x0, x1, x2, x4, t1, x3b, x3i);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t11 = live;
	let mut t12 = Z1;
	loop {
		let t13 = splat(x10);
		let t14: R<1> = R([vcltq_u32(t13[0], x7[0])]);
		t11 = R([vandq_u32(vbicq_u32(t11[0], t12[0]), t14[0])]);
		if !any(&t11) { break; }
		let mut t15 = Z1;
		let t16: R<1>;
		let t17 = bits(&t11);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t18[j], x10);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			let t22 = splat64(x1 as usize as u64);
			let t23 = splat(x10);
			t16 = i71e0454f40234285(l, lid0, t11, t22, x6, t23);
		}
		x11 = t16;
		let t24: R<1>;
		let t25 = bits(&t11);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t26[j]);
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
		} else {
			let t30 = splat64(x1 as usize as u64);
			t24 = ie3f59bb709e17b41(l, lid0, t11, t30, x11);
		}
		let t31: R<1>;
		let t32 = bits(&t11);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i094ffa6fb960e195(l, lid0, splat(u32::MAX), t33[j]);
				t34[j] = if t36 { u32::MAX } else { 0 };
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
		} else {
			t31 = i432ee795c44c84ee(l, lid0, t11, t24);
		}
		let t37: R<1> = R([vandq_u32(t11[0], t31[0])]);
		if any(&t37) {
			t12 = R([vorrq_u32(t12[0], t37[0])]);
		}
		let t38: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t15[0])]);
		if any(&t38) {
			let t39: R<1>;
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t42 = [0u32; 8];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t41[j]);
					t42[j] = t44;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				t39 = iad5df55d7c5124bd(l, lid0, t38, t45, x11);
			}
			let t46 = splat(4294967295u32);
			let t47: R<1> = R([vceqq_u32(t39[0], t46[0])]);
			let t48: R<1> = R([vbicq_u32(t38[0], t47[0])]);
			let mut t49: R<1> = t47;
			if any(&t48) {
				let t50: R<1>;
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t53 = [0u32; 8];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x1, t52[j]);
						t53[j] = t55;
					}
					t50 = core::mem::transmute::<[u32; 8], R<1>>(t53);
				} else {
					let t56 = splat64(x1 as usize as u64);
					t50 = i1501218a68f73c85(l, lid0, t48, t56, x11);
				}
				let t57 = splat(255u32);
				let t58: R<1> = R([vcneq_u32(t50[0], t57[0])]);
				t49 = R([vbslq_u32(t48[0], t58[0], t49[0])]);
			}
			let t59: R<1> = R([vbicq_u32(t38[0], t49[0])]);
			let mut t60: R<1> = t49;
			if any(&t59) {
				let t61: R<1>;
				let t62 = bits(&t59);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t64 = [0u32; 8];
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t63[j]);
						t64[j] = t66;
					}
					t61 = core::mem::transmute::<[u32; 8], R<1>>(t64);
				} else {
					let t67 = splat64(x1 as usize as u64);
					t61 = ie3f59bb709e17b41(l, lid0, t59, t67, x11);
				}
				let t68 = splat(7u32);
				let t69: R<1> = R([vceqq_u32(t61[0], t68[0])]);
				t60 = R([vbslq_u32(t59[0], t69[0], t60[0])]);
			}
			let t70: R<1> = R([vandq_u32(t38[0], t60[0])]);
			if any(&t70) {
				t15 = R([vorrq_u32(t15[0], t70[0])]);
			}
			let t71: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t38[0], live[0]), t12[0]), t15[0])]);
			if any(&t71) {
				let t72: R<1>;
				let t73 = bits(&t71);
				if t73.count_ones() <= 2 {
					let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t75 = [0u32; 8];
					let mut t76 = t73;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x1, t74[j]);
						t75[j] = t77;
					}
					t72 = core::mem::transmute::<[u32; 8], R<1>>(t75);
				} else {
					let t78 = splat64(x1 as usize as u64);
					t72 = i7c06c1558ed043dc(l, lid0, t71, t78, x11);
				}
				let t79: R<1>;
				let t80 = bits(&t71);
				if t80.count_ones() <= 2 {
					let t81 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
					let mut t82 = [0u32; 8];
					let mut t83 = t80;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x2, t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t84[0]);
					}
					t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
				} else {
					let t85 = splat64(x2 as usize as u64);
					t79 = id5731f759ce68c43(l, lid0, t71, t85, t72);
				}
				x12 = t79;
				let t86: R<1> = R([vceqq_u32(x12[0], t46[0])]);
				let t87: R<1> = R([vbicq_u32(t71[0], t86[0])]);
				let mut t88: R<1> = t86;
				if any(&t87) {
					let t89: R<1>;
					let t90 = bits(&t87);
					if t90.count_ones() <= 2 {
						let t91 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t92 = [0u32; 8];
						let mut t93 = t90;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t91[j], 4u32);
							t92[j] = t94;
						}
						t89 = core::mem::transmute::<[u32; 8], R<1>>(t92);
					} else {
						let t95 = splat64(x2 as usize as u64);
						t89 = i5fc9e3d704c246fd(l, lid0, t87, t95, x12, 4u32);
					}
					let t96: R<1> = R([vceqq_u32(t89[0], t46[0])]);
					t88 = R([vbslq_u32(t87[0], t96[0], t88[0])]);
				}
				let t97: R<1> = R([vbicq_u32(t71[0], t88[0])]);
				let mut t98: R<1> = t88;
				if any(&t97) {
					let t99: R<1>;
					let t100 = bits(&t97);
					if t100.count_ones() <= 2 {
						let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t102 = [0u32; 8];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t101[j], 4u32);
							t102[j] = t104;
						}
						t99 = core::mem::transmute::<[u32; 8], R<1>>(t102);
					} else {
						let t105 = splat64(x2 as usize as u64);
						t99 = i5fc9e3d704c246fd(l, lid0, t97, t105, x12, 4u32);
					}
					let t106: R<1>;
					let t107 = bits(&t97);
					if t107.count_ones() <= 2 {
						let t108 = core::mem::transmute::<R<1>, [u32; 8]>(t99);
						let mut t109 = [0u32; 8];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x2, t108[j]);
							t109[j] = if t111 { u32::MAX } else { 0 };
						}
						t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
					} else {
						let t112 = splat64(x2 as usize as u64);
						t106 = i34384edc517d1117(l, lid0, t97, t112, t99);
					}
					let t113: R<1> = R([vmvnq_u32(t106[0])]);
					t98 = R([vbslq_u32(t97[0], t113[0], t98[0])]);
				}
				let t114: R<1> = R([vandq_u32(t71[0], t98[0])]);
				if any(&t114) {
					t15 = R([vorrq_u32(t15[0], t114[0])]);
				}
				let t115: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t71[0], live[0]), t12[0]), t15[0])]);
				if any(&t115) {
					let t116: R<1>;
					let t117 = bits(&t115);
					if t117.count_ones() <= 2 {
						let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
						let mut t119 = [0u32; 8];
						let mut t120 = t117;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t118[j]);
							t119[j] = t121;
						}
						t116 = core::mem::transmute::<[u32; 8], R<1>>(t119);
					} else {
						let t122 = splat64(x1 as usize as u64);
						t116 = iad5df55d7c5124bd(l, lid0, t115, t122, x11);
					}
					let t123 = splat(4u32);
					let t124: R<1> = R([vaddq_u32(t123[0], t116[0])]);
					let t125: R<1>;
					let t126 = bits(&t115);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 8]>(t124);
						let mut t128 = [0u32; 8];
						let mut t129 = t126;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t127[j]);
							t128[j] = t130;
						}
						t125 = core::mem::transmute::<[u32; 8], R<1>>(t128);
					} else {
						let t131 = splat64(x4 as usize as u64);
						t125 = i5eb6b67aede8ef98(l, lid0, t115, t131, t1, t124);
					}
					let t132 = ix_on(t115, t125);
					x13 = ld_u32(x4 as *const u8, t132, 1);
					let t133: R<1>;
					let t134 = bits(&t115);
					if t134.count_ones() <= 2 {
						let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
						let mut t136 = [0u32; 8];
						let mut t137 = t134;
						while t137 != 0 {
							let j = t137.trailing_zeros() as usize;
							t137 &= t137 - 1;
							let t138 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t135[j]);
							t136[j] = t138;
						}
						t133 = core::mem::transmute::<[u32; 8], R<1>>(t136);
					} else {
						let t139 = splat64(x1 as usize as u64);
						t133 = i4e7f85ed6c92bde8(l, lid0, t115, t139, x11);
					}
					let t140 = splat(2u32);
					let t141: R<1> = R([vceqq_u32(t133[0], t140[0])]);
					let mut t142 = Z1;
					let t143: R<1> = R([vandq_u32(t115[0], t141[0])]);
					let t144: R<1> = R([vbicq_u32(t115[0], t141[0])]);
					if any(&t143) {
						let t145: R<1>;
						let t146 = bits(&t143);
						if t146.count_ones() <= 2 {
							let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t148 = [0u32; 8];
							let mut t149 = t146;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t147[j]);
								t148[j] = t150;
							}
							t145 = core::mem::transmute::<[u32; 8], R<1>>(t148);
						} else {
							let t151 = splat64(x2 as usize as u64);
							t145 = i7dd88f0bf58798ac(l, lid0, t143, t151, x3b, x3i, x12);
						}
						t142 = R([vbslq_u32(t143[0], t145[0], t142[0])]);
					}
					{
						t142 = R([vbslq_u32(t144[0], t46[0], t142[0])]);
					}
					x14 = t142;
					let t152: R<1> = R([vceqq_u32(x14[0], t46[0])]);
					let t153 = splat(2147483648u32);
					let t154: R<1> = R([vandq_u32(x13[0], t153[0])]);
					let t155: R<1> = R([vcneq_u32(t154[0], t2[0])]);
					let t156: R<1> = R([vandq_u32(t152[0], t155[0])]);
					let t157: R<1> = R([vandq_u32(t115[0], t156[0])]);
					let mut t158: R<1> = t156;
					if any(&t157) {
						let t159: R<1>;
						let t160 = bits(&t157);
						if t160.count_ones() <= 2 {
							let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t162 = [0u32; 8];
							let mut t163 = t160;
							while t163 != 0 {
								let j = t163.trailing_zeros() as usize;
								t163 &= t163 - 1;
								let t164 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t161[j]);
								t162[j] = t164;
							}
							t159 = core::mem::transmute::<[u32; 8], R<1>>(t162);
						} else {
							let t165 = splat64(x2 as usize as u64);
							t159 = id4bd0a79f6cbb0c5(l, lid0, t157, t165, x3b, x3i, x12);
						}
						let t166: R<1> = R([vcneq_u32(t159[0], t46[0])]);
						t158 = R([vbslq_u32(t157[0], t166[0], t158[0])]);
					}
					let t167: R<1> = R([vandq_u32(t115[0], t158[0])]);
					if any(&t167) {
						let t168: R<1>;
						let t169 = bits(&t167);
						if t169.count_ones() <= 2 {
							let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t171 = [0u32; 8];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t170[j]);
								t171[j] = t173;
							}
							t168 = core::mem::transmute::<[u32; 8], R<1>>(t171);
						} else {
							let t174 = splat64(x2 as usize as u64);
							t168 = id4bd0a79f6cbb0c5(l, lid0, t167, t174, x3b, x3i, x12);
						}
						let t175: R<1>;
						let t176 = bits(&t167);
						if t176.count_ones() <= 2 {
							let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t178 = [0u32; 8];
							let mut t179 = t176;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t177[j]);
								t178[j] = t180;
							}
							t175 = core::mem::transmute::<[u32; 8], R<1>>(t178);
						} else {
							let t181 = splat64(x2 as usize as u64);
							t175 = id4bd0a79f6cbb0c5(l, lid0, t167, t181, x3b, x3i, x12);
						}
						let t182: R<2>;
						let t183 = bits(&t167);
						if t183.count_ones() <= 2 {
							let t184 = core::mem::transmute::<R<1>, [u32; 8]>(t175);
							let mut t185 = [0u32; 16];
							let mut t186 = t183;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), x0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t184[j]);
								let t188: u64 = t187 as usize as u64;
								t185[j] = t188 as u32;
								t185[8 + j] = (t188 >> 32) as u32;
							}
							t182 = core::mem::transmute::<[u32; 16], R<2>>(t185);
						} else {
							t182 = id13cb6c003de5f11(l, lid0, t167, x0, x3b, x3i, t175);
						}
						let t189: R<1>;
						let t190 = bits(&t167);
						if t190.count_ones() <= 2 {
							let t191 = core::mem::transmute::<R<2>, [u32; 16]>(t182);
							let mut t192 = [0u32; 8];
							let mut t193 = t190;
							while t193 != 0 {
								let j = t193.trailing_zeros() as usize;
								t193 &= t193 - 1;
								let t194 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t191[8 + j] as u64) << 32 | t191[j] as u64) as usize as *const u8);
								t192[j] = t194;
							}
							t189 = core::mem::transmute::<[u32; 8], R<1>>(t192);
						} else {
							t189 = i6cd760f636978dbc(l, lid0, t167, t182);
						}
						let t195 = splat(1u32);
						let t196: R<1> = R([vsubq_u32(t189[0], t195[0])]);
						let t197: R<2>;
						let t198 = bits(&t167);
						if t198.count_ones() <= 2 {
							let t199 = core::mem::transmute::<R<1>, [u32; 8]>(t168);
							let t200 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
							let t201 = core::mem::transmute::<R<1>, [u32; 8]>(t196);
							let mut t202 = [0u32; 16];
							let mut t203 = t198;
							while t203 != 0 {
								let j = t203.trailing_zeros() as usize;
								t203 &= t203 - 1;
								let t204 = i25e1400d01b3b8af(l, lid0, splat(u32::MAX), x0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t199[j], t200[j], t201[j]);
								let t205: u64 = t204 as u64;
								t202[j] = t205 as u32;
								t202[8 + j] = (t205 >> 32) as u32;
							}
							t197 = core::mem::transmute::<[u32; 16], R<2>>(t202);
						} else {
							t197 = i401af18c1b1ad69c(l, lid0, t167, x0, x3b, x3i, t168, x13, t196);
						}
						x15 = R(core::array::from_fn(|r| vbslq_u32(t167[0], t197[r], x15[r])));
					}
					let t206: R<1> = R([vbicq_u32(t115[0], t158[0])]);
					if any(&t206) {
						let t207: R<1> = R([vcneq_u32(x14[0], t46[0])]);
						let t208: R<1> = R([vandq_u32(t206[0], t207[0])]);
						if any(&t208) {
							let t209: R<2>;
							let t210 = bits(&t208);
							if t210.count_ones() <= 2 {
								let t211 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
								let mut t212 = [0u32; 16];
								let mut t213 = t210;
								while t213 != 0 {
									let j = t213.trailing_zeros() as usize;
									t213 &= t213 - 1;
									let t214 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), x0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t211[j]);
									let t215: u64 = t214 as usize as u64;
									t212[j] = t215 as u32;
									t212[8 + j] = (t215 >> 32) as u32;
								}
								t209 = core::mem::transmute::<[u32; 16], R<2>>(t212);
							} else {
								t209 = id13cb6c003de5f11(l, lid0, t208, x0, x3b, x3i, x14);
							}
							x16 = t209;
							let t216 = addrs_w(x16, t208);
							let t217: R<1>;
							let t218 = bits(&t208);
							if t218.count_ones() <= 2 {
								let t219 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let mut t220 = [0u32; 8];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t219[8 + j] as u64) << 32 | t219[j] as u64) as usize as *const u8);
									t220[j] = t222;
								}
								t217 = core::mem::transmute::<[u32; 8], R<1>>(t220);
							} else {
								t217 = i6cd760f636978dbc(l, lid0, t208, x16);
							}
							let t223 = splat(1u32);
							let t224: R<1> = R([vsubq_u32(t217[0], t223[0])]);
							let t225: R<2>;
							let t226 = bits(&t208);
							if t226.count_ones() <= 2 {
								let t227 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let t228 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
								let t229 = core::mem::transmute::<R<1>, [u32; 8]>(t224);
								let mut t230 = [0u32; 16];
								let mut t231 = t226;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t227[8 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8, t228[j], t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[8 + j] = (t233 >> 32) as u32;
								}
								t225 = core::mem::transmute::<[u32; 16], R<2>>(t230);
							} else {
								t225 = ida10d64194e4ab8c(l, lid0, t208, x16, x13, t224);
							}
							x15 = R(core::array::from_fn(|r| vbslq_u32(t208[0], t225[r], x15[r])));
						}
						let t234: R<1> = R([vbicq_u32(t206[0], t207[0])]);
						if any(&t234) {
							let t235: R<1>;
							let t236 = bits(&t234);
							if t236.count_ones() <= 2 {
								let t237 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
								let mut t238 = [0u32; 8];
								let mut t239 = t236;
								while t239 != 0 {
									let j = t239.trailing_zeros() as usize;
									t239 &= t239 - 1;
									let t240 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t237[j]);
									t238[j] = t240;
								}
								t235 = core::mem::transmute::<[u32; 8], R<1>>(t238);
							} else {
								let t241 = splat64(x1 as usize as u64);
								t235 = i4e7f85ed6c92bde8(l, lid0, t234, t241, x11);
							}
							let t242: R<1>;
							let t243 = bits(&t234);
							if t243.count_ones() <= 2 {
								let mut t244 = [0u32; 8];
								let mut t245 = t243;
								while t245 != 0 {
									let j = t245.trailing_zeros() as usize;
									t245 &= t245 - 1;
									let t246 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t244[j] = t246;
								}
								t242 = core::mem::transmute::<[u32; 8], R<1>>(t244);
							} else {
								let t247 = splat64(x4 as usize as u64);
								t242 = i5eb6b67aede8ef98(l, lid0, t234, t247, t1, t140);
							}
							let t248 = ix_on(t234, t242);
							let t249 = ld_u32(x4 as *const u8, t248, 1);
							let t250: R<1>;
							let t251 = bits(&t234);
							if t251.count_ones() <= 2 {
								let t252 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
								let t253 = core::mem::transmute::<R<1>, [u32; 8]>(t235);
								let t254 = core::mem::transmute::<R<1>, [u32; 8]>(t249);
								let mut t255 = [0u32; 8];
								let mut t256 = t251;
								while t256 != 0 {
									let j = t256.trailing_zeros() as usize;
									t256 &= t256 - 1;
									let t257: *const u8 = ((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256));
									let t258 = i1bd9421cf38d5430(l, lid0, splat(u32::MAX), t257, t252[j], t253[j], t254[j] as i32);
									t255[j] = t258;
								}
								t250 = core::mem::transmute::<[u32; 8], R<1>>(t255);
							} else {
								t250 = i15a4da2c85c3af68(l, lid0, t234, t10.as_ptr() as *const u8, 0u32, x12, t235, t249);
							}
							let t259: R<1>;
							let t260 = bits(&t234);
							if t260.count_ones() <= 2 {
								let t261 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
								let mut t262 = [0u32; 8];
								let mut t263 = t260;
								while t263 != 0 {
									let j = t263.trailing_zeros() as usize;
									t263 &= t263 - 1;
									let t264 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t261[j], 1u32);
									t262[j] = t264;
								}
								t259 = core::mem::transmute::<[u32; 8], R<1>>(t262);
							} else {
								let t265 = splat64(x2 as usize as u64);
								t259 = i5fc9e3d704c246fd(l, lid0, t234, t265, x12, 1u32);
							}
							let t266 = splat(1u32);
							let t267: R<1> = R([vsubq_u32(t259[0], t266[0])]);
							let t268 = ic1a56cf9cc48f4da(l, lid0, t234, x0, t250, x13, t267);
							x15 = R(core::array::from_fn(|r| vbslq_u32(t234[0], t268[r], x15[r])));
						}
					}
					let t269 = lt64s(x9, x15);
					let t270: R<1> = R([vandq_u32(t115[0], t269[0])]);
					{
						x9 = R(core::array::from_fn(|r| vbslq_u32(t270[0], x15[r], x9[r])));
					}
				}
			}
		}
		let t271: R<1> = R([vbicq_u32(vandq_u32(t11[0], live[0]), t12[0])]);
		let t272 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `names_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07fdbf7e0d3c8a06(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z1;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = ia53fe8d617784423(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i7a4bc596f7206bcc(l, lid0, live, t1, x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = splat(42u32);
	let t7: R<1> = R([vceqq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([vorrq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vshrq_n_u32::<31>(t8[0])]);
	let t10 = iota(0u32);
	let t11 = words1(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14: R<1> = R([vtstq_u32(t13[0], t13[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t14[0])]);
	let mut t16: R<1> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18: R<1> = R([vcgeq_u32(x2[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i4c7793472ccec27d(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t21 = i8f465e170aeb8d23(l, lid0, t19, x0, x1);
			}
			t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
		}
		t16 = R([vbslq_u32(t15[0], t20[0], t16[0])]);
	}
	let t27: R<1> = R([vshrq_n_u32::<31>(t16[0])]);
	let t28 = words1(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<1> = R([vmulq_u32(t10[0], vdupq_n_u32(56))]);
	let t31: R<1> = R([vmulhiq_u32(t10[0], vdupq_n_u32(56))]);
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = i381176e8544e72fe(l, lid0, live, t29, x1, t34);
	let t36: R<1> = R([vshrq_n_u32::<31>(t35[0])]);
	let t37 = words1(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0802e85d949ee57f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u64) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0811a12302195364(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `wave_gate_gate_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0827632f845502d8(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: bool = false;
	let mut x38: bool = false;
	let mut x39: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: *const u8 = core::ptr::null();
	let mut x48: u32 = 0;
	let [mut x41, mut x42, mut x43, mut x45, mut x46] = [Z1; 5];
	let [mut x35, mut x36, mut x40] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let mut t12 = live;
		let mut t13 = Z1;
		loop {
			let mut t14 = Z1;
			x33 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x34 = (arg2 as *const u32).read_unaligned();
			let mut t15: bool = x34 == 4u32;
			if !t15 {
				t15 = x34 == 3u32;
			}
			if t15 {
				let t16: R<2>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 16];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t21: u64 = t20 as usize as u64;
						t18[j] = t21 as u32;
						t18[8 + j] = (t21 >> 32) as u32;
					}
					t16 = core::mem::transmute::<[u32; 16], R<2>>(t18);
				} else {
					let t22 = i3263a9b19f7c8ac8(l, lid0, t12, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t16 = splat64(t22 as usize as u64);
				}
				let t23: R<1>;
				let t24 = bits(&t12);
				if t24.count_ones() <= 2 {
					let t25 = core::mem::transmute::<R<2>, [u32; 16]>(t16);
					let mut t26 = [0u32; 8];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = i95883d5f5c3defea(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8);
						t26[j] = t28;
					}
					t23 = core::mem::transmute::<[u32; 8], R<1>>(t26);
				} else {
					t23 = i48d9789a765007c4(l, lid0, t12, t16);
				}
				let t29 = splat(4u32);
				let t30: R<1> = R([vmulq_u32(t29[0], t23[0])]);
				let t31 = splat(384u32);
				let t32: R<1> = R([vaddq_u32(t31[0], t30[0])]);
				let t33 = cat_w(lo(t32), Z1);
				let t34 = i38b5c6db29ca8048(l, lid0, t12, arg5, 10u32, t33);
				if !(t34) {
					t13 = R([vorrq_u32(t13[0], t12[0])]);
				}
				let t35: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t14[0])]);
				if any(&t35) {
					let t36: R<2>;
					let t37 = bits(&t12);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t41: u64 = t40 as usize as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = core::mem::transmute::<[u32; 16], R<2>>(t38);
					} else {
						let t42 = i3263a9b19f7c8ac8(l, lid0, t12, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t36 = splat64(t42 as usize as u64);
					}
					let t43 = t36 + splat64(320u64);
					let t44 = Z1;
					sta_u32(t43, t12, t44);
					if ((x34) == (3u32)) {
						t13 = R([vorrq_u32(t13[0], t12[0])]);
					}
				}
			}
			let t45: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t14[0])]);
			if any(&t45) {
				let t46: R<2>;
				let t47 = bits(&t12);
				if t47.count_ones() <= 2 {
					let mut t48 = [0u32; 16];
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t51: u64 = t50 as usize as u64;
						t48[j] = t51 as u32;
						t48[8 + j] = (t51 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t48);
				} else {
					let t52 = i3263a9b19f7c8ac8(l, lid0, t12, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t46 = splat64(t52 as usize as u64);
				}
				x35 = t46;
				let t53 = addrs_w(x35, t12);
				let t54: R<2>;
				let t55 = bits(&t12);
				if t55.count_ones() <= 2 {
					let mut t56 = [0u32; 16];
					let mut t57 = t55;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t59: u64 = t58 as usize as u64;
						t56[j] = t59 as u32;
						t56[8 + j] = (t59 >> 32) as u32;
					}
					t54 = core::mem::transmute::<[u32; 16], R<2>>(t56);
				} else {
					let t60 = i3263a9b19f7c8ac8(l, lid0, t12, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t54 = splat64(t60 as usize as u64);
				}
				x36 = t54;
				let t61 = addrs_w(x36, t12);
				let t62 = x36 + splat64(352u64);
				let t63: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(352u64 as u64 as usize));
				let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
				let t65 = Z1;
				let t66: R<1> = R([vceqq_u32(t64[0], t65[0])]);
				let t67 = x36 + splat64(356u64);
				let t68: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(356u64 as u64 as usize));
				let t69 = ldj_u32(|j| (t68[j] as *const u8) as *const u8);
				let t70: R<1> = R([vcneq_u32(t69[0], t65[0])]);
				let t71: R<1> = R([vorrq_u32(t66[0], t70[0])]);
				let t72: R<1> = R([vandq_u32(t71[0], t12[0])]);
				if any(&t72) {
					t13 = R([vorrq_u32(t13[0], t12[0])]);
				}
				let t73: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t14[0])]);
				if any(&t73) {
					let t74 = x36 + splat64(324u64);
					let t75: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(324u64 as u64 as usize));
					let t76 = ldj_u32(|j| (t75[j] as *const u8) as *const u8);
					let t77: R<1> = R([vcneq_u32(t76[0], t65[0])]);
					let t78: R<1> = R([vandq_u32(t77[0], t12[0])]);
					if any(&t78) {
						let t79 = x36 + splat64(356u64);
						let t80: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(356u64 as u64 as usize));
						let t81 = splat(1u32);
						sta_u32(t79, t12, t81);
						t13 = R([vorrq_u32(t13[0], t12[0])]);
					}
					let t82: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t14[0])]);
					if any(&t82) {
						x37 = 0i32 != 0;
						x38 = 0i32 != 0;
						x39 = 0u32;
						't83: loop {
							if !(x39 < 8u32) { break; }
							't84: {
								let t85: R<1>;
								let t86 = bits(&t12);
								if t86.count_ones() <= 2 {
									let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x35);
									let mut t88 = [0u32; 8];
									let mut t89 = t86;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, x33.wrapping_mul(8u32).wrapping_add(x39));
										t88[j] = if t90 { u32::MAX } else { 0 };
									}
									t85 = core::mem::transmute::<[u32; 8], R<1>>(t88);
								} else {
									let t91 = splat(x33.wrapping_mul(8u32).wrapping_add(x39));
									t85 = i34384edc517d1117(l, lid0, t12, x35, t91);
								}
								let t92: R<1> = R([vmvnq_u32(t85[0])]);
								let t93: R<1> = R([vandq_u32(t92[0], t12[0])]);
								if any(&t93) {
									break 't84;
								}
								let t94: R<2>;
								let t95 = bits(&t12);
								if t95.count_ones() <= 2 {
									let mut t96 = [0u32; 16];
									let mut t97 = t95;
									while t97 != 0 {
										let j = t97.trailing_zeros() as usize;
										t97 &= t97 - 1;
										let t98: u32 = (arg1.wrapping_add((2u32.wrapping_add(x39) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t99 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t98);
										let t100: u64 = t99 as usize as u64;
										t96[j] = t100 as u32;
										t96[8 + j] = (t100 >> 32) as u32;
									}
									t94 = core::mem::transmute::<[u32; 16], R<2>>(t96);
								} else {
									let t101: u32 = (arg1.wrapping_add((2u32.wrapping_add(x39) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t102 = i3263a9b19f7c8ac8(l, lid0, t12, t0.as_ptr(), t101);
									t94 = splat64(t102 as usize as u64);
								}
								x40 = t94;
								let t103 = addrs_w(x40, t12);
								let t104: R<1>;
								let t105 = bits(&t12);
								if t105.count_ones() <= 2 {
									let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
									let mut t107 = [0u32; 8];
									let mut t108 = t105;
									while t108 != 0 {
										let j = t108.trailing_zeros() as usize;
										t108 &= t108 - 1;
										let t109 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
										t107[j] = if t109 { u32::MAX } else { 0 };
									}
									t104 = core::mem::transmute::<[u32; 8], R<1>>(t107);
								} else {
									t104 = i4b7806d9e7fd4f05(l, lid0, t12, x40);
								}
								x41 = t104;
								let mut t110 = Z1;
								let t111: R<1> = R([vandq_u32(t12[0], x41[0])]);
								let t112: R<1> = R([vbicq_u32(t12[0], x41[0])]);
								if any(&t111) {
									let t113: R<1>;
									let t114 = bits(&t111);
									if t114.count_ones() <= 2 {
										let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
										let mut t116 = [0u32; 8];
										let mut t117 = t114;
										while t117 != 0 {
											let j = t117.trailing_zeros() as usize;
											t117 &= t117 - 1;
											let t118 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
											t116[j] = t118;
										}
										t113 = core::mem::transmute::<[u32; 8], R<1>>(t116);
									} else {
										t113 = ifffd04008e69d207(l, lid0, t111, x40);
									}
									t110 = R([vbslq_u32(t111[0], t113[0], t110[0])]);
								}
								{
									t110 = R([vbslq_u32(t112[0], t65[0], t110[0])]);
								}
								x42 = t110;
								let mut t119 = Z1;
								let t120: R<1> = R([vandq_u32(t12[0], x41[0])]);
								let t121: R<1> = R([vbicq_u32(t12[0], x41[0])]);
								{
									let t122 = x40 + splat64(340u64);
									let t123: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add(340u64 as u64 as usize));
									let t124 = ldj_u32(|j| (t123[j] as *const u8) as *const u8);
									t119 = R([vbslq_u32(t120[0], t124[0], t119[0])]);
								}
								{
									t119 = R([vbslq_u32(t121[0], t65[0], t119[0])]);
								}
								x43 = t119;
								x44 = 384u32.wrapping_add(8u32.wrapping_mul(x39));
								let t125 = x36 + splat64(x44.wrapping_add(4u32) as u64);
								let t126: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add((x44.wrapping_add(4u32) as u64) as u64 as usize));
								x45 = ldj_u32(|j| (t126[j] as *const u8) as *const u8);
								let t127: R<1> = R([vcgtq_u32(x43[0], t65[0])]);
								let t128: R<1> = R([vandq_u32(t127[0], t12[0])]);
								if any(&t128) {
									x38 = 1i32 != 0;
								}
								let t129: R<1> = R([vcgtq_u32(x42[0], x45[0])]);
								let t130: R<1> = R([vandq_u32(t129[0], t12[0])]);
								if any(&t130) {
									x37 = 1i32 != 0;
								}
								if ((x34) == (2u32)) {
									let t131 = x36 + splat64(x44 as u64);
									let t132: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add((x44 as u64) as u64 as usize));
									sta_u32(t131, t12, x45);
									let t133 = x36 + splat64(x44.wrapping_add(4u32) as u64);
									let t134: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add((x44.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t133, t12, x42);
								}
							}
							let t135 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						if ((x34) == (2u32)) {
							t13 = R([vorrq_u32(t13[0], t12[0])]);
						}
						let t136: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t14[0])]);
						if any(&t136) {
							if x38 {
								let t137 = x36 + splat64(356u64);
								let t138: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(356u64 as u64 as usize));
								let t139 = splat(2u32);
								sta_u32(t137, t12, t139);
								t13 = R([vorrq_u32(t13[0], t12[0])]);
							}
							let t140: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t14[0])]);
							if any(&t140) {
								let t141 = x36 + splat64(364u64);
								let t142: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(364u64 as u64 as usize));
								let t143 = ldj_u32(|j| (t142[j] as *const u8) as *const u8);
								let t144 = splat(1u32);
								let t145: R<1> = R([vceqq_u32(t143[0], t144[0])]);
								let t146: R<1> = R([vandq_u32(t145[0], t12[0])]);
								if any(&t146) {
									let t147 = x36 + splat64(372u64);
									let t148: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(372u64 as u64 as usize));
									x46 = ldj_u32(|j| (t148[j] as *const u8) as *const u8);
									let t149 = x36 + splat64(372u64);
									let t150: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t149, t12, t65);
									let t151: R<1> = R([vcneq_u32(x46[0], t65[0])]);
									let t152: R<1> = R([vandq_u32(t151[0], t12[0])]);
									if any(&t152) {
										let t153 = splat(4294967295u32);
										let t154: R<1> = R([vsubq_u32(t153[0], x46[0])]);
										let t155 = x36 + splat64(368u64);
										let t156: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t155, t12, t154);
									} else {
										let t157 = x36 + splat64(364u64);
										let t158: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(364u64 as u64 as usize));
										let t159 = splat(2u32);
										sta_u32(t157, t12, t159);
									}
								} else {
									let t160 = x36 + splat64(364u64);
									let t161: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t160, t12, t65);
									if !(x37) {
										let t162 = x36 + splat64(356u64);
										let t163: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t162, t12, t144);
										t13 = R([vorrq_u32(t13[0], t12[0])]);
									}
								}
								let t164: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t14[0])]);
								if any(&t164) {
									let t165 = x36 + splat64(352u64);
									let t166: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(352u64 as u64 as usize));
									let t167 = ldj_u32(|j| (t166[j] as *const u8) as *const u8);
									let t168 = splat(1024u32);
									let t169: R<1> = R([vcgeq_u32(t167[0], t168[0])]);
									let t170: R<1> = R([vandq_u32(t169[0], t12[0])]);
									if any(&t170) {
										let t171 = x36 + splat64(356u64);
										let t172: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t171, t12, t144);
										id817d2ba14fb074b(l, lid0, t12, x36, arg5, 6u32);
										t13 = R([vorrq_u32(t13[0], t12[0])]);
									}
									let t173: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t14[0])]);
									if any(&t173) {
										let t174 = x36 + splat64(352u64);
										let t175: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(352u64 as u64 as usize));
										let t176 = ldj_u32(|j| (t175[j] as *const u8) as *const u8);
										let t177: R<1> = R([vaddq_u32(t176[0], t144[0])]);
										let t178 = x36 + splat64(352u64);
										let t179: [usize; 8] = core::array::from_fn(|j| t61[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t178, t12, t177);
									}
								}
							}
						}
					}
				}
			}
			t12 = R([vbicq_u32(t12[0], t13[0])]);
			if any(&t12) {
				let t180 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t12 = R([vandq_u32(t12[0], t180[0])]);
			}
			if !any(&t12) { break; }
		}
		x47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x48 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x48).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t181: bool = (x47.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t181 {
				t181 = (x47.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t182: u32;
			if t181 {
				t182 = 1u32;
			} else {
				t182 = 0u32;
			}
			let t183 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add((x48 as u64) as usize) as *mut u32).write_unaligned(t182);
		}
	}
}

/// `sk_rho`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i083ccc2c865f2306(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z1;
	let mut t1 = live;
	loop {
		let t2 = x1 & splat64(9223372036854775808u64);
		let t3 = eq64(t2, splat64(0u64));
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: u64 = (t6[8 + j] as u64) << 32 | t6[j] as u64;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t7[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t8 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t9 = words2(x1);
				t9[j] = x1_j as u32;
				t9[8 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs2(t9);
				let mut t10 = words1(x2);
				t10[j] = x2_j as u32;
				x2 = regs1(t10);
			}
			break;
		}
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = R([vsubq_u32(x2[0], t1[0])]);
	}
	let t12 = splat(1u32);
	res = R([vaddq_u32(x2[0], t12[0])]);
	return res;
}

/// `ow_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i087de23c2ce178a0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2611923443488327891u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 472);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i85f6fab0f1e482a8(l, lid0, t0, x0b, x0i, x1, t7);
		let t9 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x4)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(t8)))));
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t9[r], x4[r])));
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i089732c819d78a5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = (a1.wrapping_add(4usize) as *const u32).read_unaligned();
	} else {
		t0 = iae1f517d99912b43(l, lid0, live, a2, a3);
	}
	res = t0;
	return res;
}

/// `wave_filter_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08974fbd1a2ea7bc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_encsum_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08dece4c3ee2863e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = iaa81c77728185438(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia88c326129157283(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i970a5148cfafe7aa(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ic3a7852708b8ea4e(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		ie06f193f9c657192(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `phase_freeze`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08f3284cbfd8247b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = idd89a2e4db34e5d8(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = i5078e54ba99591d7(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `ic_words`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0923fb02808295b1(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `clif_tape_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i092f1bf7bb3c0580(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = ic634cbc977c4c412(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = i8c57997a88b01d44(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i093f72ec7bc4cac7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 280);
	let t3 = i5656b45604ae2b15(l, lid0, live, x0b, x0i, t2);
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(if true { u32::MAX } else { 0 });
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7 = iota(0u32);
		let t8 = ix_on(t5, t7);
		let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		let t10 = ix_on(t5, t7);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
		x6 = R([vsubq_u32(t9[0], t11[0])]);
		let t12: R<1>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t17 = i3990e01f627599df(l, lid0, splat(u32::MAX), t16);
				t14[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t12 = i30d6acc8b2717d64(l, lid0, t5, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t12;
		let t18: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t19: R<1> = R([vcltq_u32(x1[0], t18[0])]);
		let t20 = ix_on(t5, t0);
		let t21 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t20, 280);
		let t22 = splat(x5.wrapping_add(1u32));
		let t23: R<1> = R([vceqq_u32(t22[0], t21[0])]);
		let t24: R<1> = R([vorrq_u32(t19[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t5[0], t24[0])]);
		if any(&t25) {
			let t26: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t25[0], t26[0], (*x3)[0])]);
			let mut t27 = Z1;
			let t28: R<1> = R([vandq_u32(t25[0], (*x3)[0])]);
			let t29: R<1> = R([vbicq_u32(t25[0], (*x3)[0])]);
			if any(&t28) {
				let t30 = ix_on(t28, t7);
				let t31 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 80);
				let t32 = ix_on(t28, t7);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34: R<1>;
				let t35 = bits(&t28);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
						t37[j] = t39;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t34 = i802454d4e888592b(l, lid0, t28, t33);
				}
				let t40: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				let t41: R<1> = R([vsubq_u32(t40[0], x6[0])]);
				let t42: R<2>;
				let t43 = bits(&t28);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
					let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t41);
					let mut t46 = [0u32; 16];
					let mut t47 = t43;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
						let t49: u64 = t48 as u64;
						t46[j] = t49 as u32;
						t46[8 + j] = (t49 >> 32) as u32;
					}
					t42 = core::mem::transmute::<[u32; 16], R<2>>(t46);
				} else {
					let t50 = splat(1u32);
					t42 = i5f3bdfadb926e537(l, lid0, t28, t31, t41, t50);
				}
				let t51: R<1> = R([t42[0]]);
				t27 = R([vbslq_u32(t28[0], t51[0], t27[0])]);
			}
			if any(&t29) {
				let t52 = ix_on(t29, t7);
				let t53 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t52, 80);
				let t54: R<1> = R([vaddq_u32(t53[0], x1[0])]);
				t27 = R([vbslq_u32(t29[0], t54[0], t27[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t27[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			for j in 0..8 { if t55[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		let t56: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t56) {
			let t57: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t57[0])]);
			let t58 = ix_on(t56, t7);
			let t59 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t58, 80);
			let t60 = i5656b45604ae2b15(l, lid0, t56, x0b, x0i, t59);
			let t61 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
			for j in 0..8 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t62: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t63 = x5;
		x5 = x5.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	res
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094ffa6fb960e195(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 8u32;
	}
	res = t0;
	return res;
}

/// `delta_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096028717b329210(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(809911634u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4 = x0 + splat64(68u64);
	let t5 = lda_u32(t4, live);
	let t6 = Z1;
	let t7: R<1> = R([vcgtq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t3[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = x0 + splat64(72u64);
		let t13 = lda_u32(t12, t10);
		t9 = R([vbslq_u32(t10[0], t13[0], t9[0])]);
	}
	{
		let t14 = splat(4294967295u32);
		t9 = R([vbslq_u32(t11[0], t14[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `rl`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096e30986a79374c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i098502839088cdb2(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = if7f18efde2bee625(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = if7f18efde2bee625(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `change_rows_change_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09ae55043e69904d(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i94e6a163b6eb61cc(l, lid0, t0.as_ptr(), arg2, 0i32 != 0, t16, t17, 0u64 as u64 as usize as *const u8, x30, x31, shared, shared_x28);
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bdf89ea3589ef9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i643a5289eeffed96(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i5d06dee2753a6eb7(l, lid0, live, x0b, x0i, t0);
	res = i883bff4aeaa58933(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `cache_index_room`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bfa32b7b3a4511(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i12904d9fceec0513(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09f53cb045d44327(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i399dbabfb8ec6f3a(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = i5f3bdfadb926e537(l, lid0, live, t3, x1, x2);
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

/// `wv_of_stratum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a1c084d47459951(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0 = splat(if x3 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((x3) == (4294967295u32))) {
		let t1 = splat64(x0 as usize as u64);
		let t2 = i8b008846a4031683(l, lid0, live, t1, x2);
		let t3 = splat(12u32);
		let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = R([vceqq_u32(t6[0], t7[0])]);
	}
	res = t0;
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a332fcfd770ad8a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = idd567d67958a344a(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `wave_seed_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a33cd1ddcdf4ae4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a66febb6effb5a6(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ia6afb7b060f5c6fc(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ia6afb7b060f5c6fc(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `enc_dict_limit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ad452a6699a07a1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if a0 {
		res = 0u64;
		return res;
	}
	x1 = 0u64;
	x2 = 1u32;
	't0: loop {
		let t1: u32;
		if ((a1) < (32u32)) {
			t1 = a1;
		} else {
			t1 = 32u32;
		}
		if !(x2 < t1) { break; }
		't2: {
			x3 = i0923fb02808295b1(l, lid0, live, a2 as u64, x2);
			if ((x3) >= (a3)) {
				break 't2;
			}
			x4 = a3.wrapping_sub(x3).wrapping_sub(1u64).wrapping_mul(64u64).checked_div(a1 as u64).unwrap_or(0);
			x5 = 1u64.wrapping_shl((x2 as u64) as u32);
			let t3: u64;
			if ((x5) < (x4)) {
				t3 = x5;
			} else {
				t3 = x4;
			}
			x4 = t3;
			let t4: u64;
			if ((x4) > (x1)) {
				t4 = x4;
			} else {
				t4 = x1;
			}
			x1 = t4;
		}
		let t5 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `ch_w64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0adfd6447a528047(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ae285d1ecdc03a0(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x56 = [[0u8; 128]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x41, mut x42, mut x45, mut x46, mut x47, mut x48, mut x49, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59] = [Z1; 14];
	let mut x51 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x37 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(x37 as *const u8, t15, 1);
		let t17: R<1> = R([vshlq_u32(t16[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t18 = splat(6u32);
		let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			x39 = (arg2 as *const u32).read_unaligned();
			x40 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x41 = i0693096afc36626d(l, lid0, live, x33, x36, x37, t1, x39);
			let t21 = splat64(x37 as usize as u64);
			let t22 = Z1;
			let t23 = i5eb6b67aede8ef98(l, lid0, live, t21, t1, t22);
			let t24 = ix_on(live, t23);
			let t25 = ld_u32(x37 as *const u8, t24, 1);
			let t26 = splat64(x33 as usize as u64);
			let t27 = splat(x39);
			x42 = i71e0454f40234285(l, lid0, live, t26, t25, t27);
			x43 = (x38.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t28 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t30 = i556270d6317fc0ac(l, lid0, live, arg1, t28, t29, 5u32, x40, 2u32);
			let t31 = splat64(x37 as usize as u64);
			let t32 = splat(2u32);
			let t33 = i5eb6b67aede8ef98(l, lid0, live, t31, t1, t32);
			let t34 = ix_on(live, t33);
			x45 = ld_u32(x37 as *const u8, t34, 1);
			let t35 = i3532b192a3d98f53(l, lid0, live, x33, x36, x37, t1, x39);
			let t36 = splat(4294967295u32);
			x46 = R([vcneq_u32(t35[0], t36[0])]);
			x47 = ia53339eb93255292(l, lid0, live, x33, x36, x37, t1, x39, x40);
			let t37 = i71136973a549ba16(l, lid0, live, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x47);
			let t38 = splat(x43);
			x48 = R([vandq_u32(t37[0], t38[0])]);
			x49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x50 = 0u32;
			let mut t39 = live;
			let mut t40 = Z1;
			loop {
				let t41 = splat(if x50 <= x43 { u32::MAX } else { 0 });
				t39 = R([vandq_u32(vbicq_u32(t39[0], t40[0]), t41[0])]);
				if !any(&t39) { break; }
				let t42 = splat(16u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x48[0])]);
				let t44: R<1> = R([t43[0]]);
				let t45 = splat64(x38.wrapping_add(384usize) as usize as u64) + cat_w(t44, Z1);
				x51 = cat_w(lo(t45), hi(t45));
				let t46 = addrs_w(x51, t39);
				x52 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t39)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x51)))));
				let t47: R<1> = R([vceqq_u32(x52[0], t22[0])]);
				let t48: R<1> = R([vandq_u32(t39[0], t47[0])]);
				{
					let t49 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t48)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x51)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::seq::<u32, 8>(x32.wrapping_add(1u32) as u32))));
					x52 = R([vbslq_u32(t48[0], t49[0], x52[0])]);
				}
				let t50: R<1> = R([vceqq_u32(x52[0], t22[0])]);
				let t51: R<1> = R([vandq_u32(t39[0], t50[0])]);
				if any(&t51) {
					let t52 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x49 = R([vbslq_u32(t51[0], t52[0], x49[0])]);
					t40 = R([vorrq_u32(t40[0], t51[0])]);
				}
				let t53: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				if any(&t53) {
					let t54 = splat(1u32);
					let t55: R<1> = R([vsubq_u32(x52[0], t54[0])]);
					let t56 = i2712ce8cca0279a9(l, lid0, t53, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x47, t55, x39, x40);
					let t57: R<1> = R([vandq_u32(t53[0], t56[0])]);
					if any(&t57) {
						t40 = R([vorrq_u32(t40[0], t57[0])]);
					}
					let t58: R<1> = R([vbicq_u32(vandq_u32(t53[0], live[0]), t40[0])]);
					if any(&t58) {
						let t59: R<1> = R([vaddq_u32(x48[0], t54[0])]);
						let t60 = splat(x43);
						let t61: R<1> = R([vandq_u32(t59[0], t60[0])]);
						x48 = R([vbslq_u32(t58[0], t61[0], x48[0])]);
					}
				}
				let t62: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				let t63 = x50;
				x50 = x50.wrapping_add(1u32);
			}
			let t64: R<1> = R([vandq_u32(live[0], x46[0])]);
			{
				let t65 = splat(4u32);
				let t66: R<1> = R([vmulq_u32(t65[0], x48[0])]);
				let t67 = splat(1u32);
				let t68: R<1> = R([vaddq_u32(t66[0], t67[0])]);
				let t69: R<1> = R([vmulq_u32(t65[0], t68[0])]);
				let t70 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t64)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x38.wrapping_add(384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t69))), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x45)))));
				x53 = R([vbslq_u32(t64[0], x49[0], x53[0])]);
			}
			let t71: R<1> = R([vbicq_u32(live[0], x46[0])]);
			if any(&t71) {
				let t72 = splat(2147483647u32);
				x54 = R([vandq_u32(x47[0], t72[0])]);
				let t73 = splat(x40.wrapping_mul(8u32));
				let t74: R<1> = R([vaddq_u32(t73[0], x54[0])]);
				let t75: R<1>;
				let t76 = bits(&t71);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x36, t77[j]);
						t78[j] = if t80 { u32::MAX } else { 0 };
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					let t81 = splat64(x36 as usize as u64);
					t75 = i34384edc517d1117(l, lid0, t71, t81, t74);
				}
				x55 = t75;
				let t82: R<1> = R([vandq_u32(t71[0], x55[0])]);
				if any(&t82) {
					let t83 = splat(4u32);
					let t84: R<1> = R([vmulq_u32(t83[0], x48[0])]);
					let t85: R<1> = R([vaddq_u32(t84[0], t32[0])]);
					let t86: R<1> = R([vmulq_u32(t83[0], t85[0])]);
					let t87 = i504e432fa8450d31(l, lid0, t82, t0.as_ptr(), x33, x36, t30.as_ptr(), x37, x32);
					let t88: R<1> = R([t87[0]]);
					let t89: R<1> = R([vsubq_u32(t36[0], t88[0])]);
					let t90 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t82)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x38.wrapping_add(384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t86))), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t89)))));
				}
				let t91: R<1> = R([vmvnq_u32(x49[0])]);
				let t92: R<1> = R([vandq_u32(t71[0], t91[0])]);
				{
					let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x53 = R([vbslq_u32(t92[0], t93[0], x53[0])]);
				}
				let t94: R<1> = R([vbicq_u32(t71[0], t91[0])]);
				if any(&t94) {
					let t95 = splat(if (t30.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t96: R<1> = R([vandq_u32(x55[0], t95[0])]);
					let t97: R<1> = R([vandq_u32(t94[0], t96[0])]);
					if any(&t97) {
						x57 = i49941f676b708af7(l, lid0, t97, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, t1, x42, x56.as_mut_ptr() as *const u8, 0u32);
						let t98 = splat64(x36 as usize as u64);
						x58 = ice392567592f1bb2(l, lid0, t97, t0.as_ptr(), t98, t30.as_ptr(), x54, x56.as_mut_ptr() as *const u8, 0u32, x57);
						let t99: R<1> = R([vcneq_u32(x41[0], t36[0])]);
						let t100: R<1> = R([vandq_u32(t97[0], t99[0])]);
						let mut t101: R<1> = t99;
						if any(&t100) {
							let t102 = i4daa46dbb56d055d(l, lid0, t100, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, x32, x42, x41);
							let t103: R<1> = R([vcneq_u32(t102[0], t36[0])]);
							t101 = R([vbslq_u32(t100[0], t103[0], t101[0])]);
						}
						x59 = t101;
						let t104 = splat(0i32 as u32);
						let t105: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x45[0]), vreinterpretq_s32_u32(t104[0]))]);
						let t106: R<1> = R([vandq_u32(t97[0], t105[0])]);
						{
							let t107: R<1> = R([vceqq_u32(x58[0], t22[0])]);
							let t108: R<1> = R([vandq_u32(t107[0], x59[0])]);
							x53 = R([vbslq_u32(t106[0], t108[0], x53[0])]);
						}
						let t109: R<1> = R([vbicq_u32(t97[0], t105[0])]);
						if any(&t109) {
							let t110: R<1> = R([vceqq_u32(x58[0], t22[0])]);
							let t111: R<1> = R([vandq_u32(t109[0], t110[0])]);
							{
								let t112: R<1> = R([vmvnq_u32(x59[0])]);
								x53 = R([vbslq_u32(t111[0], t112[0], x53[0])]);
							}
							let t113: R<1> = R([vbicq_u32(t109[0], t110[0])]);
							if any(&t113) {
								let t114 = splat(2147483648u32);
								let t115: R<1> = R([vandq_u32(x58[0], t114[0])]);
								let t116: R<1> = R([vceqq_u32(t115[0], t22[0])]);
								let t117: R<1> = R([vandq_u32(t113[0], t116[0])]);
								let mut t118: R<1> = t116;
								if any(&t117) {
									let t119: R<2>;
									let t120 = bits(&t117);
									if t120.count_ones() <= 2 {
										let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
										let mut t122 = [0u32; 16];
										let mut t123 = t120;
										while t123 != 0 {
											let j = t123.trailing_zeros() as usize;
											t123 &= t123 - 1;
											let t124 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), t0.as_ptr(), t30.as_ptr(), t121[j]);
											let t125: u64 = t124 as usize as u64;
											t122[j] = t125 as u32;
											t122[8 + j] = (t125 >> 32) as u32;
										}
										t119 = core::mem::transmute::<[u32; 16], R<2>>(t122);
									} else {
										t119 = ib3c78ed2b024bbcd(l, lid0, t117, t0.as_ptr(), t30.as_ptr(), x54);
									}
									let t126 = splat(268435455u32);
									let t127: R<1> = R([vandq_u32(x58[0], t126[0])]);
									let t128 = splat(1u32);
									let t129: R<1> = R([vsubq_u32(t127[0], t128[0])]);
									let t130: R<1>;
									let t131 = bits(&t117);
									if t131.count_ones() <= 2 {
										let t132 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
										let t133 = core::mem::transmute::<R<1>, [u32; 8]>(t129);
										let mut t134 = [0u32; 8];
										let mut t135 = t131;
										while t135 != 0 {
											let j = t135.trailing_zeros() as usize;
											t135 &= t135 - 1;
											let t136 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, t133[j]);
											t134[j] = t136 as u32;
										}
										t130 = core::mem::transmute::<[u32; 8], R<1>>(t134);
									} else {
										t130 = i1c16358baa90b734(l, lid0, t117, t119, t129);
									}
									let t137: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t130[0]), vreinterpretq_s32_u32(t104[0]))]);
									t118 = R([vbslq_u32(t117[0], t137[0], t118[0])]);
								}
								x53 = R([vbslq_u32(t113[0], t118[0], x53[0])]);
							}
						}
					}
					let t138: R<1> = R([vbicq_u32(t94[0], t96[0])]);
					if any(&t138) {
						let t139: R<1> = R([vceqq_u32(x41[0], t36[0])]);
						let t140: R<1> = R([vbicq_u32(t138[0], t139[0])]);
						let mut t141: R<1> = t139;
						if any(&t140) {
							let t142 = i4daa46dbb56d055d(l, lid0, t140, t0.as_ptr(), x33, x34, x35, x36, t30.as_ptr(), x37, x32, x42, x41);
							let t143: R<1> = R([vcneq_u32(t142[0], t36[0])]);
							let t144 = splat(0i32 as u32);
							let t145: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x45[0]), vreinterpretq_s32_u32(t144[0]))]);
							let t146: R<1> = R([vshrq_n_u32::<31>(t143[0])]);
							let t147: R<1> = R([vshrq_n_u32::<31>(t145[0])]);
							let t148: R<1> = R([vceqq_u32(t146[0], t147[0])]);
							t141 = R([vbslq_u32(t140[0], t148[0], t141[0])]);
						}
						x53 = R([vbslq_u32(t138[0], t141[0], x53[0])]);
					}
				}
			}
			let t149: R<1> = R([vmvnq_u32(x53[0])]);
			let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
			{
				let t151: R<1>;
				let t152 = bits(&t150);
				if t152.count_ones() <= 2 {
					let mut t153 = [0u32; 8];
					let mut t154 = t152;
					while t154 != 0 {
						let j = t154.trailing_zeros() as usize;
						t154 &= t154 - 1;
						let t155 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x37, x32.wrapping_add(j as u32), 3u32);
						t153[j] = t155;
					}
					t151 = core::mem::transmute::<[u32; 8], R<1>>(t153);
				} else {
					let t156 = splat64(x37 as usize as u64);
					t151 = i5eb6b67aede8ef98(l, lid0, t150, t156, t1, t13);
				}
				let t157 = splat(1879048191u32);
				let t158 = words1(t151);
				stj_u32(t150, t157, |j| (x37 as *mut u8).add(t158[j] as usize * 1));
			}
		}
	}
}

/// `delta_sort_again`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `rr_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b2a266bb5bf8137(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(32u64);
	let t1 = t0 + splat64(1u64.wrapping_mul(4u64));
	res = lda_u32(t1, live);
	return res;
}

/// `rl_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b93bd43c346be7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}


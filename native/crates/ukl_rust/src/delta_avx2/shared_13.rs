//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0bb00ab9891f5fc(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	let t4 = (*x0)[1];
	x2_8 = i06ea23ad160019b3(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), t4, x1);
	let t5 = (*x0)[1];
	let t6 = (*x0)[1];
	x2_12 = i3f19094bdb062ea1(l, lid0, live, t5, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), t6, x1);
	x2_16 = 0i32 != 0;
	let mut t7 = [[0u8; 24]; 8];
	let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t7[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t7[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t9[j]); (t7[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t10[j]); (t7[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t7[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t7[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t7[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia10c79aade917d4a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_group_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia13b9feff7410eee(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32, shared: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x12 = Z1;
	let [mut x11, mut x14] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x7 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x1, x2);
	x8 = 0u32;
	loop {
		if !(x8 < x7) { break; }
		x9 = x4.wrapping_add(x8);
		x10 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x9);
		let t1 = splat(x7);
		let t2: R<1> = R([vcltq_u32(t0[0], t1[0])]);
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(t2[0])]);
		if any(&t2) {
			let t5: R<2>;
			let t6 = bits(&t2);
			if t6.count_ones() <= 2 {
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ie7cfbf25d0a23b79(l, lid0, splat(u32::MAX), x1, x2, x9.wrapping_add(j as u32), x3);
					let t10: u64 = t9 as u64;
					t7[j] = t10 as u32;
					t7[8 + j] = (t10 >> 32) as u32;
				}
				t5 = core::mem::transmute::<[u32; 16], R<2>>(t7);
			} else {
				let t11 = splat(x2);
				let t12 = splat(x3);
				t5 = i4cd247f585213070(l, lid0, t2, x1, t11, t0, t12);
			}
			t3 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t5[r], t3[r])));
		}
		{
			let t13 = splat64(0i64 as u64);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t13[r], t3[r])));
		}
		x11 = t3;
		let mut t14 = splat(if x10 == 3u32 { u32::MAX } else { 0 });
		if !(((x10) == (3u32))) {
			let mut t15 = splat(if x10 == 1u32 { u32::MAX } else { 0 });
			if (((x10) == (1u32))) {
				let t16 = splat(x7);
				let t17: R<1> = R([vcgeq_u32(t0[0], t16[0])]);
				let t18: R<1> = R([vmvnq_u32(t17[0])]);
				let mut t19: R<1> = t17;
				if any(&t18) {
					let t20: R<1>;
					let t21 = bits(&t18);
					if t21.count_ones() <= 2 {
						let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let mut t23 = [0u32; 8];
						let mut t24 = t21;
						while t24 != 0 {
							let j = t24.trailing_zeros() as usize;
							t24 &= t24 - 1;
							let t25 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, ((t22[8 + j] as u64) << 32 | t22[j] as u64) as i64);
							t23[j] = t25;
						}
						t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
					} else {
						t20 = ifc23fee657993e91(l, lid0, t18, x0, x11);
					}
					let t26 = splat(4294967295u32);
					let t27: R<1> = R([vcneq_u32(t20[0], t26[0])]);
					t19 = R([vbslq_u32(t18[0], t27[0], t19[0])]);
				}
				t15 = t19;
			}
			t14 = t15;
		}
		x12 = t14;
		let mut t28 = Z1;
		let t29: R<1> = R([vmvnq_u32(x12[0])]);
		{
			let t30 = splat(1u32);
			t28 = R([vbslq_u32(x12[0], t30[0], t28[0])]);
		}
		{
			let t31 = Z1;
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		let t32 = ib70d7a2ce8d31cd8(l, lid0, splat(u32::MAX), t28, x4, x5, shared);
		let t33 = splat(t32);
		let t34 = ia77ac9bf92052f0c(l, lid0, splat(u32::MAX), t33, x4, shared);
		x13 = t34 != 0u32;
		if x13 {
			let t35 = splat(x7);
			let t36: R<1> = R([vcltq_u32(t0[0], t35[0])]);
			let mut t37 = Z2;
			let t38: R<1> = R([vmvnq_u32(t36[0])]);
			if any(&t36) {
				let t39 = i6cb4d3eee4aa49d9(l, lid0, t36, x0, x11);
				t37 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t39[r], t37[r])));
			}
			{
				let t40 = splat64(0u64);
				t37 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], t37[r])));
			}
			x14 = t37;
			let t41 = splat(65535u32);
			let t42: R<1> = R([vandq_u32(x14[0], t41[0])]);
			x15 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), t42, x4, x5, shared);
			let t43 = shr64(x14, 16u64 as u32);
			let t44: R<1> = R([t43[0]]);
			x16 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), t44, x4, x5, shared);
			let t45 = eq64(x14, splat64(1u64));
			let mut t46 = Z1;
			let t47: R<1> = R([vmvnq_u32(t45[0])]);
			{
				let t48 = splat(1u32);
				t46 = R([vbslq_u32(t45[0], t48[0], t46[0])]);
			}
			{
				let t49 = Z1;
				t46 = R([vbslq_u32(t47[0], t49[0], t46[0])]);
			}
			x17 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), t46, x4, x5, shared);
			if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
			} else {
				let t50 = iota(x4);
				let t51 = Z1;
				let t52: R<1> = R([vceqq_u32(t50[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
				{
					let t54: u32;
					if (((x7).wrapping_sub(x8)) < (x5)) {
						t54 = x7.wrapping_sub(x8);
					} else {
						t54 = x5;
					}
					if any(&t53) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t54 as u64)); }
					if ((x10) == (1u32)) {
						if any(&t53) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x15 as u64).wrapping_add((x16 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t53) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x17 as u64)); }
					}
				}
			}
		} else {
			let t55 = iota(x4);
			let t56 = Z1;
			let t57: R<1> = R([vceqq_u32(t55[0], t56[0])]);
			{
				let t58: u32;
				if (((x7).wrapping_sub(x8)) < (x5)) {
					t58 = x7;
				} else {
					t58 = x8.wrapping_add(x5);
				}
				let t59 = bits(&t57);
				let mut t60 = t59;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					ic20e81173b631845(l, lid0, x0, x1, x2, x3, x8, t58);
				}
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x8 = x8.wrapping_add(x5);
	}
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia16fee0302e3da13(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i66463c1f418d7d72(l, lid0, live, x0, &mut (*x1), x2, 2u32, x3);
	res = R([t0[0]]);
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia179ce5acfc5ed58(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: *const u8 = core::ptr::null();
	let mut x3_16: *const u8 = core::ptr::null();
	let mut x3_24: *const u8 = core::ptr::null();
	let mut x3_32: u32 = 0;
	let mut x3_36: u32 = 0;
	let mut x3_40: u32 = 0;
	let mut x3_44: u32 = 0;
	let mut x3_48: u32 = 0;
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2 = i3263a9b19f7c8ac8(l, lid0, live, x0, x1);
	x3_0 = x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize);
	x3_32 = ie713fe6cb41d6eb5(l, lid0, live, x3_0);
	x3_36 = ie017ed5be37861dc(l, lid0, live, x3_0);
	let t0: u32;
	if (((((x3_0.wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t0 = (x3_0.wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t0 = 4294967295u32;
	}
	x3_40 = t0;
	x3_44 = (x2.wrapping_add(424usize) as *const u32).read_unaligned();
	x3_48 = (x2.wrapping_add(428usize) as *const u32).read_unaligned();
	x3_24 = x2.wrapping_add(424usize).wrapping_add(48usize);
	x3_56 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t1.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x3_8);
	(t1.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x3_16);
	(t1.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x3_24);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x3_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x3_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x3_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x3_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52);
	(t1.as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `clif_tape_parent`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1aebfdfcb03cdb3(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = ie573ae6d8340d9df(l, lid0, x0, x1, x2, x3);
		return res;
	}
	let t0 = i65e59ea511bad784(l, lid0, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `consolidate_xpasses_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1d2354a8594805e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x37: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = ie465fe82713dc185(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i0aa8d24318f1973d(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = idf15d465efeb3803(l, lid0, live, t12.as_ptr());
		let t17 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t18 = if0f919d1e21f7900(l, lid0, live, t15, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t16.as_ptr() as *const u32).read_unaligned().wrapping_mul(t17));
		let t19 = i31094903b6b44f74(l, lid0, live, t14.as_ptr());
		x37 = ia4a1ab86f8177c7b(l, lid0, live, (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, t19);
		let t20 = splat(x37);
		let t21: R<1> = R([vcltq_u32(t1[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = i8193aa3baa35a18f(l, lid0, t22, t14.as_ptr());
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t14.as_ptr());
					t26[j] = t28;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				let t29 = i31094903b6b44f74(l, lid0, t22, t14.as_ptr());
				t24 = splat(t29);
			}
			let t30 = bits(&t22);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					ic391731326a70e7b(l, lid0, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t31[j], x32.wrapping_add(j as u32));
				}
			} else {
				i3cf24734489fa67e(l, lid0, t22, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t24, x32);
			}
		}
		let t33: R<1> = R([vbicq_u32(live[0], t21[0])]);
		if any(&t33) {
			let t34 = id0bc0e032c7d5e0c(l, lid0, t33, t12.as_ptr(), x35);
			let t35 = i35cd6110cd1705aa(l, lid0, t33, t18.as_ptr(), t34.as_ptr());
			let t36 = idf15d465efeb3803(l, lid0, t33, t12.as_ptr());
			let t37: R<1>;
			let t38 = bits(&t33);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ibb398414e703c345(l, lid0, splat(u32::MAX), t14.as_ptr());
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				let t42 = ibb398414e703c345(l, lid0, t33, t14.as_ptr());
				t37 = splat(t42);
			}
			let t43 = splat((t36.as_ptr() as *const u32).read_unaligned());
			let t44: R<1> = R([vmulq_u32(t43[0], t37[0])]);
			let t45 = bits(&t33);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
				let mut t47 = t45;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					i2f456f3044f14153(l, lid0, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t46[j], x32.wrapping_sub(x37).wrapping_add(j as u32));
				}
			} else {
				i3d2c3fbe4be5910e(l, lid0, t33, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t44, x32.wrapping_sub(x37));
			}
		}
	}
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia22231eee1e821e5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i4ff4ae96bff38301(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_32[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_36[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f17_size`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia264e0330db80ee3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = ifea8b917153f4d5e(l, lid0, live, x0, x1, x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	let t1: R<1> = R([t0[0]]);
	let t2: R<1> = R([x4[0]]);
	let t3 = i1e1c21799f8ac46b(l, lid0, live, x0, x1, x2, t1, t2, 0u32, 1u32, x3);
	res = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	return res;
}

/// `phase_scan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2efd47e0639441b(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, shared: *const u8) {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = splat(u32::MAX);
	x4 = ib9d9d879cd9a6615(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(28usize) as *const u32).read_unaligned(), (x0.wrapping_add(12usize) as *const u32).read_unaligned(), x1, x2, shared);
	x5 = ib9d9d879cd9a6615(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(32usize) as *const u32).read_unaligned(), (x0.wrapping_add(12usize) as *const u32).read_unaligned(), x1, x2, shared);
	if (((x1) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(x1);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			let t4 = bits(&live);
			if t4 != 0 {
			    let j = 31 - t4.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul((x0.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4)[j]);
			}
			let t5 = bits(&live);
			if t5 != 0 {
			    let j = 31 - t5.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(32usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul((x0.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x5)[j]);
			}
			let t6 = bits(&live);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(0usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4)[j]);
			}
			let t7 = bits(&live);
			if t7 != 0 {
			    let j = 31 - t7.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(4usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x5)[j]);
			}
			let t8 = splat(4u32);
			let t9: R<1> = R([vmulq_u32(t8[0], x4[0])]);
			let t10 = splat((x0.wrapping_add(48usize) as *const u32).read_unaligned());
			let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
			let t12 = words1(t11);
			stj_u32(live, x5, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t12[j] as usize * 1));
		}
	}
}

/// `ukl_sg_shuffle_up`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia43c7531c8b189b5(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let t2 = splat(x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
	let mut t4 = [0u32; 8];
	for j in 0..8 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7: R<1> = R([vcgeq_u32(t5[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		t8 = R([vbslq_u32(t9[0], x2[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], x0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia450acf8653ef17f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4: &mut [R<2>; 25], x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, arg2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i1a29d72e9ae6b4c4(l, lid0, live, x0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 168);
	(*x4)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*x4)[0][r])));
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 168);
	(*x4)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*x4)[1][r])));
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 168);
	(*x4)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], (*x4)[2][r])));
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 168);
	(*x4)[3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t21[r], (*x4)[3][r])));
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 168);
	(*x4)[4] = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], (*x4)[4][r])));
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 168);
	(*x4)[5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], (*x4)[5][r])));
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 168);
	(*x4)[6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t27[r], (*x4)[6][r])));
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 168);
	(*x4)[7] = R(core::array::from_fn(|r| vbslq_u32(live[0], t29[r], (*x4)[7][r])));
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 168);
	(*x4)[8] = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], (*x4)[8][r])));
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 168);
	(*x4)[9] = R(core::array::from_fn(|r| vbslq_u32(live[0], t33[r], (*x4)[9][r])));
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 168);
	(*x4)[10] = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], (*x4)[10][r])));
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 168);
	(*x4)[11] = R(core::array::from_fn(|r| vbslq_u32(live[0], t37[r], (*x4)[11][r])));
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 168);
	(*x4)[12] = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], (*x4)[12][r])));
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 168);
	(*x4)[13] = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], (*x4)[13][r])));
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 168);
	(*x4)[14] = R(core::array::from_fn(|r| vbslq_u32(live[0], t43[r], (*x4)[14][r])));
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 168);
	(*x4)[15] = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], (*x4)[15][r])));
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 168);
	(*x4)[16] = R(core::array::from_fn(|r| vbslq_u32(live[0], t47[r], (*x4)[16][r])));
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 168);
	(*x4)[17] = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], (*x4)[17][r])));
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 168);
	(*x4)[18] = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], (*x4)[18][r])));
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 168);
	(*x4)[19] = R(core::array::from_fn(|r| vbslq_u32(live[0], t53[r], (*x4)[19][r])));
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 168);
	(*x4)[20] = R(core::array::from_fn(|r| vbslq_u32(live[0], t55[r], (*x4)[20][r])));
	let t56 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	(*x4)[21] = R(core::array::from_fn(|r| vbslq_u32(live[0], t56[r], (*x4)[21][r])));
	let t57 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[22] = R(core::array::from_fn(|r| vbslq_u32(live[0], t57[r], (*x4)[22][r])));
	let t58 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = R(core::array::from_fn(|r| vbslq_u32(live[0], t58[r], (*x4)[23][r])));
	let t59 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = R(core::array::from_fn(|r| vbslq_u32(live[0], t59[r], (*x4)[24][r])));
	let t60 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t61 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t62: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t63 = splat(1u32);
	let t64: R<1> = R([vaddq_u32(t62[0], t63[0])]);
	let t65: R<1> = R([vmulq_u32(t6[0], t64[0])]);
	let t66 = splat(t60.wrapping_add(32u32.wrapping_mul(t61)));
	let t67: R<1> = R([vaddq_u32(t66[0], t65[0])]);
	let t68 = ix_on(live, t67);
	res = ld_u32(x6 as *const u8, t68, 1);
	return res;
}

/// `merge_place_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4541b4f0837ff45(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
	let t16 = i592c5441f08fd6bd(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = iota(0u32);
	let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t18, 208);
	let t20 = i4bbbd254190fb5fd(l, lid0, splat(u32::MAX), t17, t19);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i2b03de9752d48158(l, lid0, t16.as_ptr() as *const u8, 0u32, t20.as_ptr() as *const u8, 0u32, x39, x35, x30, x31, shared);
}

/// `delta_sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a1ab86f8177c7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add(((x1) as u64) as usize) as *const u32).read_unaligned()) < (x2)) {
		t0 = x2;
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia53fe8d617784423(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = idd567d67958a344a(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `k0_pass_docs_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5ae4f1e5d83f2cc(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = id72a7f2ade4885ea(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = id72a7f2ade4885ea(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `cand_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5b41047ba555218(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_40: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = ia179ce5acfc5ed58(l, lid0, t6, x0, x3);
			x4_16 = (t9.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
			x4_40 = (t9.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), x4_16);
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
			} else {
				let t15 = ie713fe6cb41d6eb5(l, lid0, t6, x4_16);
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1>;
			let t17 = bits(&t6);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ie017ed5be37861dc(l, lid0, splat(u32::MAX), x4_16);
					t18[j] = t20;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				let t21 = ie017ed5be37861dc(l, lid0, t6, x4_16);
				t16 = splat(t21);
			}
			x6 = R([vsubq_u32(t16[0], x5[0])]);
			let t22: R<1> = R([vcltq_u32(x2[0], x6[0])]);
			let t23: R<1> = R([vandq_u32(t6[0], t22[0])]);
			if any(&t23) {
				let t24: R<1> = R([vaddq_u32(x5[0], x2[0])]);
				let t25: R<2>;
				let t26 = bits(&t23);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
					let mut t28 = [0u32; 16];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), x4_16, t27[j], 1u32);
						let t31: u64 = t30 as u64;
						t28[j] = t31 as u32;
						t28[8 + j] = (t31 >> 32) as u32;
					}
					t25 = core::mem::transmute::<[u32; 16], R<2>>(t28);
				} else {
					let t32 = splat64(x4_16 as usize as u64);
					let t33 = splat(1u32);
					t25 = i5f3bdfadb926e537(l, lid0, t23, t32, t24, t33);
				}
				x7 = R([t25[0]]);
				let t34 = splat(a2);
				let t35: R<1> = R([vcltq_u32(x7[0], t34[0])]);
				let mut t36 = Z1;
				let t37: R<1> = R([vandq_u32(t23[0], t35[0])]);
				let t38: R<1> = R([vbicq_u32(t23[0], t35[0])]);
				{
					t36 = R([vbslq_u32(t37[0], x7[0], t36[0])]);
				}
				{
					let t39 = splat(4294967295u32);
					t36 = R([vbslq_u32(t38[0], t39[0], t36[0])]);
				}
				res = R([vbslq_u32(t23[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			let t40: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t40) {
				x2 = R([vsubq_u32(x2[0], x6[0])]);
				x3 = x4_40;
			}
			let t41: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t42 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `reach`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia690b10a7c1dba0c(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) <= ((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))) {
		res = 1i32 != 0;
		return res;
	}
	let t0: u32;
	if ((x2) > (4294967295u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x2 as u32;
	}
	let t1 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t0))));
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `intern_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6afb7b060f5c6fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_lang_name`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6b5768d1d484c62(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z1;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1: R<1> = R([vcgtq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
		let t9 = splat(x4);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = R([vbslq_u32(t3[0], t12[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], t0[0], t2[0])]);
	}
	let t13 = splat(x5);
	x6_8 = R([vaddq_u32(t13[0], t2[0])]);
	let t14 = splat(4u32);
	let t15: R<1> = R([vmulq_u32(t14[0], x1[0])]);
	let t16 = splat(x4);
	let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = R([vaddq_u32(t20[0], t19[0])]);
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 8];
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x6_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x6_12);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `merge_sort_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6f0c41f8ef7ab1c(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i60136e9c1131f6cb(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i60136e9c1131f6cb(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_f17_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia73fd4b962e7c638(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = idf1cb3eb5e3a0c9c(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x3[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ukl_tg_agree`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia77ac9bf92052f0c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, shared: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x0)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x3 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i20df2760bcb5ce2d(l, lid0, live);
	res = x3;
	return res;
}

/// `scan_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b3678693f20d58(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, mut x3: R<1>) -> [[u8; 32]; 8] {
	let mut x11 = [[0u8; 56]; 8];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4_26: u16 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_25, mut x4_28] = [Z1; 13];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	x4_24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x4_25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat(4294967295u32);
	x4_28 = t0;
	let t1: R<1> = R([vcltq_u32(x3[0], x2[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ia6b5768d1d484c62(l, lid0, t2, (x0.wrapping_add(24usize) as *const *const u8).read_unaligned(), x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 24);
		x4_0 = R([vbslq_u32(t2[0], t6[0], x4_0[0])]);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t7, 24);
		x4_4 = R([vbslq_u32(t2[0], t8[0], x4_4[0])]);
		let t9 = ix_on(t2, t4);
		let t10 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		x4_8 = R([vbslq_u32(t2[0], t10[0], x4_8[0])]);
		let t11 = ix_on(t2, t4);
		let t12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t11, 24);
		x4_12 = R([vbslq_u32(t2[0], t12[0], x4_12[0])]);
		let t13 = ix_on(t2, t4);
		let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t13, 24);
		x4_16 = R([vbslq_u32(t2[0], t14[0], x4_16[0])]);
		let t15 = ix_on(t2, t4);
		let t16 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(20) as *const u8, t15, 24);
		x4_20 = R([vbslq_u32(t2[0], t16[0], x4_20[0])]);
		let mut t17 = [[0u8; 32]; 8];
		let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
		let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
		let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
		let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
		let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
		let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
		let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
		for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t18[j]); (t17[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t19[j]); (t17[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t17[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t17[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t22[j]); (t17[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t23[j]); (t17[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t24[j] != 0); (t17[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t25[j] != 0); (t17[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t17[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t26[j]); }
		let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
		for j in 0..8 { if t27[j] != 0 { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x3 = R([vsubq_u32(x3[0], x2[0])]);
		x5 = (x1.wrapping_add(344usize) as *const u32).read_unaligned();
		x6 = (x1.wrapping_add(348usize) as *const u32).read_unaligned();
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x3[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = i6e79adbd32c800ab(l, lid0, t30, x1, 488u32, 488u32.wrapping_add(x5));
			let t32 = splat((t31.as_ptr() as *const u32).read_unaligned());
			x4_0 = R([vbslq_u32(t30[0], t32[0], x4_0[0])]);
			let t33 = splat((t31.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
			x4_4 = R([vbslq_u32(t30[0], t33[0], x4_4[0])]);
			let t34 = splat((t31.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
			x4_8 = R([vbslq_u32(t30[0], t34[0], x4_8[0])]);
			let t35 = splat((t31.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
			x4_12 = R([vbslq_u32(t30[0], t35[0], x4_12[0])]);
			let t36 = splat((t31.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
			x4_16 = R([vbslq_u32(t30[0], t36[0], x4_16[0])]);
			let t37 = splat((t31.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
			x4_20 = R([vbslq_u32(t30[0], t37[0], x4_20[0])]);
			let t38 = splat(336u32);
			x4_28 = R([vbslq_u32(t30[0], t38[0], x4_28[0])]);
			let mut t39 = [[0u8; 32]; 8];
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
			let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
			let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
			for j in 0..8 { (t39[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t40[j]); (t39[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t41[j]); (t39[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t42[j]); (t39[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t43[j]); (t39[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t44[j]); (t39[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t45[j]); (t39[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t46[j] != 0); (t39[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t47[j] != 0); (t39[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t39[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t48[j]); }
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
			for j in 0..8 { if t49[j] != 0 { res[j] = (((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t50 = splat(1u32);
			let t51: R<1> = R([vceqq_u32(x3[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			if any(&t52) {
				let t53 = i6e79adbd32c800ab(l, lid0, t52, x1, 488u32.wrapping_add(x5), 488u32.wrapping_add(x5).wrapping_add(x6));
				let t54 = splat((t53.as_ptr() as *const u32).read_unaligned());
				x4_0 = R([vbslq_u32(t52[0], t54[0], x4_0[0])]);
				let t55 = splat((t53.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
				x4_4 = R([vbslq_u32(t52[0], t55[0], x4_4[0])]);
				let t56 = splat((t53.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
				x4_8 = R([vbslq_u32(t52[0], t56[0], x4_8[0])]);
				let t57 = splat((t53.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
				x4_12 = R([vbslq_u32(t52[0], t57[0], x4_12[0])]);
				let t58 = splat((t53.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
				x4_16 = R([vbslq_u32(t52[0], t58[0], x4_16[0])]);
				let t59 = splat((t53.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
				x4_20 = R([vbslq_u32(t52[0], t59[0], x4_20[0])]);
				let t60 = splat(340u32);
				x4_28 = R([vbslq_u32(t52[0], t60[0], x4_28[0])]);
				let mut t61 = [[0u8; 32]; 8];
				let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
				let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
				let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
				for j in 0..8 { (t61[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t62[j]); (t61[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t63[j]); (t61[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t64[j]); (t61[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t65[j]); (t61[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t66[j]); (t61[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t67[j]); (t61[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t68[j] != 0); (t61[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t69[j] != 0); (t61[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t61[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t70[j]); }
				let t71 = core::mem::transmute::<R<1>, [u32; 8]>(t52);
				for j in 0..8 { if t71[j] != 0 { res[j] = (((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				let t72 = splat(2u32);
				let t73: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				x7 = R([vshlq_u32(t73[0], vdupq_n_s32(-1))]);
				let t74: R<2>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t77 = [0u32; 16];
					let mut t78 = t75;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i549b476427d77a98(l, lid0, splat(u32::MAX), x0, t76[j]);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<2>>(t77);
				} else {
					let t81 = splat64(x0 as usize as u64);
					t74 = iadd55a9bdecd8be8(l, lid0, live, t81, x7);
				}
				x8 = R([t74[0]]);
				let t82: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				let t83: R<1> = R([vandq_u32(t82[0], vdupq_n_u32(1u32))]);
				let t84 = splat(4u32);
				let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
				let t86: R<1> = R([vaddq_u32(x8[0], t85[0])]);
				let t87 = ix_on(live, t86);
				x9 = ld_u32(x1 as *const u8, t87, 1);
				let t88: R<1> = R([vsubq_u32(x3[0], t72[0])]);
				let t89: R<1> = R([vandq_u32(t88[0], vdupq_n_u32(1u32))]);
				x10 = R([vceqq_u32(t89[0], t50[0])]);
				let mut t90 = Z1;
				let t91: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t92: R<1> = R([vbicq_u32(live[0], x10[0])]);
				{
					t90 = R([vbslq_u32(t91[0], t84[0], t90[0])]);
				}
				{
					t90 = R([vbslq_u32(t92[0], t28[0], t90[0])]);
				}
				x4_28 = R([vaddq_u32(x8[0], t90[0])]);
				let mut t93 = Z1;
				let t94: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t95: R<1> = R([vbicq_u32(live[0], x10[0])]);
				{
					let t96: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t97: R<1> = R([vshrq_n_u32::<31>(t96[0])]);
					t93 = R([vbslq_u32(t94[0], t97[0], t93[0])]);
				}
				{
					let t98: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t99 = splat(4294967294u32);
					let t100: R<1> = R([vceqq_u32(x9[0], t99[0])]);
					let t101: R<1> = R([vorrq_u32(t98[0], t100[0])]);
					let t102: R<1> = R([vshrq_n_u32::<31>(t101[0])]);
					t93 = R([vbslq_u32(t95[0], t102[0], t93[0])]);
				}
				x4_24 = R([vtstq_u32(t93[0], t93[0])]);
				let t103: R<1> = R([vmvnq_u32(x4_24[0])]);
				let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
				if any(&t104) {
					let t105 = i6e79adbd32c800ab(l, lid0, t104, x1, 0u32, 0u32);
					let t106 = splat((t105.as_ptr() as *const u32).read_unaligned());
					x4_0 = R([vbslq_u32(t104[0], t106[0], x4_0[0])]);
					let t107 = splat((t105.as_ptr().wrapping_add(4) as *const u32).read_unaligned());
					x4_4 = R([vbslq_u32(t104[0], t107[0], x4_4[0])]);
					let t108 = splat((t105.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
					x4_8 = R([vbslq_u32(t104[0], t108[0], x4_8[0])]);
					let t109 = splat((t105.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
					x4_12 = R([vbslq_u32(t104[0], t109[0], x4_12[0])]);
					let t110 = splat((t105.as_ptr().wrapping_add(16) as *const u32).read_unaligned());
					x4_16 = R([vbslq_u32(t104[0], t110[0], x4_16[0])]);
					let t111 = splat((t105.as_ptr().wrapping_add(20) as *const u32).read_unaligned());
					x4_20 = R([vbslq_u32(t104[0], t111[0], x4_20[0])]);
					let mut t112 = [[0u8; 32]; 8];
					let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
					let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
					let t115 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
					let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
					let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
					let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
					let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
					let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
					let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
					for j in 0..8 { (t112[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t113[j]); (t112[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t114[j]); (t112[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t115[j]); (t112[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t116[j]); (t112[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t117[j]); (t112[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t118[j]); (t112[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t119[j] != 0); (t112[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t120[j] != 0); (t112[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t112[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t121[j]); }
					let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t104);
					for j in 0..8 { if t122[j] != 0 { res[j] = (((t112.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], t104[0])]);
				}
				if any(&live) {
					let t123 = ibd941eb87180b80c(l, lid0, live, x0, x7);
					let t124 = core::mem::transmute::<R<1>, [u32; 8]>(live);
					for j in 0..8 { if t124[j] != 0 { core::ptr::copy(((t123.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 56); } }
					let mut t125 = Z1;
					let t126: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t127: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t126) {
						let t128 = iota(0u32);
						let t129 = ix_on(t126, t128);
						let t130 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t129, 56);
						t125 = R([vbslq_u32(t126[0], t130[0], t125[0])]);
					}
					if any(&t127) {
						let t131 = iota(0u32);
						let t132 = ix_on(t127, t131);
						let t133 = ld_u8((x11.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t132, 56);
						t125 = R([vbslq_u32(t127[0], t133[0], t125[0])]);
					}
					x4_24 = R([vtstq_u32(t125[0], t125[0])]);
					let t134: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					x4_25 = R([vorrq_u32(x10[0], t134[0])]);
					let mut t135 = Z2;
					let t136: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t137: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t138 = iota(0u32);
						let t139: R<1> = R([vmulq_u32(t138[0], vdupq_n_u32(56))]);
						let t140: R<1> = R([vmulhiq_u32(t138[0], vdupq_n_u32(56))]);
						let t141 = cat_w(lo(t139), lo(t140));
						let t142 = splat64((x11.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t141;
						let t143 = cat_w(lo(t142), hi(t142));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t136[0], t143[r], t135[r])));
					}
					{
						let t144 = iota(0u32);
						let t145: R<1> = R([vmulq_u32(t144[0], vdupq_n_u32(56))]);
						let t146: R<1> = R([vmulhiq_u32(t144[0], vdupq_n_u32(56))]);
						let t147 = cat_w(lo(t145), lo(t146));
						let t148 = splat64((x11.as_mut_ptr() as *const u8) as usize as u64) + t147;
						let t149 = cat_w(lo(t148), hi(t148));
						t135 = R(core::array::from_fn(|r| vbslq_u32(t137[0], t149[r], t135[r])));
					}
					x4_0 = lda_u32(t135, live);
					let t150 = t135 + splat64(4u64);
					x4_4 = lda_u32(t150, live);
					let t151 = t135 + splat64(8u64);
					x4_8 = lda_u32(t151, live);
					let t152 = t135 + splat64(12u64);
					x4_12 = lda_u32(t152, live);
					let t153 = t135 + splat64(16u64);
					x4_16 = lda_u32(t153, live);
					let t154 = t135 + splat64(20u64);
					x4_20 = lda_u32(t154, live);
					let mut t155 = [[0u8; 32]; 8];
					let t156 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
					let t157 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
					let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
					let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
					let t160 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
					let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
					let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
					let t163 = core::mem::transmute::<R<1>, [u32; 8]>(x4_25);
					let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
					for j in 0..8 { (t155[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t156[j]); (t155[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t157[j]); (t155[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t158[j]); (t155[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t159[j]); (t155[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t160[j]); (t155[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t161[j]); (t155[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t162[j] != 0); (t155[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t163[j] != 0); (t155[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(x4_26); (t155[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t164[j]); }
					let t165 = core::mem::transmute::<R<1>, [u32; 8]>(live);
					for j in 0..8 { if t165[j] != 0 { res[j] = (((t155.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `merge_rowsout_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8cd5f0c322ef9d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie465fe82713dc185(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = idf15d465efeb3803(l, lid0, live, t0.as_ptr());
		let t7 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5, (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `room_of_room_of_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9373224a69fb339(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `docs_module`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia972730bb9d6a055(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(0u32))) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `merge_xpasses_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b6003222214299(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x37: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = ie465fe82713dc185(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i0aa8d24318f1973d(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = idf15d465efeb3803(l, lid0, live, t12.as_ptr());
		let t17 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t18 = if0f919d1e21f7900(l, lid0, live, t15, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t16.as_ptr() as *const u32).read_unaligned().wrapping_mul(t17));
		let t19 = i31094903b6b44f74(l, lid0, live, t14.as_ptr());
		x37 = ia4a1ab86f8177c7b(l, lid0, live, (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, t19);
		let t20 = splat(x37);
		let t21: R<1> = R([vcltq_u32(t1[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = i8193aa3baa35a18f(l, lid0, t22, t14.as_ptr());
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t14.as_ptr());
					t26[j] = t28;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				let t29 = i31094903b6b44f74(l, lid0, t22, t14.as_ptr());
				t24 = splat(t29);
			}
			let t30 = bits(&t22);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					ic391731326a70e7b(l, lid0, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t31[j], x32.wrapping_add(j as u32));
				}
			} else {
				i3cf24734489fa67e(l, lid0, t22, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t24, x32);
			}
		}
		let t33: R<1> = R([vbicq_u32(live[0], t21[0])]);
		if any(&t33) {
			let t34 = id0bc0e032c7d5e0c(l, lid0, t33, t12.as_ptr(), x35);
			let t35 = i35cd6110cd1705aa(l, lid0, t33, t18.as_ptr(), t34.as_ptr());
			let t36 = idf15d465efeb3803(l, lid0, t33, t12.as_ptr());
			let t37: R<1>;
			let t38 = bits(&t33);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ibb398414e703c345(l, lid0, splat(u32::MAX), t14.as_ptr());
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				let t42 = ibb398414e703c345(l, lid0, t33, t14.as_ptr());
				t37 = splat(t42);
			}
			let t43 = splat((t36.as_ptr() as *const u32).read_unaligned());
			let t44: R<1> = R([vmulq_u32(t43[0], t37[0])]);
			let t45 = bits(&t33);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
				let mut t47 = t45;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					i2f456f3044f14153(l, lid0, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t46[j], x32.wrapping_sub(x37).wrapping_add(j as u32));
				}
			} else {
				i3d2c3fbe4be5910e(l, lid0, t33, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t44, x32.wrapping_sub(x37));
			}
		}
	}
}

/// `ix_ordered`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa2b090c906c4a9f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5a6c8cbb42c99e4f(l, lid0, live, x0, x1, x2);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z1;
	res = R([vcneq_u32(t4[0], t5[0])]);
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa374cf93ff4a997(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba61f864e9bceaa6(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t4[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t5 = splat(4u32);
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = R([vandq_u32(t4[0], t6[0])]);
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z1;
		x6 = t8;
		x7 = i6781c27d460af23d(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10: R<1> = R([vcneq_u32(x7[0], t7[0])]);
			t9 = R([vandq_u32(t9[0], t10[0])]);
			if !any(&t9) { break; }
			let t11 = i85258f3a0389d490(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			{
				let t15: R<1> = R([vceqq_u32(x6[0], t8[0])]);
				let mut t16 = Z1;
				let t17: R<1> = R([vandq_u32(t14[0], t15[0])]);
				let t18: R<1> = R([vbicq_u32(t14[0], t15[0])]);
				{
					t16 = R([vbslq_u32(t17[0], x7[0], t16[0])]);
				}
				{
					t16 = R([vbslq_u32(t18[0], x5[0], t16[0])]);
				}
				x5 = R([vbslq_u32(t14[0], t16[0], x5[0])]);
				let t19 = x6;
				x6 = R([vsubq_u32(x6[0], t14[0])]);
			}
			let t20: R<1> = R([vandq_u32(t9[0], live[0])]);
			x7 = ie391e5a30b19159d(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vcneq_u32(x6[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t24[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t25 = splat(5u32);
				res = R([vbslq_u32(t24[0], t25[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
				t24 = R([vandq_u32(t24[0], live[0])]);
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = R([vandq_u32(t24[0], t26[0])]);
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = idae18b6520e2f2eb(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28: R<1> = R([vcneq_u32(t27[0], t7[0])]);
			let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t31 = splat(6u32);
					res = R([vbslq_u32(t30[0], t31[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
					t30 = R([vandq_u32(t30[0], live[0])]);
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = R([vandq_u32(t30[0], t32[0])]);
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = idae18b6520e2f2eb(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34: R<1> = R([vcneq_u32(t33[0], t7[0])]);
				let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t36[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t37 = splat(7u32);
						res = R([vbslq_u32(t36[0], t37[0], res[0])]);
						live = R([vbicq_u32(live[0], t36[0])]);
						t36 = R([vandq_u32(t36[0], live[0])]);
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = R([vandq_u32(t36[0], t38[0])]);
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = ib0bf0dfa157bdb0f(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40: R<1> = R([vcneq_u32(x9[0], t7[0])]);
						let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
						{
							res = R([vbslq_u32(t41[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t41[0])]);
						}
						t39 = R([vandq_u32(t39[0], live[0])]);
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = R([vandq_u32(t39[0], t42[0])]);
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						let t43 = bits(&live);
						if t43.count_ones() <= 2 {
							let t44 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
							let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
							let mut t47 = t43;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 0u32, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, ((t45[j] as usize).wrapping_mul(1) as u64) as i64, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64, 0i64, 0i64, 0i64);
							}
						} else {
							let t48 = cat_w(lo(x2), Z1);
							let t49 = splat64(0i64 as u64);
							i0e6e5d808e3990d6(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t48, x8, 0i64, t49, t49);
						}
						x10 = idae18b6520e2f2eb(l, lid0, live, &mut (*x0), x5, 30u32);
						let t50: R<1> = R([vcneq_u32(x10[0], t7[0])]);
						let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
						if any(&t51) {
							let mut t52 = t51;
							loop {
								let t53 = splat((-1i32) as u32);
								x11 = i681067ed9ae83567(l, lid0, t52, &mut (*x0), x1b, x1i, x2, t53, x10, &mut (*x3));
								let t54: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t55: R<1> = R([vandq_u32(t52[0], t54[0])]);
								{
									res = R([vbslq_u32(t55[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t55[0])]);
								}
								t52 = R([vandq_u32(t52[0], live[0])]);
								if any(&t52) {
									let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t52 = R([vandq_u32(t52[0], t56[0])]);
								}
								if !any(&t52) { break; }
							}
						}
						if any(&live) {
							x12 = idae18b6520e2f2eb(l, lid0, live, &mut (*x0), x2, 27u32);
							let t57: R<1> = R([vceqq_u32(x12[0], t7[0])]);
							let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
							{
								res = R([vbslq_u32(t58[0], t7[0], res[0])]);
								live = R([vbicq_u32(live[0], t58[0])]);
							}
							if any(&live) {
								let t59 = iba61f864e9bceaa6(l, lid0, live, &mut (*x0), x12);
								let t60 = splat(23u32);
								let t61: R<1> = R([vcneq_u32(t59[0], t60[0])]);
								let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
								if any(&t62) {
									let mut t63 = t62;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t63[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t64 = splat(8u32);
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
									x13 = splat(0i32 as u32);
									x14 = i6781c27d460af23d(l, lid0, live, &mut (*x0), x12);
									let mut t66 = live;
									loop {
										let t67: R<1> = R([vcneq_u32(x14[0], t7[0])]);
										t66 = R([vandq_u32(t66[0], t67[0])]);
										if !any(&t66) { break; }
										let mut t68 = Z1;
										let t69 = i47e9c1c09a6b8389(l, lid0, t66, &mut (*x0), x14);
										let t70: R<1> = R([vmvnq_u32(t69[0])]);
										let t71: R<1> = R([vandq_u32(t66[0], t70[0])]);
										if any(&t71) {
											t68 = R([vorrq_u32(t68[0], t71[0])]);
										}
										let t72: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t68[0])]);
										if any(&t72) {
											x15 = iba61f864e9bceaa6(l, lid0, t72, &mut (*x0), x14);
											let t73 = splat(25u32);
											let t74: R<1> = R([vceqq_u32(x15[0], t73[0])]);
											let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
											if any(&t75) {
												let mut t76 = t75;
												loop {
													let t77 = (*x0)[22];
													x16 = ic7e2d456bfadadb5(l, lid0, t76, &mut (*x0), x1b, x1i, x2, x13, t77, x14, &mut (*x3));
													let t78: R<1> = R([vcneq_u32(x16[0], t7[0])]);
													let t79: R<1> = R([vandq_u32(t76[0], t78[0])]);
													{
														res = R([vbslq_u32(t79[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t79[0])]);
													}
													t76 = R([vandq_u32(t76[0], live[0])]);
													if any(&t76) {
														let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t76 = R([vandq_u32(t76[0], t80[0])]);
													}
													if !any(&t76) { break; }
												}
											}
											let t81: R<1> = R([vbicq_u32(t72[0], t74[0])]);
											if any(&t81) {
												let t82 = splat(26u32);
												let t83: R<1> = R([vceqq_u32(x15[0], t82[0])]);
												let t84: R<1> = R([vandq_u32(t81[0], t83[0])]);
												if any(&t84) {
													x17 = idae18b6520e2f2eb(l, lid0, t84, &mut (*x0), x14, 33u32);
													let t85: R<1> = R([vceqq_u32(x17[0], t7[0])]);
													let t86: R<1> = R([vandq_u32(t84[0], t85[0])]);
													if any(&t86) {
														let mut t87 = t86;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t87[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t88 = splat(9u32);
															res = R([vbslq_u32(t87[0], t88[0], res[0])]);
															live = R([vbicq_u32(live[0], t87[0])]);
															t87 = R([vandq_u32(t87[0], live[0])]);
															if any(&t87) {
																let t89 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t87 = R([vandq_u32(t87[0], t89[0])]);
															}
															if !any(&t87) { break; }
														}
													}
													let t90: R<1> = R([vbicq_u32(vandq_u32(t84[0], live[0]), t68[0])]);
													if any(&t90) {
														let t91 = iba61f864e9bceaa6(l, lid0, t90, &mut (*x0), x17);
														let t92: R<1> = R([vcneq_u32(t91[0], t73[0])]);
														let t93: R<1> = R([vandq_u32(t90[0], t92[0])]);
														if any(&t93) {
															let mut t94 = t93;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t94[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t95 = splat(10u32);
																res = R([vbslq_u32(t94[0], t95[0], res[0])]);
																live = R([vbicq_u32(live[0], t94[0])]);
																t94 = R([vandq_u32(t94[0], live[0])]);
																if any(&t94) {
																	let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t94 = R([vandq_u32(t94[0], t96[0])]);
																}
																if !any(&t94) { break; }
															}
														}
														let t97: R<1> = R([vbicq_u32(vandq_u32(t90[0], live[0]), t68[0])]);
														if any(&t97) {
															let mut t98 = t97;
															loop {
																let t99 = (*x0)[23];
																x18 = ic7e2d456bfadadb5(l, lid0, t98, &mut (*x0), x1b, x1i, x2, x13, t99, x17, &mut (*x3));
																let t100: R<1> = R([vcneq_u32(x18[0], t7[0])]);
																let t101: R<1> = R([vandq_u32(t98[0], t100[0])]);
																{
																	res = R([vbslq_u32(t101[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t101[0])]);
																}
																t98 = R([vandq_u32(t98[0], live[0])]);
																if any(&t98) {
																	let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t98 = R([vandq_u32(t98[0], t102[0])]);
																}
																if !any(&t98) { break; }
															}
														}
													}
												}
												let t103: R<1> = R([vbicq_u32(t81[0], t83[0])]);
												if any(&t103) {
													let t104 = splat(27u32);
													let t105: R<1> = R([vceqq_u32(x15[0], t104[0])]);
													let t106: R<1> = R([vandq_u32(t103[0], t105[0])]);
													if any(&t106) {
														x19 = idae18b6520e2f2eb(l, lid0, t106, &mut (*x0), x14, 35u32);
														let t107: R<1> = R([vceqq_u32(x19[0], t7[0])]);
														let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
														if any(&t108) {
															let mut t109 = t108;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t109[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t110 = splat(11u32);
																res = R([vbslq_u32(t109[0], t110[0], res[0])]);
																live = R([vbicq_u32(live[0], t109[0])]);
																t109 = R([vandq_u32(t109[0], live[0])]);
																if any(&t109) {
																	let t111 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t109 = R([vandq_u32(t109[0], t111[0])]);
																}
																if !any(&t109) { break; }
															}
														}
														let t112: R<1> = R([vbicq_u32(vandq_u32(t106[0], live[0]), t68[0])]);
														if any(&t112) {
															let t113 = sx64(x13);
															let t114 = idda4d72611322189(l, lid0, t112, &mut (*x0), x19);
															let t115 = bits(&t112);
															if t115.count_ones() <= 2 {
																let t116 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
																let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
																let t118 = core::mem::transmute::<R<2>, [u32; 16]>(t113);
																let t119 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[24]);
																let t120 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
																let mut t121 = t115;
																while t121 != 0 {
																	let j = t121.trailing_zeros() as usize;
																	t121 &= t121 - 1;
																	id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t116[8 + j] as u64) << 32 | t116[j] as u64) as i64, ((t117[j] as usize).wrapping_mul(1) as u64) as i64, ((t118[8 + j] as u64) << 32 | t118[j] as u64) as i64, (-1i32) as i64, ((t119[8 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[8 + j] as u64) << 32 | t120[j] as u64) as i64);
																}
															} else {
																let t122 = cat_w(lo(x2), Z1);
																i0e6e5d808e3990d6(l, lid0, t112, x1b, x1i, 1u32, (*x0)[21], t122, t113, (-1i32) as i64, (*x0)[24], t114);
															}
															x20 = 0u32;
															let mut t123 = t112;
															loop {
																let t124 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t123 = R([vandq_u32(t123[0], t124[0])]);
																if !any(&t123) { break; }
																let t125: u32;
																if ((x20) == (0u32)) {
																	t125 = 34u32;
																} else {
																	t125 = 36u32;
																}
																x21 = idae18b6520e2f2eb(l, lid0, t123, &mut (*x0), x14, t125);
																let t126: R<1> = R([vceqq_u32(x21[0], t7[0])]);
																let t127: R<1> = R([vandq_u32(t123[0], t126[0])]);
																if any(&t127) {
																	let mut t128 = t127;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t128[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t129 = splat(12u32);
																		res = R([vbslq_u32(t128[0], t129[0], res[0])]);
																		live = R([vbicq_u32(live[0], t128[0])]);
																		t128 = R([vandq_u32(t128[0], live[0])]);
																		if any(&t128) {
																			let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t128 = R([vandq_u32(t128[0], t130[0])]);
																		}
																		if !any(&t128) { break; }
																	}
																}
																let t131: R<1> = R([vandq_u32(t123[0], live[0])]);
																if any(&t131) {
																	let t132 = sx64(x13);
																	let t133 = bits(&t131);
																	if t133.count_ones() <= 2 {
																		let t134 = core::mem::transmute::<R<2>, [u32; 16]>((*x0)[21]);
																		let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
																		let t136 = core::mem::transmute::<R<2>, [u32; 16]>(t132);
																		let t137 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
																		let mut t138 = t133;
																		while t138 != 0 {
																			let j = t138.trailing_zeros() as usize;
																			t138 &= t138 - 1;
																			id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t134[8 + j] as u64) << 32 | t134[j] as u64) as i64, ((t135[j] as usize).wrapping_mul(1) as u64) as i64, ((t136[8 + j] as u64) << 32 | t136[j] as u64) as i64, (-1i32) as i64, x20 as i64, ((t137[j] as usize).wrapping_mul(1) as u64) as i64);
																		}
																	} else {
																		let t139 = cat_w(lo(x2), Z1);
																		let t140 = splat64((x20 as i64) as u64);
																		let t141 = cat_w(lo(x21), Z1);
																		i0e6e5d808e3990d6(l, lid0, t131, x1b, x1i, 2u32, (*x0)[21], t139, t132, (-1i32) as i64, t140, t141);
																	}
																	let mut t142 = t131;
																	loop {
																		x22 = i627a4aa81517adad(l, lid0, t142, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t143: R<1> = R([vcneq_u32(x22[0], t7[0])]);
																		let t144: R<1> = R([vandq_u32(t142[0], t143[0])]);
																		{
																			res = R([vbslq_u32(t144[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t144[0])]);
																		}
																		t142 = R([vandq_u32(t142[0], live[0])]);
																		if any(&t142) {
																			let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t142 = R([vandq_u32(t142[0], t145[0])]);
																		}
																		if !any(&t142) { break; }
																	}
																}
																let t146: R<1> = R([vandq_u32(t123[0], live[0])]);
																let t147 = x20;
																x20 = x20.wrapping_add(1u32);
																t123 = R([vandq_u32(t123[0], live[0])]);
															}
														}
													}
													let t148: R<1> = R([vbicq_u32(t103[0], t105[0])]);
													if any(&t148) {
														let mut t149 = t148;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t149[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t150 = splat(13u32);
															res = R([vbslq_u32(t149[0], t150[0], res[0])]);
															live = R([vbicq_u32(live[0], t149[0])]);
															t149 = R([vandq_u32(t149[0], live[0])]);
															if any(&t149) {
																let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t149 = R([vandq_u32(t149[0], t151[0])]);
															}
															if !any(&t149) { break; }
														}
													}
												}
											}
											let t152: R<1> = R([vbicq_u32(vandq_u32(t72[0], live[0]), t68[0])]);
											if any(&t152) {
												let t153 = x13;
												x13 = R([vsubq_u32(x13[0], t152[0])]);
											}
										}
										let t154: R<1> = R([vandq_u32(t66[0], live[0])]);
										let t155 = ie391e5a30b19159d(l, lid0, t154, &mut (*x0), x12, x14);
										x14 = R([vbslq_u32(t154[0], t155[0], x14[0])]);
										t66 = R([vandq_u32(t66[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t7[0], res[0])]);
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

/// `merge_sketch_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa496b37e3513ef0(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
	let t16 = ie465fe82713dc185(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i79cd6bd6538f0396(l, lid0, t16.as_ptr(), x39, t19, x35, x30, x31, shared, shared_x28, arg5);
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa7eb265d9856fe2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 64]; 8] {
    let a0: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(196usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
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
	let mut x7 = Z1;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = ia179ce5acfc5ed58(l, lid0, live, x0, a0);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x4_16 = (t0.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
	x4_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x4_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x4_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x4_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x4_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x4_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x4_48 = (t0.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
	x4_52 = (t0.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
	x4_56 = (t0.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
	x4_60 = (t0.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x6 = x4_36.wrapping_sub(x4_32);
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
		(t3.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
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
		let t4: R<1>;
		let t5 = bits(&t1);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i1df6cd5bd3d4e253(l, lid0, splat(u32::MAX), t3.as_ptr());
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = i1df6cd5bd3d4e253(l, lid0, t1, t3.as_ptr());
			t4 = splat(t9);
		}
		x7 = t4;
		let t10 = splat(x6);
		let t11: R<1> = R([vaddq_u32(t10[0], x7[0])]);
		let t12: R<1> = R([vcltq_u32(x1[0], t11[0])]);
		let t13 = splat(if x5.wrapping_add(1u32) == a1 { u32::MAX } else { 0 });
		let t14: R<1> = R([vorrq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t1[0], t14[0])]);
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
						let t25 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), x4_16);
						t23[j] = t25;
					}
					t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
				} else {
					let t26 = ie713fe6cb41d6eb5(l, lid0, t19, x4_16);
					t21 = splat(t26);
				}
				let t27: R<1> = R([vaddq_u32(t21[0], x1[0])]);
				let t28 = splat(x6);
				let t29: R<1> = R([vsubq_u32(t27[0], t28[0])]);
				let t30: R<2>;
				let t31 = bits(&t19);
				if t31.count_ones() <= 2 {
					let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
					let mut t33 = [0u32; 16];
					let mut t34 = t31;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), x4_16, t32[j], 1u32);
						let t36: u64 = t35 as u64;
						t33[j] = t36 as u32;
						t33[8 + j] = (t36 >> 32) as u32;
					}
					t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
				} else {
					let t37 = splat64(x4_16 as usize as u64);
					let t38 = splat(1u32);
					t30 = i5f3bdfadb926e537(l, lid0, t19, t37, t29, t38);
				}
				let t39: R<1> = R([t30[0]]);
				t18 = R([vbslq_u32(t19[0], t39[0], t18[0])]);
			}
			{
				let t40 = splat(x4_32);
				let t41: R<1> = R([vaddq_u32(t40[0], x1[0])]);
				t18 = R([vbslq_u32(t20[0], t41[0], t18[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t15[0], t18[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t42 = [0u8; 64];
			(t42.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t42.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t42.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t42.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t42.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
			(t42.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t42.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t42.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t42.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t42.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t42.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t42.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t42.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t42.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t42.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			for j in 0..8 { if t43[j] != 0 { res[j] = (t42.as_ptr() as *const [u8; 64]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		let t44: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t44) {
			let t45 = splat(x6);
			let t46: R<1> = R([vaddq_u32(t45[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t46[0])]);
			let t47 = ia179ce5acfc5ed58(l, lid0, t44, x0, x4_40);
			x4_0 = (t47.as_ptr() as *const u32).read_unaligned();
			x4_4 = (t47.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
			x4_8 = (t47.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
			x4_12 = (t47.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
			x4_16 = (t47.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
			x4_24 = (t47.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
			x4_28 = (t47.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
			x4_32 = (t47.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
			x4_36 = (t47.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
			x4_40 = (t47.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
			x4_44 = (t47.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
			x4_48 = (t47.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
			x4_52 = (t47.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
			x4_56 = (t47.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
			x4_60 = (t47.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		}
		let t48: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t49 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	res
}

/// `clif_tape_end_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaabef0ef0c82fc75(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = i27d8af03296d16a1(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = ib8b50785780510ff(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaf65363fd2f3562(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8) -> [[u8; 168]; 8] {
	let mut x6 = [[0u8; 168]; 8];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words1(t1);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = splat64(x5 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 168));
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		let t8 = x4 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64);
		let t9 = lda_u32(t8, live);
		let t10 = words1(t1);
		stj_u32(live, t9, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t10[j] as usize * 168));
		let t11 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}


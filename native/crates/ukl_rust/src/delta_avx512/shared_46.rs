//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie14584c07bfa1e46(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i813a623bcc97a3af(l, lid0, live, x0, x1, x2, x3);
	let t1: u32;
	if ((t0) > (1u32)) {
		t1 = x3.wrapping_add(1u32);
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `wave_retract_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie159864fd429ee9f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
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
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i9e0adac3ce78bcaf(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9e0adac3ce78bcaf(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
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

/// `wave_head_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1728b429ce3bb2d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `wave_head_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie21344462801a38e(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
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
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i9a7ac93a7c5a1bc4(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9a7ac93a7c5a1bc4(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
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

/// `delta_wide`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2465308462b2f60(l: &Launch, lid0: u32, arg5: *const u8, ph: &PhaseP) -> *const u8 {
    let a0: u32 = ph.w;
    let a1: u32 = ph.k;
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `consolidate_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2591ffac0cca9f8(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x37 = Z1;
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
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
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
		let t12 = i7fb54eae4240f8ad(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i9f1df5d194b99a0f(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i9c84a482678b7404(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ix_on(live, t14);
		let t22 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = ix_on(live, t14);
		let t24 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t23, 104);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t25, 104);
		x37 = i869658fcd4733343(l, lid0, live, t22, 32u32, t24, t26);
		let t27 = ix_on(live, t14);
		let t28 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t27, 208);
		let t29 = i74984a7de449e320(l, lid0, live, t28);
		let t30 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t1[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i10e20b43aee6eb82(l, lid0, t33, t12.as_ptr() as *const u8, 0u32, x35);
			if610ec03765b4c45(l, lid0, t33, t12.as_ptr() as *const u8, 0u32, x35, t34.as_ptr() as *const u8, 0u32, x32);
		}
		let t35 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t36: R<1> = R([vcltq_u32(t1[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		if any(&t37) {
			ib24a067230825bee(l, lid0, t37, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t38 = ic85aaf6ebadab4d8(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t39 = ix_on(live, t14);
		let t40 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t39, 216);
		let t41 = ic85aaf6ebadab4d8(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t42, 216);
		let t44: R<1> = R([vaddq_u32(t40[0], t43[0])]);
		let t45 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t46: R<1> = R([vmulq_u32(t44[0], t45[0])]);
		let t47: R<1> = R([vcltq_u32(t1[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(live[0], t47[0])]);
		if any(&t48) {
			let t49 = i10e20b43aee6eb82(l, lid0, t48, t12.as_ptr() as *const u8, 0u32, x35);
			i3c469bd0ecb45a05(l, lid0, t48, x35, t20.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x37, x32);
		}
		let t50 = ic85aaf6ebadab4d8(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t51 = ix_on(live, t14);
		let t52 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t51, 216);
		let t53 = i10e20b43aee6eb82(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x35);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t54, 472);
		let t56 = splat(1u32);
		let t57: R<1> = R([vaddq_u32(t55[0], t56[0])]);
		let t58: R<1> = R([vmulq_u32(t52[0], t57[0])]);
		let t59: R<1> = R([vcltq_u32(t1[0], t58[0])]);
		let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
		if any(&t60) {
			let t61 = i10e20b43aee6eb82(l, lid0, t60, t12.as_ptr() as *const u8, 0u32, x35);
			let t62 = bits(&t60);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t66: *const u8 = ((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(472));
					ie8b46ff15853b96b(l, lid0, x35, t65, t66, t63[j], x32.wrapping_add(j as u32));
				}
			} else {
				i63a84d8afbe4f447(l, lid0, t60, x35, t20.as_ptr() as *const u8, 0u32, t61.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
	}
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ce9d5c0b08a4d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `intern_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2e88927bc2ec459(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: *const u8 = core::ptr::null();
	let mut x51: *const u8 = core::ptr::null();
	let mut x52: u32 = 0;
	let mut x53: u64 = 0;
	let mut x60: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let [mut x44, mut x45, mut x54, mut x57, mut x58, mut x59, mut x61, mut x62, mut x65, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x77, mut x78, mut x55_0, mut x63_0, mut x64_0, mut x55_4, mut x55_8, mut x55_12, mut x55_16, mut x55_20, mut x55_24, mut x55_25, mut x55_26, mut x55_28] = [Z1; 31];
	let mut x56 = Z2;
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
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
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
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i437c3cd4704b4792(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t17);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x41 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	x42 = ia4c1d4f3cd918378(l, lid0, splat(u32::MAX), t16.as_ptr());
	let t19 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x41.wrapping_sub(1u32));
	let t20 = icaf357dcd0558c60(l, lid0, splat(u32::MAX), t19.as_ptr());
	let t21 = i40ed4a7178e9d3be(l, lid0, splat(u32::MAX), t18.as_ptr(), t19.as_ptr(), t20);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
	let mut t24 = Z1;
	let t25: R<1> = R([vmvnq_u32(t23[0])]);
	{
		let t26 = splat(x41);
		t24 = R([vbslq_u32(t23[0], t26[0], t24[0])]);
	}
	{
		let t27 = Z1;
		t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
	}
	x44 = t24;
	let t28 = splat(2u32);
	let t29: R<1> = R([vaddq_u32(x44[0], t28[0])]);
	let t30 = splat(2u32.wrapping_mul(x42));
	x45 = R([vaddq_u32(t29[0], t30[0])]);
	x46 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 0u32);
	x47 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 16u32);
	x48 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 24u32);
	let t31 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 48u32);
	x49 = t31.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x50 = shared_x28.wrapping_add((2u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x51 = shared_x28.wrapping_add((3u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x52 = 0u32;
	let mut t32 = live;
	loop {
		let t33 = splat(x52);
		let t34: R<1> = R([vcltq_u32(t33[0], x45[0])]);
		t32 = R([vandq_u32(t32[0], t34[0])]);
		if !any(&t32) { break; }
		x53 = i36a6c790a3752c49(l, lid0, t32, t16.as_ptr(), x39, x44, x45, x52, x51, x30, x31, shared);
		x52 = x53.wrapping_shr(32u64 as u32) as u32;
		let t35 = iota(x30);
		let t36 = splat(x53 as u32);
		let t37: R<1> = R([vcltq_u32(t35[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t32[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t32[0], t37[0])]);
		if any(&t39) {
			let mut t41: R<1>;
			if all(&t39) {
				let t42 = (x51 as *const u32).add(x30 as usize);
				t41 = R([vld1q_u32(t42.add(0))]);
			} else {
				let t43 = ix_on(t39, t35);
				let t44 = x51 as *const u32;
				let mut t45 = Z1;
				let t46 = words1(t43);
				t45 = ldj_u32(|j| t44.add(t46[j] as usize) as *const u8);
				t41 = t45;
			}
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], t22[0], t38[0])]);
		}
		x54 = t38;
		x55_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x55_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x55_28 = t22;
		let t47: R<1> = R([vcneq_u32(x54[0], t22[0])]);
		let t48: R<1> = R([vandq_u32(t32[0], t47[0])]);
		if any(&t48) {
			let t49 = i8b04784bfab4fa20(l, lid0, t48, t16.as_ptr(), x39, x40, x44, x54);
			let t50 = iota(0u32);
			let t51 = ix_on(t48, t50);
			let t52 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t51, 32);
			x55_0 = R([vbslq_u32(t48[0], t52[0], x55_0[0])]);
			let t53 = ix_on(t48, t50);
			let t54 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t53, 32);
			x55_4 = R([vbslq_u32(t48[0], t54[0], x55_4[0])]);
			let t55 = ix_on(t48, t50);
			let t56 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(8) as *const u8, t55, 32);
			x55_8 = R([vbslq_u32(t48[0], t56[0], x55_8[0])]);
			let t57 = ix_on(t48, t50);
			let t58 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(12) as *const u8, t57, 32);
			x55_12 = R([vbslq_u32(t48[0], t58[0], x55_12[0])]);
			let t59 = ix_on(t48, t50);
			let t60 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(16) as *const u8, t59, 32);
			x55_16 = R([vbslq_u32(t48[0], t60[0], x55_16[0])]);
			let t61 = ix_on(t48, t50);
			let t62 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(20) as *const u8, t61, 32);
			x55_20 = R([vbslq_u32(t48[0], t62[0], x55_20[0])]);
			let t63 = ix_on(t48, t50);
			let t64 = ld_u8((t49.as_ptr() as *const u8).wrapping_add(24) as *const u8, t63, 32);
			let t65: R<1> = R([vtstq_u32(t64[0], t64[0])]);
			x55_24 = R([vbslq_u32(t48[0], t65[0], x55_24[0])]);
			let t66 = ix_on(t48, t50);
			let t67 = ld_u8((t49.as_ptr() as *const u8).wrapping_add(25) as *const u8, t66, 32);
			let t68: R<1> = R([vtstq_u32(t67[0], t67[0])]);
			x55_25 = R([vbslq_u32(t48[0], t68[0], x55_25[0])]);
			let t69 = ix_on(t48, t50);
			let t70 = ld_u16((t49.as_ptr() as *const u8).wrapping_add(26) as *const u8, t69, 32);
			x55_26 = R([vbslq_u32(t48[0], t70[0], x55_26[0])]);
			let t71 = ix_on(t48, t50);
			let t72 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(28) as *const u8, t71, 32);
			x55_28 = R([vbslq_u32(t48[0], t72[0], x55_28[0])]);
		}
		let mut t73 = Z2;
		let t74: R<1> = R([vandq_u32(t32[0], x55_24[0])]);
		let t75: R<1> = R([vbicq_u32(t32[0], x55_24[0])]);
		if any(&t74) {
			let mut t76 = [[0u8; 32]; 16];
			let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x55_0);
			let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x55_4);
			let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x55_8);
			let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x55_12);
			let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x55_16);
			let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x55_20);
			let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x55_24);
			let t84 = core::mem::transmute::<R<1>, [u32; 16]>(x55_25);
			let t85 = core::mem::transmute::<R<1>, [u32; 16]>(x55_26);
			let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x55_28);
			for j in 0..16 { (t76[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t77[j]); (t76[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t78[j]); (t76[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t79[j]); (t76[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t80[j]); (t76[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t81[j]); (t76[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t82[j]); (t76[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t83[j] != 0); (t76[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t84[j] != 0); (t76[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t85[j] as u16); (t76[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t86[j]); }
			let t87: R<2>;
			let t88 = bits(&t74);
			if t88.count_ones() <= 2 {
				let mut t89 = [0u32; 32];
				let mut t90 = t88;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					let t91: *const u8 = ((t76.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t92 = icaf357dcd0558c60(l, lid0, splat(u32::MAX), t91);
					t89[j] = vgetq_lane_u32::<0>(t92[0]);
					t89[16 + j] = vgetq_lane_u32::<0>(t92[1]);
				}
				t87 = core::mem::transmute::<[u32; 32], R<2>>(t89);
			} else {
				t87 = i62db8b2130be2607(l, lid0, t74, t76.as_ptr() as *const u8, 0u32);
			}
			t73 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t87[r], t73[r])));
		}
		{
			let t93 = splat64(0u64);
			t73 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t93[r], t73[r])));
		}
		x56 = t73;
		let mut t94 = Z1;
		let t95: R<1> = R([vandq_u32(t32[0], x55_24[0])]);
		let t96: R<1> = R([vbicq_u32(t32[0], x55_24[0])]);
		if any(&t95) {
			let mut t97 = [[0u8; 32]; 16];
			let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x55_0);
			let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x55_4);
			let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x55_8);
			let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x55_12);
			let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x55_16);
			let t103 = core::mem::transmute::<R<1>, [u32; 16]>(x55_20);
			let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x55_24);
			let t105 = core::mem::transmute::<R<1>, [u32; 16]>(x55_25);
			let t106 = core::mem::transmute::<R<1>, [u32; 16]>(x55_26);
			let t107 = core::mem::transmute::<R<1>, [u32; 16]>(x55_28);
			for j in 0..16 { (t97[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t98[j]); (t97[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t99[j]); (t97[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t100[j]); (t97[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t101[j]); (t97[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t102[j]); (t97[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t103[j]); (t97[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t104[j] != 0); (t97[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t105[j] != 0); (t97[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t106[j] as u16); (t97[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t107[j]); }
			let t108: R<1>;
			let t109 = bits(&t95);
			if t109.count_ones() <= 2 {
				let t110 = core::mem::transmute::<R<2>, [u32; 32]>(x56);
				let mut t111 = [0u32; 16];
				let mut t112 = t109;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = ((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t114 = ib172f6812a015a7c(l, lid0, splat(u32::MAX), t18.as_ptr(), t113, (t110[16 + j] as u64) << 32 | t110[j] as u64);
					t111[j] = vgetq_lane_u32::<0>(t114[0]);
				}
				t108 = core::mem::transmute::<[u32; 16], R<1>>(t111);
			} else {
				t108 = iae6b1dc824336e7a(l, lid0, t95, t18.as_ptr(), t97.as_ptr() as *const u8, 0u32, x56);
			}
			t94 = R([vbslq_u32(t95[0], t108[0], t94[0])]);
		}
		{
			t94 = R([vbslq_u32(t96[0], t22[0], t94[0])]);
		}
		x57 = t94;
		let t115: R<1> = R([vandq_u32(x55_24[0], x55_25[0])]);
		let t116: R<1> = R([vceqq_u32(x57[0], t22[0])]);
		x58 = R([vandq_u32(t115[0], t116[0])]);
		let mut t117 = Z1;
		let t118: R<1> = R([vandq_u32(t32[0], x58[0])]);
		let t119: R<1> = R([vbicq_u32(t32[0], x58[0])]);
		{
			t117 = R([vbslq_u32(t118[0], x54[0], t117[0])]);
		}
		{
			t117 = R([vbslq_u32(t119[0], t22[0], t117[0])]);
		}
		if ((x30.wrapping_mul(2u32)) as u64) + 15 * ((2u32) as u64) <= u32::MAX as u64 {
			let t120 = (shared_x28 as *mut u32).add(x30.wrapping_mul(2u32) as usize);
			let t121 = 2u32 as usize;
			stj_u32(t32, t117, |j| t120.add(j * t121) as *mut u8);
		} else {
			let t122: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t123 = words1(t122);
			stj_u32(t32, t117, |j| (shared_x28 as *mut u32).add(t123[j] as usize) as *mut u8);
		}
		let t124: R<1> = R([x56[0]]);
		if ((x30.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 15 * ((2u32) as u64) <= u32::MAX as u64 {
			let t125 = (shared_x28 as *mut u32).add(x30.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t126 = 2u32 as usize;
			stj_u32(t32, t124, |j| t125.add(j * t126) as *mut u8);
		} else {
			let t127: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t128 = words1(t127);
			stj_u32(t32, t124, |j| (shared_x28 as *mut u32).add(t128[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t32);
		x59 = t22;
		x60 = 0u32;
		let mut t129 = t32;
		loop {
			let t130 = splat(x60);
			let t131: R<1> = R([vcgtq_u32(t35[0], t130[0])]);
			let t132: R<1> = R([vandq_u32(x58[0], t131[0])]);
			let t133: R<1> = R([vceqq_u32(x59[0], t22[0])]);
			let t134: R<1> = R([vandq_u32(t132[0], t133[0])]);
			t129 = R([vandq_u32(t129[0], t134[0])]);
			if !any(&t129) { break; }
			let mut t135 = splat(if (shared_x28.wrapping_add((2u32.wrapping_mul(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((shared_x28.wrapping_add(((((2u32).wrapping_mul(x60)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t136: R<1> = R([x56[0]]);
				let t137 = splat((shared_x28.wrapping_add((2u32.wrapping_mul(x60).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t135 = R([vceqq_u32(t137[0], t136[0])]);
			}
			let t138: R<1> = R([vandq_u32(t129[0], t135[0])]);
			let mut t139: R<1> = t135;
			if any(&t138) {
				let t140: u32 = (shared_x28.wrapping_add((2u32.wrapping_mul(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t141 = splat(t140);
				let t142 = i8b04784bfab4fa20(l, lid0, t138, t16.as_ptr(), x39, x40, x44, t141);
				let mut t143 = [[0u8; 32]; 16];
				let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x55_0);
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x55_4);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x55_8);
				let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x55_12);
				let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x55_16);
				let t149 = core::mem::transmute::<R<1>, [u32; 16]>(x55_20);
				let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x55_24);
				let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x55_25);
				let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x55_26);
				let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x55_28);
				for j in 0..16 { (t143[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t144[j]); (t143[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t145[j]); (t143[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t146[j]); (t143[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t147[j]); (t143[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t148[j]); (t143[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t149[j]); (t143[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t150[j] != 0); (t143[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t151[j] != 0); (t143[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t152[j] as u16); (t143[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t153[j]); }
				let t154: R<1>;
				let t155 = bits(&t138);
				if t155.count_ones() <= 2 {
					let mut t156 = [0u32; 16];
					let mut t157 = t155;
					while t157 != 0 {
						let j = t157.trailing_zeros() as usize;
						t157 &= t157 - 1;
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159: *const u8 = ((t143.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t160 = i0aec1779968e2312(l, lid0, splat(u32::MAX), t158, t159);
						t156[j] = if t160 { u32::MAX } else { 0 };
					}
					t154 = core::mem::transmute::<[u32; 16], R<1>>(t156);
				} else {
					t154 = i2d88f8831793ed18(l, lid0, t138, t142.as_ptr() as *const u8, 0u32, t143.as_ptr() as *const u8, 0u32);
				}
				t139 = R([vbslq_u32(t138[0], t154[0], t139[0])]);
			}
			let t161: R<1> = R([vandq_u32(t129[0], t139[0])]);
			{
				let t162 = splat(x60);
				x59 = R([vbslq_u32(t161[0], t162[0], x59[0])]);
			}
			let t163: R<1> = R([vandq_u32(t129[0], live[0])]);
			let t164 = x60;
			x60 = x60.wrapping_add(1u32);
		}
		let t165: R<1> = R([vceqq_u32(x59[0], t22[0])]);
		x61 = R([vandq_u32(x58[0], t165[0])]);
		let mut t166 = Z1;
		let t167: R<1> = R([vandq_u32(t32[0], x61[0])]);
		let t168: R<1> = R([vbicq_u32(t32[0], x61[0])]);
		if any(&t167) {
			let mut t169 = [[0u8; 32]; 16];
			let t170 = core::mem::transmute::<R<1>, [u32; 16]>(x55_0);
			let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x55_4);
			let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x55_8);
			let t173 = core::mem::transmute::<R<1>, [u32; 16]>(x55_12);
			let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x55_16);
			let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x55_20);
			let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x55_24);
			let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x55_25);
			let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x55_26);
			let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x55_28);
			for j in 0..16 { (t169[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t170[j]); (t169[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t171[j]); (t169[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t172[j]); (t169[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t173[j]); (t169[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t174[j]); (t169[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t175[j]); (t169[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t176[j] != 0); (t169[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t177[j] != 0); (t169[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t178[j] as u16); (t169[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t179[j]); }
			let t180: R<1>;
			let t181 = bits(&t167);
			if t181.count_ones() <= 2 {
				let mut t182 = [0u32; 16];
				let mut t183 = t181;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = ((t169.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t185 = if0cad793ce9031bb(l, lid0, t184);
					t182[j] = vgetq_lane_u32::<0>(t185[0]);
				}
				t180 = core::mem::transmute::<[u32; 16], R<1>>(t182);
			} else {
				t180 = ibe082ffd7838c05b(l, lid0, t167, t169.as_ptr() as *const u8, 0u32);
			}
			t166 = R([vbslq_u32(t167[0], t180[0], t166[0])]);
		}
		{
			let t186 = Z1;
			t166 = R([vbslq_u32(t168[0], t186[0], t166[0])]);
		}
		x62 = t166;
		let mut t187 = Z1;
		let t188: R<1> = R([vandq_u32(t32[0], x61[0])]);
		let t189: R<1> = R([vbicq_u32(t32[0], x61[0])]);
		{
			let t190 = splat(1u32);
			t187 = R([vbslq_u32(t188[0], t190[0], t187[0])]);
		}
		{
			let t191 = Z1;
			t187 = R([vbslq_u32(t189[0], t191[0], t187[0])]);
		}
		let t192 = id8f6ecd9da71ea73(l, lid0, t32, t187, x30, x31, shared);
		let t193 = iota(0u32);
		let t194 = ix_on(t32, t193);
		x63_0 = ld_u32((t192.as_ptr() as *const u8) as *const u8, t194, 8);
		let t195 = id8f6ecd9da71ea73(l, lid0, t32, x62, x30, x31, shared);
		let t196 = ix_on(t32, t193);
		x64_0 = ld_u32((t195.as_ptr() as *const u8) as *const u8, t196, 8);
		let t197: R<1>;
		let t198 = bits(&t32);
		if t198.count_ones() <= 2 {
			let mut t199 = [0u32; 16];
			let mut t200 = t198;
			while t200 != 0 {
				let j = t200.trailing_zeros() as usize;
				t200 &= t200 - 1;
				let t201 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 32u32);
				t199[j] = t201;
			}
			t197 = core::mem::transmute::<[u32; 16], R<1>>(t199);
		} else {
			let t202 = ib4824771414547f4(l, lid0, t32, t18.as_ptr(), 32u32);
			t197 = splat(t202);
		}
		x65 = t197;
		let t203: R<1>;
		let t204 = bits(&t32);
		if t204.count_ones() <= 2 {
			let mut t205 = [0u32; 16];
			let mut t206 = t204;
			while t206 != 0 {
				let j = t206.trailing_zeros() as usize;
				t206 &= t206 - 1;
				let t207 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 40u32);
				t205[j] = t207;
			}
			t203 = core::mem::transmute::<[u32; 16], R<1>>(t205);
		} else {
			let t208 = ib4824771414547f4(l, lid0, t32, t18.as_ptr(), 40u32);
			t203 = splat(t208);
		}
		x66 = t203;
		let t209: R<1>;
		let t210 = bits(&t32);
		if t210.count_ones() <= 2 {
			let mut t211 = [0u32; 16];
			let mut t212 = t210;
			while t212 != 0 {
				let j = t212.trailing_zeros() as usize;
				t212 &= t212 - 1;
				let t213 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 56u32);
				t211[j] = t213;
			}
			t209 = core::mem::transmute::<[u32; 16], R<1>>(t211);
		} else {
			let t214 = ib4824771414547f4(l, lid0, t32, t18.as_ptr(), 56u32);
			t209 = splat(t214);
		}
		x67 = t209;
		let t215: R<1> = R([vaddq_u32(x65[0], x63_0[0])]);
		let t216 = splat(x47);
		let t217: R<1> = R([vcltq_u32(t215[0], t216[0])]);
		let t218: R<1> = R([vandq_u32(x61[0], t217[0])]);
		let t219: R<1> = R([vaddq_u32(x66[0], x64_0[0])]);
		let t220: R<1> = R([vaddq_u32(t219[0], x62[0])]);
		let t221 = splat(x48);
		let t222: R<1> = R([vcleq_u32(t220[0], t221[0])]);
		let t223: R<1> = R([vandq_u32(t218[0], t222[0])]);
		let t224: R<1> = R([vaddq_u32(x67[0], x63_0[0])]);
		let t225 = splat(x49);
		let t226: R<1> = R([vcltq_u32(t224[0], t225[0])]);
		x68 = R([vandq_u32(t223[0], t226[0])]);
		x69 = t22;
		let t227: R<1> = R([vandq_u32(t32[0], x68[0])]);
		if any(&t227) {
			let t228: R<1>;
			let t229 = bits(&t227);
			if t229.count_ones() <= 2 {
				let mut t230 = [0u32; 16];
				let mut t231 = t229;
				while t231 != 0 {
					let j = t231.trailing_zeros() as usize;
					t231 &= t231 - 1;
					let t232 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 88u32, 1u32);
					t230[j] = t232;
				}
				t228 = core::mem::transmute::<[u32; 16], R<1>>(t230);
			} else {
				let t233 = if4f8b1f886891105(l, lid0, t227, t18.as_ptr(), 88u32, 1u32);
				t228 = splat(t233);
			}
			let t234: R<1> = R([vaddq_u32(t228[0], x66[0])]);
			x70 = R([vaddq_u32(t234[0], x64_0[0])]);
			x71 = x55_8;
			let mut t235 = t227;
			loop {
				let mut t236 = [[0u8; 32]; 16];
				let t237 = core::mem::transmute::<R<1>, [u32; 16]>(x55_0);
				let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x55_4);
				let t239 = core::mem::transmute::<R<1>, [u32; 16]>(x55_8);
				let t240 = core::mem::transmute::<R<1>, [u32; 16]>(x55_12);
				let t241 = core::mem::transmute::<R<1>, [u32; 16]>(x55_16);
				let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x55_20);
				let t243 = core::mem::transmute::<R<1>, [u32; 16]>(x55_24);
				let t244 = core::mem::transmute::<R<1>, [u32; 16]>(x55_25);
				let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x55_26);
				let t246 = core::mem::transmute::<R<1>, [u32; 16]>(x55_28);
				for j in 0..16 { (t236[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t237[j]); (t236[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t238[j]); (t236[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t239[j]); (t236[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t240[j]); (t236[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t241[j]); (t236[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t242[j]); (t236[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t243[j] != 0); (t236[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t244[j] != 0); (t236[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t245[j] as u16); (t236[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t246[j]); }
				let t247 = t236.as_ptr() as *const u8;
				let t248 = i76bfe2cf3a42919c(l, lid0, t235, t247, 0u32, &mut x71, &mut x72);
				x73 = R([vbslq_u32(t235[0], t248[0], x73[0])]);
				let t249 = Z1;
				let t250: R<1> = R([vcneq_u32(t248[0], t249[0])]);
				let t251: R<1> = R([vcneq_u32(x73[0], t22[0])]);
				let t252: R<1> = R([vandq_u32(t250[0], t251[0])]);
				t235 = R([vandq_u32(t235[0], t252[0])]);
				if !any(&t235) { break; }
				x74 = 0u32;
				let mut t253 = t235;
				loop {
					let t254 = splat(x74);
					let t255: R<1> = R([vcltq_u32(t254[0], x73[0])]);
					t253 = R([vandq_u32(t253[0], t255[0])]);
					if !any(&t253) { break; }
					let t256: R<1> = R([vshlq_u32(x72[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x74) & 31) as i32)))]);
					let t257: R<1> = R([vandq_u32(t256[0], vdupq_n_u32(255))]);
					let t258 = x70;
					x70 = R([vsubq_u32(x70[0], t253[0])]);
					let t259 = words1(t258);
					stj_u8(t253, t257, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t259[j] as usize * 1));
					let t260: R<1> = R([vandq_u32(t253[0], live[0])]);
					let t261 = x74;
					x74 = x74.wrapping_add(1u32);
				}
			}
			let t262: R<1> = R([vaddq_u32(x66[0], x64_0[0])]);
			let t263: R<1> = R([vaddq_u32(t262[0], x62[0])]);
			let t264: R<1>;
			let t265 = bits(&t227);
			if t265.count_ones() <= 2 {
				let mut t266 = [0u32; 16];
				let mut t267 = t265;
				while t267 != 0 {
					let j = t267.trailing_zeros() as usize;
					t267 &= t267 - 1;
					let t268 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 64u32, 8u32);
					t266[j] = t268;
				}
				t264 = core::mem::transmute::<[u32; 16], R<1>>(t266);
			} else {
				let t269 = if4f8b1f886891105(l, lid0, t227, t18.as_ptr(), 64u32, 8u32);
				t264 = splat(t269);
			}
			let t270: R<1> = R([vaddq_u32(x65[0], x63_0[0])]);
			let t271 = splat(8u32);
			let t272: R<1> = R([vmulq_u32(t271[0], t270[0])]);
			let t273: R<1> = R([vaddq_u32(t264[0], t272[0])]);
			let t274 = cat_w(lo(t263), Z1);
			let t275 = words1(t273);
			stj_u64(t227, t274, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t275[j] as usize * 1));
			let t276: R<1>;
			let t277 = bits(&t227);
			if t277.count_ones() <= 2 {
				let mut t278 = [0u32; 16];
				let mut t279 = t277;
				while t279 != 0 {
					let j = t279.trailing_zeros() as usize;
					t279 &= t279 - 1;
					let t280 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 72u32, 8u32);
					t278[j] = t280;
				}
				t276 = core::mem::transmute::<[u32; 16], R<1>>(t278);
			} else {
				let t281 = if4f8b1f886891105(l, lid0, t227, t18.as_ptr(), 72u32, 8u32);
				t276 = splat(t281);
			}
			let t282: R<1> = R([vaddq_u32(x65[0], x63_0[0])]);
			let t283: R<1> = R([vmulq_u32(t271[0], t282[0])]);
			let t284: R<1> = R([vaddq_u32(t276[0], t283[0])]);
			let t285 = words1(t284);
			stj_u64(t227, x56, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t285[j] as usize * 1));
			let t286 = splat(x46);
			let t287: R<1> = R([vaddq_u32(t286[0], x65[0])]);
			let t288: R<1> = R([vaddq_u32(t287[0], x63_0[0])]);
			x69 = R([vbslq_u32(t227[0], t288[0], x69[0])]);
		}
		let t289 = (x50 as *mut u32).add(x30 as usize);
		if all(&t32) {
			vst1q_u32(t289.add(0), x69[0]);
		} else {
			stj_u32(t32, x69, |j| t289.add(j) as *mut u8);
		}
		let mut t290 = Z1;
		let t291: R<1> = R([vandq_u32(t32[0], x68[0])]);
		let t292: R<1> = R([vbicq_u32(t32[0], x68[0])]);
		{
			let t293 = splat(1u32);
			t290 = R([vbslq_u32(t291[0], t293[0], t290[0])]);
		}
		{
			let t294 = Z1;
			t290 = R([vbslq_u32(t292[0], t294[0], t290[0])]);
		}
		x75 = i7c10261a91c95018(l, lid0, t32, t290, x30, x31, shared);
		let mut t295 = Z1;
		let t296: R<1> = R([vandq_u32(t32[0], x68[0])]);
		let t297: R<1> = R([vbicq_u32(t32[0], x68[0])]);
		{
			t295 = R([vbslq_u32(t296[0], x62[0], t295[0])]);
		}
		{
			let t298 = Z1;
			t295 = R([vbslq_u32(t297[0], t298[0], t295[0])]);
		}
		x76 = i7c10261a91c95018(l, lid0, t32, t295, x30, x31, shared);
		i1524a186ede64168(l, lid0, t32);
		let t299 = Z1;
		let t300: R<1> = R([vceqq_u32(t35[0], t299[0])]);
		let t301: R<1> = R([vandq_u32(t32[0], t300[0])]);
		{
			let t302 = bits(&t301);
			let t303 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
			let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x67);
			let t305 = core::mem::transmute::<R<1>, [u32; 16]>(x66);
			let mut t306 = t302;
			while t306 != 0 {
				let j = t306.trailing_zeros() as usize;
				t306 &= t306 - 1;
				i3246a152ca54efa6(l, lid0, t18.as_ptr(), x46, t303[j], x75, t304[j], t305[j], x76);
			}
		}
		i1524a186ede64168(l, lid0, t32);
		let t307: R<1> = R([vcneq_u32(x55_28[0], t22[0])]);
		let t308: R<1> = R([vandq_u32(x55_24[0], t307[0])]);
		let t309: R<1> = R([vandq_u32(t32[0], t308[0])]);
		if any(&t309) {
			x77 = x57;
			let t310: R<1> = R([vmvnq_u32(x55_25[0])]);
			let t311: R<1> = R([vceqq_u32(x57[0], t22[0])]);
			let t312: R<1> = R([vandq_u32(t310[0], t311[0])]);
			let t313: R<1> = R([vandq_u32(t309[0], t312[0])]);
			if any(&t313) {
				let mut t314 = [[0u8; 32]; 16];
				let t315 = core::mem::transmute::<R<1>, [u32; 16]>(x55_0);
				let t316 = core::mem::transmute::<R<1>, [u32; 16]>(x55_4);
				let t317 = core::mem::transmute::<R<1>, [u32; 16]>(x55_8);
				let t318 = core::mem::transmute::<R<1>, [u32; 16]>(x55_12);
				let t319 = core::mem::transmute::<R<1>, [u32; 16]>(x55_16);
				let t320 = core::mem::transmute::<R<1>, [u32; 16]>(x55_20);
				let t321 = core::mem::transmute::<R<1>, [u32; 16]>(x55_24);
				let t322 = core::mem::transmute::<R<1>, [u32; 16]>(x55_25);
				let t323 = core::mem::transmute::<R<1>, [u32; 16]>(x55_26);
				let t324 = core::mem::transmute::<R<1>, [u32; 16]>(x55_28);
				for j in 0..16 { (t314[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t315[j]); (t314[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t316[j]); (t314[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t317[j]); (t314[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t318[j]); (t314[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t319[j]); (t314[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t320[j]); (t314[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t321[j] != 0); (t314[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t322[j] != 0); (t314[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t323[j] as u16); (t314[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t324[j]); }
				let t325: R<1>;
				let t326 = bits(&t313);
				if t326.count_ones() <= 2 {
					let t327 = core::mem::transmute::<R<2>, [u32; 32]>(x56);
					let mut t328 = [0u32; 16];
					let mut t329 = t326;
					while t329 != 0 {
						let j = t329.trailing_zeros() as usize;
						t329 &= t329 - 1;
						let t330: *const u8 = ((t314.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t331 = ib172f6812a015a7c(l, lid0, splat(u32::MAX), t18.as_ptr(), t330, (t327[16 + j] as u64) << 32 | t327[j] as u64);
						t328[j] = vgetq_lane_u32::<0>(t331[0]);
					}
					t325 = core::mem::transmute::<[u32; 16], R<1>>(t328);
				} else {
					t325 = iae6b1dc824336e7a(l, lid0, t313, t18.as_ptr(), t314.as_ptr() as *const u8, 0u32, x56);
				}
				x78 = t325;
				let t332: R<1> = R([vcneq_u32(x78[0], t22[0])]);
				let t333 = splat(x46);
				let t334: R<1> = R([vaddq_u32(t333[0], x65[0])]);
				let t335: R<1> = R([vaddq_u32(t334[0], x63_0[0])]);
				let t336: R<1> = R([vcltq_u32(x78[0], t335[0])]);
				let t337: R<1> = R([vandq_u32(t332[0], t336[0])]);
				let mut t338 = Z1;
				let t339: R<1> = R([vandq_u32(t313[0], t337[0])]);
				let t340: R<1> = R([vbicq_u32(t313[0], t337[0])]);
				{
					t338 = R([vbslq_u32(t339[0], x78[0], t338[0])]);
				}
				{
					t338 = R([vbslq_u32(t340[0], t299[0], t338[0])]);
				}
				x77 = R([vbslq_u32(t313[0], t338[0], x77[0])]);
			}
			let t341: R<1> = R([vbicq_u32(t309[0], t312[0])]);
			if any(&t341) {
				let t342: R<1> = R([vandq_u32(t341[0], x61[0])]);
				{
					x77 = R([vbslq_u32(t342[0], x69[0], x77[0])]);
				}
				let t343: R<1> = R([vbicq_u32(t341[0], x61[0])]);
				if any(&t343) {
					let t344: R<1> = R([vandq_u32(t343[0], x58[0])]);
					if any(&t344) {
						let t345 = ix_on(t344, x59);
						let t346 = x50 as *const u32;
						let mut t347 = Z1;
						let t348 = words1(t345);
						t347 = ldj_u32(|j| t346.add(t348[j] as usize) as *const u8);
						x77 = R([vbslq_u32(t344[0], t347[0], x77[0])]);
					}
				}
			}
			let t349 = words1(x55_28);
			stj_u32(t309, x77, |j| (x39 as *mut u8).add(t349[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t32);
		let t350: R<1> = R([vandq_u32(t32[0], live[0])]);
	}
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t351 = iota(x30);
		let t352 = Z1;
		let t353: R<1> = R([vceqq_u32(t351[0], t352[0])]);
		let t354: R<1> = R([vandq_u32(live[0], t353[0])]);
		{
			if any(&t354) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x42))); }
		}
	}
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2fe55cbdacebfad(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i4f2d2268e0a6da64(l, lid0, live, x0, &mut (*x1), x2, 0u32, x3);
	return res;
}

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie333c90a298f1acb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x30, mut x31, mut x32, mut x35, mut x36] = [Z1; 27];
	let mut x19 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t10, 256);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 256);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t31, 256);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t33, 256);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t35, 256);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i1bd9421cf38d5430(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = i3a2ca23612121d7f(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t55, 256);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t61 = [0u32; 16];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t64 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t57 = i78c69e5467424192(l, lid0, t21, t56, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t66: R<1> = R([vandq_u32(t21[0], t65[0])]);
			if any(&t66) {
				let t67: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let mut t68 = Z1;
				let t69: R<1> = R([vandq_u32(t66[0], t67[0])]);
				let t70: R<1> = R([vbicq_u32(t66[0], t67[0])]);
				if any(&t69) {
					let t71 = i2e86df3686638b5f(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = R([vbslq_u32(t69[0], t71[0], t68[0])]);
				}
				{
					t68 = R([vbslq_u32(t70[0], t6[0], t68[0])]);
				}
				res = R([vbslq_u32(t66[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t72: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t73, 256);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 16], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t83, 256);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t89 = [0u32; 16];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
				} else {
					t85 = i5fc9e3d704c246fd(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92: R<1> = R([vceqq_u32(x10[0], t7[0])]);
				let t93: R<1> = R([vandq_u32(x9[0], t92[0])]);
				let t94: R<1> = R([vandq_u32(t72[0], t93[0])]);
				{
					res = R([vbslq_u32(t94[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t94[0])]);
				}
				let t95: R<1> = R([vandq_u32(t72[0], live[0])]);
				if any(&t95) {
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t95[0], x9[0])]);
					let t98: R<1> = R([vbicq_u32(t95[0], x9[0])]);
					if any(&t97) {
						let t99: R<1>;
						let t100 = bits(&t97);
						if t100.count_ones() <= 2 {
							let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let mut t102 = [0u32; 16];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i4bdd1b4523bec06e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t101[j]);
								t102[j] = vgetq_lane_u32::<0>(t104[0]);
							}
							t99 = core::mem::transmute::<[u32; 16], R<1>>(t102);
						} else {
							t99 = i760d682b6c1910a7(l, lid0, t97, x0b, x0i, x10);
						}
						t96 = R([vbslq_u32(t97[0], t99[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t105 = ix_on(t95, t0);
					let t106 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t105, 256);
					let t107: R<1>;
					let t108 = bits(&t95);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t111 = [0u32; 16];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t114 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t109[16 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t113, t110[j]);
							t111[j] = t114;
						}
						t107 = core::mem::transmute::<[u32; 16], R<1>>(t111);
					} else {
						t107 = i78c69e5467424192(l, lid0, t95, t106, x0b.wrapping_add(208u64 as usize), x0i, x5);
					}
					x12 = t107;
					let t115 = ix_on(t95, t0);
					let t116 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t115, 256);
					let t117: R<1>;
					let t118 = bits(&t95);
					if t118.count_ones() <= 2 {
						let t119 = core::mem::transmute::<R<2>, [u32; 32]>(t116);
						let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t121 = [0u32; 16];
						let mut t122 = t118;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t119[16 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j]);
							t121[j] = t123;
						}
						t117 = core::mem::transmute::<[u32; 16], R<1>>(t121);
					} else {
						t117 = i4e7f85ed6c92bde8(l, lid0, t95, t116, x1);
					}
					let t124 = splat(3u32);
					let t125: R<1> = R([vceqq_u32(t117[0], t124[0])]);
					let t126: R<1> = R([vandq_u32(t95[0], t125[0])]);
					let mut t127: R<1> = t125;
					if any(&t126) {
						let t128 = ix_on(t126, t0);
						let t129 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t128, 256);
						let t130 = ix_on(t126, t0);
						let t131 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t130, 256);
						let t132 = ix_on(t126, t0);
						let t133 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t132, 256);
						let t134: R<1>;
						let t135 = bits(&t126);
						if t135.count_ones() <= 2 {
							let t136 = core::mem::transmute::<R<2>, [u32; 32]>(t131);
							let t137 = core::mem::transmute::<R<1>, [u32; 16]>(t133);
							let mut t138 = [0u32; 16];
							let mut t139 = t135;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t136[16 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
								t138[j] = t140;
							}
							t134 = core::mem::transmute::<[u32; 16], R<1>>(t138);
						} else {
							t134 = i5eb6b67aede8ef98(l, lid0, t126, t131, t133, t19);
						}
						let t141: R<1> = R([t134[0]]);
						let t142 = t129 + cat_w(t141, Z1);
						let t143 = lda_u32(t142, t126);
						let t144 = splat(0i32 as u32);
						let t145: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t143[0]), vreinterpretq_s32_u32(t144[0]))]);
						t127 = R([vbslq_u32(t126[0], t145[0], t127[0])]);
					}
					x13 = t127;
					let t146 = i43c6179a35c1d4f4(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = ic4212d2e419de5ad(l, lid0, t95, t146.as_ptr() as *const u8, 0u32);
					let mut t147 = t95;
					loop {
						let t148: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t147 = R([vandq_u32(t147[0], t148[0])]);
						if !any(&t147) { break; }
						let mut t149 = Z1;
						let t150: R<1> = R([vandq_u32(t147[0], x9[0])]);
						let mut t151: R<1> = x9;
						if any(&t150) {
							let t152: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t153: R<1> = R([vbicq_u32(t150[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = i33b9af235c2a1c4f(l, lid0, t153, x0b, x0i, x10, x15);
								let t156: R<1> = R([vmvnq_u32(t155[0])]);
								t154 = R([vbslq_u32(t153[0], t156[0], t154[0])]);
							}
							t151 = R([vbslq_u32(t150[0], t154[0], t151[0])]);
						}
						let t157: R<1> = R([vandq_u32(t147[0], t151[0])]);
						if any(&t157) {
							t149 = R([vorrq_u32(t149[0], t157[0])]);
						}
						let t158: R<1> = R([vbicq_u32(vandq_u32(t147[0], live[0]), t149[0])]);
						if any(&t158) {
							let t159 = i72b0e8ce43e2d2cc(l, lid0, t158, x0b, x0i, x1, x5, x7, x15);
							let t160: R<1> = R([vmvnq_u32(t159[0])]);
							let t161: R<1> = R([vandq_u32(t158[0], t160[0])]);
							if any(&t161) {
								t149 = R([vorrq_u32(t149[0], t161[0])]);
							}
							let t162: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t149[0])]);
							if any(&t162) {
								let t163: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t164: R<1> = R([vandq_u32(t162[0], t163[0])]);
								let mut t165: R<1> = t163;
								if any(&t164) {
									let t166 = ix_on(t164, t0);
									let t167 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t166, 256);
									let t168 = i1aa073f7a9003506(l, lid0, t164, x0b, x0i, t167, x0b.wrapping_add(208u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t169: R<1> = R([vmvnq_u32(t168[0])]);
									t165 = R([vbslq_u32(t164[0], t169[0], t165[0])]);
								}
								let t170: R<1> = R([vandq_u32(t162[0], t165[0])]);
								if any(&t170) {
									t149 = R([vorrq_u32(t149[0], t170[0])]);
								}
								let t171: R<1> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t149[0])]);
								if any(&t171) {
									let t172: R<1>;
									let t173 = bits(&t171);
									if t173.count_ones() <= 2 {
										let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
										let t176 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t179 = [0u32; 16];
										let mut t180 = t173;
										while t180 != 0 {
											let j = t180.trailing_zeros() as usize;
											t180 &= t180 - 1;
											let t181 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t174[j], t175[j], 1i32, ((t176[16 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8, t177[j], t178[j]);
											t179[j] = t181;
										}
										t172 = core::mem::transmute::<[u32; 16], R<1>>(t179);
									} else {
										let t182 = splat(1i32 as u32);
										t172 = iec2e6a8dad9604b0(l, lid0, t171, x0b, x0i, x1, x15, t182, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t171[0], t172[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t171[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t171[0])]);
									}
								}
							}
						}
						let t183: R<1> = R([vandq_u32(t147[0], live[0])]);
						let t184 = ic4212d2e419de5ad(l, lid0, t183, t146.as_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t183[0], t184[0], x15[0])]);
						t147 = R([vandq_u32(t147[0], live[0])]);
					}
					let t185: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t185) {
						let t186: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t187 = Z1;
						let t188: R<1> = R([vandq_u32(t185[0], t186[0])]);
						let t189: R<1> = R([vbicq_u32(t185[0], t186[0])]);
						if any(&t188) {
							let t190 = i2e86df3686638b5f(l, lid0, t188, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t187 = R([vbslq_u32(t188[0], t190[0], t187[0])]);
						}
						{
							t187 = R([vbslq_u32(t189[0], x6[0], t187[0])]);
						}
						res = R([vbslq_u32(t185[0], t187[0], res[0])]);
						live = R([vbicq_u32(live[0], t185[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t191 = ix_on(live, t0);
			let t192 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t191, 256);
			let t193: R<1>;
			let t194 = bits(&live);
			if t194.count_ones() <= 2 {
				let t195 = core::mem::transmute::<R<2>, [u32; 32]>(t192);
				let t196 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t197 = [0u32; 16];
				let mut t198 = t194;
				while t198 != 0 {
					let j = t198.trailing_zeros() as usize;
					t198 &= t198 - 1;
					let t199: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t200 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t195[16 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t199, t196[j]);
					t197[j] = t200;
				}
				t193 = core::mem::transmute::<[u32; 16], R<1>>(t197);
			} else {
				t193 = i0cf6bfea34c9fcbb(l, lid0, live, t192, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x16 = t193;
			let t201: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t202: R<1> = R([vandq_u32(live[0], t201[0])]);
			if any(&t202) {
				let t203: R<1>;
				let t204 = bits(&t202);
				if t204.count_ones() <= 2 {
					let t205 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t206 = [0u32; 16];
					let mut t207 = t204;
					while t207 != 0 {
						let j = t207.trailing_zeros() as usize;
						t207 &= t207 - 1;
						let t208: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t209 = i652e6620f433241a(l, lid0, splat(u32::MAX), t208, t205[j]);
						t206[j] = t209;
					}
					t203 = core::mem::transmute::<[u32; 16], R<1>>(t206);
				} else {
					t203 = i9a59188e17211526(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x17 = t203;
				let t210: R<1>;
				let t211 = bits(&t202);
				if t211.count_ones() <= 2 {
					let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t213 = [0u32; 16];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t216 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = core::mem::transmute::<[u32; 16], R<1>>(t213);
				} else {
					t210 = iac484e3e92c7f526(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x18 = t210;
				let t217: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t218: R<1> = R([vandq_u32(t202[0], t217[0])]);
				{
					res = R([vbslq_u32(t218[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t218[0])]);
				}
				let t219: R<1> = R([vandq_u32(t202[0], live[0])]);
				if any(&t219) {
					let t220: R<2>;
					let t221 = bits(&t219);
					if t221.count_ones() <= 2 {
						let t222 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut t223 = [0u32; 32];
						let mut t224 = t221;
						while t224 != 0 {
							let j = t224.trailing_zeros() as usize;
							t224 &= t224 - 1;
							let t225: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t226 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t225, t222[j]);
							let t227: u64 = t226 as usize as u64;
							t223[j] = t227 as u32;
							t223[16 + j] = (t227 >> 32) as u32;
						}
						t220 = core::mem::transmute::<[u32; 32], R<2>>(t223);
					} else {
						t220 = if9fed1566d49fb25(l, lid0, t219, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x16);
					}
					x19 = t220;
					let t228 = addrs_w(x19, t219);
					x20 = x17;
					let mut t229 = t219;
					loop {
						let t230: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t229 = R([vandq_u32(t229[0], t230[0])]);
						if !any(&t229) { break; }
						let mut t231 = Z1;
						let t232 = ib610d56ad876d2ad(l, lid0, t229, x0b, x0i, x1, x19, x20);
						let t233: R<1> = R([vmvnq_u32(t232[0])]);
						let t234: R<1> = R([vandq_u32(t229[0], t233[0])]);
						if any(&t234) {
							t231 = R([vorrq_u32(t231[0], t234[0])]);
						}
						let t235: R<1> = R([vbicq_u32(vandq_u32(t229[0], live[0]), t231[0])]);
						if any(&t235) {
							let t236: R<1>;
							let t237 = bits(&t235);
							if t237.count_ones() <= 2 {
								let t238 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
								let t239 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t240 = [0u32; 16];
								let mut t241 = t237;
								while t241 != 0 {
									let j = t241.trailing_zeros() as usize;
									t241 &= t241 - 1;
									let t242 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t238[16 + j] as u64) << 32 | t238[j] as u64) as usize as *const u8, t239[j]);
									t240[j] = t242 as u32;
								}
								t236 = core::mem::transmute::<[u32; 16], R<1>>(t240);
							} else {
								t236 = i1c16358baa90b734(l, lid0, t235, x19, x20);
							}
							let t243: R<1>;
							let t244 = bits(&t235);
							if t244.count_ones() <= 2 {
								let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t246 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let t247 = core::mem::transmute::<R<1>, [u32; 16]>(t236);
								let t248 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t249 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t251 = [0u32; 16];
								let mut t252 = t244;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t245[j], t246[j], t247[j] as i32, ((t248[16 + j] as u64) << 32 | t248[j] as u64) as usize as *const u8, t249[j], t250[j]);
									t251[j] = t253;
								}
								t243 = core::mem::transmute::<[u32; 16], R<1>>(t251);
							} else {
								t243 = iec2e6a8dad9604b0(l, lid0, t235, x0b, x0i, x1, x20, t236, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t235[0], t243[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t235[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t235[0])]);
							}
						}
						let t254: R<1> = R([vandq_u32(t229[0], live[0])]);
						let t255 = x20;
						x20 = R([vsubq_u32(x20[0], t254[0])]);
						t229 = R([vandq_u32(t229[0], live[0])]);
					}
					let t256: R<1> = R([vandq_u32(t219[0], live[0])]);
					if any(&t256) {
						res = R([vbslq_u32(t256[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t256[0])]);
					}
				}
			}
			if any(&live) {
				let t257: R<1>;
				let t258 = bits(&live);
				if t258.count_ones() <= 2 {
					let mut t259 = [0u32; 16];
					let mut t260 = t258;
					while t260 != 0 {
						let j = t260.trailing_zeros() as usize;
						t260 &= t260 - 1;
						let t261: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t262 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t261);
						t259[j] = if t262 { u32::MAX } else { 0 };
					}
					t257 = core::mem::transmute::<[u32; 16], R<1>>(t259);
				} else {
					t257 = i84972b558a15952e(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i);
				}
				let t263: R<1> = R([vmvnq_u32(t257[0])]);
				let t264: R<1> = R([vandq_u32(live[0], t263[0])]);
				{
					res = R([vbslq_u32(t264[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t264[0])]);
				}
				if any(&live) {
					let t265 = ix_on(live, t0);
					let t266 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t265, 256);
					let t267: R<1>;
					let t268 = bits(&live);
					if t268.count_ones() <= 2 {
						let t269 = core::mem::transmute::<R<2>, [u32; 32]>(t266);
						let t270 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t271 = [0u32; 16];
						let mut t272 = t268;
						while t272 != 0 {
							let j = t272.trailing_zeros() as usize;
							t272 &= t272 - 1;
							let t273 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t269[16 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, t270[j], 2u32);
							t271[j] = t273;
						}
						t267 = core::mem::transmute::<[u32; 16], R<1>>(t271);
					} else {
						t267 = i5fc9e3d704c246fd(l, lid0, live, t266, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t267[0], x21[0])]);
					let t274 = ix_on(live, t0);
					let t275 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t274, 256);
					let t276: R<1>;
					let t277 = bits(&live);
					if t277.count_ones() <= 2 {
						let t278 = core::mem::transmute::<R<2>, [u32; 32]>(t275);
						let t279 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t280 = [0u32; 16];
						let mut t281 = t277;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t278[16 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 3u32);
							t280[j] = t282;
						}
						t276 = core::mem::transmute::<[u32; 16], R<1>>(t280);
					} else {
						t276 = i5fc9e3d704c246fd(l, lid0, live, t275, x5, 3u32);
					}
					x22 = t276;
					let t283: R<1>;
					let t284 = bits(&live);
					if t284.count_ones() <= 2 {
						let t285 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t286 = [0u32; 16];
						let mut t287 = t284;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = i4bdd1b4523bec06e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t285[j]);
							t286[j] = vgetq_lane_u32::<0>(t288[0]);
						}
						t283 = core::mem::transmute::<[u32; 16], R<1>>(t286);
					} else {
						t283 = i760d682b6c1910a7(l, lid0, live, x0b, x0i, x21);
					}
					x23 = t283;
					let t289 = ix_on(live, t0);
					let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 256);
					let t291: R<1>;
					let t292 = bits(&live);
					if t292.count_ones() <= 2 {
						let t293 = core::mem::transmute::<R<2>, [u32; 32]>(t290);
						let t294 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t295 = [0u32; 16];
						let mut t296 = t292;
						while t296 != 0 {
							let j = t296.trailing_zeros() as usize;
							t296 &= t296 - 1;
							let t297 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t293[16 + j] as u64) << 32 | t293[j] as u64) as usize as *const u8, t294[j]);
							t295[j] = if t297 { u32::MAX } else { 0 };
						}
						t291 = core::mem::transmute::<[u32; 16], R<1>>(t295);
					} else {
						t291 = i9b718872bf565273(l, lid0, live, t290, x1);
					}
					let mut t298 = Z1;
					let t299: R<1> = R([vandq_u32(live[0], t291[0])]);
					let t300: R<1> = R([vbicq_u32(live[0], t291[0])]);
					{
						let t301 = splat((-1i32) as u32);
						t298 = R([vbslq_u32(t299[0], t301[0], t298[0])]);
					}
					{
						let t302 = splat(1i32 as u32);
						t298 = R([vbslq_u32(t300[0], t302[0], t298[0])]);
					}
					x24 = t298;
					let t303: R<1>;
					let t304 = bits(&live);
					if t304.count_ones() <= 2 {
						let mut t305 = [0u32; 16];
						let mut t306 = t304;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = ib4631358308821c4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)));
							t305[j] = vgetq_lane_u32::<0>(t307[0]);
						}
						t303 = core::mem::transmute::<[u32; 16], R<1>>(t305);
					} else {
						t303 = i5116d00a38abc290(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t303[0], x25[0])]);
					let t308: R<1>;
					let t309 = bits(&live);
					if t309.count_ones() <= 2 {
						let t310 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t311 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t312 = [0u32; 16];
						let mut t313 = t309;
						while t313 != 0 {
							let j = t313.trailing_zeros() as usize;
							t313 &= t313 - 1;
							let t314: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t315 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t314, t310[j] as i32, t311[j] != 0);
							t312[j] = if t315 { u32::MAX } else { 0 };
						}
						t308 = core::mem::transmute::<[u32; 16], R<1>>(t312);
					} else {
						t308 = i72401449152173c3(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, x24, x25);
					}
					x26 = t308;
					let t316: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t317: R<1>;
					let t318 = bits(&live);
					if t318.count_ones() <= 2 {
						let t319 = core::mem::transmute::<R<1>, [u32; 16]>(t316);
						let t320 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t321 = [0u32; 16];
						let mut t322 = t318;
						while t322 != 0 {
							let j = t322.trailing_zeros() as usize;
							t322 &= t322 - 1;
							let t323: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t324 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t323, t319[j] as i32, t320[j] != 0);
							t321[j] = if t324 { u32::MAX } else { 0 };
						}
						t317 = core::mem::transmute::<[u32; 16], R<1>>(t321);
					} else {
						t317 = i72401449152173c3(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, t316, x25);
					}
					x27 = t317;
					let t325: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t326: R<1> = R([vandq_u32(live[0], t325[0])]);
					if any(&t326) {
						let t327: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t328: R<1> = R([vmvnq_u32(x27[0])]);
						let t329: R<1> = R([vorrq_u32(t327[0], t328[0])]);
						let t330: R<1> = R([vandq_u32(t326[0], t329[0])]);
						{
							res = R([vbslq_u32(t330[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t330[0])]);
						}
						let t331: R<1> = R([vandq_u32(t326[0], live[0])]);
						if any(&t331) {
							let t332 = ibeffc0f2eb158a8f(l, lid0, t331, x0b, x0i, x21);
							x29 = ic4212d2e419de5ad(l, lid0, t331, t332.as_ptr() as *const u8, 0u32);
							let mut t333 = t331;
							loop {
								let t334: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t333 = R([vandq_u32(t333[0], t334[0])]);
								if !any(&t333) { break; }
								let mut t335 = Z1;
								let t336 = i72b0e8ce43e2d2cc(l, lid0, t333, x0b, x0i, x1, x5, x21, x29);
								let t337: R<1> = R([vmvnq_u32(t336[0])]);
								let t338: R<1> = R([vbicq_u32(t333[0], t337[0])]);
								let mut t339: R<1> = t337;
								if any(&t338) {
									let t340 = iceabe2fdb3603cbb(l, lid0, t338, x0b, x0i, x1, x5, x29, -1i32);
									let t341: R<1> = R([vmvnq_u32(t340[0])]);
									t339 = R([vbslq_u32(t338[0], t341[0], t339[0])]);
								}
								let t342: R<1> = R([vandq_u32(t333[0], t339[0])]);
								if any(&t342) {
									t335 = R([vorrq_u32(t335[0], t342[0])]);
								}
								let t343: R<1> = R([vbicq_u32(vandq_u32(t333[0], live[0]), t335[0])]);
								if any(&t343) {
									let t344: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t345: R<1>;
									let t346 = bits(&t343);
									if t346.count_ones() <= 2 {
										let t347 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t348 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
										let t349 = core::mem::transmute::<R<1>, [u32; 16]>(t344);
										let t350 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t351 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t352 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t353 = [0u32; 16];
										let mut t354 = t346;
										while t354 != 0 {
											let j = t354.trailing_zeros() as usize;
											t354 &= t354 - 1;
											let t355 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t347[j], t348[j], t349[j] as i32, ((t350[16 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, t351[j], t352[j]);
											t353[j] = t355;
										}
										t345 = core::mem::transmute::<[u32; 16], R<1>>(t353);
									} else {
										t345 = iec2e6a8dad9604b0(l, lid0, t343, x0b, x0i, x1, x29, t344, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t343[0], t345[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t343[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t343[0])]);
									}
								}
								let t356: R<1> = R([vandq_u32(t333[0], live[0])]);
								let t357 = ic4212d2e419de5ad(l, lid0, t356, t332.as_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t356[0], t357[0], x29[0])]);
								t333 = R([vandq_u32(t333[0], live[0])]);
							}
							let t358: R<1> = R([vandq_u32(t331[0], live[0])]);
							if any(&t358) {
								res = R([vbslq_u32(t358[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t358[0])]);
							}
						}
					}
					if any(&live) {
						x30 = R([vbslq_u32(live[0], x23[0], x30[0])]);
						let mut t359 = Z1;
						let t360: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t361: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t360) {
							let t362: R<1>;
							let t363 = bits(&t360);
							if t363.count_ones() <= 2 {
								let t364 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t365 = [0u32; 16];
								let mut t366 = t363;
								while t366 != 0 {
									let j = t366.trailing_zeros() as usize;
									t366 &= t366 - 1;
									let t367 = i4bdd1b4523bec06e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t364[j]);
									t365[j] = vgetq_lane_u32::<0>(t367[0]);
								}
								t362 = core::mem::transmute::<[u32; 16], R<1>>(t365);
							} else {
								t362 = i760d682b6c1910a7(l, lid0, t360, x0b, x0i, x22);
							}
							t359 = R([vbslq_u32(t360[0], t362[0], t359[0])]);
						}
						{
							t359 = R([vbslq_u32(t361[0], x23[0], t359[0])]);
						}
						x31 = R([vbslq_u32(live[0], t359[0], x31[0])]);
						let mut t368 = live;
						loop {
							let t369: R<1> = R([vcltq_u32(x30[0], x31[0])]);
							t368 = R([vandq_u32(t368[0], t369[0])]);
							if !any(&t368) { break; }
							let mut t370 = Z1;
							let t371 = i33b9af235c2a1c4f(l, lid0, t368, x0b, x0i, x22, x30);
							let t372: R<1> = R([vmvnq_u32(t371[0])]);
							let t373: R<1> = R([vbicq_u32(t368[0], t372[0])]);
							let mut t374: R<1> = t372;
							if any(&t373) {
								let t375 = i72b0e8ce43e2d2cc(l, lid0, t373, x0b, x0i, x1, x5, x22, x30);
								let t376: R<1> = R([vmvnq_u32(t375[0])]);
								t374 = R([vbslq_u32(t373[0], t376[0], t374[0])]);
							}
							let t377: R<1> = R([vbicq_u32(t368[0], t374[0])]);
							let mut t378: R<1> = t374;
							if any(&t377) {
								let t379 = iceabe2fdb3603cbb(l, lid0, t377, x0b, x0i, x1, x5, x30, 1i32);
								let t380: R<1> = R([vmvnq_u32(t379[0])]);
								t378 = R([vbslq_u32(t377[0], t380[0], t378[0])]);
							}
							let t381: R<1> = R([vandq_u32(t368[0], t378[0])]);
							if any(&t381) {
								t370 = R([vorrq_u32(t370[0], t381[0])]);
							}
							let t382: R<1> = R([vbicq_u32(vandq_u32(t368[0], live[0]), t370[0])]);
							if any(&t382) {
								let t383: R<1>;
								let t384 = bits(&t382);
								if t384.count_ones() <= 2 {
									let t385 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t386 = core::mem::transmute::<R<1>, [u32; 16]>(x30);
									let t387 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t388 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t389 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t390 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t391 = [0u32; 16];
									let mut t392 = t384;
									while t392 != 0 {
										let j = t392.trailing_zeros() as usize;
										t392 &= t392 - 1;
										let t393 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t385[j], t386[j], t387[j] as i32, ((t388[16 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], t390[j]);
										t391[j] = t393;
									}
									t383 = core::mem::transmute::<[u32; 16], R<1>>(t391);
								} else {
									t383 = iec2e6a8dad9604b0(l, lid0, t382, x0b, x0i, x1, x30, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t382[0], t383[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t382[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t382[0])]);
								}
							}
							let t394: R<1> = R([vandq_u32(t368[0], live[0])]);
							let t395 = x30;
							x30 = R([vsubq_u32(x30[0], t394[0])]);
							t368 = R([vandq_u32(t368[0], live[0])]);
						}
						if any(&live) {
							let t396: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t397: R<1> = R([vmvnq_u32(x27[0])]);
							let t398: R<1> = R([vorrq_u32(t396[0], t397[0])]);
							let t399: R<1> = R([vandq_u32(live[0], t398[0])]);
							{
								res = R([vbslq_u32(t399[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t399[0])]);
							}
							if any(&live) {
								x32 = R([vbslq_u32(live[0], x22[0], x32[0])]);
								let mut t400 = live;
								loop {
									let t401: R<1> = R([vcneq_u32(x32[0], t7[0])]);
									let t402: R<1> = R([vcneq_u32(x32[0], x21[0])]);
									let t403: R<1> = R([vandq_u32(t401[0], t402[0])]);
									t400 = R([vandq_u32(t400[0], t403[0])]);
									if !any(&t400) { break; }
									let t404 = i740f697df271c840(l, lid0, t400, x0b, x0i, x32);
									let t405 = iota(0u32);
									let t406 = ix_on(t400, t405);
									let t407 = ld_u32((t404.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t406, 80);
									x32 = R([vbslq_u32(t400[0], t407[0], x32[0])]);
								}
								let t408: R<1> = R([vceqq_u32(x32[0], x21[0])]);
								let t409: R<1> = R([vandq_u32(live[0], t408[0])]);
								if any(&t409) {
									x32 = x22;
									let mut t410 = t409;
									loop {
										let t411: R<1> = R([vcneq_u32(x32[0], x21[0])]);
										t410 = R([vandq_u32(t410[0], t411[0])]);
										if !any(&t410) { break; }
										let mut t412 = Z1;
										let t413 = i740f697df271c840(l, lid0, t410, x0b, x0i, x32);
										x34 = 0u32;
										let t414: R<1>;
										let t415 = bits(&t410);
										if t415.count_ones() <= 2 {
											let mut t416 = [0u32; 16];
											let mut t417 = t415;
											while t417 != 0 {
												let j = t417.trailing_zeros() as usize;
												t417 &= t417 - 1;
												let t418: *const u8 = ((t413.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t419 = i699709ce2f8a9546(l, lid0, splat(u32::MAX), t418);
												t416[j] = t419;
											}
											t414 = core::mem::transmute::<[u32; 16], R<1>>(t416);
										} else {
											t414 = iaa12a17f2374d4ed(l, lid0, t410, t413.as_ptr() as *const u8, 0u32);
										}
										x35 = t414;
										let mut t420 = t410;
										loop {
											let t421 = splat(x34);
											let t422: R<1> = R([vcltq_u32(t421[0], x35[0])]);
											t420 = R([vandq_u32(t420[0], t422[0])]);
											if !any(&t420) { break; }
											let mut t423 = Z1;
											let t424 = splat(x34);
											x36 = i229bef71633f1d9e(l, lid0, t420, x0b, x0i, t413.as_ptr() as *const u8, 0u32, t424);
											let t425: R<1> = R([vceqq_u32(x36[0], t7[0])]);
											let t426: R<1> = R([vcgeq_u32(x36[0], x23[0])]);
											let t427: R<1> = R([vorrq_u32(t425[0], t426[0])]);
											let t428: R<1> = R([vbicq_u32(t420[0], t427[0])]);
											let mut t429: R<1> = t427;
											if any(&t428) {
												let t430 = iota(0u32);
												let t431 = ix_on(t428, t430);
												let t432 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t431, 80);
												let t433 = i33b9af235c2a1c4f(l, lid0, t428, x0b, x0i, t432, x36);
												let t434: R<1> = R([vmvnq_u32(t433[0])]);
												t429 = R([vbslq_u32(t428[0], t434[0], t429[0])]);
											}
											let t435: R<1> = R([vbicq_u32(t420[0], t429[0])]);
											let mut t436: R<1> = t429;
											if any(&t435) {
												let t437 = i72b0e8ce43e2d2cc(l, lid0, t435, x0b, x0i, x1, x5, x21, x36);
												let t438: R<1> = R([vmvnq_u32(t437[0])]);
												t436 = R([vbslq_u32(t435[0], t438[0], t436[0])]);
											}
											let t439: R<1> = R([vbicq_u32(t420[0], t436[0])]);
											let mut t440: R<1> = t436;
											if any(&t439) {
												let t441 = iceabe2fdb3603cbb(l, lid0, t439, x0b, x0i, x1, x5, x36, -1i32);
												let t442: R<1> = R([vmvnq_u32(t441[0])]);
												t440 = R([vbslq_u32(t439[0], t442[0], t440[0])]);
											}
											let t443: R<1> = R([vandq_u32(t420[0], t440[0])]);
											if any(&t443) {
												t423 = R([vorrq_u32(t423[0], t443[0])]);
											}
											let t444: R<1> = R([vbicq_u32(vandq_u32(t420[0], live[0]), t423[0])]);
											if any(&t444) {
												let t445: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t446: R<1>;
												let t447 = bits(&t444);
												if t447.count_ones() <= 2 {
													let t448 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t449 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
													let t450 = core::mem::transmute::<R<1>, [u32; 16]>(t445);
													let t451 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t452 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t453 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t454 = [0u32; 16];
													let mut t455 = t447;
													while t455 != 0 {
														let j = t455.trailing_zeros() as usize;
														t455 &= t455 - 1;
														let t456 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t448[j], t449[j], t450[j] as i32, ((t451[16 + j] as u64) << 32 | t451[j] as u64) as usize as *const u8, t452[j], t453[j]);
														t454[j] = t456;
													}
													t446 = core::mem::transmute::<[u32; 16], R<1>>(t454);
												} else {
													t446 = iec2e6a8dad9604b0(l, lid0, t444, x0b, x0i, x1, x36, t445, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t444[0], t446[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t444[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t444[0])]);
												}
											}
											let t457: R<1> = R([vandq_u32(t420[0], live[0])]);
											let t458 = x34;
											x34 = x34.wrapping_add(1u32);
											t420 = R([vandq_u32(t420[0], live[0])]);
										}
										let t459: R<1> = R([vbicq_u32(vandq_u32(t410[0], live[0]), t412[0])]);
										if any(&t459) {
											let t460 = iota(0u32);
											let t461 = ix_on(t459, t460);
											let t462 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t461, 80);
											x32 = R([vbslq_u32(t459[0], t462[0], x32[0])]);
										}
										let t463: R<1> = R([vandq_u32(t410[0], live[0])]);
										t410 = R([vandq_u32(t410[0], live[0])]);
									}
									let t464: R<1> = R([vandq_u32(t409[0], live[0])]);
									if any(&t464) {
										res = R([vbslq_u32(t464[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t464[0])]);
									}
								}
								if any(&live) {
									x37 = 0u32;
									let mut t465 = live;
									loop {
										let t466 = splat(x37);
										let t467: R<1> = R([vcltq_u32(t466[0], x23[0])]);
										t465 = R([vandq_u32(t465[0], t467[0])]);
										if !any(&t465) { break; }
										let mut t468 = Z1;
										let t469 = splat(x37);
										let t470 = i33b9af235c2a1c4f(l, lid0, t465, x0b, x0i, x21, t469);
										let t471: R<1> = R([vmvnq_u32(t470[0])]);
										let t472: R<1> = R([vbicq_u32(t465[0], t471[0])]);
										let mut t473: R<1> = t471;
										if any(&t472) {
											let t474 = splat(x37);
											let t475 = i33b9af235c2a1c4f(l, lid0, t472, x0b, x0i, x22, t474);
											t473 = R([vbslq_u32(t472[0], t475[0], t473[0])]);
										}
										let t476: R<1> = R([vbicq_u32(t465[0], t473[0])]);
										let mut t477: R<1> = t473;
										if any(&t476) {
											let t478 = splat(x37);
											let t479 = i72b0e8ce43e2d2cc(l, lid0, t476, x0b, x0i, x1, x5, x21, t478);
											let t480: R<1> = R([vmvnq_u32(t479[0])]);
											t477 = R([vbslq_u32(t476[0], t480[0], t477[0])]);
										}
										let t481: R<1> = R([vbicq_u32(t465[0], t477[0])]);
										let mut t482: R<1> = t477;
										if any(&t481) {
											let t483 = splat(x37);
											let t484 = iceabe2fdb3603cbb(l, lid0, t481, x0b, x0i, x1, x5, t483, -1i32);
											let t485: R<1> = R([vmvnq_u32(t484[0])]);
											t482 = R([vbslq_u32(t481[0], t485[0], t482[0])]);
										}
										let t486: R<1> = R([vandq_u32(t465[0], t482[0])]);
										if any(&t486) {
											t468 = R([vorrq_u32(t468[0], t486[0])]);
										}
										let t487: R<1> = R([vbicq_u32(vandq_u32(t465[0], live[0]), t468[0])]);
										if any(&t487) {
											let t488: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t489: R<1>;
											let t490 = bits(&t487);
											if t490.count_ones() <= 2 {
												let t491 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t492 = core::mem::transmute::<R<1>, [u32; 16]>(t488);
												let t493 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t494 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t495 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t496 = [0u32; 16];
												let mut t497 = t490;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t491[j], x37, t492[j] as i32, ((t493[16 + j] as u64) << 32 | t493[j] as u64) as usize as *const u8, t494[j], t495[j]);
													t496[j] = t498;
												}
												t489 = core::mem::transmute::<[u32; 16], R<1>>(t496);
											} else {
												let t499 = splat(x37);
												t489 = iec2e6a8dad9604b0(l, lid0, t487, x0b, x0i, x1, t499, t488, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t487[0], t489[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t487[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t487[0])]);
											}
										}
										let t500: R<1> = R([vandq_u32(t465[0], live[0])]);
										let t501 = x37;
										x37 = x37.wrapping_add(1u32);
										t465 = R([vandq_u32(t465[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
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

/// `wave_semi_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie36a3964401120e4(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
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
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ic0424854e8181edc(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ic0424854e8181edc(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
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

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie399122d2f4d2098(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u64 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x5 = ic98fe408eba121a3(l, lid0, live, x0, x1, x2, x3);
	x6 = ia70517574e3027a4(l, lid0, live, x0, x1, x2, 1u32.wrapping_add(x3), x4.wrapping_shr(10u32 as u32));
	x7 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x5)).0;
	let t0 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>((x4 & 1023u32).wrapping_mul(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(8u32)).0;
	x8 = t0 & x7;
	let t1: u64;
	if ((x8) == (x7)) {
		t1 = i2f69491af01761a1(l, lid0, live, x0, x1, x2, x3.wrapping_add(1u32), x4);
	} else {
		t1 = x8;
	}
	res = t1;
	return res;
}

/// `ungiven_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3eb408f93606e36(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(x1);
	let t1 = iota(x2);
	let t2 = ibb0a5cce14749019(l, lid0, live, x0, t0, t1);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x7 = 0u32;
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x3);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = idb16c44b2d552bb4(l, lid0, live, x3);
			t6 = splat(t11);
		}
		x8 = t6;
		let mut t12 = live;
		loop {
			let t13 = splat(x7);
			let t14: R<1> = R([vcltq_u32(t13[0], x8[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15: R<1>;
			let t16 = bits(&t12);
			if t16.count_ones() <= 2 {
				let mut t17 = [0u32; 16];
				let mut t18 = t16;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x3, x7);
					t17[j] = t19 as u32;
				}
				t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
			} else {
				let t20 = i831f1dd950df02ec(l, lid0, t12, x3, x7);
				t15 = splat(t20 as u32);
			}
			let t21 = splat(0i32 as u32);
			let t22: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t15[0]), vreinterpretq_s32_u32(t21[0]))]);
			let t23: R<1> = R([vandq_u32(t12[0], t22[0])]);
			let mut t24: R<1> = t22;
			if any(&t23) {
				let t25 = splat(x7);
				let t26 = i8349ed6efba9d75b(l, lid0, t23, x0, x1, t1, x3, t25, x4);
				t24 = R([vbslq_u32(t23[0], t26[0], t24[0])]);
			}
			let t27: R<1> = R([vandq_u32(t12[0], t24[0])]);
			{
				let t28 = Z1;
				res = R([vbslq_u32(t27[0], t28[0], res[0])]);
				live = R([vbicq_u32(live[0], t27[0])]);
			}
			let t29: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t30 = x7;
			x7 = x7.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t31 = splat(x1);
					let t32 = splat(x9);
					let t33 = i1c165f4b51a4f777(l, lid0, live, x0, t31, t1, t32);
					let t34 = bits(&live);
					if t34.count_ones() <= 2 {
						let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
						let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
						let mut t37 = t34;
						while t37 != 0 {
							let j = t37.trailing_zeros() as usize;
							t37 &= t37 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t35[j], x9, ((t36[16 + j] as u64) << 32 | t36[j] as u64) as i64);
						}
					} else {
						let t38 = splat64(x5 as usize as u64);
						let t39 = splat(x9);
						ieada0311f9031904(l, lid0, live, t38, x6, t39, t33);
					}
					let t40 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t41 = splat64(x5 as usize as u64);
				let t42 = splat((-1i32) as u32);
				id743706302d0e091(l, lid0, live, t41, x6, t42);
			}
			let t43 = splat(1u32);
			res = R([vbslq_u32(live[0], t43[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f59bb709e17b41(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	res = lda_u32(t1, live);
	return res;
}

/// `delta_r64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4051d8ded6a0e11(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[1]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	for j in 0..16 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<1> = R([vld1q_u32(t2xl.as_ptr().add(0))]);
	let t4: R<1> = R([vld1q_u32(t2xh.as_ptr().add(0))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4336067a61b4546(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 16>(x0b as usize, ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x0i))), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x1)))));
}

/// `ch_pattern_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie46e91091797adb7(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}


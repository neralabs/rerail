//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_join_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec617369b41e0611(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i4096a79e780b4d2f(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i4096a79e780b4d2f(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec8f964751e4ce90(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)))));
	return res;
}

/// `src_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca28be3e006d6f7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `bloom_words`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iece0e98f12ec574f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(10u32);
	let t1: R<1> = R([vmulq_u32(x0[0], t0[0])]);
	let t2 = splat(63u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	x1 = R([vshlq_u32(t3[0], vdupq_n_s32(-6))]);
	x2 = splat(1u32);
	let mut t4 = live;
	loop {
		let t5: R<1> = R([vcltq_u32(x2[0], x1[0])]);
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t8[j];
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t9[j];
				loop {
					if !(x2_j < x1_j) { break; }
					x2_j = x2_j.wrapping_mul(2u32);
				}
				let mut t10 = words1(x2);
				t10[j] = x2_j as u32;
				x2 = regs1(t10);
			}
			break;
		}
		let t11 = splat(2u32);
		let t12: R<1> = R([vmulq_u32(x2[0], t11[0])]);
		x2 = R([vbslq_u32(t4[0], t12[0], x2[0])]);
	}
	res = x2;
	return res;
}

/// `wave_filter_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieced0919df6c5745(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: *const u8 = core::ptr::null();
	let mut x46: *const u8 = core::ptr::null();
	let mut x47: *const u8 = core::ptr::null();
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
		x35 = i6c8e98bfafafbb28(l, lid0, live, x34);
		x36 = 0u32;
		x37 = 0u32;
		x38 = 0u32;
		x39 = ibdb7485fa58ac7c8(l, lid0, live, x33);
		x40 = (arg2 as *const u32).read_unaligned();
		x41 = 0u32;
		't12: loop {
			if !(x41 < x35) { break; }
			't13: {
				let t14 = ida1ddee9d697f8f3(l, lid0, live, x34, x41, 3u32);
				x42 = (x34.wrapping_add((t14 as u64) as usize) as *const u32).read_unaligned();
				if (((x42).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't13;
				}
				let t15 = i72c8acca3779576b(l, lid0, live, x33, x34, x41, x40);
				if t15 {
					x37 = x37.wrapping_add(x42 & 268435455u32);
				} else {
					x36 = x36.wrapping_add(x42 & 268435455u32);
					let t16 = x38;
					x38 = x38.wrapping_add(1u32);
				}
			}
			let t17 = x41;
			x41 = x41.wrapping_add(1u32);
		}
		let t18: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t18 = 0u32;
		} else {
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t18 = i6c8e98bfafafbb28(l, lid0, live, t19);
		}
		x43 = t18;
		let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x44 = i6c8e98bfafafbb28(l, lid0, live, t20);
		let t21: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x43.wrapping_add(x36))) as u64;
		let t22 = ia690b10a7c1dba0c(l, lid0, live, arg5, 4u32, t21);
		if !(t22) {
			return;
		}
		let t23: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x44.wrapping_add(x37))) as u64;
		let t24 = ia690b10a7c1dba0c(l, lid0, live, arg5, 7u32, t23);
		if !(t24) {
			return;
		}
		x45 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x48 = x43;
		x49 = x44;
		x50 = 0u32;
		't25: loop {
			if !(x50 < x35) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
				x51 = (x34.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x51).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i72c8acca3779576b(l, lid0, live, x33, x34, x50, x40);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x49);
					x49 = x49.wrapping_add(x51 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x48);
					x48 = x48.wrapping_add(x51 & 268435455u32);
				}
			}
			let t31 = x50;
			x50 = x50.wrapping_add(1u32);
		}
		(x45.wrapping_add(320usize) as *mut u32).write_unaligned(x48);
		(x45.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x46.wrapping_add(320usize) as *mut u32).write_unaligned(x49);
		(x46.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
	}
}

/// `gone_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecf16346a7a3bee1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1>;
	if ((x5) != (0u32)) {
		t0 = i3f355641c7b4f872(l, lid0, live, x0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i249c11a43b076345(l, lid0, live, x0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `k0_pass_count_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied166af09aa6ee4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, x2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	res = i6874341529fc457a(l, lid0, live, x6, x9);
	return res;
}

/// `delta_sort_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied48224a11c59d7f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x3;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied5a61094857078f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0: i64;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		let t2 = if5aac44ac0ad023a(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
		let t3 = (bits(&live).trailing_zeros() as usize).min(7);
		let t4 = core::mem::transmute::<R<2>, [u32; 16]>(t2);
		t0 = { let j = t3; (((t4[8 + j] as u64) << 32 | t4[j] as u64) as i64) };
	} else {
		t0 = ie7cfbf25d0a23b79(l, lid0, live, a3, a4, x1, x2);
	}
	res = t0;
	return res;
}

/// `wave_head_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied76e753b24e147b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = if5c3915f60ca47a5(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = if5c3915f60ca47a5(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `state_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied78fd8255171e61(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = Z1;
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6 = ib71fb035161faf52(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = R([vbslq_u32(t4[0], t9[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `sk_label_grow`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied8e9f927aa33e59(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = 2u32.wrapping_mul(((x0.wrapping_add(56usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) <= x1;
	if !t0 {
		t0 = x1 >= 2048u32;
	}
	if t0 {
		return;
	}
	x2 = 0u32;
	loop {
		if !(x2 < x1) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			x4 = (x0.wrapping_add(18768usize).wrapping_add((x2 as u64).wrapping_mul(16u64) as usize).wrapping_add((x3 as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4 as u32);
			(x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x4.wrapping_shr(32u64 as u32) as u32);
			let t1 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(2u32.wrapping_mul(x1) as u64);
	x5 = 0u32;
	loop {
		if !(x5 < 2u32.wrapping_mul(x1)) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x5 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	x6 = 0u32;
	't4: loop {
		if !(x6 < x1) { break; }
		't5: {
			x7 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			x8 = (((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add(51536usize).wrapping_add((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
			if ((x7) == (-1i64)) {
				break 't5;
			}
			x9 = if930105e42ceb97a(l, lid0, live, x0, x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x7);
			(x0.wrapping_add(18768usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x8);
			let t6 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
			(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
		}
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `ord_passes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedb8ce0982f937db(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `ch_loc_fcol`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede3aa064b7dd162(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(255u32);
	res = R([vandq_u32(x0[0], t0[0])]);
	return res;
}

/// `docs_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb8262966b3b5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb92724043aa38(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee2fb2b318d67f17(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = icdb8a3469405e6fc(l, lid0, live, x0, x1, x2);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = a0 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = i793a484afe7d18bd(l, lid0, live, x0, a1.wrapping_mul(8u32).wrapping_add(x3));
	}
	let t2: u32;
	if t1 {
		t2 = x3;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee62d28e8c559abe(l: &Launch, lid0: u32, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = ia015ddc226c7acde(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3: R<1> = R([vcneq_u32(t2[0], t0[0])]);
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let t7: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t1[0], t7[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee7b28b6d3293f87(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = if782540cb781e7e1(l, lid0, live, x0, x1, x2, 0u32, x3);
	return res;
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeb3b454409102d4(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i6ef80d248257e65d(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i6ef80d248257e65d(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `wave_retract_clear_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieebcd99bfb87bba8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = 0u32;
	let t0: u32;
	if ((((((x2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != (0u32)) {
		let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t0 = ib59470767bced6f5(l, lid0, live, t1);
	} else {
		t0 = 0u32;
	}
	x7 = t0;
	if ((x7) > (x6)) {
		x6 = x7;
	}
	let t2: u32;
	if ((((((x2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != (0u32)) {
		let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t2 = ib59470767bced6f5(l, lid0, live, t3);
	} else {
		t2 = 0u32;
	}
	x8 = t2;
	if ((x8) > (x6)) {
		x6 = x8;
	}
	let t4: u32;
	if ((((((x2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != (0u32)) {
		let t5 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t4 = ib59470767bced6f5(l, lid0, live, t5);
	} else {
		t4 = 0u32;
	}
	x9 = t4;
	if ((x9) > (x6)) {
		x6 = x9;
	}
	let t6: u32;
	if ((((((x2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != (0u32)) {
		let t7 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t6 = ib59470767bced6f5(l, lid0, live, t7);
	} else {
		t6 = 0u32;
	}
	x10 = t6;
	if ((x10) > (x6)) {
		x6 = x10;
	}
	let t8: u32;
	if ((((((x2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != (0u32)) {
		let t9 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t8 = ib59470767bced6f5(l, lid0, live, t9);
	} else {
		t8 = 0u32;
	}
	x11 = t8;
	if ((x11) > (x6)) {
		x6 = x11;
	}
	let t10: u32;
	if ((((((x2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != (0u32)) {
		let t11 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t10 = ib59470767bced6f5(l, lid0, live, t11);
	} else {
		t10 = 0u32;
	}
	x12 = t10;
	if ((x12) > (x6)) {
		x6 = x12;
	}
	let t12: u32;
	if ((((((x2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != (0u32)) {
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t12 = ib59470767bced6f5(l, lid0, live, t13);
	} else {
		t12 = 0u32;
	}
	x13 = t12;
	if ((x13) > (x6)) {
		x6 = x13;
	}
	let t14: u32;
	if ((((((x2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != (0u32)) {
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		t14 = ib59470767bced6f5(l, lid0, live, t15);
	} else {
		t14 = 0u32;
	}
	x14 = t14;
	if ((x14) > (x6)) {
		x6 = x14;
	}
	res = x6;
	return res;
}

/// `merge_encplan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieec0c521cb3ba053(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i653598590a143744(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i653598590a143744(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `clif_f17_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieedf35ef3604a601(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i63be8aea3b979dfb(l, lid0, live, x0, x1, x2, x3);
	let t1 = ie9790a8750f97d85(l, lid0, live, x0, x1, x2, x3);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `wave_gate_pick_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeee998366e39cec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: bool = false;
	let mut x9: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut t0: bool = (x6.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		t0 = (x6.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
	}
	x8 = t0;
	let mut t1: bool = x7 == 3u32;
	if !t1 {
		let mut t2: bool = x7 == 4u32;
		if t2 {
			t2 = (x6.wrapping_add(364usize) as *const u32).read_unaligned() != 0u32;
		}
		t1 = t2;
	}
	x9 = t1;
	let mut t3: bool = x8;
	if t3 {
		t3 = x9;
	}
	let t4: u32;
	if t3 {
		t4 = i95883d5f5c3defea(l, lid0, live, x6);
	} else {
		t4 = 0u32;
	}
	res = t4;
	return res;
}

/// `docs_of_docs_of_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief97489805b51bc6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x47: [R<1>; 3] = [Z1; 3];
	let mut x48: [R<1>; 3] = [Z1; 3];
	let mut x49: [R<1>; 3] = [Z1; 3];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x53: u32 = 0;
	let mut x37_0: u64 = 0;
	let mut x37_8: u32 = 0;
	let mut x37_12: u32 = 0;
	let mut x37_16: u32 = 0;
	let mut x37_20: u32 = 0;
	let [mut x41, mut x50, mut x51, mut x54, mut x52_0, mut x52_4] = [Z1; 6];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
	x37_0 = (arg2 as *const u64).read_unaligned();
	x37_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x37_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x37_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x37_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = x37_0 as u32;
	let t16 = Z1;
	x41 = t16;
	x42 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x38);
	x43 = 4294967295u32;
	x44 = 0u32;
	x45 = 0u32;
	loop {
		if !(x45 < x42) { break; }
		x46 = x30.wrapping_add(x45);
		let t17 = iota(x46);
		let t18 = splat(x42);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		let mut t20: R<1> = t19;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 8];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x38, x46.wrapping_add(j as u32));
					t23[j] = t25 as u32;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				let t26 = splat64(x38 as usize as u64);
				t21 = i1c16358baa90b734(l, lid0, t19, t26, t17);
			}
			let t27 = splat(0i32 as u32);
			let t28: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t27[0]))]);
			t20 = R([vbslq_u32(t19[0], t28[0], t20[0])]);
		}
		x50 = t20;
		x51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x50) {
			let t29 = t0.as_ptr();
			let t30 = ie79f66cc1faa5744(l, lid0, x50, t29, x40, x38, t17, x37_12, &mut x47);
			x51 = R([vbslq_u32(x50[0], t30[0], x51[0])]);
			let t31 = t0.as_ptr();
			let t32 = ie79f66cc1faa5744(l, lid0, x50, t31, x40, x38, t17, x37_16, &mut x48);
			let t33: R<1> = R([vandq_u32(t32[0], x51[0])]);
			x51 = R([vbslq_u32(x50[0], t33[0], x51[0])]);
			let t34 = t0.as_ptr();
			let t35 = ie79f66cc1faa5744(l, lid0, x50, t34, x40, x38, t17, x37_20, &mut x49);
			let t36: R<1> = R([vandq_u32(t35[0], x51[0])]);
			x51 = R([vbslq_u32(x50[0], t36[0], x51[0])]);
		}
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(x51[0])]);
		{
			let t39 = splat(1u32);
			t37 = R([vbslq_u32(x51[0], t39[0], t37[0])]);
		}
		{
			t37 = R([vbslq_u32(t38[0], t16[0], t37[0])]);
		}
		let t40 = i396f151a39512bc3(l, lid0, splat(u32::MAX), t37, x30, x31, shared);
		let t41 = iota(0u32);
		x52_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t41, 8);
		x52_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 8);
		let t42: R<1> = R([vmvnq_u32(x51[0])]);
		let t43: R<1> = R([vandq_u32(x50[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		{
			t44 = R([vbslq_u32(t43[0], t17[0], t44[0])]);
		}
		{
			let t46 = splat(4294967295u32);
			t44 = R([vbslq_u32(t45[0], t46[0], t44[0])]);
		}
		x53 = ib70d7a2ce8d31cd8(l, lid0, splat(u32::MAX), t44, x30, x31, shared);
		let t47: u32;
		if ((x53) < (x43)) {
			t47 = x53;
		} else {
			t47 = x43;
		}
		x43 = t47;
		let mut t48 = Z1;
		let t49: R<1> = R([vmvnq_u32(x51[0])]);
		{
			let t50: R<1> = R([vshlq_u32(x49[2][0], vdupq_n_s32(-3))]);
			t48 = R([vbslq_u32(x51[0], t50[0], t48[0])]);
		}
		{
			t48 = R([vbslq_u32(t49[0], t16[0], t48[0])]);
		}
		let t51 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), t48, x30, x31, shared);
		x44 = x44.wrapping_add(t51);
		{
			x54 = R([vaddq_u32(x41[0], x52_0[0])]);
			let t52: R<2>;
			let t53 = bits(&x51);
			if t53.count_ones() <= 2 {
				let mut t54 = [0u32; 16];
				let mut t55 = t53;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x38, x46.wrapping_add(j as u32), x37_8);
					let t57: u64 = t56 as u64;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t52 = core::mem::transmute::<[u32; 16], R<2>>(t54);
			} else {
				let t58 = splat64(x38 as usize as u64);
				let t59 = splat(x37_8);
				t52 = ida10d64194e4ab8c(l, lid0, x51, t58, t17, t59);
			}
			let t60 = splat(8u32);
			let t61: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t62: R<1> = R([vaddq_u32(t61[0], t16[0])]);
			let t63: R<1> = R([vmulq_u32(t60[0], t62[0])]);
			let t64 = splat(352u32);
			let t65: R<1> = R([vaddq_u32(t64[0], t63[0])]);
			let t66 = words1(t65);
			stj_u64(x51, t52, |j| (x39 as *mut u8).add(t66[j] as usize * 1));
			let t67: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t68 = splat(1u32);
			let t69: R<1> = R([vaddq_u32(t67[0], t68[0])]);
			let t70: R<1> = R([vmulq_u32(t60[0], t69[0])]);
			let t71: R<1> = R([vaddq_u32(t64[0], t70[0])]);
			let t72: R<1> = R([x47[0][0]]);
			let t73 = cat_w(t72, Z1);
			let t74 = words1(t71);
			stj_u64(x51, t73, |j| (x39 as *mut u8).add(t74[j] as usize * 1));
			let t75: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t76 = splat(2u32);
			let t77: R<1> = R([vaddq_u32(t75[0], t76[0])]);
			let t78: R<1> = R([vmulq_u32(t60[0], t77[0])]);
			let t79: R<1> = R([vaddq_u32(t64[0], t78[0])]);
			let t80: R<1> = R([x48[0][0]]);
			let t81 = cat_w(t80, Z1);
			let t82 = words1(t79);
			stj_u64(x51, t81, |j| (x39 as *mut u8).add(t82[j] as usize * 1));
			let t83: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t84 = splat(3u32);
			let t85: R<1> = R([vaddq_u32(t83[0], t84[0])]);
			let t86: R<1> = R([vmulq_u32(t60[0], t85[0])]);
			let t87: R<1> = R([vaddq_u32(t64[0], t86[0])]);
			let t88: R<1> = R([x49[0][0]]);
			let t89 = cat_w(t88, Z1);
			let t90 = words1(t87);
			stj_u64(x51, t89, |j| (x39 as *mut u8).add(t90[j] as usize * 1));
			let t91: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t92 = splat(4u32);
			let t93: R<1> = R([vaddq_u32(t91[0], t92[0])]);
			let t94: R<1> = R([vmulq_u32(t60[0], t93[0])]);
			let t95: R<1> = R([vaddq_u32(t64[0], t94[0])]);
			let t96: R<1> = R([x47[1][0]]);
			let t97 = cat_w(t96, Z1);
			let t98 = words1(t95);
			stj_u64(x51, t97, |j| (x39 as *mut u8).add(t98[j] as usize * 1));
			let t99: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t100 = splat(5u32);
			let t101: R<1> = R([vaddq_u32(t99[0], t100[0])]);
			let t102: R<1> = R([vmulq_u32(t60[0], t101[0])]);
			let t103: R<1> = R([vaddq_u32(t64[0], t102[0])]);
			let t104: R<1> = R([x47[2][0]]);
			let t105 = cat_w(t104, Z1);
			let t106 = words1(t103);
			stj_u64(x51, t105, |j| (x39 as *mut u8).add(t106[j] as usize * 1));
			let t107: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t108 = splat(6u32);
			let t109: R<1> = R([vaddq_u32(t107[0], t108[0])]);
			let t110: R<1> = R([vmulq_u32(t60[0], t109[0])]);
			let t111: R<1> = R([vaddq_u32(t64[0], t110[0])]);
			let t112: R<1> = R([x48[1][0]]);
			let t113 = cat_w(t112, Z1);
			let t114 = words1(t111);
			stj_u64(x51, t113, |j| (x39 as *mut u8).add(t114[j] as usize * 1));
			let t115: R<1> = R([vmulq_u32(t60[0], x54[0])]);
			let t116 = splat(7u32);
			let t117: R<1> = R([vaddq_u32(t115[0], t116[0])]);
			let t118: R<1> = R([vmulq_u32(t60[0], t117[0])]);
			let t119: R<1> = R([vaddq_u32(t64[0], t118[0])]);
			let t120: R<1> = R([x48[2][0]]);
			let t121 = cat_w(t120, Z1);
			let t122 = words1(t119);
			stj_u64(x51, t121, |j| (x39 as *mut u8).add(t122[j] as usize * 1));
		}
		x41 = R([vaddq_u32(x41[0], x52_4[0])]);
		x45 = x45.wrapping_add(x31);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		return;
	} else {
		let t123 = iota(x30);
		let t124: R<1> = R([vcneq_u32(t123[0], t16[0])]);
		let t125: R<1> = R([vandq_u32(live[0], t124[0])]);
		{
			live = R([vbicq_u32(live[0], t125[0])]);
		}
		if any(&live) {
			let t126: R<2>;
			if ((x43) != (4294967295u32)) {
				let t127: R<2>;
				let t128 = bits(&live);
				let mut t129 = [0u32; 16];
				let mut t130 = t128;
				while t130 != 0 {
					let j = t130.trailing_zeros() as usize;
					t130 &= t130 - 1;
					let t131 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x38, x43, x37_8);
					let t132: u64 = t131 as u64;
					t129[j] = t132 as u32;
					t129[8 + j] = (t132 >> 32) as u32;
				}
				t127 = core::mem::transmute::<[u32; 16], R<2>>(t129);
				t126 = t127;
			} else {
				t126 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t133 = core::mem::transmute::<R<2>, [u32; 16]>(t126);
			let t134 = bits(&live);
			if t134 != 0 { let j = 31 - t134.leading_zeros() as usize; (x39.wrapping_add(336usize) as *mut i64).write_unaligned(((t133[8 + j] as u64) << 32 | t133[j] as u64) as i64); }
			let t135 = bits(&live);
			let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
			let mut t137 = t135;
			while t137 != 0 {
				let j = t137.trailing_zeros() as usize;
				t137 &= t137 - 1;
				ie0bf86c1849e04e2(l, lid0, x39, t136[j]);
			}
			(x39.wrapping_add(344usize) as *mut u64).write_unaligned(x44 as u64);
			let t138 = splat(64u32);
			let t139: R<1> = R([vmulq_u32(t138[0], x41[0])]);
			let t140 = splat(32u32);
			let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
			let t142 = bits(&live);
			if t142 != 0 {
			    let j = 31 - t142.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t141)[j]);
			}
		}
	}
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefa20c4423c68bef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = ice66b0c7e9b39d53(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let t2 = splat64(t1 as usize as u64);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t4[j] as usize * 80));
	let t5 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t8 = words1(t3);
		stj_u8(t6, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words1(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words1(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = words1(t3);
		stj_u64(t6, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t11[j] as usize * 80));
		let t12: R<1>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			t12 = i096028717b329210(l, lid0, t6, x2);
		}
		let t18 = words1(t3);
		stj_u32(t6, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t18[j] as usize * 80));
		let t19 = ix_on(t6, t3);
		let t20 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t19, 80);
		let t21: R<1>;
		let t22 = bits(&t6);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(t20);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = id146557623b5511b(l, lid0, splat(u32::MAX), x0, t23[j]);
				t24[j] = t26;
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t21 = i40ed6929fe7e0437(l, lid0, t6, x0, t20);
		}
		let t27 = words1(t3);
		stj_u32(t6, t21, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = ix_on(t6, t3);
		let t29 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t28, 80);
		let t30: R<1>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
				t33[j] = t35;
			}
			t30 = core::mem::transmute::<[u32; 8], R<1>>(t33);
		} else {
			t30 = ifffd04008e69d207(l, lid0, t6, x2);
		}
		let t36: R<1> = R([vaddq_u32(t29[0], t30[0])]);
		let t37 = words1(t3);
		stj_u32(t6, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = x2 + splat64(344u64);
		let t39: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
		let t41 = words1(t3);
		stj_u32(t6, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t41[j] as usize * 80));
		let t42 = x2 + splat64(348u64);
		let t43: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
		let t45 = words1(t3);
		stj_u32(t6, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t45[j] as usize * 80));
		let t46 = x2 + splat64(344u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t48 = t46 + splat64(48u64);
		let t49: [usize; 8] = core::array::from_fn(|j| t47[j].wrapping_add(48u64 as u64 as usize));
		let t50 = words1(t3);
		stj_u64(t6, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t50[j] as usize * 80));
		let t51 = splat64(0u64);
		let t52 = words1(t3);
		stj_u64(t6, t51, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t52[j] as usize * 80));
		let t53 = Z1;
		let t54 = words1(t3);
		stj_u32(t6, t53, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t54[j] as usize * 80));
		let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
		for j in 0..8 { if t55[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t56 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t57 = words1(t3);
		stj_u8(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t57[j] as usize * 80));
		let t58 = x2 + splat64(336u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61 = x2 + t60;
		let t62 = words1(t3);
		stj_u64(live, t61, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t62[j] as usize * 80));
		let t63 = x2 + splat64(344u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words1(t3);
		stj_u64(live, t66, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t67[j] as usize * 80));
		let t68 = x2 + splat64(352u64);
		let t69: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = x2 + t70;
		let t72 = words1(t3);
		stj_u64(live, t71, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t72[j] as usize * 80));
		let t73 = ix_on(live, t3);
		let t74 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t73, 80);
		let t75: R<1>;
		let t76 = bits(&live);
		if t76.count_ones() <= 2 {
			let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
			let mut t78 = [0u32; 8];
			let mut t79 = t76;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8);
				t78[j] = t80;
			}
			t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
		} else {
			t75 = i802454d4e888592b(l, lid0, live, t74);
		}
		let t81 = words1(t3);
		stj_u32(live, t75, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t81[j] as usize * 80));
		let t82 = x2 + splat64(444u64);
		let t83: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
		let t85 = words1(t3);
		stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 80));
		let t86 = ix_on(live, t3);
		let t87 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t86, 80);
		let t88 = Z1;
		let t89: R<1> = R([vcneq_u32(t87[0], t88[0])]);
		let t90 = x2 + splat64(392u64);
		let t91: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
		let t93 = ne64(t92, splat64(0u64));
		let t94: R<1> = R([vandq_u32(t89[0], t93[0])]);
		let mut t95 = Z2;
		let t96: R<1> = R([vandq_u32(live[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(live[0], t94[0])]);
		{
			let t98 = x2 + splat64(392u64);
			let t99: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t100 = ldj_u64(|j| (t99[j] as *const u8) as *const u8);
			let t101 = x2 + t100;
			t95 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t101[r], t95[r])));
		}
		{
			let t102 = splat64(0u64);
			t95 = R(core::array::from_fn(|r| vbslq_u32(t97[0], t102[r], t95[r])));
		}
		let t103 = words1(t3);
		stj_u64(live, t95, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t103[j] as usize * 80));
		let t104: R<1>;
		let t105 = bits(&live);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t107 = [0u32; 8];
			let mut t108 = t105;
			while t108 != 0 {
				let j = t108.trailing_zeros() as usize;
				t108 &= t108 - 1;
				let t109 = i49d7f23fe7ab4cee(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
				t107[j] = t109;
			}
			t104 = core::mem::transmute::<[u32; 8], R<1>>(t107);
		} else {
			t104 = ia5a45f169e9f013d(l, lid0, live, x2);
		}
		let t110 = words1(t3);
		stj_u32(live, t104, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t110[j] as usize * 80));
		let t111 = ix_on(live, t3);
		let t112 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t111, 80);
		let t113 = t112 + splat64(4u64);
		let t114 = lda_u32(t113, live);
		let t115 = splat(64u32);
		let t116: R<1> = R([vandq_u32(t114[0], t115[0])]);
		let t117: R<1> = R([vcneq_u32(t116[0], t88[0])]);
		let mut t118 = Z1;
		let t119: R<1> = R([vandq_u32(live[0], t117[0])]);
		let t120: R<1> = R([vbicq_u32(live[0], t117[0])]);
		if any(&t119) {
			let t121 = ix_on(t119, t3);
			let t122 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t121, 80);
			let t123 = t122 + splat64(208u64);
			let t124 = lda_u32(t123, t119);
			t118 = R([vbslq_u32(t119[0], t124[0], t118[0])]);
		}
		{
			let t125 = splat(4294967295u32);
			t118 = R([vbslq_u32(t120[0], t125[0], t118[0])]);
		}
		let t126 = words1(t3);
		stj_u32(live, t118, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t126[j] as usize * 80));
		let t127 = x2 + splat64(432u64);
		let t128: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t129 = ldj_u32(|j| (t128[j] as *const u8) as *const u8);
		let t130 = words1(t3);
		stj_u32(live, t129, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t130[j] as usize * 80));
		let t131 = x2 + splat64(436u64);
		let t132: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t133 = ldj_u32(|j| (t132[j] as *const u8) as *const u8);
		let t134 = words1(t3);
		stj_u32(live, t133, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t134[j] as usize * 80));
		let t135 = x2 + splat64(432u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t137 = t135 + splat64(48u64);
		let t138: [usize; 8] = core::array::from_fn(|j| t136[j].wrapping_add(48u64 as u64 as usize));
		let t139 = words1(t3);
		stj_u64(live, t137, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t139[j] as usize * 80));
		let t140 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t140[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefafc038501827ae(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = ib46858e26e0899ab(l, lid0, live, x0, x1);
	x4 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x3.wrapping_add(48u32);
	x6 = 0u32;
	loop {
		let mut t0: bool = x6 < x2;
		if t0 {
			t0 = x6 < x4;
		}
		if !t0 { break; }
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `enc_form`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefb0112ff9c6b25b(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64, x2: i64) -> i64 {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	if ((x0) == (0u32)) {
		res = x1;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1.wrapping_shr(18i64 as u32);
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 & x3;
		return res;
	}
	if ((x0) == (3u32)) {
		res = (x1 as u64).wrapping_sub(x2 as u64) as i64;
		return res;
	}
	if ((x0) == (4u32)) {
		res = (x1.wrapping_shr(18i64 as u32) as u64).wrapping_sub(x2.wrapping_shr(18i64 as u32) as u64) as i64;
		return res;
	}
	res = (x1 & x3).wrapping_sub(x2 & x3);
	return res;
}

/// `member_kills_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefc2991f4b74ac65(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t7, 80);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(t8[0], t10[0])]);
		t4 = R([vbslq_u32(t5[0], t11[0], t4[0])]);
	}
	if any(&t6) {
		let t12 = ix_on(t6, t0);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 80);
		let t14: R<1>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ie017ed5be37861dc(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			t14 = i668d16a14ac304b0(l, lid0, t6, t13);
		}
		let t20 = ix_on(t6, t0);
		let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 80);
		let t22: R<1>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t21);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
				t25[j] = t27;
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t22 = i802454d4e888592b(l, lid0, t6, t21);
		}
		let t28: R<1> = R([vsubq_u32(t14[0], t22[0])]);
		t4 = R([vbslq_u32(t6[0], t28[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieff5e8a0a2c4f1fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i80818f70e8109915(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = iefa20c4423c68bef(l, lid0, t2, x0, x3);
		let t5 = ib456fcb45e52936b(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `clif_f17_length`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0291745595675d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = ifea8b917153f4d5e(l, lid0, live, x0, x1, x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	let t1: R<1> = R([t0[0]]);
	let t2: R<1> = R([x4[0]]);
	res = i1e1c21799f8ac46b(l, lid0, live, x0, x1, x2, t1, t2, 2u32, 3u32, x3);
	return res;
}

/// `phase_ranges`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if06b8ef10f4b7d90(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut x10: i64 = 0;
	let mut x11: i64 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = 0u32;
	x5 = x3;
	x6 = 0u32;
	loop {
		if !(x5 >= (x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x6 = x6.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		x5 = x5.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = x6.wrapping_add(x5.wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	x7 = 9223372036854775807i64;
	x8 = (-9223372036854775807i64).wrapping_sub(1i64);
	x9 = 0u32;
	loop {
		if !(x9 < (x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x10 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))) as u64) as usize) as *const i64).read_unaligned();
		x11 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		let t1: i64;
		if ((x10) < (x7)) {
			t1 = x10;
		} else {
			t1 = x7;
		}
		x7 = t1;
		let t2: i64;
		if ((x11) > (x8)) {
			t2 = x11;
		} else {
			t2 = x8;
		}
		x8 = t2;
		let t3 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t4: u32 = (x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(120u32);
	x12 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t4, 8u32);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)) as u64) as usize) as *mut i64).write_unaligned(x7);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(x8);
}

/// `wave_filter_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if07e0a2ee3990b41(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut x39 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<1> = R([vshlq_u32(x35[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(5u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = idaeb36ce825586b0(l, lid0, live, x33, t20, x34, x32, x36, 5u32);
			let t21 = splat(4294967295u32);
			let t22: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			{
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			if any(&live) {
				let t24 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i556270d6317fc0ac(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = ic0ad279904dc9dec(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				if any(&t29) {
					let t31: R<2>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 16];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[8 + j] = (t36 >> 32) as u32;
						}
						t31 = core::mem::transmute::<[u32; 16], R<2>>(t33);
					} else {
						let t37 = i3263a9b19f7c8ac8(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t31[r], t28[r])));
				}
				if any(&t30) {
					let t38: R<2>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 16];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[8 + j] = (t43 >> 32) as u32;
						}
						t38 = core::mem::transmute::<[u32; 16], R<2>>(t40);
					} else {
						let t44 = i3263a9b19f7c8ac8(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t38[r], t28[r])));
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51: R<1> = R([vandq_u32(x35[0], t50[0])]);
				let t52 = id324458d034641ef(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 5u32, x39, t51);
			}
		}
	}
}

/// `cand_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0873b617d3583ee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: R<1>, x5: &mut R<2>) -> R<1> {
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcltq_u32(x4[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ifa6243f922e69741(l, lid0, t5, x0, x1b, x1i, x4);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8 = splat(4294967295u32);
		t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
	}
	x6 = t4;
	let t9 = splat(4294967295u32);
	let t10: R<1> = R([vceqq_u32(x6[0], t9[0])]);
	let mut t11 = Z1;
	let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
	let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
	{
		let t14 = splat(0i32 as u32);
		t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
	}
	if any(&t13) {
		let t15 = i8f201f5e7906225c(l, lid0, t13, x0, x2, x3, x6, &mut (*x5));
		t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
	}
	res = t11;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if09c85ed0ce7cbb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = i65e2aae51284ba5f(l, lid0, live, x0, x1, x2);
	let t1 = i87a33710bb645d5c(l, lid0, live, x0, t0);
	res = ic266d3cc7e1768ae(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `wv_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0b918bee249ea6f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (((x0.wrapping_add(((x5) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
		t0 = ic8fb020f2ad1bfec(l, lid0, live, x0, x1, x2, x3, x4, (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t1 = idc02e0ed499a2234(l, lid0, live, x0, x5);
		t0 = splat64(t1 as u64);
	}
	res = t0;
	return res;
}

/// `st_counted`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0ed75b927b07bcc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 16777216u32) != 0u32;
	return res;
}

/// `wv_list`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0fc942ef121545b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_part_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1017933b41fa0b5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> [[u8; 8]; 8] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
    let a3: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x2_0, mut x2_4] = [Z1; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = Z1;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = splat(a0);
	x2_0 = t1;
	x2_4 = splat(a1);
	let mut t2: bool = a2 == 4294967295u32;
	if !t2 {
		t2 = a3;
	}
	if t2 {
		let mut t3 = [[0u8; 8]; 8];
		let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x2_0);
		let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2_4);
		for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t4[j]); (t3[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t5[j]); }
		for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = i69c307633b7a805b(l, lid0, live, x0, x1);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		x2_4 = R([vbslq_u32(t8[0], x2_0[0], x2_4[0])]);
		let mut t9 = [[0u8; 8]; 8];
		let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2_0);
		let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2_4);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		let t12 = core::mem::transmute::<R<1>, [u32; 8]>(t8);
		for j in 0..8 { if t12[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), a4, t15[j], 4u32);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			let t20 = splat64(a4 as usize as u64);
			let t21 = splat(4u32);
			t13 = i5f3bdfadb926e537(l, lid0, live, t20, x3, t21);
		}
		let t22: R<1> = R([t13[0]]);
		x2_0 = R([vaddq_u32(t1[0], t22[0])]);
		let t23: R<2>;
		let t24 = bits(&live);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t26 = [0u32; 16];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), a4, t25[j], 2u32);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 16], R<2>>(t26);
		} else {
			let t30 = splat64(a4 as usize as u64);
			let t31 = splat(2u32);
			t23 = i5f3bdfadb926e537(l, lid0, live, t30, x3, t31);
		}
		let t32: R<1> = R([t23[0]]);
		x2_4 = R([vaddq_u32(x2_0[0], t32[0])]);
		let mut t33 = [[0u8; 8]; 8];
		let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x2_0);
		let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x2_4);
		for j in 0..8 { (t33[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t34[j]); (t33[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t35[j]); }
		let t36 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t36[j] != 0 { res[j] = (((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_tape_end_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if17eb05fc7c0f95c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5: R<1>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t11 = [0u32; 8];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i27d8af03296d16a1(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t5 = id9d860a7269c80e9(l, lid0, t4, x0, x1, x2, x3);
		}
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t20 = [0u32; 8];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ib8b50785780510ff(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t14 = ibda160b0bc6158da(l, lid0, live, x0, x1, x2, x3);
		}
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_key_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1ab0abb4f29b211(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = R([veorq_u32(t0[0], x0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t6[j];
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: u32 = t7[j];
				let mut x4_j: u32 = x4;
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let mut x5_j: u64 = (t8[8 + j] as u64) << 32 | t8[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t9 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t10 = words1(x3);
				t10[j] = x3_j as u32;
				x3 = regs1(t10);
				let mut t11 = words2(x5);
				t11[j] = x5_j as u32;
				t11[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t11);
			}
			break;
		}
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<1> = R([x5[0]]);
		let t15: R<1> = R([veorq_u32(x3[0], t14[0])]);
		let t16 = splat(2246822519u32);
		let t17: R<1> = R([vmulq_u32(t15[0], t16[0])]);
		x3 = R([vbslq_u32(t1[0], t17[0], x3[0])]);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<1> = R([t18[0]]);
		let t20: R<1> = R([veorq_u32(x3[0], t19[0])]);
		let t21 = splat(3266489917u32);
		let t22: R<1> = R([vmulq_u32(t20[0], t21[0])]);
		x3 = R([vbslq_u32(t1[0], t22[0], x3[0])]);
		let t23: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x3[0], t25[0])]);
	return res;
}

/// `consolidate_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1b0ef053775428b(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x38_0: *const u8 = core::ptr::null();
	let mut x38_24: u32 = 0;
	let mut x38_28: u32 = 0;
	let mut x38_32: u32 = 0;
	let mut x37_204: u32 = 0;
	let mut x44 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
	let t16 = i841aecc0a15585cd(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	x37_204 = (t16.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t17, x37_204);
	x38_0 = (t18.as_ptr() as *const *const u8).read_unaligned();
	x38_24 = (t18.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x38_28 = (t18.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x38_32 = (t18.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = 0u32;
	x41 = 0u32;
	x42 = 0u32;
	loop {
		if !(x42 < 64u32) { break; }
		x43 = x30.wrapping_add(x35.wrapping_mul(64u32).wrapping_add(x42));
		let t19 = iota(x30.wrapping_add(x42));
		let t20 = splat(64u32);
		let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
		let t22 = iota(x43);
		let t23 = splat(x37_204);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t21[0], t24[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vmvnq_u32(t25[0])]);
		if any(&t25) {
			let t28: R<1>;
			if (4u32) == 4u32 && ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
				let t29 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
				t28 = R(core::array::from_fn(|r| vld1q_u32((t29 as *const u32).add(8 * r))));
			} else {
				let mut t30 = Z1;
				if ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
					let t31 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
					let t32 = (4u32 as usize) * 1;
					t30 = ldj_u32(|j| t31.add(j * t32) as *const u8);
				} else {
					let t33: R<1> = R([vmlaq_u32(vdupq_n_u32(x43.wrapping_mul(4u32).wrapping_add(x38_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t34 = ix_on(t25, t33);
					t30 = ld_u32(x38_0 as *const u8, t34, 1);
				}
				t28 = t30;
			}
			t26 = R([vbslq_u32(t25[0], t28[0], t26[0])]);
		}
		{
			let t35 = splat(0i32 as u32);
			t26 = R([vbslq_u32(t27[0], t35[0], t26[0])]);
		}
		x44 = t26;
		let t36 = splat(0i32 as u32);
		let t37: R<1> = R([vcneq_u32(x44[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vmvnq_u32(t37[0])]);
		{
			let t40 = splat(1u32);
			t38 = R([vbslq_u32(t37[0], t40[0], t38[0])]);
		}
		{
			let t41 = Z1;
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		let t42 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), t38, x30, x31, shared);
		x40 = x40.wrapping_add(t42);
		let t43: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x44[0]), vreinterpretq_s32_u32(t36[0]))]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		{
			let t46 = splat(1u32);
			t44 = R([vbslq_u32(t43[0], t46[0], t44[0])]);
		}
		{
			let t47 = Z1;
			t44 = R([vbslq_u32(t45[0], t47[0], t44[0])]);
		}
		let t48 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), t44, x30, x31, shared);
		x41 = x41.wrapping_add(t48);
		x42 = x42.wrapping_add(x31);
	}
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t49 = iota(x30);
		let t50 = Z1;
		let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
		let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
		{
			if any(&t52) { (x38_0.wrapping_add((x38_28.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x40); }
			if any(&t52) { (x38_0.wrapping_add((x38_32.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x41); }
		}
	}
}

/// `src_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1bea905483fc042(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = i8a4debfbfc3e4c84(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if20fa904fd302f95(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x2 = ld_u32(x1b as *const u8, t1, 40);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 40);
	let t5: R<1> = R([vcltq_u32(x2[0], t4[0])]);
	let t6 = ix_on(live, t2);
	let t7 = ld_u64(x0b as *const u8, t6, 40);
	let t8: R<1> = R([x2[0]]);
	let t9 = t7 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = splat(123i32 as u32);
	let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
	if any(&t14) {
		let t15 = splat(1u32);
		let t16: R<1> = R([vaddq_u32(x2[0], t15[0])]);
		x3 = R([vbslq_u32(t14[0], t16[0], x3[0])]);
		x4 = R([vbslq_u32(t14[0], x3[0], x4[0])]);
		let mut t17 = t14;
		loop {
			let t18 = ix_on(t17, t2);
			let t19 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t18, 40);
			let t20: R<1> = R([vcltq_u32(x4[0], t19[0])]);
			let t21 = ix_on(t17, t2);
			let t22 = ld_u64(x0b as *const u8, t21, 40);
			let t23: R<1> = R([x4[0]]);
			let t24 = t22 + cat_w(t23, Z1);
			let t25 = lda_u8(t24, t17);
			let t26 = splat(125i32 as u32);
			let t27: R<1> = R([vcneq_u32(t25[0], t26[0])]);
			let t28: R<1> = R([vandq_u32(t20[0], t27[0])]);
			t17 = R([vandq_u32(t17[0], t28[0])]);
			if !any(&t17) { break; }
			let t29 = bits(&t17);
			if t29.count_ones() <= 2 {
				let mut t30 = t29;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t31[j];
					loop {
						let mut t32: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t32 {
							t32 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t32 { break; }
						let t33 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t34 = words1(x4);
					t34[j] = x4_j as u32;
					x4 = regs1(t34);
				}
				break;
			}
			let t35: R<1> = R([vandq_u32(t17[0], live[0])]);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
		}
		let t37 = ix_on(t14, t2);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 40);
		let t39: R<1> = R([vcltq_u32(x4[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vandq_u32(t14[0], t39[0])]);
		let t42: R<1> = R([vbicq_u32(t14[0], t39[0])]);
		{
			let t43: R<1> = R([vaddq_u32(x4[0], t15[0])]);
			t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0])]);
		}
		x5 = R([vbslq_u32(t14[0], t40[0], x5[0])]);
	}
	let t44: R<1> = R([vbicq_u32(live[0], t13[0])]);
	if any(&t44) {
		x3 = R([vbslq_u32(t44[0], x2[0], x3[0])]);
		let t45 = ix_on(t44, t2);
		let t46 = ld_u64(x0b as *const u8, t45, 40);
		let t47 = ix_on(t44, t2);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 40);
		let t49: R<1>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t46);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
			let mut t54 = [0u32; 8];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i46bc823a217b297b(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = core::mem::transmute::<[u32; 8], R<1>>(t54);
		} else {
			t49 = i9ceaed5414d43d49(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = R([vbslq_u32(t44[0], t49[0], x5[0])]);
		x4 = R([vbslq_u32(t44[0], t49[0], x4[0])]);
		let t57 = splat(4294967295u32);
		let t58: R<1> = R([vceqq_u32(x4[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(t44[0], t58[0])]);
		{
			res = R([vbslq_u32(t59[0], t57[0], res[0])]);
			live = R([vbicq_u32(live[0], t59[0])]);
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t2);
		let t61 = ld_u64(x0b as *const u8, t60, 40);
		let t62: R<1>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
			let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 8], R<1>>(t67);
		} else {
			t62 = i44b6451f94dd9343(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		let t70 = words1(t0);
		stj_u32(live, x5, |j| (x1b as *mut u8).add(t70[j] as usize * 40));
		let t71 = splat(4294967295u32);
		let t72: R<1> = R([vceqq_u32(x6[0], t71[0])]);
		let t73: R<1> = R([vandq_u32(live[0], t72[0])]);
		{
			res = R([vbslq_u32(t73[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], t73[0])]);
		}
		if any(&live) {
			let t74 = splat(55296u32);
			let t75: R<1> = R([vcgeq_u32(x6[0], t74[0])]);
			let t76 = splat(56320u32);
			let t77: R<1> = R([vcltq_u32(x6[0], t76[0])]);
			let t78: R<1> = R([vandq_u32(t75[0], t77[0])]);
			let t79 = splat(1u32);
			let t80: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t81 = ix_on(live, t2);
			let t82 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t81, 40);
			let t83: R<1> = R([vcltq_u32(t80[0], t82[0])]);
			let t84: R<1> = R([vandq_u32(t78[0], t83[0])]);
			let t85 = ix_on(live, t2);
			let t86 = ld_u64(x0b as *const u8, t85, 40);
			let t87: R<1> = R([x5[0]]);
			let t88 = t86 + cat_w(t87, Z1);
			let t89 = lda_u8(t88, live);
			let t90 = splat(92i32 as u32);
			let t91: R<1> = R([vceqq_u32(t89[0], t90[0])]);
			let t92: R<1> = R([vandq_u32(t84[0], t91[0])]);
			let t93 = ix_on(live, t2);
			let t94 = ld_u64(x0b as *const u8, t93, 40);
			let t95: R<1> = R([vaddq_u32(x5[0], t79[0])]);
			let t96: R<1> = R([t95[0]]);
			let t97 = t94 + cat_w(t96, Z1);
			let t98 = lda_u8(t97, live);
			let t99 = splat(117i32 as u32);
			let t100: R<1> = R([vceqq_u32(t98[0], t99[0])]);
			let t101: R<1> = R([vandq_u32(t92[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(live[0], t101[0])]);
			if any(&t102) {
				let t103 = ix_on(t102, t2);
				let t104 = ld_u64(x0b as *const u8, t103, 40);
				let t105 = splat(2u32);
				let t106: R<1> = R([vaddq_u32(x5[0], t105[0])]);
				let t107 = ix_on(t102, t2);
				let t108 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t107, 40);
				let t109: R<1>;
				let t110 = bits(&t102);
				if t110.count_ones() <= 2 {
					let t111 = core::mem::transmute::<R<2>, [u32; 16]>(t104);
					let t112 = core::mem::transmute::<R<1>, [u32; 8]>(t106);
					let t113 = core::mem::transmute::<R<1>, [u32; 8]>(t108);
					let mut t114 = [0u32; 8];
					let mut t115 = t110;
					while t115 != 0 {
						let j = t115.trailing_zeros() as usize;
						t115 &= t115 - 1;
						let t116 = i46bc823a217b297b(l, lid0, splat(u32::MAX), ((t111[8 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], t113[j], 4u32);
						t114[j] = t116;
					}
					t109 = core::mem::transmute::<[u32; 8], R<1>>(t114);
				} else {
					t109 = i9ceaed5414d43d49(l, lid0, t102, t104, t106, t108, 4u32);
				}
				x7 = t109;
				let t117: R<1> = R([vceqq_u32(x7[0], t71[0])]);
				let mut t118 = Z1;
				let t119: R<1> = R([vandq_u32(t102[0], t117[0])]);
				let t120: R<1> = R([vbicq_u32(t102[0], t117[0])]);
				{
					t118 = R([vbslq_u32(t119[0], t71[0], t118[0])]);
				}
				if any(&t120) {
					let t121 = ix_on(t120, t2);
					let t122 = ld_u64(x0b as *const u8, t121, 40);
					let t123: R<1> = R([vaddq_u32(x5[0], t105[0])]);
					let t124: R<1>;
					let t125 = bits(&t120);
					if t125.count_ones() <= 2 {
						let t126 = core::mem::transmute::<R<2>, [u32; 16]>(t122);
						let t127 = core::mem::transmute::<R<1>, [u32; 8]>(t123);
						let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t129 = [0u32; 8];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], t128[j]);
							t129[j] = t131;
						}
						t124 = core::mem::transmute::<[u32; 8], R<1>>(t129);
					} else {
						t124 = i44b6451f94dd9343(l, lid0, t120, t122, t123, x7);
					}
					t118 = R([vbslq_u32(t120[0], t124[0], t118[0])]);
				}
				x8 = t118;
				let t132: R<1> = R([vcgeq_u32(x8[0], t76[0])]);
				let t133 = splat(57344u32);
				let t134: R<1> = R([vcltq_u32(x8[0], t133[0])]);
				let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
				let t136: R<1> = R([vandq_u32(t102[0], t135[0])]);
				if any(&t136) {
					let t137 = words1(t0);
					stj_u32(t136, x7, |j| (x1b as *mut u8).add(t137[j] as usize * 40));
					let t138: R<1> = R([vsubq_u32(x6[0], t74[0])]);
					let t139: R<1> = R([vshlq_u32(t138[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t140 = splat(65536u32);
					let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
					let t142: R<1> = R([vsubq_u32(x8[0], t76[0])]);
					let t143: R<1> = R([vaddq_u32(t141[0], t142[0])]);
					res = R([vbslq_u32(t136[0], t143[0], res[0])]);
					live = R([vbicq_u32(live[0], t136[0])]);
				}
			}
			if any(&live) {
				let t144: R<1>;
				let t145 = bits(&live);
				if t145.count_ones() <= 2 {
					let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t147 = [0u32; 8];
					let mut t148 = t145;
					while t148 != 0 {
						let j = t148.trailing_zeros() as usize;
						t148 &= t148 - 1;
						let t149 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t146[j]);
						t147[j] = if t149 { u32::MAX } else { 0 };
					}
					t144 = core::mem::transmute::<[u32; 8], R<1>>(t147);
				} else {
					t144 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t150 = Z1;
				let t151: R<1> = R([vandq_u32(live[0], t144[0])]);
				let t152: R<1> = R([vbicq_u32(live[0], t144[0])]);
				{
					t150 = R([vbslq_u32(t151[0], x6[0], t150[0])]);
				}
				{
					t150 = R([vbslq_u32(t152[0], t71[0], t150[0])]);
				}
				res = R([vbslq_u32(live[0], t150[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}


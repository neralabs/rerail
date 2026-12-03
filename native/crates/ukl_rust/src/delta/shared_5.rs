//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_of`.
pub(super) unsafe fn i1435b21a894739aa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 352]; 8] {
	let mut x4 = [[0u8; 352]; 8];
	let mut live = k;
	let mut res: [[u8; 352]; 8] = [[0u8; 352]; 8];
	if !any(&live) { return res; }
	let t0 = i98c97be9e2613045(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t4[j] as usize * 352));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t6[j] as usize * 352));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i14645152b884716e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = i3ac54fd00e500502(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `merge_passes_items_n`.
pub(super) unsafe fn i14694efcb871ab15(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_204);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i87c56e5e4d20cdae(l, lid0, live, x7_0, 12u32, x6_204);
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i14743103ed30b6c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia6ab91aa32e2771b(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ic94014b60cd41b88(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = regs2(t8);
		} else {
			t4 = i09defec436cd3d48(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12 = clt_r(t4, t11);
		t3 = bsl_r(t2, t12, t3);
	}
	res = t3;
	return res;
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i149db4536e109112(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `wv_lost`.
pub(super) unsafe fn i14c9300c496579f2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = i9a17bea5323e9943(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	res = t1;
	return res;
}

/// `consolidate_enc_items_n`.
pub(super) unsafe fn i14ca1be0d43e08f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = ic5c5ee0475732fa7(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `clif_f17_start_stated`.
pub(super) unsafe fn i14eb3969e85831a7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = iad3cc44ffa25869a(l, lid0, live, x0, x1, x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	x5 = lo(t0);
	x6 = lo(x4);
	let t1 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x7 = lo(t1);
	x8 = 1u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x8);
		let t4 = cle_r(t3, x6);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let t5 = x3 - x6;
		let t6 = splat(x8);
		let t7 = t5 + t6;
		let t8: R<2>;
		let t9 = bits(&t2);
		if t9.count_ones() <= 2 {
			let t10 = words4(x0);
			let t11 = words4(x1);
			let t12 = words4(x2);
			let t13 = words2(x5);
			let t14 = words2(t7);
			let mut t15 = [0u32; 8];
			let mut t16 = t9;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i734b2ecd51702e34(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], x8, 1u32, 2u32, t14[j]);
				t15[j] = vgetq_lane_u32::<0>(t17[0]);
			}
			t8 = regs2(t15);
		} else {
			let t18 = splat(x8);
			t8 = ic541a76e5282e165(l, lid0, t2, x0, x1, x2, x5, t18, 1u32, 2u32, t7);
		}
		let t19 = x7 + t8;
		x7 = bsl_r(t2, t19, x7);
		let t20 = t2 & live;
		let t21 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	res = x7;
	return res;
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn i155e2e3d3c310fd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `consolidate_encwords_inner`.
pub(super) unsafe fn i15a326bc6e78bdcf(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ia683930e0f316f52(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		iaabee2a2a3ed90af(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x35, x32);
	}
}

/// `enc_dict_limit`.
pub(super) unsafe fn i15a3dc5b36c3c512(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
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
			x3 = ic5274842bcb4f6c2(l, lid0, live, a2 as u64, x2);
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

/// `i128_sub`.
pub(super) unsafe fn i15aca34bda10e412(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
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

/// `ungiven_one`.
pub(super) unsafe fn i15c6e083f2c4a1fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(x1);
	let t1 = iota(x2);
	let t2 = i81412ca773ad98ce(l, lid0, live, x0, t0, t1);
	let t3 = !t2;
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		x7 = 0u32;
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = ib982d6185cf64269(l, lid0, live, x3);
			t6 = splat(t11);
		}
		x8 = t6;
		let mut t12 = live;
		loop {
			let t13 = splat(x7);
			let t14 = clt_r(t13, x8);
			t12 = t12 & t14;
			if !any(&t12) { break; }
			let t15: R<2>;
			let t16 = bits(&t12);
			if t16.count_ones() <= 2 {
				let mut t17 = [0u32; 8];
				let mut t18 = t16;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, x7);
					t17[j] = t19 as u32;
				}
				t15 = regs2(t17);
			} else {
				let t20 = i529b6981f76f2f69(l, lid0, t12, x3, x7);
				t15 = splat(t20 as u32);
			}
			let t21 = splat(0i32 as u32);
			let t22: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t15[r]), vreinterpretq_s32_u32(t21[r]))));
			let t23 = t12 & t22;
			let mut t24: R<2> = t22;
			if any(&t23) {
				let t25 = splat(x7);
				let t26 = i2474fddbaa163a8e(l, lid0, t23, x0, x1, t1, x3, t25, x4);
				t24 = bsl_r(t23, t26, t24);
			}
			let t27 = t12 & t24;
			{
				let t28 = Z2;
				res = bsl_r(t27, t28, res);
				live = live & !t27;
			}
			let t29 = t12 & live;
			let t30 = x7;
			x7 = x7.wrapping_add(1u32);
			t12 = t12 & live;
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t31 = splat(x1);
					let t32 = splat(x9);
					let t33 = i2b13f9cbe198b186(l, lid0, live, x0, t31, t1, t32);
					let t34 = bits(&live);
					if t34.count_ones() <= 2 {
						let t35 = words2(x6);
						let t36 = words4(t33);
						let mut t37 = t34;
						while t37 != 0 {
							let j = t37.trailing_zeros() as usize;
							t37 &= t37 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t35[j], x9, ((t36[8 + j] as u64) << 32 | t36[j] as u64) as i64);
						}
					} else {
						let t38 = splat64(x5 as usize as u64);
						let t39 = splat(x9);
						i7c9459bd73b0d288(l, lid0, live, t38, x6, t39, t33);
					}
					let t40 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t41 = splat64(x5 as usize as u64);
				let t42 = splat((-1i32) as u32);
				if2d9ee10ba66f5ab(l, lid0, live, t41, x6, t42);
			}
			let t43 = splat(1u32);
			res = bsl_r(live, t43, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i15decf39bf45a7f9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1))));
	}
}

/// `ch_reaches`.
pub(super) unsafe fn i165aac099f28d54b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = id3090f9738a4a3e7(l, lid0, live, x0, x5);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i3a357f98df726ba0(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = id3090f9738a4a3e7(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i11e4c49613bc6079(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i3a357f98df726ba0(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i11e4c49613bc6079(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = id3090f9738a4a3e7(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = i2edbf01039f4435c(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = id3090f9738a4a3e7(l, lid0, live, x0, x7);
						(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = id3090f9738a4a3e7(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = i11e4c49613bc6079(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = id3090f9738a4a3e7(l, lid0, live, x0, x11);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn i16ad45431343ae58(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = x0 + splat64(8u64);
	let t6 = lda_u64(t5, live);
	let t7 = id677918b57fb70e1(l, lid0, live, t3, t4, t6, x1);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = splat(336u32);
	let t11 = t10 + t9;
	let t12: R<2> = lo(t11);
	let t13 = t1 + cat_w(t12, Z2);
	res = lda_u32(t13, live);
	return res;
}

/// `state_end`.
pub(super) unsafe fn i17115826c794e582(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i5fbb39f125a21be6(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		let t4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
		let t5 = (bits(&live).trailing_zeros() as usize).min(7);
		let t6 = words2(t4);
		t0 = { let j = t5; t6[j] };
	}
	res = t0;
	return res;
}

/// `wave_filter_write_inner`.
pub(super) unsafe fn i171a7618e67a464b(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let [mut x35, mut x37] = [Z2; 2];
	let mut x39 = Z4;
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i3440cf059c1b5924(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x35[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t17 = splat(5u32);
		let t18 = cne_r(t16, t17);
		let t19 = live & t18;
		{
			live = live & !t19;
		}
		if any(&live) {
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = i6e2333e4d98b90e2(l, lid0, live, x33, t20, x34, x32, x36, 5u32);
			let t21 = splat(4294967295u32);
			let t22 = ceq_r(x37, t21);
			let t23 = live & t22;
			{
				live = live & !t23;
			}
			if any(&live) {
				let t24 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i3155d5f1660c1e67(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = ifeb5f9410ca8fe92(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z4;
				let t29 = live & t27;
				let t30 = live & !t27;
				if any(&t29) {
					let t31: R<4>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 16];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[8 + j] = (t36 >> 32) as u32;
						}
						t31 = regs4(t33);
					} else {
						let t37 = if229e26828adcf7e(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = bsl_w(t29, t31, t28);
				}
				if any(&t30) {
					let t38: R<4>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 16];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[8 + j] = (t43 >> 32) as u32;
						}
						t38 = regs4(t40);
					} else {
						let t44 = if229e26828adcf7e(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = bsl_w(t30, t38, t28);
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51 = x35 & t50;
				let t52 = i53d34ed800d7d3b9(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 5u32, x39, t51);
			}
		}
	}
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn i172bd8eff67251f4(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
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
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ib93e5872ae5e330a(l, lid0, t0.as_ptr(), arg2, 1i32 != 0, t16, t17, t18, x30, x31, shared, shared_x28);
}

/// `chains_finish_inner`.
pub(super) unsafe fn i173bb0ab19a315f6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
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
	let mut x45: u32 = 0;
	let mut x46: i32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: bool = false;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u32 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: bool = false;
	let mut x69: u32 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u32 = 0;
	let mut x81: u32 = 0;
	let mut x82: u32 = 0;
	let mut x83: u32 = 0;
	let mut x84: u32 = 0;
	let mut x85: u32 = 0;
	let mut x86: i32 = 0;
	let mut x87: u32 = 0;
	let mut x88: bool = false;
	let mut x89: u32 = 0;
	let mut x90: u32 = 0;
	let mut x91: u32 = 0;
	let mut x92: u32 = 0;
	let mut x93: u32 = 0;
	let mut x94: u32 = 0;
	let mut x95: u32 = 0;
	let mut x96: u32 = 0;
	let mut x97: u32 = 0;
	let mut x98: u32 = 0;
	let mut x99: u32 = 0;
	let mut x100: u32 = 0;
	let mut x101: u32 = 0;
	let mut x102: u32 = 0;
	let mut x33_176: u32 = 0;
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = iecf3502ba2976e2f(l, lid0, live, t0.as_ptr(), arg2);
		x33_176 = (t12.as_ptr().wrapping_add(176) as *const u32).read_unaligned();
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = if1f56c61bf039a2a(l, lid0, live, t0.as_ptr(), arg2);
		x36 = (x34.wrapping_add(484usize) as *const u32).read_unaligned();
		x37 = (x34.wrapping_add(480usize) as *const u32).read_unaligned();
		x38 = (x34.wrapping_add(488usize) as *const u32).read_unaligned();
		x39 = (x34.wrapping_add(504usize) as *const u32).read_unaligned();
		x40 = 0u32;
		x41 = 0u32;
		x42 = 0u32;
		x43 = 0u32;
		x44 = 0u32;
		x45 = 0u32;
		x46 = 0i32;
		x47 = 0u32;
		x48 = 0u32;
		x49 = 0u32;
		x50 = 0u32;
		x51 = 0u32;
		x52 = 0u32;
		loop {
			if !(x52 < x35) { break; }
			x53 = 1200u32.wrapping_add(16u32.wrapping_mul(x52));
			x54 = (x34.wrapping_add((x53 as u64) as usize) as *const u32).read_unaligned();
			x55 = (x34.wrapping_add((x53.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x56 = 0i32 != 0;
			let mut t13: bool = (x34.wrapping_add((x53.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t13 {
				t13 = x55 > 0u32;
			}
			if t13 {
				x57 = (x34.wrapping_add((x38.wrapping_add(4u32.wrapping_mul(x54)) as u64) as usize) as *const u32).read_unaligned();
				let mut t14: bool = (x34.wrapping_add((x57.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t14 {
					t14 = i6cdff5ca9bcd400c(l, lid0, live, x34, x57);
				}
				x56 = t14;
			}
			let t15: u32;
			if x56 {
				t15 = 1u32;
			} else {
				t15 = 0u32;
			}
			(x34.wrapping_add((x53.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = x52;
			x52 = x52.wrapping_add(1u32);
		}
		x58 = 0u32;
		loop {
			if !(x58 < x35) { break; }
			x59 = 1200u32.wrapping_add(16u32.wrapping_mul(x58));
			let mut t17: bool = ((x34.wrapping_add((x59.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t17 {
				t17 = iadb4bb4e48cf2d97(l, lid0, live, x34, x35, x38, x58);
			}
			if t17 {
				(x34.wrapping_add((x59.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x34.wrapping_add((x59.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t18 = x58;
			x58 = x58.wrapping_add(1u32);
		}
		x60 = 0u32;
		loop {
			if !(x60 < x35) { break; }
			x61 = 1200u32.wrapping_add(16u32.wrapping_mul(x60));
			let t19 = i3a357f98df726ba0(l, lid0, live, x34, x60);
			let mut t20: bool = t19;
			if t20 {
				t20 = i302f4ba8dc7e3b32(l, lid0, live, x34, x35, x38, x60);
			}
			if t20 {
				(x34.wrapping_add((x61.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x34.wrapping_add((x61.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t21 = x60;
			x60 = x60.wrapping_add(1u32);
		}
		x62 = 0u32;
		loop {
			if !(x62 < x35) { break; }
			x63 = 1200u32.wrapping_add(16u32.wrapping_mul(x62));
			if (((((x34.wrapping_add((((x63).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x34.wrapping_add((x63.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			}
			let t22 = x62;
			x62 = x62.wrapping_add(1u32);
		}
		x64 = 0u32;
		't23: loop {
			if !(x64 < x35) { break; }
			't24: {
				x65 = 1200u32.wrapping_add(16u32.wrapping_mul(x64));
				x66 = (x34.wrapping_add((x65 as u64) as usize) as *const u32).read_unaligned();
				x67 = (x34.wrapping_add((x65.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x34.wrapping_add((((x65).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't24;
				}
				x68 = i798d0bea175c5416(l, lid0, live, x34, x35, x38, x64);
				x69 = 0u32;
				't25: loop {
					if !(x69 < x67) { break; }
					't26: {
						x70 = (x34.wrapping_add((x38.wrapping_add(4u32.wrapping_mul(x66.wrapping_add(x69))) as u64) as usize) as *const u32).read_unaligned();
						x71 = i991df96d0f74333b(l, lid0, live, x34, x70);
						let mut t27: bool = x68;
						if t27 {
							t27 = x71 == 3u32;
						}
						if t27 {
							break 't26;
						}
						if ((x71) == (0u32)) {
							let t28 = x47;
							x47 = x47.wrapping_add(1u32);
						} else {
							if ((x71) == (1u32)) {
								let t29 = x48;
								x48 = x48.wrapping_add(1u32);
							} else {
								if ((x71) == (2u32)) {
									let t30 = x49;
									x49 = x49.wrapping_add(1u32);
								} else {
									let t31 = x50;
									x50 = x50.wrapping_add(1u32);
								}
							}
						}
						let mut t32: bool = x71 == 2u32;
						if t32 {
							t32 = iecf19dd5ebd43626(l, lid0, live, x34, x35, x38, x70);
						}
						if t32 {
							let t33 = x51;
							x51 = x51.wrapping_add(1u32);
						}
					}
					let t34 = x69;
					x69 = x69.wrapping_add(1u32);
				}
			}
			let t35 = x64;
			x64 = x64.wrapping_add(1u32);
		}
		x72 = x39;
		x73 = x72.wrapping_add(4u32.wrapping_mul(x47));
		x74 = x73.wrapping_add(4u32.wrapping_mul(x48));
		x75 = x74.wrapping_add(4u32.wrapping_mul(x49));
		x76 = 0u32;
		x77 = 0u32;
		x78 = x51;
		x79 = 0u32;
		x80 = 0u32;
		x81 = 0u32;
		't36: loop {
			if !(x81 < x35) { break; }
			't37: {
				x82 = 1200u32.wrapping_add(16u32.wrapping_mul(x81));
				x83 = (x34.wrapping_add((x82 as u64) as usize) as *const u32).read_unaligned();
				x84 = (x34.wrapping_add((x82.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x85 = (x34.wrapping_add((x82.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x85) != (0u32)) {
					let t38 = x40;
					x40 = x40.wrapping_add(1u32);
					let t39 = icf9220b70f8c87cb(l, lid0, live, t0.as_ptr(), x33_176, x81, 0u32);
					x86 = t39 as i32;
					let t40 = icf9220b70f8c87cb(l, lid0, live, t0.as_ptr(), x33_176, x81, 1u32);
					x87 = t40 as u32;
					let mut t41: bool = x42 == 0u32;
					if !t41 {
						t41 = x86 < x46;
					}
					let mut t42: bool = t41;
					if !t42 {
						let mut t43: bool = x86 == x46;
						if t43 {
							t43 = x87 < x43;
						}
						t42 = t43;
					}
					if t42 {
						x46 = x86;
						x43 = x87;
						x42 = x85;
					}
					break 't37;
				}
				x88 = i798d0bea175c5416(l, lid0, live, x34, x35, x38, x81);
				x89 = 0u32;
				't44: loop {
					if !(x89 < x84) { break; }
					't45: {
						x90 = (x34.wrapping_add((x38.wrapping_add(4u32.wrapping_mul(x83.wrapping_add(x89))) as u64) as usize) as *const u32).read_unaligned();
						x91 = (x34.wrapping_add((x90.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x92 = x90.wrapping_add(48u32);
						x93 = i991df96d0f74333b(l, lid0, live, x34, x90);
						let mut t46: bool = x88;
						if t46 {
							t46 = x93 == 3u32;
						}
						if t46 {
							break 't45;
						}
						x94 = (x34.wrapping_add((x90.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x95 = 4294967295u32;
						x96 = 0u32;
						loop {
							let mut t47: bool = x96 < 8u32;
							if t47 {
								t47 = x95 == 4294967295u32;
							}
							if !t47 { break; }
							let mut t48: bool = x94 != 0u32;
							if t48 {
								t48 = (x34.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x96))) as u64) as usize) as *const u32).read_unaligned() == x94;
							}
							if t48 {
								x95 = x96;
							}
							let t49 = x96;
							x96 = x96.wrapping_add(1u32);
						}
						(x34.wrapping_add((x90.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x95);
						let mut t50: bool = x95 == 4294967295u32;
						if t50 {
							t50 = x93 == 0u32;
						}
						if t50 {
							let t51 = x45;
							x45 = x45.wrapping_add(1u32);
						}
						if (((x34.wrapping_add((((x90).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x44)) {
							x44 = (x34.wrapping_add((x90.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						if ((x93) == (0u32)) {
							let t52 = x76;
							x76 = x76.wrapping_add(1u32);
							(x34.wrapping_add((x72.wrapping_add(4u32.wrapping_mul(t52)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
						} else {
							if ((x93) == (1u32)) {
								let t53 = x77;
								x77 = x77.wrapping_add(1u32);
								(x34.wrapping_add((x73.wrapping_add(4u32.wrapping_mul(t53)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
							} else {
								let mut t54: bool = x93 == 2u32;
								if t54 {
									t54 = iecf19dd5ebd43626(l, lid0, live, x34, x35, x38, x90);
								}
								if t54 {
									let t55 = x80;
									x80 = x80.wrapping_add(1u32);
									(x34.wrapping_add((x74.wrapping_add(4u32.wrapping_mul(t55)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
								} else {
									if ((x93) == (2u32)) {
										let t56 = x78;
										x78 = x78.wrapping_add(1u32);
										(x34.wrapping_add((x74.wrapping_add(4u32.wrapping_mul(t56)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
									} else {
										let t57 = x79;
										x79 = x79.wrapping_add(1u32);
										(x34.wrapping_add((x75.wrapping_add(4u32.wrapping_mul(t57)) as u64) as usize) as *mut u32).write_unaligned(x83.wrapping_add(x89));
									}
								}
							}
						}
						x97 = 0u32;
						loop {
							if !(x97 < x91) { break; }
							x98 = (x34.wrapping_add((x92 as u64) as usize) as *const u32).read_unaligned();
							x99 = (x34.wrapping_add((x92.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
							x100 = (x34.wrapping_add((x92.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
							x101 = (x34.wrapping_add((x92.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
							x102 = (x34.wrapping_add((x92.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
							let mut t58: bool = x98 != 5u32;
							if t58 {
								t58 = x98 != 7u32;
							}
							let mut t59: bool = t58;
							if t59 {
								t59 = (x101 & 255u32) == 255u32;
							}
							let mut t60: bool = t59;
							if t60 {
								t60 = x102 != 0u32;
							}
							let mut t61: bool = t60;
							if t61 {
								t61 = ia5b9de273040220f(l, lid0, live, x34, x36, x37, x99, x100 | x102.wrapping_shl(16u32 as u32));
							}
							if t61 {
								let t62 = x41;
								x41 = x41.wrapping_add(1u32);
							}
							x92 = x92.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x100))));
							let t63 = x97;
							x97 = x97.wrapping_add(1u32);
						}
						if x88 {
							(x34.wrapping_add((x92.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x34.wrapping_add((x92.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t64 = x89;
					x89 = x89.wrapping_add(1u32);
				}
			}
			let t65 = x81;
			x81 = x81.wrapping_add(1u32);
		}
		(x34.wrapping_add(476usize) as *mut u32).write_unaligned(x41);
		(x34.wrapping_add(460usize) as *mut u32).write_unaligned(x40);
		(x34.wrapping_add(496usize) as *mut u32).write_unaligned(x44);
		(x34.wrapping_add(500usize) as *mut u32).write_unaligned(x47);
		(x34.wrapping_add(504usize) as *mut u32).write_unaligned(x72);
		(x34.wrapping_add(512usize) as *mut u32).write_unaligned(x48);
		(x34.wrapping_add(516usize) as *mut u32).write_unaligned(x73);
		(x34.wrapping_add(520usize) as *mut u32).write_unaligned(x49);
		(x34.wrapping_add(524usize) as *mut u32).write_unaligned(x74);
		(x34.wrapping_add(528usize) as *mut u32).write_unaligned(x50);
		(x34.wrapping_add(532usize) as *mut u32).write_unaligned(x75);
		(x34.wrapping_add(508usize) as *mut u32).write_unaligned(x45);
		(x34.wrapping_add(536usize) as *mut u32).write_unaligned(x51);
		if ((x42) != (0u32)) {
			(x34.wrapping_add(464usize) as *mut u32).write_unaligned(x42);
			(x34.wrapping_add(468usize) as *mut i32).write_unaligned(x46);
			(x34.wrapping_add(472usize) as *mut u32).write_unaligned(x43);
		}
		(arg5.wrapping_add(102u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x34.wrapping_add(492usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x40) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x42);
		}
	}
}

/// `unheld_one`.
pub(super) unsafe fn i17795ea3dc2312e5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let [mut x8, mut x12] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(x1);
	let t1 = iota(x2);
	let t2 = i81412ca773ad98ce(l, lid0, live, x0, t0, t1);
	let t3 = !t2;
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = splat(x1);
		let t7 = splat(x5);
		x8 = i2b13f9cbe198b186(l, lid0, live, x0, t6, t1, t7);
		let t8 = Z2;
		x9 = t8;
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = ib982d6185cf64269(l, lid0, live, x3);
			t9 = splat(t14);
		}
		x10 = t9;
		let mut t15 = live;
		let mut t16 = Z2;
		loop {
			let t17 = clt_r(x9, x10);
			t15 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t15[r], t16[r]), t17[r])));
			if !any(&t15) { break; }
			let t18 = x9 + x10;
			x11 = R(core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-1))));
			let t19: R<4>;
			let t20 = bits(&t15);
			if t20.count_ones() <= 2 {
				let t21 = words2(x11);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x3, t21[j], 0u32);
					let t25: u64 = t24 as u64;
					t22[j] = t25 as u32;
					t22[8 + j] = (t25 >> 32) as u32;
				}
				t19 = regs4(t22);
			} else {
				let t26 = splat64(x3 as usize as u64);
				t19 = i1c5ec8f209decd30(l, lid0, t15, t26, x11, t8);
			}
			x12 = t19;
			let t27 = eq64(x12, x8);
			let t28 = t15 & t27;
			if any(&t28) {
				let t29: R<2>;
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = words2(x11);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, t31[j]);
						t32[j] = t34 as u32;
					}
					t29 = regs2(t32);
				} else {
					let t35 = splat64(x3 as usize as u64);
					t29 = i3a9a1e2bf6fa96be(l, lid0, t28, t35, x11);
				}
				let t36 = splat(0i32 as u32);
				let t37: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t29[r]), vreinterpretq_s32_u32(t36[r]))));
				let t38 = t28 & t37;
				{
					res = bsl_r(t38, t8, res);
					live = live & !t38;
				}
				let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t16[r])));
				if any(&t39) {
					t16 = t16 | t39;
				}
			}
			let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t15[r], live[r]), t16[r])));
			if any(&t40) {
				let t41 = lt64s(x12, x8);
				let t42 = t40 & t41;
				{
					let t43 = splat(1u32);
					let t44 = x11 + t43;
					x9 = bsl_r(t42, t44, x9);
				}
				let t45 = t40 & !t41;
				{
					x10 = bsl_r(t45, x11, x10);
				}
			}
			t15 = t15 & live;
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t46 = splat(x1);
					let t47 = splat(x13);
					let t48 = i2b13f9cbe198b186(l, lid0, live, x0, t46, t1, t47);
					let t49 = bits(&live);
					if t49.count_ones() <= 2 {
						let t50 = words2(x7);
						let t51 = words4(t48);
						let mut t52 = t49;
						while t52 != 0 {
							let j = t52.trailing_zeros() as usize;
							t52 &= t52 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t50[j], x13, ((t51[8 + j] as u64) << 32 | t51[j] as u64) as i64);
						}
					} else {
						let t53 = splat64(x6 as usize as u64);
						let t54 = splat(x13);
						i7c9459bd73b0d288(l, lid0, live, t53, x7, t54, t48);
					}
					let t55 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t56 = splat64(x6 as usize as u64);
				let t57 = splat((-1i32) as u32);
				if2d9ee10ba66f5ab(l, lid0, live, t56, x7, t57);
			}
			let t58 = splat(1u32);
			res = bsl_r(live, t58, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_mode`.
pub(super) unsafe fn i177a5d4fe8c67fb3(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<4> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
	let [mut x11, mut x12] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x6 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	x7 = i920e942b95977ca7(l, lid0, splat(u32::MAX), x1);
	x8 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, 0u32);
	let t0 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, x8);
	let mut t1 = splat(if t0 { u32::MAX } else { 0 });
	if (t0) {
		let t2 = i623b6264893cfa30(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, x8);
		t1 = ne64(t2, splat64(x2 as u64));
	}
	{
		let t3 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = bsl_w(t1, t3, res);
		live = live & !t1;
	}
	if any(&live) {
		if ((x6) == (6u32)) {
			let t4 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = bsl_w(live, t4, res);
			live = live & !live;
		}
		if any(&live) {
			let t5: u32;
			if ((x6) == (2u32)) {
				t5 = 3u32;
			} else {
				let t6: u32;
				if ((x6) == (3u32)) {
					t6 = 2u32;
				} else {
					t6 = 1u32;
				}
				t5 = t6;
			}
			let t7: R<2>;
			let t8 = bits(&live);
			if t8.count_ones() <= 2 {
				let mut t9 = [0u32; 8];
				let mut t10 = t8;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, t5);
					t9[j] = t11;
				}
				t7 = regs2(t9);
			} else {
				let t12 = i810d499c41928af9(l, lid0, live, x5, t5);
				t7 = splat(t12);
			}
			x9 = t7;
			let t13: R<2>;
			let t14 = bits(&live);
			if t14.count_ones() <= 2 {
				let mut t15 = [0u32; 8];
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, 1u32);
					t15[j] = t17;
				}
				t13 = regs2(t15);
			} else {
				let t18 = i810d499c41928af9(l, lid0, live, x5, 1u32);
				t13 = splat(t18);
			}
			x10 = t13;
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = words2(x9);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t21[j]);
					t22[j] = if t24 { u32::MAX } else { 0 };
				}
				t19 = regs2(t22);
			} else {
				let t25 = splat64(x0 as usize as u64);
				t19 = i6fc59f1b4ef46230(l, lid0, live, t25, x9);
			}
			let t26 = live & t19;
			if any(&t26) {
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words2(x9);
					let mut t30 = [0u32; 16];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = i623b6264893cfa30(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t29[j]);
						t30[j] = vgetq_lane_u32::<0>(t32[0]);
						t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
					}
					t27 = regs4(t30);
				} else {
					let t33 = splat64(x1 as usize as u64);
					let t34 = splat64(x2 as u64);
					let t35 = splat(x4);
					t27 = i0c496610dc9415f0(l, lid0, t26, x0, t33, t34, x3, t35, x9);
				}
				x11 = t27;
				let t36 = lt64s(x11, splat64(0i64 as u64));
				let t37 = ge64s(x11, splat64((x7 as i64) as u64));
				let t38 = t36 | t37;
				let t39 = t26 & t38;
				{
					let t40 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = bsl_w(t39, t40, res);
					live = live & !t39;
				}
				let t41 = t26 & live;
				if any(&t41) {
					let t42 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = bsl_w(t41, t42, res);
					live = live & !t41;
				}
			}
			if any(&live) {
				let mut t43: bool = x6 == 2u32;
				if !t43 {
					t43 = x6 == 3u32;
				}
				let mut t44 = splat(if t43 { u32::MAX } else { 0 });
				if (t43) {
					let t45: R<2>;
					let t46 = bits(&live);
					if t46.count_ones() <= 2 {
						let t47 = words2(x10);
						let mut t48 = [0u32; 8];
						let mut t49 = t46;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							let t50 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t47[j]);
							t48[j] = if t50 { u32::MAX } else { 0 };
						}
						t45 = regs2(t48);
					} else {
						let t51 = splat64(x0 as usize as u64);
						t45 = i6fc59f1b4ef46230(l, lid0, live, t51, x10);
					}
					t44 = t45;
				}
				let t52 = live & t44;
				if any(&t52) {
					let t53: R<4>;
					let t54 = bits(&t52);
					if t54.count_ones() <= 2 {
						let t55 = words2(x10);
						let mut t56 = [0u32; 16];
						let mut t57 = t54;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							let t58 = i623b6264893cfa30(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t55[j]);
							t56[j] = vgetq_lane_u32::<0>(t58[0]);
							t56[8 + j] = vgetq_lane_u32::<0>(t58[2]);
						}
						t53 = regs4(t56);
					} else {
						let t59 = splat64(x1 as usize as u64);
						let t60 = splat64(x2 as u64);
						let t61 = splat(x4);
						t53 = i0c496610dc9415f0(l, lid0, t52, x0, t59, t60, x3, t61, x10);
					}
					x12 = t53;
					let t62 = lt64s(x12, splat64(0i64 as u64));
					let t63 = ge64s(x12, splat64((x7 as i64) as u64));
					let t64 = t62 | t63;
					let t65 = t52 & t64;
					{
						let t66 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = bsl_w(t65, t66, res);
						live = live & !t65;
					}
					let t67 = t52 & live;
					if any(&t67) {
						let t68 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = bsl_w(t67, t68, res);
						live = live & !t67;
					}
				}
				if any(&live) {
					let t69: u32;
					if ((x7) == (0u32)) {
						t69 = 0u32;
					} else {
						t69 = 3u32;
					}
					let t70 = splat64((t69 as u64).wrapping_shl(32u64 as u32));
					res = bsl_w(live, t70, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `semi_change_header_items_inner`.
pub(super) unsafe fn i17d5cc8d3bf22305(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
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
							let t25 = i95e737db0713bace(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i95e737db0713bace(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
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

/// `consolidate_header_inner`.
pub(super) unsafe fn i17e5ec57d2496da5(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t12, arg2.wrapping_add(0usize), 1u32);
	}
}

/// `wv_owner`.
pub(super) unsafe fn i17e9c53fa921bb74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x1);
	let t2 = i9bf1d2051ef4eca5(l, lid0, live, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(5u32);
		t3 = bsl_r(t4, t6, t3);
	}
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t7 = i57573a10148c7564(l, lid0, t5, t13, x1);
		}
		let t14: R<2>;
		let t15 = bits(&t5);
		if t15.count_ones() <= 2 {
			let t16 = words2(t7);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = if32a785b3af23fd0(l, lid0, splat(u32::MAX), t16[j]);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			t14 = i082896c51fd76e0a(l, lid0, t5, t7);
		}
		t3 = bsl_r(t5, t14, t3);
	}
	res = t3;
	return res;
}

/// `ch_arity`.
pub(super) unsafe fn i17fce72910a26959(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z2;
		return res;
	}
	x5 = Z2;
	let t0 = i6194c829de99692b(l, lid0, live, x0, a0, 0u32, x1, 1u32, x2);
	x7 = i19f7e5894b078bf6(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x7, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = splat(a0);
		let t5 = splat(2u32);
		let t6 = i2b13f9cbe198b186(l, lid0, t1, x0, t4, x7, t5);
		let t7 = eq64(t6, x3);
		let t8 = t1 & t7;
		let mut t9: R<2> = t7;
		if any(&t8) {
			let t10 = splat(3u32);
			let t11 = i2b13f9cbe198b186(l, lid0, t8, x0, t4, x7, t10);
			let t12 = eq64(t11, x4);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = t1 & t9;
		{
			let t14 = x5;
			x5 = x5 - t13;
		}
		let t15 = t1 & live;
		x7 = i19f7e5894b078bf6(l, lid0, t15, t0.as_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `ch_loc`.
#[inline]
pub(super) unsafe fn i1810c14a5cd977f1(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 | x1.wrapping_shl(8u32 as u32)) | x2.wrapping_shl(16u32 as u32);
	return res;
}

/// `fx_capped`.
pub(super) unsafe fn i18605706a9b4bec2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 4u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	res = t0;
	return res;
}

/// `ix_entry`.
pub(super) unsafe fn i188bcfe8cc51045a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(216u64 as usize) as *const u8, t1, 472);
	let t3 = splat(112u32);
	let t4 = t2 + t3;
	let t5 = splat64(x0 as usize as u64);
	let t6 = i1c43e472eaa43ec5(l, lid0, live, t5, t4, 8u32);
	let t7 = splat(120u32);
	let t8 = x2 * t7;
	res = t6 + t8;
	return res;
}

/// `bloom_x`.
pub(super) unsafe fn i189b1b28db1003b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 16u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = x2;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i190637ef3affed7b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i74c98d6871be6a1d(l, lid0, live, x0, x1, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `wave_gate_pick_items_inner`.
pub(super) unsafe fn i193757651dc3ca31(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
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
							let t25 = i1fc89d14eaa9f063(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i1fc89d14eaa9f063(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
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

/// `rl_col`.
pub(super) unsafe fn i193d88961943e24a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac98e9ce7091c25a(l, lid0, live, x0, x1, 5u32);
	let t1 = splat(1u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, x2, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = Z2;
		let t5 = ceq_r(x2, t4);
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			t6 = bsl_r(t7, t4, t6);
		}
		{
			let t9 = ceq_r(x2, t1);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				t10 = bsl_r(t11, t1, t10);
			}
			{
				let t13 = splat(4294967295u32);
				t10 = bsl_r(t12, t13, t10);
			}
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `rr_counted`.
pub(super) unsafe fn i1944ca815ed68ed9(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i338bb55fee75177a(l, lid0, live, &mut (*x0), x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = i669e6dd3775b6495(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `enc_b`.
pub(super) unsafe fn i1972cd5958b6746f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = x3 & t4;
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t9, 32);
		let t11 = t10 + x2;
		let t12 = i07ac1244e818bf56(l, lid0, t7, x0b, x0i, t11, t3);
		t6 = bsl_w(t7, t12, t6);
	}
	{
		let t13 = splat64(0i64 as u64);
		t6 = bsl_w(t8, t13, t6);
	}
	res = t6;
	return res;
}

/// `kill_place_pass`.
pub(super) unsafe fn i19ab2297ca75ab39(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t1 = x8 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x3 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = ic2e6caaa621da007(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t4);
}

/// `delta_net_of`.
pub(super) unsafe fn i19b714f57d98121e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = i9979b73d1746b66f(l, lid0, live, x1, x2, t0);
		x3 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t1)))));
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x3 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x3)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64))));
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x0b as *const u8, t4, 80);
	x5 = i225409e879c226f2(l, lid0, live, t5);
	let t6 = addrs_w(x5, live);
	let t7 = ix_on(live, t3);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	let t9 = t8 + splat64(632u64);
	x6 = lda_u32(t9, live);
	let t10: R<2> = lo(x3);
	x7 = t10 & x6;
	let mut t11 = live;
	loop {
		let t12 = splat(if true { u32::MAX } else { 0 });
		t11 = t11 & t12;
		if !any(&t11) { break; }
		let t13: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t14: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t15 = cat_w(t13, t14);
		let t16 = x5 + t15;
		x8 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t11)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t16)))));
		let t17 = Z2;
		let t18 = ceq_r(x8, t17);
		let t19 = t11 & t18;
		{
			let t20 = splat(0i32 as u32);
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		let t21 = t11 & live;
		if any(&t21) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t22 = t21;
			loop {
				let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[r])));
				t22 = t22 & t23;
				if !any(&t22) { break; }
				let t24 = ix_on(t22, t3);
				let t25 = ld_u64(x0b as *const u8, t24, 80);
				let t26 = splat(1u32);
				let t27 = x8 - t26;
				let t28: R<4>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = words4(t25);
					let t31 = words2(t27);
					let mut t32 = [0u32; 16];
					let mut t33 = t29;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x10);
						let t35: u64 = t34 as u64;
						t32[j] = t35 as u32;
						t32[8 + j] = (t35 >> 32) as u32;
					}
					t28 = regs4(t32);
				} else {
					let t36 = splat(x10);
					t28 = i1c5ec8f209decd30(l, lid0, t22, t25, t27, t36);
				}
				let t37 = splat(x10);
				let t38 = i9979b73d1746b66f(l, lid0, t22, x1, x2, t37);
				let t39 = eq64(t28, t38);
				x9 = bsl_r(t22, t39, x9);
				let t40 = t22 & live;
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42 = t21 & x9;
			if any(&t42) {
				let t43 = ix_on(t42, t3);
				let t44 = ld_u64(x0b as *const u8, t43, 80);
				let t45: R<2>;
				let t46 = bits(&t42);
				if t46.count_ones() <= 2 {
					let t47 = words4(t44);
					let t48 = words2(x7);
					let mut t49 = [0u32; 8];
					let mut t50 = t46;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = ic972f38fd6cce83b(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
						t49[j] = vgetq_lane_u32::<0>(t51[0]);
					}
					t45 = regs2(t49);
				} else {
					t45 = if431cad0e85a9ac9(l, lid0, t42, t44, x7);
				}
				res = bsl_r(t42, t45, res);
				live = live & !t42;
			}
		}
		let t52 = t11 & live;
		let t53 = splat(1u32);
		let t54 = x7 + t53;
		x7 = t54 & x6;
		t11 = t11 & live;
	}
	res
}

/// `probe_next`.
pub(super) unsafe fn i19f7e5894b078bf6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t5, 352);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t9, 352);
			let t11 = Z2;
			let t12 = cne_r(t10, t11);
			let t13 = t8 & t12;
			t3 = t3 & t13;
			if !any(&t3) { break; }
			let mut t14 = Z2;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t15, 352);
			let t17 = splat(1u32);
			x1 = t16 - t17;
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(184u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 352);
			x2 = t19 + x1;
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t20, 352);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(344u64 as usize) as *const u8, t22, 352);
			let t24 = splat(4u32);
			let t25 = t24 * x1;
			let t26: R<2> = lo(t25);
			let t27 = t23 + cat_w(t26, Z2);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words2(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t30[j] as usize * 352));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t31, 352);
			let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(352))));
			let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(352))));
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = i71c89ad1aa179094(l, lid0, t3, t37, x0b.wrapping_add(184u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40 = cne_r(t38, t39);
			let t41 = t3 & t40;
			if any(&t41) {
				t14 = t14 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t42) {
				let t43 = ix_on(t42, t4);
				let t44 = ld_u32(x0b.wrapping_add(304u64 as usize) as *const u8, t43, 352);
				let t45 = ix_on(t42, t4);
				let t46 = ld_u32(x0b.wrapping_add(308u64 as usize) as *const u8, t45, 352);
				let t47 = i3fe6c5be78693ed1(l, lid0, t42, x0b, x0i, t44, t46, x0b.wrapping_add(184u64 as usize), x0i, x2);
				let t48 = t42 & t47;
				{
					res = bsl_r(t48, x2, res);
					live = live & !t48;
				}
			}
			t3 = t3 & live;
		}
		let t49: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t49) {
			let mut t50 = t49;
			loop {
				let t51 = iota(x0i);
				let t52 = ix_on(t50, t51);
				let t53 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t52, 352);
				let t54 = ix_on(t50, t51);
				let t55 = ld_u32(x0b.wrapping_add(328u64 as usize) as *const u8, t54, 352);
				let t56 = clt_r(t53, t55);
				t50 = t50 & t56;
				if !any(&t50) { break; }
				let mut t57 = Z2;
				let t58 = ix_on(t50, t51);
				let t59 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t58, 352);
				let t60 = splat(1u32);
				let t61 = ceq_r(t59, t60);
				let mut t62 = Z2;
				let t63 = t50 & t61;
				let t64 = t50 & !t61;
				if any(&t63) {
					let t65 = ix_on(t63, t51);
					let t66 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t65, 352);
					let t67 = ix_on(t63, t51);
					let t68 = ld_u32(x0b.wrapping_add(320u64 as usize) as *const u8, t67, 352);
					let t69 = ix_on(t63, t51);
					let t70 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t69, 352);
					let t71: R<2>;
					let t72 = bits(&t63);
					if t72.count_ones() <= 2 {
						let t73 = words4(t66);
						let t74 = words2(t68);
						let t75 = words2(t70);
						let mut t76 = [0u32; 8];
						let mut t77 = t72;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i68a7b422a8f795be(l, lid0, ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, 0u32, t74[j], t75[j]);
							t76[j] = t78;
						}
						t71 = regs2(t76);
					} else {
						t71 = i45359ba2581b44fa(l, lid0, t63, t66, 0u32, t68, t70);
					}
					t62 = bsl_r(t63, t71, t62);
				}
				if any(&t64) {
					let t79 = ix_on(t64, t51);
					let t80 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t79, 352);
					let t81 = splat(4u32);
					let t82 = ceq_r(t80, t81);
					let mut t83 = Z2;
					let t84 = t64 & t82;
					let t85 = t64 & !t82;
					if any(&t84) {
						let t86 = ix_on(t84, t51);
						let t87 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t86, 352);
						let t88: R<2>;
						let t89 = bits(&t84);
						if t89.count_ones() <= 2 {
							let t90 = words2(t87);
							let mut t91 = [0u32; 8];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = i237295293212b55a(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t90[j]);
								t91[j] = t93;
							}
							t88 = regs2(t91);
						} else {
							let t94: R<2> = R(core::array::from_fn(|r| vmulq_u32(t51[r], vdupq_n_u32(352))));
							let t95: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t51[r], vdupq_n_u32(352))));
							let t96 = cat_w(lo(t94), lo(t95));
							let t97 = splat64(x0b as usize as u64) + t96;
							let t98 = cat_w(lo(t97), hi(t97));
							t88 = iead50c466dcb0957(l, lid0, t84, t98, t87);
						}
						t83 = bsl_r(t84, t88, t83);
					}
					if any(&t85) {
						let t99 = ix_on(t85, t51);
						let t100 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t99, 352);
						let t101 = splat(5u32);
						let t102 = ceq_r(t100, t101);
						let mut t103 = Z2;
						let t104 = t85 & t102;
						let t105 = t85 & !t102;
						if any(&t104) {
							let t106 = ix_on(t104, t51);
							let t107 = ld_u32(x0b.wrapping_add(184u64 as usize).wrapping_add(44u64 as usize) as *const u8, t106, 352);
							let t108 = ix_on(t104, t51);
							let t109 = ld_u64(x0b.wrapping_add(184u64 as usize).wrapping_add(32u64 as usize) as *const u8, t108, 352);
							let t110 = ix_on(t104, t51);
							let t111 = ld_u32(x0b.wrapping_add(336u64 as usize) as *const u8, t110, 352);
							let t112: R<2> = lo(t111);
							let t113 = t109 + cat_w(t112, Z2);
							let t114 = ix_on(t104, t51);
							let t115 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t114, 352);
							let t116: R<4>;
							let t117 = bits(&t104);
							if t117.count_ones() <= 2 {
								let t118 = words4(t113);
								let t119 = words2(t115);
								let mut t120 = [0u32; 16];
								let mut t121 = t117;
								while t121 != 0 {
									let j = t121.trailing_zeros() as usize;
									t121 &= t121 - 1;
									let t122 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t118[8 + j] as u64) << 32 | t118[j] as u64) as u64 as usize as *const u8, t119[j]);
									let t123: u64 = t122 as u64;
									t120[j] = t123 as u32;
									t120[8 + j] = (t123 >> 32) as u32;
								}
								t116 = regs4(t120);
							} else {
								t116 = i9429ea1a8ac414d9(l, lid0, t104, t113, t115);
							}
							let t124: R<2> = lo(t116);
							let t125 = t107 + t124;
							t103 = bsl_r(t104, t125, t103);
						}
						if any(&t105) {
							let t126 = ix_on(t105, t51);
							let t127 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t126, 352);
							t103 = bsl_r(t105, t127, t103);
						}
						t83 = bsl_r(t85, t103, t83);
					}
					t62 = bsl_r(t64, t83, t62);
				}
				x3 = t62;
				let t128 = ix_on(t50, t51);
				let t129 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t128, 352);
				let t130 = t129;
				let t131 = t129 + t60;
				let t132 = words2(t51);
				stj_u32(t50, t131, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t132[j] as usize * 352));
				let t133 = ix_on(t50, t51);
				let t134 = ld_u32(x0b.wrapping_add(184u64 as usize).wrapping_add(44u64 as usize) as *const u8, t133, 352);
				let t135 = clt_r(x3, t134);
				let t136 = ix_on(t50, t51);
				let t137 = ld_u32(x0b.wrapping_add(184u64 as usize).wrapping_add(48u64 as usize) as *const u8, t136, 352);
				let t138 = cge_r(x3, t137);
				let t139 = t135 | t138;
				let t140 = t50 & t139;
				if any(&t140) {
					t57 = t57 | t140;
				}
				let t141: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t57[r])));
				if any(&t141) {
					let t142 = ix_on(t141, t51);
					let t143 = ld_u32(x0b.wrapping_add(316u64 as usize) as *const u8, t142, 352);
					let t144 = Z2;
					let t145 = ceq_r(t143, t144);
					let t146 = t141 & t145;
					let mut t147: R<2> = t145;
					if any(&t146) {
						let t148 = ix_on(t146, t51);
						let t149 = ld_u32(x0b.wrapping_add(332u64 as usize) as *const u8, t148, 352);
						let t150: R<2> = R(core::array::from_fn(|r| vmulq_u32(t51[r], vdupq_n_u32(352))));
						let t151: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t51[r], vdupq_n_u32(352))));
						let t152 = cat_w(lo(t150), lo(t151));
						let t153 = splat64(x0b as usize as u64) + t152;
						let t154 = cat_w(lo(t153), hi(t153));
						let t155 = i71c89ad1aa179094(l, lid0, t146, t154, x0b.wrapping_add(184u64 as usize), x0i, x3, t149);
						let t156 = splat(0i32 as u32);
						let t157 = cne_r(t155, t156);
						t147 = bsl_r(t146, t157, t147);
					}
					let t158 = t141 & t147;
					if any(&t158) {
						let t159 = ix_on(t158, t51);
						let t160 = ld_u32(x0b.wrapping_add(328u64 as usize) as *const u8, t159, 352);
						let t161 = words2(t51);
						stj_u32(t158, t160, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t161[j] as usize * 352));
						t57 = t57 | t158;
					}
					let t162: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t141[r], live[r]), t57[r])));
					if any(&t162) {
						let t163 = ix_on(t162, t51);
						let t164 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t163, 352);
						let t165: R<2> = R(core::array::from_fn(|r| vmulq_u32(t51[r], vdupq_n_u32(352))));
						let t166: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t51[r], vdupq_n_u32(352))));
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = i71c89ad1aa179094(l, lid0, t162, t169, x0b.wrapping_add(184u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172 = cne_r(t170, t171);
						let t173 = t162 & t172;
						if any(&t173) {
							t57 = t57 | t173;
						}
						let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t162[r], live[r]), t57[r])));
						if any(&t174) {
							let t175 = ix_on(t174, t51);
							let t176 = ld_u32(x0b.wrapping_add(304u64 as usize) as *const u8, t175, 352);
							let t177 = ix_on(t174, t51);
							let t178 = ld_u32(x0b.wrapping_add(308u64 as usize) as *const u8, t177, 352);
							let t179 = i3fe6c5be78693ed1(l, lid0, t174, x0b, x0i, t176, t178, x0b.wrapping_add(184u64 as usize), x0i, x3);
							let t180 = t174 & t179;
							{
								res = bsl_r(t180, x3, res);
								live = live & !t180;
							}
						}
					}
				}
				t50 = t50 & live;
			}
			let t181: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t49[r], live[r]), t2[r])));
			if any(&t181) {
				let t182 = iota(x0i);
				let t183 = ix_on(t181, t182);
				let t184 = ld_u32(x0b.wrapping_add(312u64 as usize) as *const u8, t183, 352);
				let t185 = splat(4294967295u32);
				let t186 = ceq_r(t184, t185);
				let t187 = t181 & t186;
				{
					res = bsl_r(t187, t185, res);
					live = live & !t187;
				}
				let t188: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t181[r], live[r]), t2[r])));
				if any(&t188) {
					let t189 = ix_on(t188, t182);
					let t190 = ld_u32(x0b.wrapping_add(312u64 as usize) as *const u8, t189, 352);
					i8643f60698574366(l, lid0, t188, x0b, x0i, t190);
				}
			}
		}
		let t191 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn i19fcaa672e9c3893(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn i1a01de7936e582bb(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x36 = Z4;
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = (x33.wrapping_add(328usize) as *const u64).read_unaligned();
		(x34.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x35)));
		(x34.wrapping_add(328usize) as *mut u64).write_unaligned(x35);
		let t12 = (x33.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		let mut t13: R<4>;
		if all(&live) {
			let t14 = vld2q_u32((t12 as *const u32).add(0));
			let t15 = vld2q_u32((t12 as *const u32).add(8));
			t13 = R([t14.0, t15.0, t14.1, t15.1]);
		} else {
			let t16 = ix_on(live, t1);
			t13 = ld_u64(x33.wrapping_add(336usize) as *const u8, t16, 8);
		}
		x36 = t13;
		let t17 = x36 * x36;
		let t18 = t17 * x36;
		let t19 = (x34.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		if all(&live) {
			vst2q_u32((t19 as *mut u32).add(0), uint32x4x2_t(t18[0], t18[2]));
			vst2q_u32((t19 as *mut u32).add(8), uint32x4x2_t(t18[1], t18[3]));
		} else {
			stj_u64(live, t18, |j| (t19 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `clif_f17_start`.
#[inline]
pub(super) unsafe fn i1a0d0984e6c2c5b1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i84993d622954bac2(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(*((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 2) as *mut R<2>))))));
	return res;
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i1a22eb798aeb1b95(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	res = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rows_get(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x3)))));
	return res;
}

/// `phase_encruns`.
pub(super) unsafe fn i1a457a496787686e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12] = [Z2; 9];
	let [mut x11, mut x13] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 352);
	let t3 = splat(1u32);
	let t4 = cgt_r(t2, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(88u64 as usize) as *const u8, t8, 352);
		t5 = bsl_r(t6, t9, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x2 = t5;
	let t10 = iota(x1);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	let mut t12x = [0u32; 8];
	let mut t12y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t12x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t12y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t12x[j] = (t12x[j] as u32).checked_rem(t12y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t12x.as_ptr().add(0)), vld1q_u32(t12x.as_ptr().add(4))]);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(68u64 as usize) as *const u8, t13, 352);
	let t15 = t14 + x3;
	let t16 = Z2;
	let t17 = i49fcddcd193505a4(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, t15, t16, t16);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(52u64 as usize) as *const u8, t18, 352);
	let t20 = splat(4u32);
	let t21 = t20 * x3;
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(64u64 as usize) as *const u8, t22, 352);
	let t24 = t23 + t3;
	let t25 = t21 * t24;
	x6 = t19 + t25;
	let t26 = ix_on(live, t0);
	let t27 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(56u64 as usize) as *const u8, t26, 352);
	let t28 = splat(8u32);
	let t29 = t28 * x3;
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(64u64 as usize) as *const u8, t30, 352);
	let t32 = t29 * t31;
	x7 = t27 + t32;
	let t33 = ceq_r(x4, t16);
	let t34 = live & t33;
	if any(&t34) {
		let t35 = ix_on(t34, t0);
		let t36 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(64u64 as usize) as *const u8, t35, 352);
		let t37 = ix_on(t34, t0);
		let t38 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t37, 352);
		let t39 = ix_on(t34, t0);
		let t40 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t39, 352);
		let t41 = ix_on(t34, t0);
		let t42 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(68u64 as usize) as *const u8, t41, 352);
		let t43 = t42 + x3;
		let t44: R<2>;
		let t45 = bits(&t34);
		if t45.count_ones() <= 2 {
			let t46 = words2(t43);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = (x0b.wrapping_add(240u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352));
				let t50 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), t49, t46[j], 0u32, 0u32);
				t47[j] = t50;
			}
			t44 = regs2(t47);
		} else {
			t44 = i7d875849d0b8322a(l, lid0, t34, x0b.wrapping_add(240u64 as usize), x0i, t43, t16, t16);
		}
		let t51 = splat(56u32);
		let t52 = t44 + t51;
		let t53: R<2> = lo(t52);
		let t54 = t40 + cat_w(t53, Z2);
		let t55 = lda_u32(t54, t34);
		let t56 = t20 * t55;
		let t57 = x6 + t56;
		let t58: R<2> = lo(t57);
		let t59 = t38 + cat_w(t58, Z2);
		sta_u32(t59, t34, t36);
	}
	let t60 = splat(128u32);
	x8 = x4 * t60;
	let t61 = ix_on(live, t0);
	let t62 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(64u64 as usize) as *const u8, t61, 352);
	let t63 = x8 + t60;
	x9 = i3fbb7c903d16894b(l, lid0, live, t62, t63);
	let t64 = cge_r(x8, x9);
	let t65 = live & t64;
	{
		live = live & !t65;
	}
	if any(&live) {
		let t66 = ix_on(live, t0);
		let t67 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t66, 352);
		let t68 = ix_on(live, t0);
		let t69 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(68u64 as usize) as *const u8, t68, 352);
		let t70 = t69 + x3;
		let t71 = if46a8fb1a4aa21ee(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, t70, x4, t16);
		let t72 = splat(60u32);
		let t73 = t71 + t72;
		let t74: R<2> = lo(t73);
		let t75 = t67 + cat_w(t74, Z2);
		x10 = lda_u32(t75, live);
		let t76 = cgt_r(x8, t16);
		let mut t77 = Z4;
		let t78 = live & t76;
		let t79 = live & !t76;
		if any(&t78) {
			let t80 = x8 - t3;
			let t81 = i58177fffd78c8f7f(l, lid0, t78, x0b, x0i, t17.as_ptr() as *const u8, 0u32, t80);
			t77 = bsl_w(t78, t81, t77);
		}
		{
			let t82 = splat64(0i64 as u64);
			t77 = bsl_w(t79, t82, t77);
		}
		x11 = t77;
		x12 = x8;
		let mut t83 = live;
		loop {
			let t84 = clt_r(x12, x9);
			t83 = t83 & t84;
			if !any(&t83) { break; }
			x13 = i58177fffd78c8f7f(l, lid0, t83, x0b, x0i, t17.as_ptr() as *const u8, 0u32, x12);
			let t85 = ceq_r(x12, t16);
			let t86 = ne64(x13, x11);
			let t87 = t85 | t86;
			let t88 = t83 & t87;
			if any(&t88) {
				let t89 = ix_on(t88, t0);
				let t90 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t89, 352);
				let t91 = t20 * x10;
				let t92 = x6 + t91;
				let t93: R<2> = lo(t92);
				let t94 = t90 + cat_w(t93, Z2);
				sta_u32(t94, t88, x12);
				let t95 = ix_on(t88, t0);
				let t96 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t95, 352);
				let t97 = t28 * x10;
				let t98 = x7 + t97;
				let t99: R<2> = lo(t98);
				let t100 = t96 + cat_w(t99, Z2);
				sta_u64(t100, t88, x13);
				let t101 = x10;
				x10 = x10 - t88;
			}
			x11 = x13;
			let t102 = t83 & live;
			let t103 = x12 + t3;
			let t104 = x12;
			x12 = t103;
		}
	}
}

/// `rl_find`.
pub(super) unsafe fn i1a46d011370c78c3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<2>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = words4(x0);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = regs2(t8);
			} else {
				t5 = i9edaac871c6884e8(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12 = clt_r(t11, t5);
			t4 = t4 & t12;
			if !any(&t4) { break; }
			let t13: R<2>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = words4(x0);
				let mut t16 = [0u32; 8];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = regs2(t16);
			} else {
				let t19 = splat(x2);
				t13 = iac98e9ce7091c25a(l, lid0, t4, x0, t19, 0u32);
			}
			let t20 = ceq_r(t13, x1);
			let t21 = t4 & t20;
			{
				let t22 = splat(x2);
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23 = t4 & live;
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_start`.
pub(super) unsafe fn i1a4cb9d486c9f4c4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<2>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia4ac07dfdbc72a06(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(8u32);
		let t13 = t12 * x3;
		let t14 = splat(x4);
		let t15 = t13 + t14;
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = t6 + t17;
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = bsl_r(t4, t20, t2);
	}
	res = t2;
	return res;
}

/// `clif_tape_parent`.
pub(super) unsafe fn i1a56c6aace6b0c86(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words4(x2);
			let t10 = words2(x3);
			let mut t11 = [0u32; 8];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic8691e057f5f26d4(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = regs2(t11);
		} else {
			t5 = iffa941b041c79732(l, lid0, t4, x0, x1, x2, x3);
		}
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words4(x1);
			let t18 = words4(x2);
			let t19 = words2(x3);
			let mut t20 = [0u32; 8];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i6443c0fac13215cd(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = regs2(t20);
		} else {
			t14 = i4eee9db9f350b7c0(l, lid0, live, x0, x1, x2, x3);
		}
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `ord_rank`.
pub(super) unsafe fn i1acf639a0b689d43(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = splat(x1);
	let t5 = clt_r(t3, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = x3 + t2;
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(x1);
		t6 = bsl_r(t8, t10, t6);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12 = clt_r(x6, x4);
		t11 = t11 & t12;
		if !any(&t11) { break; }
		let t13 = cne_r(x6, t0);
		let t14 = t11 & t13;
		let mut t15: R<2> = t13;
		if any(&t14) {
			let t16 = i08260c8d22bf6f66(l, lid0, t14, x0, x6, x2);
			t15 = bsl_r(t14, t16, t15);
		}
		let mut t17 = Z2;
		let t18 = t11 & t15;
		let t19 = t11 & !t15;
		{
			let t20 = splat(1u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = Z2;
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = x5 + t17;
		x5 = bsl_r(t11, t22, x5);
		let t23 = t11 & live;
		let t24 = splat(1u32);
		let t25 = x6 + t24;
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `src_get`.
pub(super) unsafe fn i1ae42807aea5394f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 472);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 472);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = ice9c84465b39e323(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 472);
			let t22 = i7c4c5613156672be(l, lid0, t18, x0b, x0i, t21, x3, x2);
			t17 = bsl_w(t18, t22, t17);
		}
		if any(&t19) {
			let t23 = ib124984319f09d93(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t23, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `atom_is`.
pub(super) unsafe fn i1b3c3e18e5d09891(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = ia0861403ac409a4e(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = cne_r(t14, t0);
		let t16 = splat(4294967295u32);
		let t17 = cne_r(x8, t16);
		let t18 = t15 & t17;
		t13 = t13 & t18;
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21 = clt_r(t20, x8);
			t19 = t19 & t21;
			if !any(&t19) { break; }
			let t22 = cge_r(x4, x5);
			let t23 = splat(x3);
			let t24 = t23 + x4;
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t28 = splat(255u32);
			let t29 = t27 & t28;
			let t30 = cne_r(t26, t29);
			let t31 = t22 | t30;
			let t32 = t19 & t31;
			{
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t32, t33, res);
				live = live & !t32;
			}
			let t34 = t19 & live;
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = x4 - t34;
			t19 = t19 & live;
		}
		t13 = t13 & live;
	}
	if any(&live) {
		let t37 = ceq_r(x8, t0);
		let t38 = ceq_r(x4, x5);
		let t39 = t37 & t38;
		res = bsl_r(live, t39, res);
		live = live & !live;
	}
	res
}


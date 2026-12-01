//! `nearest_jump` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;

/// `nearest_jump_inner`.
#[inline(always)]
unsafe fn b0_r0r1sg_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, x2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x2.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x2 as *const u32).read_unaligned();
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t1 = R([vdupq_n_u32(a0); 2]);
	let t2: R<2> = R([vcgeq_u32(t0[0], t1[0]), vcgeq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	{
		live = R([vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])]);
	}
	if any(&live) {
		x4 = b1_ag4r0_p(l, lid0, live, arg0);
		let t4 = R([vdupq_n_u32(a1); 2]);
		let mut t5x = [0u32; 8];
		let mut t5y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t5x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t5y.as_mut_ptr().add(4 * r), t4[r]); }
		for j in 0..8 { t5x[j] = (t5x[j] as u32).checked_div(t5y[j] as u32).unwrap_or(0) as u32; }
		let t6: R<2> = R([vld1q_u32(t5x.as_ptr().add(0)), vld1q_u32(t5x.as_ptr().add(4))]);
		x5 = R([vmulq_u32(t6[0], t4[0]), vmulq_u32(t6[1], t4[1])]);
		let t7 = Z2;
		x6 = t7;
		let mut t8 = live;
		loop {
			// Lanes part: each its own rounds.
			let t9 = R([vdupq_n_u32(2147483648u32); 2]);
			let t10: R<2> = R([vandq_u32(x4[0], t9[0]), vandq_u32(x4[1], t9[1])]);
			let t11: R<2> = R([vceqq_u32(t10[0], t7[0]), vceqq_u32(t10[1], t7[1])]);
			let t12: R<2> = R([vcltq_u32(x6[0], t4[0]), vcltq_u32(x6[1], t4[1])]);
			let t13: R<2> = R([vandq_u32(t11[0], t12[0]), vandq_u32(t11[1], t12[1])]);
			t8 = R([vandq_u32(t8[0], t13[0]), vandq_u32(t8[1], t13[1])]);
			if !any(&t8) { break; }
			let t14: R<2> = R([vaddq_u32(x5[0], x4[0]), vaddq_u32(x5[1], x4[1])]);
			x7 = b1_al4r0_p(l, lid0, t8, arg0, t14);
			x4 = x7;
			let t15 = x6;
			x6 = R([vsubq_u32(x6[0], t8[0]), vsubq_u32(x6[1], t8[1])]);
			b2_ag4r0l_p(l, lid0, t8, arg0, x4);
		}
		let t16 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)))));
	}
}

/// `nearest_jump_inner`.
#[inline(always)]
unsafe fn b0_r0r1sg_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x2.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x2 as *const u32).read_unaligned();
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if ((gid0) as u64 + 7) < ((a0) as u64) {
		x4 = b1_ag4r0_f(l, lid0, arg0);
		let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t1 = R([vdupq_n_u32(a1); 2]);
		let mut t2x = [0u32; 8];
		let mut t2y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
		for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
		let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
		x5 = R([vmulq_u32(t3[0], t1[0]), vmulq_u32(t3[1], t1[1])]);
		let t4 = Z2;
		x6 = t4;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = R([vdupq_n_u32(2147483648u32); 2]);
			let t7: R<2> = R([vandq_u32(x4[0], t6[0]), vandq_u32(x4[1], t6[1])]);
			let t8: R<2> = R([vceqq_u32(t7[0], t4[0]), vceqq_u32(t7[1], t4[1])]);
			let t9: R<2> = R([vcltq_u32(x6[0], t1[0]), vcltq_u32(x6[1], t1[1])]);
			let t10: R<2> = R([vandq_u32(t8[0], t9[0]), vandq_u32(t8[1], t9[1])]);
			t5 = R([vandq_u32(t5[0], t10[0]), vandq_u32(t5[1], t10[1])]);
			if !any(&t5) { break; }
			let t11: R<2> = R([vaddq_u32(x5[0], x4[0]), vaddq_u32(x5[1], x4[1])]);
			x7 = b1_al4r0_p_v0(l, lid0, t5, arg0, t11);
			x4 = x7;
			let t12 = x6;
			x6 = R([vsubq_u32(x6[0], t5[0]), vsubq_u32(x6[1], t5[1])]);
			b2_ag4r0l_p_v0(l, lid0, t5, arg0, x4);
		}
		let t13 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::every::<8>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)))));
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t14: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t15 = R([vdupq_n_u32(a0); 2]);
		let t16: R<2> = R([vcgeq_u32(t14[0], t15[0]), vcgeq_u32(t14[1], t15[1])]);
		let t17: R<2> = R([vandq_u32(live[0], t16[0]), vandq_u32(live[1], t16[1])]);
		{
			live = R([vbicq_u32(live[0], t17[0]), vbicq_u32(live[1], t17[1])]);
		}
		if any(&live) {
			x4 = b1_ag4r0_p(l, lid0, live, arg0);
			let t18 = R([vdupq_n_u32(a1); 2]);
			let mut t19x = [0u32; 8];
			let mut t19y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t19x.as_mut_ptr().add(4 * r), t14[r]); vst1q_u32(t19y.as_mut_ptr().add(4 * r), t18[r]); }
			for j in 0..8 { t19x[j] = (t19x[j] as u32).checked_div(t19y[j] as u32).unwrap_or(0) as u32; }
			let t20: R<2> = R([vld1q_u32(t19x.as_ptr().add(0)), vld1q_u32(t19x.as_ptr().add(4))]);
			x5 = R([vmulq_u32(t20[0], t18[0]), vmulq_u32(t20[1], t18[1])]);
			let t21 = Z2;
			x6 = t21;
			let mut t22 = live;
			loop {
				// Lanes part: each its own rounds.
				let t23 = R([vdupq_n_u32(2147483648u32); 2]);
				let t24: R<2> = R([vandq_u32(x4[0], t23[0]), vandq_u32(x4[1], t23[1])]);
				let t25: R<2> = R([vceqq_u32(t24[0], t21[0]), vceqq_u32(t24[1], t21[1])]);
				let t26: R<2> = R([vcltq_u32(x6[0], t18[0]), vcltq_u32(x6[1], t18[1])]);
				let t27: R<2> = R([vandq_u32(t25[0], t26[0]), vandq_u32(t25[1], t26[1])]);
				t22 = R([vandq_u32(t22[0], t27[0]), vandq_u32(t22[1], t27[1])]);
				if !any(&t22) { break; }
				let t28: R<2> = R([vaddq_u32(x5[0], x4[0]), vaddq_u32(x5[1], x4[1])]);
				x7 = b1_al4r0_p(l, lid0, t22, arg0, t28);
				x4 = x7;
				let t29 = x6;
				x6 = R([vsubq_u32(x6[0], t22[0]), vsubq_u32(x6[1], t22[1])]);
				b2_ag4r0l_p(l, lid0, t22, arg0, x4);
			}
			let t30 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)))));
		}
	}
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b1_al4r0_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x0i: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = vdupq_n_u32(maxv_on(&live, &x0i));
	let t1: R<2> = R([vbslq_u32(live[0], x0i[0], t0), vbslq_u32(live[1], x0i[1], t0)]);
	let t2 = arg0 as *const u32;
	let mut t3 = Z2;
	t3[0] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[0]) as usize), t3[0]);
	t3[1] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[1]) as usize), t3[1]);
	res = t3;
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b1_al4r0_p_v0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x0i: R<2>) -> R<2> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t1: R<2> = R([vbslq_u32(live[0], x0i[0], t0[0]), vbslq_u32(live[1], x0i[1], t0[1])]);
	let t2 = arg0 as *const u32;
	let mut t3 = Z2;
	t3[0] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[0]) as usize), t3[0]);
	t3[0] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[0]) as usize), t3[0]);
	t3[1] = vld1q_lane_u32::<0>(t2.add(vgetq_lane_u32::<0>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<1>(t2.add(vgetq_lane_u32::<1>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<2>(t2.add(vgetq_lane_u32::<2>(t1[1]) as usize), t3[1]);
	t3[1] = vld1q_lane_u32::<3>(t2.add(vgetq_lane_u32::<3>(t1[1]) as usize), t3[1]);
	res = t3;
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b1_ag4r0_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8) -> R<2> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0: R<2>;
	if all(&live) {
		let t1 = (arg0 as *const u32).add(gid0 as usize);
		t0 = R([vld1q_u32(t1.add(0)), vld1q_u32(t1.add(4))]);
	} else {
		let t2: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t3 = vdupq_n_u32(maxv_on(&live, &t2));
		let t4: R<2> = R([vbslq_u32(live[0], t2[0], t3), vbslq_u32(live[1], t2[1], t3)]);
		let t5 = arg0 as *const u32;
		let mut t6 = Z2;
		t6[0] = vld1q_lane_u32::<0>(t5.add(vgetq_lane_u32::<0>(t4[0]) as usize), t6[0]);
		t6[0] = vld1q_lane_u32::<1>(t5.add(vgetq_lane_u32::<1>(t4[0]) as usize), t6[0]);
		t6[0] = vld1q_lane_u32::<2>(t5.add(vgetq_lane_u32::<2>(t4[0]) as usize), t6[0]);
		t6[0] = vld1q_lane_u32::<3>(t5.add(vgetq_lane_u32::<3>(t4[0]) as usize), t6[0]);
		t6[1] = vld1q_lane_u32::<0>(t5.add(vgetq_lane_u32::<0>(t4[1]) as usize), t6[1]);
		t6[1] = vld1q_lane_u32::<1>(t5.add(vgetq_lane_u32::<1>(t4[1]) as usize), t6[1]);
		t6[1] = vld1q_lane_u32::<2>(t5.add(vgetq_lane_u32::<2>(t4[1]) as usize), t6[1]);
		t6[1] = vld1q_lane_u32::<3>(t5.add(vgetq_lane_u32::<3>(t4[1]) as usize), t6[1]);
		t0 = t6;
	}
	res = t0;
	return res;
}

/// `ukl_atomic_load`.
#[inline(always)]
unsafe fn b1_ag4r0_f(l: &Launch, lid0: u32, arg0: *const u8) -> R<2> {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res = Z2;
	let t0 = (arg0 as *const u32).add(gid0 as usize);
	res = R([vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4))]);
	return res;
}

/// `ukl_atomic_store`.
#[inline(always)]
unsafe fn b2_ag4r0l_p(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<2>) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = (arg0 as *mut u32).add(gid0 as usize);
	if all(&live) {
		vst1q_u32(t0.add(0), x1[0]);
		vst1q_u32(t0.add(4), x1[1]);
	} else {
		let mut t1w = 0u32;
		let t1 = core::hint::black_box(&raw mut t1w);
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t0.add(0), t1).write(vgetq_lane_u32::<0>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t0.add(1), t1).write(vgetq_lane_u32::<1>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t0.add(2), t1).write(vgetq_lane_u32::<2>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t0.add(3), t1).write(vgetq_lane_u32::<3>(x1[0]));
		core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t0.add(4), t1).write(vgetq_lane_u32::<0>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t0.add(5), t1).write(vgetq_lane_u32::<1>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t0.add(6), t1).write(vgetq_lane_u32::<2>(x1[1]));
		core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t0.add(7), t1).write(vgetq_lane_u32::<3>(x1[1]));
	}
}

/// `ukl_atomic_store`.
#[inline(always)]
unsafe fn b2_ag4r0l_p_v0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<2>) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = (arg0 as *mut u32).add(gid0 as usize);
	vst1q_u32(t0.add(0), vbslq_u32(live[0], x1[0], vld1q_u32(t0.add(0))));
	vst1q_u32(t0.add(4), vbslq_u32(live[1], x1[1], vld1q_u32(t0.add(4))));
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn nearest_jump_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let x2: *const u8 = *argv.add(2);
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let x4: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t104: bool = !arg3.is_null();
	if t104 {
		let mut t105: bool = l.group[0] >= (arg3.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t105 {
			t105 = l.group[1] >= (arg3.wrapping_add((x4.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t106: bool = t105;
		if !t106 {
			t106 = l.group[2] >= (arg3.wrapping_add((x4.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t104 = t106;
	}
	if t104 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = R([vdupq_n_u32(u32::MAX); 2]);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1sg_f(l, lid0, arg0, arg1, x2);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t107: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t107;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1sg_p(l, lid0, live, arg0, arg1, x2);
		}
	}
}

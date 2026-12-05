//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_retract_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94797197f6ccece2(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x46: [R<2>; 16] = [Z2; 16];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let [mut x37, mut x38, mut x39, mut x40, mut x41, mut x42, mut x43, mut x44] = [Z1; 8];
	let [mut x45, mut x48] = [Z2; 2];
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x36 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x37 = i0bf22b6612fa3542(l, lid0, live, x33, x34, x32, x35, x36);
		let t12: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(16 * r))));
		} else {
			let mut t14 = Z1;
			if ((x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				let t16 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x34 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		x38 = t12;
		let t19 = splat(4294967295u32);
		let t20: R<1> = R([vceqq_u32(x37[0], t19[0])]);
		let t21 = splat(268435455u32);
		let t22: R<1> = R([vceqq_u32(x38[0], t21[0])]);
		let t23: R<1> = R([vorrq_u32(t20[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		{
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t25: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t26 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t25 = R(core::array::from_fn(|r| vld1q_u32((t26 as *const u32).add(16 * r))));
			} else {
				let mut t27 = Z1;
				if ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t28 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t29 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t27 = ldj_u32(|j| t28.add(j * t29) as *const u8);
				} else {
					let t30: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t31 = ix_on(live, t30);
					t27 = ld_u32(x34 as *const u8, t31, 1);
				}
				t25 = t27;
			}
			x39 = t25;
			let t32: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t33 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t32 = R(core::array::from_fn(|r| vld1q_u32((t33 as *const u32).add(16 * r))));
			} else {
				let mut t34 = Z1;
				if ((x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t35 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t36 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t34 = ldj_u32(|j| t35.add(j * t36) as *const u8);
				} else {
					let t37: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t38 = ix_on(live, t37);
					t34 = ld_u32(x34 as *const u8, t38, 1);
				}
				t32 = t34;
			}
			x40 = t32;
			let t39 = splat64(x33 as usize as u64);
			x41 = i5fc9e3d704c246fd(l, lid0, live, t39, x40, 2u32);
			let t40: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t41 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t40 = R(core::array::from_fn(|r| vld1q_u32((t41 as *const u32).add(16 * r))));
			} else {
				let mut t42 = Z1;
				if ((x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t43 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t44 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t42 = ldj_u32(|j| t43.add(j * t44) as *const u8);
				} else {
					let t45: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t46 = ix_on(live, t45);
					t42 = ld_u32(x34 as *const u8, t46, 1);
				}
				t40 = t42;
			}
			x42 = t40;
			let t47 = splat64(x33 as usize as u64);
			x43 = i5fc9e3d704c246fd(l, lid0, live, t47, x40, 1u32);
			let t48 = splat(6u32);
			let t49: R<1> = R([vceqq_u32(x39[0], t48[0])]);
			let mut t50 = Z1;
			let t51: R<1> = R([vandq_u32(live[0], t49[0])]);
			let t52: R<1> = R([vbicq_u32(live[0], t49[0])]);
			{
				let t53 = splat(1i32 as u32);
				t50 = R([vbslq_u32(t51[0], t53[0], t50[0])]);
			}
			{
				let t54 = splat((-1i32) as u32);
				t50 = R([vbslq_u32(t52[0], t54[0], t50[0])]);
			}
			x44 = t50;
			let t55 = splat(2u32);
			let t56: R<1> = R([vaddq_u32(t55[0], x37[0])]);
			let t57 = ix_on(live, t56);
			let t58 = arg1 as *const u32;
			let mut t59 = Z1;
			let t60 = words1(t57);
			t59 = ldj_u32(|j| t58.add(t60[j] as usize) as *const u8);
			x45 = iede743ebd9b24640(l, lid0, live, t0.as_ptr(), t59);
			let t61 = addrs_w(x45, live);
			x47 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = splat(x47);
				let t64: R<1> = R([vcltq_u32(t63[0], x43[0])]);
				t62 = R([vandq_u32(t62[0], t64[0])]);
				if !any(&t62) { break; }
				let t65 = splat(x47);
				x48 = i1c165f4b51a4f777(l, lid0, t62, t0.as_ptr(), x41, x42, t65);
				let t66 = splat(x47.wrapping_add(1u32));
				let t67: R<1> = R([vcltq_u32(t66[0], x43[0])]);
				let t68: R<1> = R([vandq_u32(t62[0], t67[0])]);
				{
					let t69 = (x47 as u64).wrapping_mul(8u64) as usize / 8;
					x46[t69] = R(core::array::from_fn(|r| vbslq_u32(t68[0], x48[r], x46[t69][r])));
				}
				let t70 = splat(0i32 as u32);
				let t71: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x44[0]), vreinterpretq_s32_u32(t70[0]))]);
				let t72 = splat(x47.wrapping_add(1u32));
				let t73: R<1> = R([vceqq_u32(t72[0], x43[0])]);
				let t74: R<1> = R([vandq_u32(t71[0], t73[0])]);
				let t75: R<1> = R([vandq_u32(t62[0], t74[0])]);
				if any(&t75) {
					let t76: R<1>;
					if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t75) {
						let t77 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
						t76 = R(core::array::from_fn(|r| vld1q_u32((t77 as *const u32).add(16 * r))));
					} else {
						let mut t78 = Z1;
						if ((x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t75) {
							let t79 = (x34 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
							let t80 = (8u32.wrapping_mul(4u32) as usize) * 1;
							t78 = ldj_u32(|j| t79.add(j * t80) as *const u8);
						} else {
							let t81: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
							let t82 = ix_on(t75, t81);
							t78 = ld_u32(x34 as *const u8, t82, 1);
						}
						t76 = t78;
					}
					let t83: R<1> = R([vsubq_u32(t19[0], t76[0])]);
					let t84 = cat_w(lo(t83), Z1);
					x48 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t84[r], x48[r])));
				}
				let t85 = bits(&t62);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 32]>(x45);
					let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x38);
					let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x48);
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j], x47, ((t88[16 + j] as u64) << 32 | t88[j] as u64) as i64);
					}
				} else {
					let t90 = splat(x47);
					ieada0311f9031904(l, lid0, t62, x45, x38, t90, x48);
				}
				let t91: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t92 = x47;
				x47 = x47.wrapping_add(1u32);
			}
			ibf017bb74bdae47b(l, lid0, live, x45, x38, x44);
			if ((x36) != (4u32)) {
				return;
			}
			let t93 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t94 = i556270d6317fc0ac(l, lid0, live, arg1, x34, t93, 2u32, x35, x36);
			let t95 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t96 = splat(1u32);
			let t97: R<1> = R([vsubq_u32(x43[0], t96[0])]);
			let t98: R<1> = R([vshlq_u32(x37[0], vdupq_n_s32((28u32 & 31) as i32))]);
			let t99: R<1> = R([vaddq_u32(x38[0], t96[0])]);
			let t100: R<1> = R([vorrq_u32(t98[0], t99[0])]);
			let t101 = splat64(t95 as usize as u64);
			let t102 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t103 = t0.as_ptr();
			let t104 = t94.as_ptr();
			i8a218a7be02e74d8(l, lid0, live, t103, x33, t104, t101, x37, &mut x46, t97, t102, t100);
			let t105 = splat(0i32 as u32);
			let t106: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x44[0]), vreinterpretq_s32_u32(t105[0]))]);
			let mut t107 = Z1;
			let t108: R<1> = R([vandq_u32(live[0], t106[0])]);
			let t109: R<1> = R([vbicq_u32(live[0], t106[0])]);
			{
				let t110 = splat(3u32);
				t107 = R([vbslq_u32(t108[0], t110[0], t107[0])]);
			}
			{
				let t111 = splat(4u32);
				t107 = R([vbslq_u32(t109[0], t111[0], t107[0])]);
			}
			let t112: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t113 = words1(t112);
			stj_u32(live, t107, |j| (x34 as *mut u8).add(t113[j] as usize * 1));
			let t114: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x44[0]), vreinterpretq_s32_u32(t105[0]))]);
			let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
			{
				let t116: R<2>;
				let t117 = bits(&t115);
				if t117.count_ones() <= 2 {
					let mut t118 = [0u32; 32];
					let mut t119 = t117;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t121: u64 = t120 as usize as u64;
						t118[j] = t121 as u32;
						t118[16 + j] = (t121 >> 32) as u32;
					}
					t116 = core::mem::transmute::<[u32; 32], R<2>>(t118);
				} else {
					let t122 = i3263a9b19f7c8ac8(l, lid0, t115, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t116 = splat64(t122 as usize as u64);
				}
				let t123 = splat((x34.wrapping_add(360usize) as *const u32).read_unaligned());
				i630d44daaa41e026(l, lid0, t115, t116, t123, x37, x45, x38);
			}
		}
	}
}

/// `clif_tape_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94cbde6382f2335e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = i76ac0119611a50b6(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i8aadaeb906155f57(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kctx`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i951cd31b1ec4a04a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 16] {
	let [mut x1_8, mut x1_12] = [Z1; 2];
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 16];
	let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x1_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x1_12);
	for j in 0..16 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9569f2c8ce27f257(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i365feb83d7ee1fe2(l, lid0, t0, x0, t9);
		}
		x5 = idf1aaa5d8dc05065(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = i3d4c7d75747b51e4(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cd_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95883d5f5c3defea(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `wave_source_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i958c7feaf9864632(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let [mut x35, mut x37] = [Z1; 2];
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i658c08ff96545426(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 1u32);
		let t13 = splat(4294967295u32);
		let t14: R<1> = R([vceqq_u32(x35[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i556270d6317fc0ac(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z1;
			x37 = id87ac933e858b9ad(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 1u32, t23, t24);
			let t25 = splat(268435456u32);
			let t26: R<1> = R([vorrq_u32(t25[0], x37[0])]);
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i5eb6b67aede8ef98(l, lid0, live, t27, t1, t28);
			let t30 = words1(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
	}
}

/// `wave_head_size_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95de58e1c471ffd8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95e3c2e77ad49c1a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	x3 = lda_u32(t8, live);
	let t9 = iota(x0i);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t10, 208);
	x4 = ic2397cabf65e8f3f(l, lid0, live, x0b, x0i, t11, x3);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x1b as *const u8, t12, 64);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t14, 64);
	let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = t13 + cat_w(t18, Z1);
	let t20 = lda_u32(t19, live);
	let t21 = splat(1u32);
	x5 = R([vcneq_u32(t20[0], t21[0])]);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(x4[0], t22[0])]);
	let t24: R<1> = R([vandq_u32(x5[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		i0428a7fce19e4568(l, lid0, t25, x1b, x1i, 2u32);
	}
	let t26: R<1> = R([vmvnq_u32(x5[0])]);
	let t27: R<1> = R([vcneq_u32(x4[0], t22[0])]);
	let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
	let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
	if any(&t29) {
		i0428a7fce19e4568(l, lid0, t29, x1b, x1i, 3u32);
	}
	let t30: R<1> = R([vmvnq_u32(x5[0])]);
	let t31 = ix_on(live, t9);
	let t32 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t31, 208);
	let t33 = ne64(t32, splat64(0u64));
	let t34: R<1> = R([vandq_u32(t30[0], t33[0])]);
	let t35 = ix_on(live, t9);
	let t36 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t35, 208);
	let t37 = t36 + splat64(8u64);
	let t38 = lda_u32(t37, live);
	let t39 = Z1;
	let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
	let t41: R<1> = R([vandq_u32(t34[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
	let mut t43: R<1> = t41;
	if any(&t42) {
		let t44 = i225f1e856c2833e7(l, lid0, t42, x0b, x0i, x1b, x1i, x2);
		let t45: R<1> = R([vmvnq_u32(t44[0])]);
		t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
	}
	let t46: R<1> = R([vandq_u32(live[0], t43[0])]);
	if any(&t46) {
		i0428a7fce19e4568(l, lid0, t46, x1b, x1i, 4u32);
	}
	let mut t47 = Z1;
	let t48: R<1> = R([vandq_u32(live[0], x5[0])]);
	let t49: R<1> = R([vbicq_u32(live[0], x5[0])]);
	{
		t47 = R([vbslq_u32(t48[0], x4[0], t47[0])]);
	}
	{
		t47 = R([vbslq_u32(t49[0], t22[0], t47[0])]);
	}
	let t50 = ix_on(live, t0);
	let t51 = ld_u64(x1b as *const u8, t50, 64);
	let t52 = ix_on(live, t0);
	let t53 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 64);
	let t54: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t51 + cat_w(t56, Z1);
	sta_u32(t57, live, t47);
}

/// `cand_id`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95efd111a754557e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(20u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		res = x2;
		return res;
	}
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 24);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t7, 24);
	let t9: R<1> = R([vsubq_u32(t6[0], t8[0])]);
	let t10: R<1> = R([vcltq_u32(x2[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		let t12 = ix_on(t11, t0);
		let t13 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14: R<1> = R([vaddq_u32(t13[0], x2[0])]);
		res = R([vbslq_u32(t11[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 24);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t17, 24);
		let t19: R<1> = R([vsubq_u32(t16[0], t18[0])]);
		x2 = R([vsubq_u32(x2[0], t19[0])]);
		let t20 = ix_on(live, t0);
		x3 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t20, 24);
		let mut t21 = live;
		loop {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u32(x1b as *const u8, t22, 24);
			let t24: R<1> = R([vcneq_u32(x3[0], t23[0])]);
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vcneq_u32(x3[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			t21 = R([vandq_u32(t21[0], t27[0])]);
			if !any(&t21) { break; }
			let t28 = i964b9c0816f26332(l, lid0, t21, x0, x3);
			let t29: R<1>;
			let t30 = bits(&t21);
			if t30.count_ones() <= 2 {
				let mut t31 = [0u32; 16];
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33: *const u8 = ((t28.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t34 = i699709ce2f8a9546(l, lid0, splat(u32::MAX), t33);
					t31[j] = t34;
				}
				t29 = core::mem::transmute::<[u32; 16], R<1>>(t31);
			} else {
				t29 = iaa12a17f2374d4ed(l, lid0, t21, t28.as_ptr() as *const u8, 0u32);
			}
			x5 = t29;
			let t35: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t36: R<1> = R([vandq_u32(t21[0], t35[0])]);
			if any(&t36) {
				x6 = ida9ad150f720ec3c(l, lid0, t36, x0, t28.as_ptr() as *const u8, 0u32, x2);
				let t37 = ix_on(t36, t0);
				let t38 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t37, 24);
				let t39: R<1> = R([vcltq_u32(x6[0], t38[0])]);
				let mut t40 = Z1;
				let t41: R<1> = R([vandq_u32(t36[0], t39[0])]);
				let t42: R<1> = R([vbicq_u32(t36[0], t39[0])]);
				{
					t40 = R([vbslq_u32(t41[0], x6[0], t40[0])]);
				}
				{
					t40 = R([vbslq_u32(t42[0], t25[0], t40[0])]);
				}
				res = R([vbslq_u32(t36[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t36[0])]);
			}
			let t43: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t43) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				let t44 = iota(0u32);
				let t45 = ix_on(t43, t44);
				x3 = ld_u32((t28.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t45, 80);
			}
			let t46: R<1> = R([vandq_u32(t21[0], live[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		if any(&live) {
			let t47 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i961df2a4ad0b8e54(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i17e60bd85e07a556(l, lid0, live, x0, x1, x2, x3);
	let t0 = ieaa23d27a3b30db4(l, lid0, live, x0, x1, x2, x3);
	let t1 = ::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(t0), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x4)).0;
	res = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(t1), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())).0;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i964b9c0816f26332(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 80]; 16] {
	let mut x3 = [[0u8; 80]; 16];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = ida4573057e0cc25a(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let t2 = splat64(t1 as usize as u64);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t4[j] as usize * 80));
	let t5 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		let t7 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t8 = words1(t3);
		stj_u8(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words1(t3);
		stj_u64(live, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words1(t3);
		stj_u64(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = words1(t3);
		stj_u64(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t11[j] as usize * 80));
		let t12 = i096028717b329210(l, lid0, live, x2);
		let t13 = words1(t3);
		stj_u32(live, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t13[j] as usize * 80));
		let t14 = ix_on(live, t3);
		let t15 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t14, 80);
		let t16 = ibce44b22d2faa0a5(l, lid0, live, x0, t15);
		let t17 = words1(t3);
		stj_u32(live, t16, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(live, t3);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t18, 80);
		let t20 = ifffd04008e69d207(l, lid0, live, x2);
		let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
		let t22 = words1(t3);
		stj_u32(live, t21, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t22[j] as usize * 80));
		let t23 = x2 + splat64(344u64);
		let t24: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		let t26 = words1(t3);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = x2 + splat64(348u64);
		let t28: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
		let t30 = words1(t3);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = x2 + splat64(344u64);
		let t32: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t33 = t31 + splat64(48u64);
		let t34: [usize; 16] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
		let t35 = words1(t3);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t35[j] as usize * 80));
		let t36 = splat64(0u64);
		let t37 = words1(t3);
		stj_u64(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = Z1;
		let t39 = words1(t3);
		stj_u32(live, t38, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t39[j] as usize * 80));
		for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t40 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t41 = words1(t3);
	stj_u8(live, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t41[j] as usize * 80));
	let t42 = x2 + splat64(336u64);
	let t43: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t44 = ldj_u64(|j| (t43[j] as *const u8) as *const u8);
	let t45 = x2 + t44;
	let t46 = words1(t3);
	stj_u64(live, t45, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t46[j] as usize * 80));
	let t47 = x2 + splat64(344u64);
	let t48: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = words1(t3);
	stj_u64(live, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t51[j] as usize * 80));
	let t52 = x2 + splat64(352u64);
	let t53: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t54 = ldj_u64(|j| (t53[j] as *const u8) as *const u8);
	let t55 = x2 + t54;
	let t56 = words1(t3);
	stj_u64(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t56[j] as usize * 80));
	let t57 = ix_on(live, t3);
	let t58 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t57, 80);
	let t59 = i802454d4e888592b(l, lid0, live, t58);
	let t60 = words1(t3);
	stj_u32(live, t59, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t60[j] as usize * 80));
	let t61 = x2 + splat64(444u64);
	let t62: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
	let t64 = words1(t3);
	stj_u32(live, t63, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t64[j] as usize * 80));
	let t65 = ix_on(live, t3);
	let t66 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t65, 80);
	let t67 = Z1;
	let t68: R<1> = R([vcneq_u32(t66[0], t67[0])]);
	let t69 = x2 + splat64(392u64);
	let t70: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
	let t71 = ldj_u64(|j| (t70[j] as *const u8) as *const u8);
	let t72 = ne64(t71, splat64(0u64));
	let t73: R<1> = R([vandq_u32(t68[0], t72[0])]);
	let mut t74 = Z2;
	let t75: R<1> = R([vandq_u32(live[0], t73[0])]);
	let t76: R<1> = R([vbicq_u32(live[0], t73[0])]);
	{
		let t77 = x2 + splat64(392u64);
		let t78: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t79 = ldj_u64(|j| (t78[j] as *const u8) as *const u8);
		let t80 = x2 + t79;
		t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t80[r], t74[r])));
	}
	{
		let t81 = splat64(0u64);
		t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], t81[r], t74[r])));
	}
	let t82 = words1(t3);
	stj_u64(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t82[j] as usize * 80));
	let t83 = i46117121ce0466c8(l, lid0, live, x2);
	let t84 = words1(t3);
	stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t84[j] as usize * 80));
	let t85 = ix_on(live, t3);
	let t86 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t85, 80);
	let t87 = t86 + splat64(4u64);
	let t88 = lda_u32(t87, live);
	let t89 = splat(64u32);
	let t90: R<1> = R([vandq_u32(t88[0], t89[0])]);
	let t91: R<1> = R([vcneq_u32(t90[0], t67[0])]);
	let mut t92 = Z1;
	let t93: R<1> = R([vandq_u32(live[0], t91[0])]);
	let t94: R<1> = R([vbicq_u32(live[0], t91[0])]);
	if any(&t93) {
		let t95 = ix_on(t93, t3);
		let t96 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t95, 80);
		let t97 = t96 + splat64(208u64);
		let t98 = lda_u32(t97, t93);
		t92 = R([vbslq_u32(t93[0], t98[0], t92[0])]);
	}
	{
		let t99 = splat(4294967295u32);
		t92 = R([vbslq_u32(t94[0], t99[0], t92[0])]);
	}
	let t100 = words1(t3);
	stj_u32(live, t92, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t100[j] as usize * 80));
	let t101 = x2 + splat64(432u64);
	let t102: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t103 = ldj_u32(|j| (t102[j] as *const u8) as *const u8);
	let t104 = words1(t3);
	stj_u32(live, t103, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t104[j] as usize * 80));
	let t105 = x2 + splat64(436u64);
	let t106: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t107 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
	let t108 = words1(t3);
	stj_u32(live, t107, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t108[j] as usize * 80));
	let t109 = x2 + splat64(432u64);
	let t110: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t111 = t109 + splat64(48u64);
	let t112: [usize; 16] = core::array::from_fn(|j| t110[j].wrapping_add(48u64 as u64 as usize));
	let t113 = words1(t3);
	stj_u64(live, t111, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t113[j] as usize * 80));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `consolidate_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96c66d819bbf179f(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let [mut x34_16, mut x34_20] = [Z1; 2];
	let mut x34_0 = Z2;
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
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x34_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t22, 208);
		i40f3bda52fcb50d0(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x34_0, 12u32, x34_0, x34_16, x34_20, t23, x32);
	}
}

/// `cache_sizes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96e62f9ad7b0f2c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i5616f881f1d09f69(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97a11bd172af529e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 472);
	let t3 = i660dda3e40a87544(l, lid0, live, x0b, x0i, t2);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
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
			let mut t14 = [0u32; 16];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t17 = i5778e131cb2a4e89(l, lid0, splat(u32::MAX), t16);
				t14[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t12 = i5e5a5c9e6162db6c(l, lid0, t5, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t12;
		let t18: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t19: R<1> = R([vcltq_u32(x1[0], t18[0])]);
		let t20 = ix_on(t5, t0);
		let t21 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t20, 472);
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
					let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
						t37[j] = t39;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = i802454d4e888592b(l, lid0, t28, t33);
				}
				let t40: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				let t41: R<1> = R([vsubq_u32(t40[0], x6[0])]);
				let t42: R<2>;
				let t43 = bits(&t28);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
					let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t41);
					let mut t46 = [0u32; 32];
					let mut t47 = t43;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
						let t49: u64 = t48 as u64;
						t46[j] = t49 as u32;
						t46[16 + j] = (t49 >> 32) as u32;
					}
					t42 = core::mem::transmute::<[u32; 32], R<2>>(t46);
				} else {
					let t50 = splat(1u32);
					t42 = i2d573bf9f58babea(l, lid0, t28, t31, t41, t50);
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
			let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			for j in 0..16 { if t55[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		let t56: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t56) {
			let t57: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t57[0])]);
			let t58 = ix_on(t56, t7);
			let t59 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t58, 80);
			let t60 = i660dda3e40a87544(l, lid0, t56, x0b, x0i, t59);
			let t61 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			for j in 0..16 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t62: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t63 = x5;
		x5 = x5.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	res
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97e543a3a9d6b04a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = ix_on(t0, x1i);
		let t2 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 80);
		let t3 = splat(x4);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = ifaa962c16f6ebaad(l, lid0, t0, x1b, x1i, x2, t5);
		let t7 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x3)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t6)))));
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x3[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x3 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x3)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(24301u64))));
	x5 = i7c3f3de696de4968(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t10: R<1> = R([x3[0]]);
	let t11 = splat(x6);
	x7 = R([vandq_u32(t10[0], t11[0])]);
	let mut t12 = live;
	loop {
		let t13 = splat(if true { u32::MAX } else { 0 });
		t12 = R([vandq_u32(t12[0], t13[0])]);
		if !any(&t12) { break; }
		x8 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t12)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 16>(x5 as usize, ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x7))))));
		let t14 = Z1;
		let t15: R<1> = R([vceqq_u32(x8[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
		{
			let t17 = splat(0i32 as u32);
			res = R([vbslq_u32(t16[0], t17[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t18: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t18) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t19 = t18;
			loop {
				let t20 = ix_on(t19, x1i);
				let t21 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t20, 80);
				let t22 = splat(x10);
				let t23: R<1> = R([vcltq_u32(t22[0], t21[0])]);
				let t24: R<1> = R([vandq_u32(t23[0], x9[0])]);
				t19 = R([vandq_u32(t19[0], t24[0])]);
				if !any(&t19) { break; }
				let t25 = splat(1u32);
				let t26: R<1> = R([vsubq_u32(x8[0], t25[0])]);
				let t27: R<2>;
				let t28 = bits(&t19);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
					let mut t30 = [0u32; 32];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a0, t29[j], x10);
						let t33: u64 = t32 as u64;
						t30[j] = t33 as u32;
						t30[16 + j] = (t33 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 32], R<2>>(t30);
				} else {
					let t34 = splat64(a0 as usize as u64);
					let t35 = splat(x10);
					t27 = ida10d64194e4ab8c(l, lid0, t19, t34, t26, t35);
				}
				let t36 = splat(x10);
				let t37 = ifaa962c16f6ebaad(l, lid0, t19, x1b, x1i, x2, t36);
				let t38 = eq64(t27, t37);
				x9 = R([vbslq_u32(t19[0], t38[0], x9[0])]);
				let t39: R<1> = R([vandq_u32(t19[0], live[0])]);
				let t40 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t41: R<1> = R([vandq_u32(t18[0], x9[0])]);
			if any(&t41) {
				let t42: R<1>;
				let t43 = bits(&t41);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t45 = [0u32; 16];
					let mut t46 = t43;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i735785c79ab25397(l, lid0, splat(u32::MAX), a0, t44[j]);
						t45[j] = vgetq_lane_u32::<0>(t47[0]);
					}
					t42 = core::mem::transmute::<[u32; 16], R<1>>(t45);
				} else {
					let t48 = splat64(a0 as usize as u64);
					t42 = i003b33ff69a946c1(l, lid0, t41, t48, x7);
				}
				res = R([vbslq_u32(t41[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t49: R<1> = R([vandq_u32(t12[0], live[0])]);
		let t50 = splat(1u32);
		let t51: R<1> = R([vaddq_u32(x7[0], t50[0])]);
		let t52 = splat(x6);
		x7 = R([vandq_u32(t51[0], t52[0])]);
		t12 = R([vandq_u32(t12[0], live[0])]);
	}
	res
}

/// `probe_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98612c1abeff0a00(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: R<2>) -> [[u8; 352]; 16] {
	let mut x4 = [[0u8; 352]; 16];
	let mut live = k;
	let mut res: [[u8; 352]; 16] = [[0u8; 352]; 16];
	if !any(&live) { return res; }
	let t0 = iebda15ba8f43e507(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t4[j] as usize * 352));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t6[j] as usize * 352));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `bloom_x`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9868e50c257ca2a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = i369924d78e255c9f(l, lid0, live, x0, x2);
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

/// `wv_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98747490a51aa722(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = i50f14941f585e4f8(l, lid0, live, x0);
	x8 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `stat_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98854e79d964f87d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `delta_refer`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c0c782d35841cc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg2_x1: *const u8, x2: u32) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(64usize) as *mut u32).write_unaligned(809911634u32);
	x3 = 0u32;
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		't1: {
			let mut t2: bool = (arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 4294967295u32;
			if !t2 {
				t2 = x3 >= 30u32;
			}
			if t2 {
				break 't1;
			}
			(x0.wrapping_add((72u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(x0.wrapping_add((76u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t3 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(68usize) as *mut u32).write_unaligned(x3);
}

/// `wv_given`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c38aa52d9285c8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x3 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t10, 256);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t12, 256);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t14, 256);
		let t16: R<1>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i5eb6b67aede8ef98(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28: R<1> = R([vmulq_u32(t27[0], t26[0])]);
		let t29 = Z1;
		let t30: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t31 = splat(4u32);
		let t32: R<1> = R([vmulq_u32(t31[0], t30[0])]);
		let t33 = splat(448u32);
		let t34: R<1> = R([vaddq_u32(t33[0], t32[0])]);
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37: R<1> = R([vcneq_u32(t36[0], x3[0])]);
		t9 = R([vbslq_u32(t8[0], t37[0], t9[0])]);
	}
	let t38: R<1> = R([vbicq_u32(live[0], t9[0])]);
	let mut t39: R<1> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t40, 256);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t42, 256);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t44, 256);
		let t46: R<1>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
			let mut t50 = [0u32; 16];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i5eb6b67aede8ef98(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<1> = R([t46[0]]);
		let t55 = t41 + cat_w(t54, Z1);
		let t56 = lda_u32(t55, t38);
		let t57: R<1>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			let mut t60 = [0u32; 16];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t63 = i6e091a1103951c8c(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
		} else {
			t57 = ic0c0c373d67cf196(l, lid0, t38, x0b.wrapping_add(208u64 as usize), x0i, t56);
		}
		let t64: R<1> = R([vmvnq_u32(t57[0])]);
		t39 = R([vbslq_u32(t38[0], t64[0], t39[0])]);
	}
	let t65: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t65[0], t66[0], res[0])]);
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t67, 256);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t73 = [0u32; 16];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t71[16 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t69 = i5fc9e3d704c246fd(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t76, 256);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t78, 256);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t80, 256);
		let t82: R<1>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
			let t85 = core::mem::transmute::<R<1>, [u32; 16]>(t81);
			let mut t86 = [0u32; 16];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t84[16 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = core::mem::transmute::<[u32; 16], R<1>>(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i5eb6b67aede8ef98(l, lid0, live, t79, t81, t89);
		}
		let t90: R<1> = R([t82[0]]);
		let t91 = t77 + cat_w(t90, Z1);
		x5 = lda_u32(t91, live);
		let t92: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t93: R<1> = R([vandq_u32(live[0], t92[0])]);
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t93[0], t94[0], res[0])]);
			live = R([vbicq_u32(live[0], t93[0])]);
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t96, 256);
				let t98: R<1>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t97);
					let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t102 = [0u32; 16];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t100[16 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = core::mem::transmute::<[u32; 16], R<1>>(t102);
				} else {
					t98 = i6b371e870e33c626(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106: R<1> = R([vcltq_u32(t105[0], t98[0])]);
				t95 = R([vandq_u32(t95[0], t106[0])]);
				if !any(&t95) { break; }
				let t107: R<1>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t110 = [0u32; 16];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
				} else {
					let t113 = splat(x6);
					t107 = i76407ef7fb0397e1(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t114, 256);
				let t116: R<1> = R([x7[0]]);
				let t117 = t115 + cat_w(t116, Z1);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119: R<1> = R([vceqq_u32(x8[0], t118[0])]);
				let t120: R<1> = R([vandq_u32(t95[0], t119[0])]);
				let mut t121: R<1> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t122, 256);
					let t124 = splat(x6);
					let t125 = i2fda5e62ad5113b8(l, lid0, t120, x0b, x0i, t123, x3, x4, x5, t124);
					let t126 = ix_on(t120, t0);
					let t127 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t126, 256);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t128, 256);
					let t130 = splat(4u32);
					let t131: R<1> = R([vaddq_u32(x7[0], t130[0])]);
					let t132: R<1> = R([t131[0]]);
					let t133 = t129 + cat_w(t132, Z1);
					let t134 = lda_u32(t133, t120);
					let t135: R<1> = R([vshlq_u32(t134[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
					let t136 = splat(255u32);
					let t137: R<1> = R([vandq_u32(t135[0], t136[0])]);
					let t138 = i2fda5e62ad5113b8(l, lid0, t120, x0b, x0i, t127, x3, x4, x5, t137);
					let t139 = ne64(t125, t138);
					t121 = R([vbslq_u32(t120[0], t139[0], t121[0])]);
				}
				let t140: R<1> = R([vandq_u32(t95[0], t121[0])]);
				{
					let t141 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t140[0], t141[0], res[0])]);
					live = R([vbicq_u32(live[0], t140[0])]);
				}
				let t142: R<1> = R([vandq_u32(t95[0], live[0])]);
				if any(&t142) {
					let t143 = splat(4u32);
					let t144: R<1> = R([vceqq_u32(x8[0], t143[0])]);
					let t145 = splat(5u32);
					let t146: R<1> = R([vceqq_u32(x8[0], t145[0])]);
					let t147: R<1> = R([vorrq_u32(t144[0], t146[0])]);
					let t148: R<1> = R([vandq_u32(t142[0], t147[0])]);
					let mut t149: R<1> = t147;
					if any(&t148) {
						let t150 = ix_on(t148, t0);
						let t151 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t150, 256);
						let t152 = splat(x6);
						let t153 = i2fda5e62ad5113b8(l, lid0, t148, x0b, x0i, t151, x3, x4, x5, t152);
						let t154 = ix_on(t148, t0);
						let t155 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t154, 256);
						let t156: R<2>;
						let t157 = bits(&t148);
						if t157.count_ones() <= 2 {
							let t158 = core::mem::transmute::<R<2>, [u32; 32]>(t155);
							let t159 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t160 = [0u32; 32];
							let mut t161 = t157;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t158[16 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j]);
								let t163: u64 = t162 as u64;
								t160[j] = t163 as u32;
								t160[16 + j] = (t163 >> 32) as u32;
							}
							t156 = core::mem::transmute::<[u32; 32], R<2>>(t160);
						} else {
							t156 = i6b87902b078cd66c(l, lid0, t148, t155, x7);
						}
						let t164 = ne64(t153, t156);
						t149 = R([vbslq_u32(t148[0], t164[0], t149[0])]);
					}
					let t165: R<1> = R([vandq_u32(t142[0], t149[0])]);
					{
						let t166 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t165[0], t166[0], res[0])]);
						live = R([vbicq_u32(live[0], t165[0])]);
					}
				}
				let t167: R<1> = R([vandq_u32(t95[0], live[0])]);
				let t168 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = R([vandq_u32(t95[0], live[0])]);
			}
			if any(&live) {
				let t169 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t169[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ukl_tg_exclusive_max`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9951ea27a6293565(l: &Launch, lid0: u32, x0: R<1>, x1: u32, x2: u32, shared: *const u8) -> [[u8; 8]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		x9 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), x7, x8);
		let t0: R<1> = R([vcgtq_u32(x9[0], x7[0])]);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t3[0], t0[0])]);
		{
			x7 = R([vbslq_u32(t4[0], x9[0], x7[0])]);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z1;
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			x10 = R([vbslq_u32(t8[0], t6[0], x10[0])]);
		}
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((15u32) as u64) < ((x4) as u64) || ((15u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(15u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (shared.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x7)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (shared.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17: R<1> = R([vcgtq_u32(t16[0], x10[0])]);
	let mut t18 = Z1;
	let t19: R<1> = R([vmvnq_u32(t17[0])]);
	{
		let t20 = splat(x11);
		t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
	}
	{
		t18 = R([vbslq_u32(t19[0], x10[0], t18[0])]);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x15_0);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `ch_arg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99734fffbbb13c35(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i14755d68cc167ca3(l, lid0, live, x0, a0, 0u32, x1, 1u32, x2);
	x7 = ic4212d2e419de5ad(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x7[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat(a0);
		let t5 = splat(2u32);
		let t6 = i1c165f4b51a4f777(l, lid0, t1, x0, t4, x7, t5);
		let t7 = eq64(t6, x3);
		let t8: R<1> = R([vandq_u32(t1[0], t7[0])]);
		let mut t9: R<1> = t7;
		if any(&t8) {
			let t10 = splat(3u32);
			let t11 = i1c165f4b51a4f777(l, lid0, t8, x0, t4, x7, t10);
			let t12 = eq64(t11, x4);
			t9 = R([vbslq_u32(t8[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vandq_u32(t1[0], t9[0])]);
		let mut t14: R<1> = t9;
		if any(&t13) {
			let t15 = splat(4u32);
			let t16 = i1c165f4b51a4f777(l, lid0, t13, x0, t4, x7, t15);
			let t17: R<1> = R([x5[0]]);
			let t18 = eq64(t16, cat_w(t17, Z1));
			t14 = R([vbslq_u32(t13[0], t18[0], t14[0])]);
		}
		let t19: R<1> = R([vandq_u32(t1[0], t14[0])]);
		if any(&t19) {
			let t20 = splat(5u32);
			let t21 = i1c165f4b51a4f777(l, lid0, t19, x0, t4, x7, t20);
			let t22: R<1> = R([t21[0]]);
			res = R([vbslq_u32(t19[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t23: R<1> = R([vandq_u32(t1[0], live[0])]);
		x7 = ic4212d2e419de5ad(l, lid0, t23, t0.as_ptr() as *const u8, 0u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t24 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_bits`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i998f3cd8644295dd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_clz64(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x0)))));
	let t1 = splat(64u32);
	res = R([vsubq_u32(t1[0], t0[0])]);
	return res;
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99902c22a43c1304(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	let mut x40: u32 = 0;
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
	let t16 = i04413c2151f27d1a(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = ibb398414e703c345(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t21 = if9ee2fac816f33cf(l, lid0, splat(u32::MAX), t19, t16.as_ptr(), t20);
	ic9acdcae39616161(l, lid0, t18.as_ptr(), x39, x30, x31, shared, arg5);
	i38063ae8a7349036(l, lid0, t18.as_ptr(), t21.as_ptr(), x30, x31, shared_x28);
}

/// `tot_b`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99c9e386671eeeeb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `wv_crows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99d65954ff583573(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: i64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() as i64;
	x3 = x2.wrapping_add(((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned() as i32) as i64);
	if ((x2) == (x3)) {
		res = 0u32;
		return res;
	}
	let t0: u32;
	if ((x2) > (0i64)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	let t1: u32;
	if ((x3) > (0i64)) {
		t1 = 1u32;
	} else {
		t1 = 0u32;
	}
	res = t0.wrapping_add(t1);
	return res;
}

/// `ch_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99ff6976682a4add(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(196usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
	x4 = if9d89a4abcac14ee(l, lid0, live, x0, a0, x1, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vcneq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = splat(a0);
		let t5 = splat(2u32);
		let t6 = i1c165f4b51a4f777(l, lid0, t3, x0, t4, x4, t5);
		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t3[0], t6[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
		let t7 = splat(1u32);
		res = R([vbslq_u32(t3[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x4 = if9d89a4abcac14ee(l, lid0, live, x0, a1, x1, x2);
		let t8: R<1> = R([vcneq_u32(x4[0], t1[0])]);
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		if any(&t9) {
			let t10 = splat(a1);
			let t11 = splat(2u32);
			let t12 = i1c165f4b51a4f777(l, lid0, t9, x0, t10, x4, t11);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t9[0], t12[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
			let t13 = splat(4u32);
			res = R([vbslq_u32(t9[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		if any(&live) {
			x4 = if9d89a4abcac14ee(l, lid0, live, x0, a2, x1, x2);
			let t14: R<1> = R([vcneq_u32(x4[0], t1[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			if any(&t15) {
				let t16 = splat(a2);
				let t17 = splat(2u32);
				let t18 = i1c165f4b51a4f777(l, lid0, t15, x0, t16, x4, t17);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t15[0], t18[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
				let t19 = splat(5u32);
				res = R([vbslq_u32(t15[0], t19[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t20 = if9d89a4abcac14ee(l, lid0, live, x0, a3, x1, x2);
				let t21: R<1> = R([vcneq_u32(t20[0], t1[0])]);
				let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
				{
					let t23 = splat(6u32);
					res = R([vbslq_u32(t22[0], t23[0], res[0])]);
					live = R([vbicq_u32(live[0], t22[0])]);
				}
				if any(&live) {
					let t24 = Z1;
					res = R([vbslq_u32(live[0], t24[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}


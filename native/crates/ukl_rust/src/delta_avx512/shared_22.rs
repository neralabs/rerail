//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b3ff039906490ad(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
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
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: *const u8 = core::ptr::null();
	let mut x50: u32 = 0;
	let mut x52: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x60: u32 = 0;
	let mut x66: u32 = 0;
	let mut x69: u32 = 0;
	let mut x71: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x81: u32 = 0;
	let mut x85: u32 = 0;
	let mut x87: u32 = 0;
	let mut x88: u32 = 0;
	let mut x90: u32 = 0;
	let mut x93: u32 = 0;
	let [mut x42, mut x46, mut x48, mut x49, mut x53, mut x54, mut x55, mut x56, mut x59, mut x61, mut x63, mut x64, mut x67, mut x68, mut x70, mut x72, mut x73, mut x74, mut x76, mut x77, mut x80, mut x82, mut x83, mut x84, mut x86, mut x89, mut x91, mut x92] = [Z1; 28];
	let [mut x44, mut x51, mut x62, mut x65, mut x75] = [Z2; 5];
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
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x39 = (arg2 as *const u32).read_unaligned();
		x40 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x41 = i6c8e98bfafafbb28(l, lid0, live, x37);
		let t12 = Z1;
		x42 = t12;
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i556270d6317fc0ac(l, lid0, live, arg1, t13, t14, 5u32, x40, 2u32);
		x44 = splat64(0u64);
		x45 = 0u32;
		loop {
			if !(x45 < x41) { break; }
			let t16 = i5e0933b11dac0683(l, lid0, live, x33, x36, x37, x45, x39, x40);
			let t17 = splat(4294967295u32);
			let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
			let mut t20: R<1> = t18;
			if any(&t19) {
				let t21: R<1>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 16];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i2ca9c3b6b7cd0d51(l, lid0, splat(u32::MAX), x33, x36, x37, x45, x39);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 16], R<1>>(t23);
				} else {
					t21 = i2ca9c3b6b7cd0d51(l, lid0, t19, x33, x36, x37, x45, x39);
				}
				t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
			}
			let t26: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t27 = x42;
				x42 = R([vsubq_u32(x42[0], t26[0])]);
			}
			let t28 = x45;
			x45 = x45.wrapping_add(1u32);
		}
		let t29 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i95883d5f5c3defea(l, lid0, live, t29);
		x46 = splat(t30);
		let t31: R<1> = R([vcgtq_u32(x42[0], t12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		let mut t33: R<1> = t31;
		if any(&t32) {
			let t34: R<1> = R([vaddq_u32(x46[0], x42[0])]);
			let t35 = splat(32u32);
			let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
			let t37 = splat(448u32);
			let t38: R<1> = R([vaddq_u32(t37[0], t36[0])]);
			let t39 = cat_w(lo(t38), Z1);
			let t40 = ia3080672d13df3c3(l, lid0, t32, arg5, 14u32, t39);
			let t41: R<1> = R([vmvnq_u32(t40[0])]);
			t33 = R([vbslq_u32(t32[0], t41[0], t33[0])]);
		}
		let t42: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			live = R([vbicq_u32(live[0], t42[0])]);
		}
		if any(&live) {
			x47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t43: bool = (x47.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t43 {
				t43 = (x47.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t43 {
				x48 = t12;
				x49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x50 = 0u32;
				loop {
					if !(x50 < 8u32) { break; }
					let mut t44 = Z1;
					let t45 = i793a484afe7d18bd(l, lid0, live, x36, x40.wrapping_mul(8u32).wrapping_add(x50));
					if !(t45) {
						t44 = R([vorrq_u32(t44[0], live[0])]);
					}
					let t46: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t44[0])]);
					if any(&t46) {
						let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x49 = R([vbslq_u32(t46[0], t47[0], x49[0])]);
						let t48: R<2>;
						let t49 = bits(&t46);
						if t49.count_ones() <= 2 {
							let mut t50 = [0u32; 32];
							let mut t51 = t49;
							while t51 != 0 {
								let j = t51.trailing_zeros() as usize;
								t51 &= t51 - 1;
								let t52: u32 = (arg1.wrapping_add((5u32.wrapping_add(x50) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t53 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t52);
								let t54: u64 = t53 as usize as u64;
								t50[j] = t54 as u32;
								t50[16 + j] = (t54 >> 32) as u32;
							}
							t48 = core::mem::transmute::<[u32; 32], R<2>>(t50);
						} else {
							let t55: u32 = (arg1.wrapping_add((5u32.wrapping_add(x50) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t56 = i3263a9b19f7c8ac8(l, lid0, t46, t0.as_ptr(), t55);
							t48 = splat64(t56 as usize as u64);
						}
						x51 = t48;
						let t57 = addrs_w(x51, t46);
						let t58: R<1>;
						let t59 = bits(&t46);
						if t59.count_ones() <= 2 {
							let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x51);
							let mut t61 = [0u32; 16];
							let mut t62 = t59;
							while t62 != 0 {
								let j = t62.trailing_zeros() as usize;
								t62 &= t62 - 1;
								let t63 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8);
								t61[j] = if t63 { u32::MAX } else { 0 };
							}
							t58 = core::mem::transmute::<[u32; 16], R<1>>(t61);
						} else {
							t58 = i4b7806d9e7fd4f05(l, lid0, t46, x51);
						}
						let t64: R<1> = R([vandq_u32(t46[0], t58[0])]);
						{
							let t65 = x51 + splat64(332u64);
							let t66: [usize; 16] = core::array::from_fn(|j| t57[j].wrapping_add(332u64 as u64 as usize));
							let t67 = ldj_u32(|j| (t66[j] as *const u8) as *const u8);
							let t68: R<1> = R([vaddq_u32(x48[0], t67[0])]);
							x48 = R([vbslq_u32(t64[0], t68[0], x48[0])]);
						}
					}
					let t69 = x50;
					x50 = x50.wrapping_add(1u32);
				}
				x52 = 0u32;
				let mut t70 = live;
				loop {
					let t71: R<1>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x36);
							t73[j] = t75;
						}
						t71 = core::mem::transmute::<[u32; 16], R<1>>(t73);
					} else {
						let t76 = i0b93bd43c346be7b(l, lid0, t70, x36);
						t71 = splat(t76);
					}
					let t77 = splat(x52);
					let t78: R<1> = R([vcltq_u32(t77[0], t71[0])]);
					t70 = R([vandq_u32(t70[0], t78[0])]);
					if !any(&t70) { break; }
					let t79: R<1>;
					let t80 = bits(&t70);
					if t80.count_ones() <= 2 {
						let mut t81 = [0u32; 16];
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							let t83 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, x52, 4u32);
							t81[j] = t83;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t81);
					} else {
						let t84 = i096e30986a79374c(l, lid0, t70, x36, x52, 4u32);
						t79 = splat(t84);
					}
					x53 = t79;
					let t85 = splat(4294967295u32);
					let t86: R<1> = R([vcneq_u32(x53[0], t85[0])]);
					let t87: R<1> = R([vshlq_u32(x53[0], vdupq_n_s32(-3))]);
					let t88 = splat(x40);
					let t89: R<1> = R([vceqq_u32(t87[0], t88[0])]);
					let t90: R<1> = R([vandq_u32(t86[0], t89[0])]);
					let t91: R<1> = R([vandq_u32(t70[0], t90[0])]);
					let mut t92: R<1> = t90;
					if any(&t91) {
						let t93: R<1>;
						let t94 = bits(&t91);
						if t94.count_ones() <= 2 {
							let t95 = core::mem::transmute::<R<1>, [u32; 16]>(x53);
							let mut t96 = [0u32; 16];
							let mut t97 = t94;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x36, t95[j]);
								t96[j] = if t98 { u32::MAX } else { 0 };
							}
							t93 = core::mem::transmute::<[u32; 16], R<1>>(t96);
						} else {
							let t99 = splat64(x36 as usize as u64);
							t93 = i34384edc517d1117(l, lid0, t91, t99, x53);
						}
						t92 = R([vbslq_u32(t91[0], t93[0], t92[0])]);
					}
					let t100: R<1> = R([vandq_u32(t70[0], t92[0])]);
					if any(&t100) {
						let t101: R<1>;
						let t102 = bits(&t100);
						if t102.count_ones() <= 2 {
							let mut t103 = [0u32; 16];
							let mut t104 = t102;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, x52, 2u32);
								t103[j] = t105;
							}
							t101 = core::mem::transmute::<[u32; 16], R<1>>(t103);
						} else {
							let t106 = i096e30986a79374c(l, lid0, t100, x36, x52, 2u32);
							t101 = splat(t106);
						}
						let t107: R<1>;
						let t108 = bits(&t100);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t101);
							let mut t110 = [0u32; 16];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = ieaeec7616aa14f91(l, lid0, splat(u32::MAX), t0.as_ptr(), t109[j]);
								t110[j] = t112;
							}
							t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
						} else {
							t107 = i2f431b0ea667ecb8(l, lid0, t100, t0.as_ptr(), t101);
						}
						let t113: R<1> = R([vaddq_u32(x48[0], t107[0])]);
						x48 = R([vbslq_u32(t100[0], t113[0], x48[0])]);
					}
					let t114: R<1> = R([vandq_u32(t70[0], live[0])]);
					let t115 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t116: R<1> = R([vandq_u32(live[0], x49[0])]);
				if any(&t116) {
					let t117 = splat(16u32);
					x54 = t117;
					let mut t118 = t116;
					loop {
						let t119 = splat(2u32);
						let t120: R<1> = R([vmulq_u32(t119[0], x48[0])]);
						let t121: R<1> = R([vcltq_u32(x54[0], t120[0])]);
						t118 = R([vandq_u32(t118[0], t121[0])]);
						if !any(&t118) { break; }
						let t122 = bits(&t118);
						if t122.count_ones() <= 2 {
							let mut t123 = t122;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = core::mem::transmute::<R<1>, [u32; 16]>(x48);
								let mut x48_j: u32 = t124[j];
								let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
								let mut x54_j: u32 = t125[j];
								loop {
									if !(x54_j < 2u32.wrapping_mul(x48_j)) { break; }
									x54_j = x54_j.wrapping_mul(2u32);
								}
								let mut t126 = words1(x54);
								t126[j] = x54_j as u32;
								x54 = regs1(t126);
							}
							break;
						}
						let t127: R<1> = R([vmulq_u32(x54[0], t119[0])]);
						x54 = R([vbslq_u32(t118[0], t127[0], x54[0])]);
					}
					x55 = t12;
					let t128: R<1>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
						let mut t131 = [0u32; 16];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = core::mem::transmute::<[u32; 16], R<1>>(t131);
					} else {
						t128 = i6014be497089977a(l, lid0, t116, x54);
					}
					let t134 = splat(4u32);
					let t135: R<1> = R([vaddq_u32(t128[0], t134[0])]);
					let t136 = splat(160u32);
					x56 = R([vaddq_u32(t135[0], t136[0])]);
					x57 = (x33.wrapping_add(520usize) as *const u32).read_unaligned();
					x58 = 0u32;
					't137: loop {
						if !(x58 < x57) { break; }
						let t138: R<1>;
						let t139 = bits(&t116);
						if t139.count_ones() <= 2 {
							let mut t140 = [0u32; 16];
							let mut t141 = t139;
							while t141 != 0 {
								let j = t141.trailing_zeros() as usize;
								t141 &= t141 - 1;
								let t142 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x33, 520u32, x58);
								t140[j] = t142;
							}
							t138 = core::mem::transmute::<[u32; 16], R<1>>(t140);
						} else {
							let t143 = if0fc942ef121545b(l, lid0, t116, x33, 520u32, x58);
							t138 = splat(t143);
						}
						let t144: R<1>;
						let t145 = bits(&t116);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 16]>(t138);
							let mut t147 = [0u32; 16];
							let mut t148 = t145;
							while t148 != 0 {
								let j = t148.trailing_zeros() as usize;
								t148 &= t148 - 1;
								let t149 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x33, t146[j]);
								t147[j] = t149;
							}
							t144 = core::mem::transmute::<[u32; 16], R<1>>(t147);
						} else {
							let t150 = splat64(x33 as usize as u64);
							t144 = i8b008846a4031683(l, lid0, t116, t150, t138);
						}
						let t151 = splat(24u32);
						let t152: R<1> = R([vaddq_u32(t144[0], t151[0])]);
						let t153 = ix_on(t116, t152);
						x59 = ld_u32(x33 as *const u8, t153, 1);
						x60 = 1u32;
						let mut t154 = t116;
						loop {
							let t155 = splat(x60);
							let t156: R<1> = R([vcltq_u32(t155[0], x59[0])]);
							t154 = R([vandq_u32(t154[0], t156[0])]);
							if !any(&t154) { break; }
							let mut t157 = Z1;
							let t158: R<1>;
							let t159 = bits(&t154);
							if t159.count_ones() <= 2 {
								let mut t160 = [0u32; 16];
								let mut t161 = t159;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i096ef74dacac9ace(l, lid0, splat(u32::MAX), x33, x36, x40, x58, x60);
									t160[j] = vgetq_lane_u32::<0>(t162[0]);
								}
								t158 = core::mem::transmute::<[u32; 16], R<1>>(t160);
							} else {
								t158 = i096ef74dacac9ace(l, lid0, t154, x33, x36, x40, x58, x60);
							}
							x61 = t158;
							let t163: R<1> = R([vceqq_u32(x61[0], t12[0])]);
							let t164: R<1> = R([vbicq_u32(t154[0], t163[0])]);
							let mut t165: R<1> = t163;
							if any(&t164) {
								let t166: R<1>;
								let t167 = bits(&t164);
								if t167.count_ones() <= 2 {
									let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
									let mut t169 = [0u32; 16];
									let mut t170 = t167;
									while t170 != 0 {
										let j = t170.trailing_zeros() as usize;
										t170 &= t170 - 1;
										let t171 = ieb757ecdd52abe18(l, lid0, splat(u32::MAX), x33, x36, x40, x58, x60, t168[j]);
										t169[j] = vgetq_lane_u32::<0>(t171[0]);
									}
									t166 = core::mem::transmute::<[u32; 16], R<1>>(t169);
								} else {
									t166 = idb18e8f67e48f0a9(l, lid0, t164, x33, x36, x40, x58, x60, x61);
								}
								let t172: R<1> = R([vmvnq_u32(t166[0])]);
								t165 = R([vbslq_u32(t164[0], t172[0], t165[0])]);
							}
							let t173: R<1> = R([vandq_u32(t154[0], t165[0])]);
							if any(&t173) {
								t157 = R([vorrq_u32(t157[0], t173[0])]);
							}
							let t174: R<1> = R([vbicq_u32(vandq_u32(t154[0], live[0]), t157[0])]);
							if any(&t174) {
								let t175 = splat(1u32);
								let t176: R<1> = R([vsubq_u32(x61[0], t175[0])]);
								let t177 = splat(255u32);
								let t178: R<1> = R([vandq_u32(t176[0], t177[0])]);
								let t179 = splat(5u32);
								let t180: R<1> = R([vaddq_u32(t179[0], t178[0])]);
								let t181 = ix_on(t174, t180);
								let t182 = arg1 as *const u32;
								let mut t183 = Z1;
								let t184 = words1(t181);
								t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
								let t185: R<2>;
								let t186 = bits(&t174);
								if t186.count_ones() <= 2 {
									let t187 = core::mem::transmute::<R<1>, [u32; 16]>(t183);
									let mut t188 = [0u32; 32];
									let mut t189 = t186;
									while t189 != 0 {
										let j = t189.trailing_zeros() as usize;
										t189 &= t189 - 1;
										let t190 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t187[j]);
										let t191: u64 = t190 as usize as u64;
										t188[j] = t191 as u32;
										t188[16 + j] = (t191 >> 32) as u32;
									}
									t185 = core::mem::transmute::<[u32; 32], R<2>>(t188);
								} else {
									t185 = iede743ebd9b24640(l, lid0, t174, t0.as_ptr(), t183);
								}
								x62 = t185;
								let t192 = addrs_w(x62, t174);
								let t193: R<1>;
								let t194 = bits(&t174);
								if t194.count_ones() <= 2 {
									let t195 = core::mem::transmute::<R<2>, [u32; 32]>(x62);
									let mut t196 = [0u32; 16];
									let mut t197 = t194;
									while t197 != 0 {
										let j = t197.trailing_zeros() as usize;
										t197 &= t197 - 1;
										let t198 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t195[16 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8);
										t196[j] = if t198 { u32::MAX } else { 0 };
									}
									t193 = core::mem::transmute::<[u32; 16], R<1>>(t196);
								} else {
									t193 = i4b7806d9e7fd4f05(l, lid0, t174, x62);
								}
								let mut t199 = Z1;
								let t200: R<1> = R([vandq_u32(t174[0], t193[0])]);
								let t201: R<1> = R([vbicq_u32(t174[0], t193[0])]);
								{
									let t202 = x62 + splat64(332u64);
									let t203: [usize; 16] = core::array::from_fn(|j| t192[j].wrapping_add(332u64 as u64 as usize));
									let t204 = ldj_u32(|j| (t203[j] as *const u8) as *const u8);
									t199 = R([vbslq_u32(t200[0], t204[0], t199[0])]);
								}
								{
									t199 = R([vbslq_u32(t201[0], t12[0], t199[0])]);
								}
								x63 = t199;
								x64 = t117;
								let mut t205 = t174;
								loop {
									let t206 = splat(2u32);
									let t207: R<1> = R([vmulq_u32(t206[0], x63[0])]);
									let t208: R<1> = R([vcltq_u32(x64[0], t207[0])]);
									t205 = R([vandq_u32(t205[0], t208[0])]);
									if !any(&t205) { break; }
									let t209 = bits(&t205);
									if t209.count_ones() <= 2 {
										let mut t210 = t209;
										while t210 != 0 {
											let j = t210.trailing_zeros() as usize;
											t210 &= t210 - 1;
											let t211 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
											let mut x63_j: u32 = t211[j];
											let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
											let mut x64_j: u32 = t212[j];
											loop {
												if !(x64_j < 2u32.wrapping_mul(x63_j)) { break; }
												x64_j = x64_j.wrapping_mul(2u32);
											}
											let mut t213 = words1(x64);
											t213[j] = x64_j as u32;
											x64 = regs1(t213);
										}
										break;
									}
									let t214: R<1> = R([vmulq_u32(x64[0], t206[0])]);
									x64 = R([vbslq_u32(t205[0], t214[0], x64[0])]);
								}
								let t215 = x55;
								x55 = R([vsubq_u32(x55[0], t174[0])]);
								let t216: R<1> = R([vaddq_u32(x64[0], x63[0])]);
								let t217: R<1> = R([vmulq_u32(t134[0], t216[0])]);
								let t218: R<1> = R([vaddq_u32(x56[0], t217[0])]);
								x56 = R([vbslq_u32(t174[0], t218[0], x56[0])]);
							}
							let t219: R<1> = R([vandq_u32(t154[0], live[0])]);
							let t220 = x60;
							x60 = x60.wrapping_add(1u32);
						}
						let t221 = x58;
						x58 = x58.wrapping_add(1u32);
					}
					let t222 = splat(8u32);
					let t223: R<1> = R([vcgtq_u32(x55[0], t222[0])]);
					let t224: R<1> = R([vandq_u32(t116[0], t223[0])]);
					if any(&t224) {
						i62f18beddb83bb58(l, lid0, t224, x47, arg5, 5u32);
						live = R([vbicq_u32(live[0], t224[0])]);
					}
					let t225: R<1> = R([vandq_u32(t116[0], live[0])]);
					if any(&t225) {
						let t226 = cat_w(lo(x56), Z1);
						let t227 = ia3080672d13df3c3(l, lid0, t225, arg5, 15u32, t226);
						let t228: R<1> = R([vmvnq_u32(t227[0])]);
						let t229: R<1> = R([vandq_u32(t225[0], t228[0])]);
						{
							live = R([vbicq_u32(live[0], t229[0])]);
						}
						let t230: R<1> = R([vandq_u32(t225[0], live[0])]);
						if any(&t230) {
							let t231: R<2>;
							let t232 = bits(&t230);
							if t232.count_ones() <= 2 {
								let mut t233 = [0u32; 32];
								let mut t234 = t232;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t236: u64 = t235 as usize as u64;
									t233[j] = t236 as u32;
									t233[16 + j] = (t236 >> 32) as u32;
								}
								t231 = core::mem::transmute::<[u32; 32], R<2>>(t233);
							} else {
								let t237 = i3263a9b19f7c8ac8(l, lid0, t230, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t231 = splat64(t237 as usize as u64);
							}
							x65 = t231;
							let t238 = addrs_w(x65, t230);
							x66 = 0u32;
							let mut t239 = t230;
							loop {
								let t240 = splat(x66);
								let t241: R<1> = R([vcltq_u32(t240[0], x54[0])]);
								t239 = R([vandq_u32(t239[0], t241[0])]);
								if !any(&t239) { break; }
								let t242 = x65 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x66)) as u64);
								let t243: [usize; 16] = core::array::from_fn(|j| t238[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x66)) as u64) as u64 as usize));
								sta_u32(t242, t239, t12);
								let t244: R<1> = R([vandq_u32(t239[0], live[0])]);
								let t245 = x66;
								x66 = x66.wrapping_add(1u32);
							}
							let t246 = x65 + splat64(320u64);
							let t247: [usize; 16] = core::array::from_fn(|j| t238[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t246, t230, x54);
							let t248: R<1>;
							let t249 = bits(&t230);
							if t249.count_ones() <= 2 {
								let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
								let mut t251 = [0u32; 16];
								let mut t252 = t249;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t250[j]);
									t251[j] = t253;
								}
								t248 = core::mem::transmute::<[u32; 16], R<1>>(t251);
							} else {
								t248 = i6014be497089977a(l, lid0, t230, x54);
							}
							let t254: R<1> = R([t248[0]]);
							let t255 = x65 + cat_w(t254, Z1);
							sta_u32(t255, t230, x55);
							x67 = t12;
							let t256: R<1>;
							let t257 = bits(&t230);
							if t257.count_ones() <= 2 {
								let t258 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
								let mut t259 = [0u32; 16];
								let mut t260 = t257;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t258[j]);
									t259[j] = t261;
								}
								t256 = core::mem::transmute::<[u32; 16], R<1>>(t259);
							} else {
								t256 = i6014be497089977a(l, lid0, t230, x54);
							}
							let t262: R<1> = R([vaddq_u32(t256[0], t134[0])]);
							x68 = R([vaddq_u32(t262[0], t136[0])]);
							x69 = 0u32;
							't263: loop {
								if !(x69 < x57) { break; }
								let t264: R<1>;
								let t265 = bits(&t230);
								if t265.count_ones() <= 2 {
									let mut t266 = [0u32; 16];
									let mut t267 = t265;
									while t267 != 0 {
										let j = t267.trailing_zeros() as usize;
										t267 &= t267 - 1;
										let t268 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x33, 520u32, x69);
										t266[j] = t268;
									}
									t264 = core::mem::transmute::<[u32; 16], R<1>>(t266);
								} else {
									let t269 = if0fc942ef121545b(l, lid0, t230, x33, 520u32, x69);
									t264 = splat(t269);
								}
								let t270: R<1>;
								let t271 = bits(&t230);
								if t271.count_ones() <= 2 {
									let t272 = core::mem::transmute::<R<1>, [u32; 16]>(t264);
									let mut t273 = [0u32; 16];
									let mut t274 = t271;
									while t274 != 0 {
										let j = t274.trailing_zeros() as usize;
										t274 &= t274 - 1;
										let t275 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x33, t272[j]);
										t273[j] = t275;
									}
									t270 = core::mem::transmute::<[u32; 16], R<1>>(t273);
								} else {
									let t276 = splat64(x33 as usize as u64);
									t270 = i8b008846a4031683(l, lid0, t230, t276, t264);
								}
								let t277 = splat(24u32);
								let t278: R<1> = R([vaddq_u32(t270[0], t277[0])]);
								let t279 = ix_on(t230, t278);
								x70 = ld_u32(x33 as *const u8, t279, 1);
								x71 = 1u32;
								let mut t280 = t230;
								loop {
									let t281 = splat(x71);
									let t282: R<1> = R([vcltq_u32(t281[0], x70[0])]);
									t280 = R([vandq_u32(t280[0], t282[0])]);
									if !any(&t280) { break; }
									let mut t283 = Z1;
									let t284: R<1>;
									let t285 = bits(&t280);
									if t285.count_ones() <= 2 {
										let mut t286 = [0u32; 16];
										let mut t287 = t285;
										while t287 != 0 {
											let j = t287.trailing_zeros() as usize;
											t287 &= t287 - 1;
											let t288 = i096ef74dacac9ace(l, lid0, splat(u32::MAX), x33, x36, x40, x69, x71);
											t286[j] = vgetq_lane_u32::<0>(t288[0]);
										}
										t284 = core::mem::transmute::<[u32; 16], R<1>>(t286);
									} else {
										t284 = i096ef74dacac9ace(l, lid0, t280, x33, x36, x40, x69, x71);
									}
									x72 = t284;
									let t289: R<1> = R([vceqq_u32(x72[0], t12[0])]);
									let t290: R<1> = R([vbicq_u32(t280[0], t289[0])]);
									let mut t291: R<1> = t289;
									if any(&t290) {
										let t292: R<1>;
										let t293 = bits(&t290);
										if t293.count_ones() <= 2 {
											let t294 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
											let mut t295 = [0u32; 16];
											let mut t296 = t293;
											while t296 != 0 {
												let j = t296.trailing_zeros() as usize;
												t296 &= t296 - 1;
												let t297 = ieb757ecdd52abe18(l, lid0, splat(u32::MAX), x33, x36, x40, x69, x71, t294[j]);
												t295[j] = vgetq_lane_u32::<0>(t297[0]);
											}
											t292 = core::mem::transmute::<[u32; 16], R<1>>(t295);
										} else {
											t292 = idb18e8f67e48f0a9(l, lid0, t290, x33, x36, x40, x69, x71, x72);
										}
										let t298: R<1> = R([vmvnq_u32(t292[0])]);
										t291 = R([vbslq_u32(t290[0], t298[0], t291[0])]);
									}
									let t299: R<1> = R([vandq_u32(t280[0], t291[0])]);
									if any(&t299) {
										t283 = R([vorrq_u32(t283[0], t299[0])]);
									}
									let t300: R<1> = R([vbicq_u32(vandq_u32(t280[0], live[0]), t283[0])]);
									if any(&t300) {
										let t301 = splat(1u32);
										let t302: R<1> = R([vsubq_u32(x72[0], t301[0])]);
										let t303 = splat(255u32);
										x73 = R([vandq_u32(t302[0], t303[0])]);
										let t304: R<1>;
										let t305 = bits(&t300);
										if t305.count_ones() <= 2 {
											let t306 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
											let mut t307 = [0u32; 16];
											let mut t308 = t305;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t306[j]);
												t307[j] = t309;
											}
											t304 = core::mem::transmute::<[u32; 16], R<1>>(t307);
										} else {
											t304 = i6014be497089977a(l, lid0, t300, x54);
										}
										let t310: R<1> = R([vaddq_u32(t304[0], t134[0])]);
										let t311 = splat(20u32);
										let t312: R<1> = R([vmulq_u32(t311[0], x67[0])]);
										x74 = R([vaddq_u32(t310[0], t312[0])]);
										let t313 = splat(5u32);
										let t314: R<1> = R([vaddq_u32(t313[0], x73[0])]);
										let t315 = ix_on(t300, t314);
										let t316 = arg1 as *const u32;
										let mut t317 = Z1;
										let t318 = words1(t315);
										t317 = ldj_u32(|j| t316.add(t318[j] as usize) as *const u8);
										let t319: R<2>;
										let t320 = bits(&t300);
										if t320.count_ones() <= 2 {
											let t321 = core::mem::transmute::<R<1>, [u32; 16]>(t317);
											let mut t322 = [0u32; 32];
											let mut t323 = t320;
											while t323 != 0 {
												let j = t323.trailing_zeros() as usize;
												t323 &= t323 - 1;
												let t324 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t321[j]);
												let t325: u64 = t324 as usize as u64;
												t322[j] = t325 as u32;
												t322[16 + j] = (t325 >> 32) as u32;
											}
											t319 = core::mem::transmute::<[u32; 32], R<2>>(t322);
										} else {
											t319 = iede743ebd9b24640(l, lid0, t300, t0.as_ptr(), t317);
										}
										x75 = t319;
										let t326 = addrs_w(x75, t300);
										let t327: R<1>;
										let t328 = bits(&t300);
										if t328.count_ones() <= 2 {
											let t329 = core::mem::transmute::<R<2>, [u32; 32]>(x75);
											let mut t330 = [0u32; 16];
											let mut t331 = t328;
											while t331 != 0 {
												let j = t331.trailing_zeros() as usize;
												t331 &= t331 - 1;
												let t332 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t329[16 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8);
												t330[j] = if t332 { u32::MAX } else { 0 };
											}
											t327 = core::mem::transmute::<[u32; 16], R<1>>(t330);
										} else {
											t327 = i4b7806d9e7fd4f05(l, lid0, t300, x75);
										}
										let mut t333 = Z1;
										let t334: R<1> = R([vandq_u32(t300[0], t327[0])]);
										let t335: R<1> = R([vbicq_u32(t300[0], t327[0])]);
										{
											let t336 = x75 + splat64(332u64);
											let t337: [usize; 16] = core::array::from_fn(|j| t326[j].wrapping_add(332u64 as u64 as usize));
											let t338 = ldj_u32(|j| (t337[j] as *const u8) as *const u8);
											t333 = R([vbslq_u32(t334[0], t338[0], t333[0])]);
										}
										{
											t333 = R([vbslq_u32(t335[0], t12[0], t333[0])]);
										}
										x76 = t333;
										x77 = t117;
										let mut t339 = t300;
										loop {
											let t340 = splat(2u32);
											let t341: R<1> = R([vmulq_u32(t340[0], x76[0])]);
											let t342: R<1> = R([vcltq_u32(x77[0], t341[0])]);
											t339 = R([vandq_u32(t339[0], t342[0])]);
											if !any(&t339) { break; }
											let t343 = bits(&t339);
											if t343.count_ones() <= 2 {
												let mut t344 = t343;
												while t344 != 0 {
													let j = t344.trailing_zeros() as usize;
													t344 &= t344 - 1;
													let t345 = core::mem::transmute::<R<1>, [u32; 16]>(x76);
													let mut x76_j: u32 = t345[j];
													let t346 = core::mem::transmute::<R<1>, [u32; 16]>(x77);
													let mut x77_j: u32 = t346[j];
													loop {
														if !(x77_j < 2u32.wrapping_mul(x76_j)) { break; }
														x77_j = x77_j.wrapping_mul(2u32);
													}
													let mut t347 = words1(x77);
													t347[j] = x77_j as u32;
													x77 = regs1(t347);
												}
												break;
											}
											let t348: R<1> = R([vmulq_u32(x77[0], t340[0])]);
											x77 = R([vbslq_u32(t339[0], t348[0], x77[0])]);
										}
										let t349: R<1> = R([vaddq_u32(x74[0], t12[0])]);
										let t350: R<1> = R([t349[0]]);
										let t351 = x65 + cat_w(t350, Z1);
										sta_u32(t351, t300, x73);
										let t352: R<1> = R([vsubq_u32(x72[0], t301[0])]);
										let t353: R<1> = R([vshlq_u32(t352[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t354: R<1> = R([vaddq_u32(x74[0], t134[0])]);
										let t355: R<1> = R([t354[0]]);
										let t356 = x65 + cat_w(t355, Z1);
										sta_u32(t356, t300, t353);
										let t357: R<1> = R([vaddq_u32(x74[0], t222[0])]);
										let t358: R<1> = R([t357[0]]);
										let t359 = x65 + cat_w(t358, Z1);
										sta_u32(t359, t300, x77);
										let t360 = splat(12u32);
										let t361: R<1> = R([vaddq_u32(x74[0], t360[0])]);
										let t362: R<1> = R([t361[0]]);
										let t363 = x65 + cat_w(t362, Z1);
										sta_u32(t363, t300, x68);
										let t364: R<1> = R([vmulq_u32(t134[0], x77[0])]);
										let t365: R<1> = R([vaddq_u32(x68[0], t364[0])]);
										let t366: R<1> = R([vaddq_u32(x74[0], t117[0])]);
										let t367: R<1> = R([t366[0]]);
										let t368 = x65 + cat_w(t367, Z1);
										sta_u32(t368, t300, t365);
										x78 = 0u32;
										let mut t369 = t300;
										loop {
											let t370 = splat(x78);
											let t371: R<1> = R([vcltq_u32(t370[0], x77[0])]);
											t369 = R([vandq_u32(t369[0], t371[0])]);
											if !any(&t369) { break; }
											let t372 = splat(4u32.wrapping_mul(x78));
											let t373: R<1> = R([vaddq_u32(x68[0], t372[0])]);
											let t374: R<1> = R([t373[0]]);
											let t375 = x65 + cat_w(t374, Z1);
											sta_u32(t375, t369, t12);
											let t376: R<1> = R([vandq_u32(t369[0], live[0])]);
											let t377 = x78;
											x78 = x78.wrapping_add(1u32);
										}
										let t378: R<1> = R([vaddq_u32(x77[0], x76[0])]);
										let t379: R<1> = R([vmulq_u32(t134[0], t378[0])]);
										let t380: R<1> = R([vaddq_u32(x68[0], t379[0])]);
										x68 = R([vbslq_u32(t300[0], t380[0], x68[0])]);
										let t381 = x67;
										x67 = R([vsubq_u32(x67[0], t300[0])]);
									}
									let t382: R<1> = R([vandq_u32(t280[0], live[0])]);
									let t383 = x71;
									x71 = x71.wrapping_add(1u32);
								}
								let t384 = x69;
								x69 = x69.wrapping_add(1u32);
							}
							let t385 = bits(&t230);
							if t385 != 0 {
							    let j = 31 - t385.leading_zeros() as usize;
							    (x47.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x54)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x79 = 0u32;
				let mut t386 = live;
				loop {
					let t387 = splat(if x79 < 8u32 { u32::MAX } else { 0 });
					t386 = R([vandq_u32(t386[0], t387[0])]);
					if !any(&t386) { break; }
					let mut t388 = Z1;
					x80 = t12;
					x81 = 0u32;
					loop {
						if !(x81 < x41) { break; }
						x82 = i663808a723efaf04(l, lid0, t386, t0.as_ptr(), x33, x34, x35, x36, t15.as_ptr(), x37, x38, x81, x39, x40);
						let t389 = splat(4294967295u32);
						let t390: R<1> = R([vcneq_u32(x82[0], t389[0])]);
						let t391: R<1> = R([vandq_u32(t386[0], t390[0])]);
						let mut t392: R<1> = t390;
						if any(&t391) {
							let t393: R<1>;
							let t394 = bits(&t391);
							if t394.count_ones() <= 2 {
								let mut t395 = [0u32; 16];
								let mut t396 = t394;
								while t396 != 0 {
									let j = t396.trailing_zeros() as usize;
									t396 &= t396 - 1;
									let t397 = i78cacfbb2dfc687f(l, lid0, splat(u32::MAX), x33, x36, x37, x81, x39);
									t395[j] = vgetq_lane_u32::<0>(t397[0]);
								}
								t393 = core::mem::transmute::<[u32; 16], R<1>>(t395);
							} else {
								t393 = i78cacfbb2dfc687f(l, lid0, t391, x33, x36, x37, x81, x39);
							}
							let t398 = splat(x79);
							let t399: R<1> = R([vceqq_u32(t393[0], t398[0])]);
							t392 = R([vbslq_u32(t391[0], t399[0], t392[0])]);
						}
						let t400: R<1> = R([vandq_u32(t386[0], t392[0])]);
						if any(&t400) {
							let t401: R<1>;
							let t402 = bits(&t400);
							if t402.count_ones() <= 2 {
								let t403 = core::mem::transmute::<R<1>, [u32; 16]>(x82);
								let mut t404 = [0u32; 16];
								let mut t405 = t402;
								while t405 != 0 {
									let j = t405.trailing_zeros() as usize;
									t405 &= t405 - 1;
									let t406 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t403[j]);
									t404[j] = t406;
								}
								t401 = core::mem::transmute::<[u32; 16], R<1>>(t404);
							} else {
								t401 = i13a2fef9f00fbee4(l, lid0, t400, x38, x82);
							}
							let t407: R<1> = R([vaddq_u32(x80[0], t401[0])]);
							x80 = R([vbslq_u32(t400[0], t407[0], x80[0])]);
						}
						let t408 = x81;
						x81 = x81.wrapping_add(1u32);
					}
					let t409: R<1> = R([vceqq_u32(x80[0], t12[0])]);
					let t410: R<1> = R([vandq_u32(t386[0], t409[0])]);
					if any(&t410) {
						t388 = R([vorrq_u32(t388[0], t410[0])]);
					}
					let t411: R<1> = R([vbicq_u32(vandq_u32(t386[0], live[0]), t388[0])]);
					if any(&t411) {
						let t412: R<2>;
						let t413 = bits(&t411);
						if t413.count_ones() <= 2 {
							let mut t414 = [0u32; 32];
							let mut t415 = t413;
							while t415 != 0 {
								let j = t415.trailing_zeros() as usize;
								t415 &= t415 - 1;
								let t416: u32 = (arg1.wrapping_add((5u32.wrapping_add(x79) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t417 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t416);
								let t418: u64 = t417 as usize as u64;
								t414[j] = t418 as u32;
								t414[16 + j] = (t418 >> 32) as u32;
							}
							t412 = core::mem::transmute::<[u32; 32], R<2>>(t414);
						} else {
							let t419: u32 = (arg1.wrapping_add((5u32.wrapping_add(x79) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t420 = i3263a9b19f7c8ac8(l, lid0, t411, t0.as_ptr(), t419);
							t412 = splat64(t420 as usize as u64);
						}
						x83 = i315b9df1566aeb43(l, lid0, t411, t412, x80);
						let t421 = splat(4294967295u32);
						let t422: R<1> = R([vceqq_u32(x83[0], t421[0])]);
						let mut t423 = Z1;
						let t424: R<1> = R([vandq_u32(t411[0], t422[0])]);
						let t425: R<1> = R([vbicq_u32(t411[0], t422[0])]);
						{
							let t426 = splat(268435455u32);
							t423 = R([vbslq_u32(t424[0], t426[0], t423[0])]);
						}
						{
							t423 = R([vbslq_u32(t425[0], x83[0], t423[0])]);
						}
						x84 = t423;
						x85 = 0u32;
						let mut t427 = t411;
						loop {
							let t428 = splat(if x85 < x41 { u32::MAX } else { 0 });
							t427 = R([vandq_u32(t427[0], t428[0])]);
							if !any(&t427) { break; }
							let mut t429 = Z1;
							x86 = i663808a723efaf04(l, lid0, t427, t0.as_ptr(), x33, x34, x35, x36, t15.as_ptr(), x37, x38, x85, x39, x40);
							let t430: R<1> = R([vceqq_u32(x86[0], t421[0])]);
							let t431: R<1> = R([vbicq_u32(t427[0], t430[0])]);
							let mut t432: R<1> = t430;
							if any(&t431) {
								let t433: R<1>;
								let t434 = bits(&t431);
								if t434.count_ones() <= 2 {
									let mut t435 = [0u32; 16];
									let mut t436 = t434;
									while t436 != 0 {
										let j = t436.trailing_zeros() as usize;
										t436 &= t436 - 1;
										let t437 = i78cacfbb2dfc687f(l, lid0, splat(u32::MAX), x33, x36, x37, x85, x39);
										t435[j] = vgetq_lane_u32::<0>(t437[0]);
									}
									t433 = core::mem::transmute::<[u32; 16], R<1>>(t435);
								} else {
									t433 = i78cacfbb2dfc687f(l, lid0, t431, x33, x36, x37, x85, x39);
								}
								let t438 = splat(x79);
								let t439: R<1> = R([vcneq_u32(t433[0], t438[0])]);
								t432 = R([vbslq_u32(t431[0], t439[0], t432[0])]);
							}
							let t440: R<1> = R([vbicq_u32(t427[0], t432[0])]);
							let mut t441: R<1> = t432;
							if any(&t440) {
								let t442: R<1>;
								let t443 = bits(&t440);
								if t443.count_ones() <= 2 {
									let t444 = core::mem::transmute::<R<1>, [u32; 16]>(x86);
									let mut t445 = [0u32; 16];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t444[j]);
										t445[j] = t447;
									}
									t442 = core::mem::transmute::<[u32; 16], R<1>>(t445);
								} else {
									t442 = i13a2fef9f00fbee4(l, lid0, t440, x38, x86);
								}
								let t448: R<1> = R([vceqq_u32(t442[0], t12[0])]);
								t441 = R([vbslq_u32(t440[0], t448[0], t441[0])]);
							}
							let t449: R<1> = R([vandq_u32(t427[0], t441[0])]);
							if any(&t449) {
								t429 = R([vorrq_u32(t429[0], t449[0])]);
							}
							let t450: R<1> = R([vbicq_u32(vandq_u32(t427[0], live[0]), t429[0])]);
							if any(&t450) {
								let t451 = splat(4u32);
								let t452: R<1> = R([vmulq_u32(t451[0], x86[0])]);
								let t453 = splat(3u32);
								let t454: R<1> = R([vaddq_u32(t452[0], t453[0])]);
								let t455: R<1> = R([vmulq_u32(t451[0], t454[0])]);
								let t456 = splat(384u32);
								let t457: R<1> = R([vaddq_u32(t456[0], t455[0])]);
								let t458 = words1(t457);
								stj_u32(t450, x84, |j| (x38 as *mut u8).add(t458[j] as usize * 1));
								let t459 = splat(268435455u32);
								let t460: R<1> = R([vcneq_u32(x84[0], t459[0])]);
								let t461: R<1> = R([vandq_u32(t450[0], t460[0])]);
								if any(&t461) {
									let t462: R<1>;
									let t463 = bits(&t461);
									if t463.count_ones() <= 2 {
										let t464 = core::mem::transmute::<R<1>, [u32; 16]>(x86);
										let mut t465 = [0u32; 16];
										let mut t466 = t463;
										while t466 != 0 {
											let j = t466.trailing_zeros() as usize;
											t466 &= t466 - 1;
											let t467 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t464[j]);
											t465[j] = t467;
										}
										t462 = core::mem::transmute::<[u32; 16], R<1>>(t465);
									} else {
										t462 = i13a2fef9f00fbee4(l, lid0, t461, x38, x86);
									}
									let t468: R<1> = R([vaddq_u32(x84[0], t462[0])]);
									x84 = R([vbslq_u32(t461[0], t468[0], x84[0])]);
									let t469: R<1>;
									let t470 = bits(&t461);
									if t470.count_ones() <= 2 {
										let t471 = core::mem::transmute::<R<1>, [u32; 16]>(x86);
										let mut t472 = [0u32; 16];
										let mut t473 = t470;
										while t473 != 0 {
											let j = t473.trailing_zeros() as usize;
											t473 &= t473 - 1;
											let t474 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t471[j]);
											t472[j] = t474;
										}
										t469 = core::mem::transmute::<[u32; 16], R<1>>(t472);
									} else {
										t469 = i13a2fef9f00fbee4(l, lid0, t461, x38, x86);
									}
									let t475: R<1> = R([t469[0]]);
									let t476 = x44 + cat_w(t475, Z1);
									x44 = R(core::array::from_fn(|r| vbslq_u32(t461[0], t476[r], x44[r])));
								}
							}
							let t477: R<1> = R([vandq_u32(t427[0], live[0])]);
							let t478 = x85;
							x85 = x85.wrapping_add(1u32);
						}
					}
					let t479: R<1> = R([vandq_u32(t386[0], live[0])]);
					let t480 = x79;
					x79 = x79.wrapping_add(1u32);
				}
				x87 = 0u32;
				let mut t481 = live;
				loop {
					let t482 = splat(if x87 < x41 { u32::MAX } else { 0 });
					t481 = R([vandq_u32(t481[0], t482[0])]);
					if !any(&t481) { break; }
					let mut t483 = Z1;
					let t484: R<1>;
					let t485 = bits(&t481);
					if t485.count_ones() <= 2 {
						let mut t486 = [0u32; 16];
						let mut t487 = t485;
						while t487 != 0 {
							let j = t487.trailing_zeros() as usize;
							t487 &= t487 - 1;
							let t488 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x33, x36, x37, x87, x39, x40);
							t486[j] = vgetq_lane_u32::<0>(t488[0]);
						}
						t484 = core::mem::transmute::<[u32; 16], R<1>>(t486);
					} else {
						t484 = i5e0933b11dac0683(l, lid0, t481, x33, x36, x37, x87, x39, x40);
					}
					let t489 = splat(4294967295u32);
					let t490: R<1> = R([vceqq_u32(t484[0], t489[0])]);
					let t491: R<1> = R([vbicq_u32(t481[0], t490[0])]);
					let mut t492: R<1> = t490;
					if any(&t491) {
						let t493: R<1>;
						let t494 = bits(&t491);
						if t494.count_ones() <= 2 {
							let mut t495 = [0u32; 16];
							let mut t496 = t494;
							while t496 != 0 {
								let j = t496.trailing_zeros() as usize;
								t496 &= t496 - 1;
								let t497 = i2ca9c3b6b7cd0d51(l, lid0, splat(u32::MAX), x33, x36, x37, x87, x39);
								t495[j] = vgetq_lane_u32::<0>(t497[0]);
							}
							t493 = core::mem::transmute::<[u32; 16], R<1>>(t495);
						} else {
							t493 = i2ca9c3b6b7cd0d51(l, lid0, t491, x33, x36, x37, x87, x39);
						}
						let t498: R<1> = R([vmvnq_u32(t493[0])]);
						t492 = R([vbslq_u32(t491[0], t498[0], t492[0])]);
					}
					let t499: R<1> = R([vandq_u32(t481[0], t492[0])]);
					if any(&t499) {
						t483 = R([vorrq_u32(t483[0], t499[0])]);
					}
					let t500: R<1> = R([vbicq_u32(vandq_u32(t481[0], live[0]), t483[0])]);
					if any(&t500) {
						let t501 = splat(1610612736u32);
						let t502: R<1> = R([vorrq_u32(t501[0], x46[0])]);
						let t503: R<1>;
						let t504 = bits(&t500);
						if t504.count_ones() <= 2 {
							let mut t505 = [0u32; 16];
							let mut t506 = t504;
							while t506 != 0 {
								let j = t506.trailing_zeros() as usize;
								t506 &= t506 - 1;
								let t507 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x37, x87, 3u32);
								t505[j] = t507;
							}
							t503 = core::mem::transmute::<[u32; 16], R<1>>(t505);
						} else {
							let t508 = ida1ddee9d697f8f3(l, lid0, t500, x37, x87, 3u32);
							t503 = splat(t508);
						}
						let t509 = words1(t503);
						stj_u32(t500, t502, |j| (x37 as *mut u8).add(t509[j] as usize * 1));
						let t510 = x46;
						x46 = R([vsubq_u32(x46[0], t500[0])]);
					}
					let t511: R<1> = R([vandq_u32(t481[0], live[0])]);
					let t512 = x87;
					x87 = x87.wrapping_add(1u32);
				}
				let t513 = bits(&live);
				if t513 != 0 {
				    let j = 31 - t513.leading_zeros() as usize;
				    (x47.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x46)[j]);
				}
				x88 = 0u32;
				let mut t514 = live;
				loop {
					let t515 = splat(if x88 < 8u32 { u32::MAX } else { 0 });
					t514 = R([vandq_u32(t514[0], t515[0])]);
					if !any(&t514) { break; }
					let mut t516 = Z1;
					x89 = t12;
					x90 = 0u32;
					loop {
						if !(x90 < x41) { break; }
						let t517: R<1>;
						let t518 = bits(&t514);
						if t518.count_ones() <= 2 {
							let mut t519 = [0u32; 16];
							let mut t520 = t518;
							while t520 != 0 {
								let j = t520.trailing_zeros() as usize;
								t520 &= t520 - 1;
								let t521 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x33, x36, x37, x90, x39, x40);
								t519[j] = vgetq_lane_u32::<0>(t521[0]);
							}
							t517 = core::mem::transmute::<[u32; 16], R<1>>(t519);
						} else {
							t517 = i5e0933b11dac0683(l, lid0, t514, x33, x36, x37, x90, x39, x40);
						}
						let t522 = splat(x88);
						let t523: R<1> = R([vceqq_u32(t517[0], t522[0])]);
						let t524: R<1> = R([vandq_u32(t514[0], t523[0])]);
						let mut t525: R<1> = t523;
						if any(&t524) {
							let t526: R<1>;
							let t527 = bits(&t524);
							if t527.count_ones() <= 2 {
								let mut t528 = [0u32; 16];
								let mut t529 = t527;
								while t529 != 0 {
									let j = t529.trailing_zeros() as usize;
									t529 &= t529 - 1;
									let t530 = i2ca9c3b6b7cd0d51(l, lid0, splat(u32::MAX), x33, x36, x37, x90, x39);
									t528[j] = vgetq_lane_u32::<0>(t530[0]);
								}
								t526 = core::mem::transmute::<[u32; 16], R<1>>(t528);
							} else {
								t526 = i2ca9c3b6b7cd0d51(l, lid0, t524, x33, x36, x37, x90, x39);
							}
							let t531: R<1> = R([vmvnq_u32(t526[0])]);
							t525 = R([vbslq_u32(t524[0], t531[0], t525[0])]);
						}
						let t532: R<1> = R([vandq_u32(t514[0], t525[0])]);
						{
							let t533 = x89;
							x89 = R([vsubq_u32(x89[0], t532[0])]);
						}
						let t534 = x90;
						x90 = x90.wrapping_add(1u32);
					}
					let t535: R<1> = R([vceqq_u32(x89[0], t12[0])]);
					let t536: R<1> = R([vandq_u32(t514[0], t535[0])]);
					if any(&t536) {
						t516 = R([vorrq_u32(t516[0], t536[0])]);
					}
					let t537: R<1> = R([vbicq_u32(vandq_u32(t514[0], live[0]), t516[0])]);
					if any(&t537) {
						let t538: R<2>;
						let t539 = bits(&t537);
						if t539.count_ones() <= 2 {
							let mut t540 = [0u32; 32];
							let mut t541 = t539;
							while t541 != 0 {
								let j = t541.trailing_zeros() as usize;
								t541 &= t541 - 1;
								let t542: u32 = (arg1.wrapping_add((5u32.wrapping_add(x88) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t543 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t542);
								let t544: u64 = t543 as usize as u64;
								t540[j] = t544 as u32;
								t540[16 + j] = (t544 >> 32) as u32;
							}
							t538 = core::mem::transmute::<[u32; 32], R<2>>(t540);
						} else {
							let t545: u32 = (arg1.wrapping_add((5u32.wrapping_add(x88) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t546 = i3263a9b19f7c8ac8(l, lid0, t537, t0.as_ptr(), t545);
							t538 = splat64(t546 as usize as u64);
						}
						x91 = i315b9df1566aeb43(l, lid0, t537, t538, x89);
						let t547 = splat(4294967295u32);
						let t548: R<1> = R([vceqq_u32(x91[0], t547[0])]);
						let mut t549 = Z1;
						let t550: R<1> = R([vandq_u32(t537[0], t548[0])]);
						let t551: R<1> = R([vbicq_u32(t537[0], t548[0])]);
						{
							let t552 = splat(268435455u32);
							t549 = R([vbslq_u32(t550[0], t552[0], t549[0])]);
						}
						{
							t549 = R([vbslq_u32(t551[0], x91[0], t549[0])]);
						}
						x92 = t549;
						x93 = 0u32;
						let mut t553 = t537;
						loop {
							let t554 = splat(if x93 < x41 { u32::MAX } else { 0 });
							t553 = R([vandq_u32(t553[0], t554[0])]);
							if !any(&t553) { break; }
							let mut t555 = Z1;
							let t556: R<1>;
							let t557 = bits(&t553);
							if t557.count_ones() <= 2 {
								let mut t558 = [0u32; 16];
								let mut t559 = t557;
								while t559 != 0 {
									let j = t559.trailing_zeros() as usize;
									t559 &= t559 - 1;
									let t560 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x33, x36, x37, x93, x39, x40);
									t558[j] = vgetq_lane_u32::<0>(t560[0]);
								}
								t556 = core::mem::transmute::<[u32; 16], R<1>>(t558);
							} else {
								t556 = i5e0933b11dac0683(l, lid0, t553, x33, x36, x37, x93, x39, x40);
							}
							let t561 = splat(x88);
							let t562: R<1> = R([vcneq_u32(t556[0], t561[0])]);
							let t563: R<1> = R([vbicq_u32(t553[0], t562[0])]);
							let mut t564: R<1> = t562;
							if any(&t563) {
								let t565: R<1>;
								let t566 = bits(&t563);
								if t566.count_ones() <= 2 {
									let mut t567 = [0u32; 16];
									let mut t568 = t566;
									while t568 != 0 {
										let j = t568.trailing_zeros() as usize;
										t568 &= t568 - 1;
										let t569 = i2ca9c3b6b7cd0d51(l, lid0, splat(u32::MAX), x33, x36, x37, x93, x39);
										t567[j] = vgetq_lane_u32::<0>(t569[0]);
									}
									t565 = core::mem::transmute::<[u32; 16], R<1>>(t567);
								} else {
									t565 = i2ca9c3b6b7cd0d51(l, lid0, t563, x33, x36, x37, x93, x39);
								}
								t564 = R([vbslq_u32(t563[0], t565[0], t564[0])]);
							}
							let t570: R<1> = R([vandq_u32(t553[0], t564[0])]);
							if any(&t570) {
								t555 = R([vorrq_u32(t555[0], t570[0])]);
							}
							let t571: R<1> = R([vbicq_u32(vandq_u32(t553[0], live[0]), t555[0])]);
							if any(&t571) {
								let t572 = splat(1610612736u32);
								let t573: R<1> = R([vorrq_u32(t572[0], x92[0])]);
								let t574: R<1>;
								let t575 = bits(&t571);
								if t575.count_ones() <= 2 {
									let mut t576 = [0u32; 16];
									let mut t577 = t575;
									while t577 != 0 {
										let j = t577.trailing_zeros() as usize;
										t577 &= t577 - 1;
										let t578 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x37, x93, 3u32);
										t576[j] = t578;
									}
									t574 = core::mem::transmute::<[u32; 16], R<1>>(t576);
								} else {
									let t579 = ida1ddee9d697f8f3(l, lid0, t571, x37, x93, 3u32);
									t574 = splat(t579);
								}
								let t580 = words1(t574);
								stj_u32(t571, t573, |j| (x37 as *mut u8).add(t580[j] as usize * 1));
								let t581 = splat(268435455u32);
								let t582: R<1> = R([vcneq_u32(x92[0], t581[0])]);
								let t583: R<1> = R([vandq_u32(t571[0], t582[0])]);
								{
									let t584 = x92;
									x92 = R([vsubq_u32(x92[0], t583[0])]);
									let t585 = x44 + splat64(1u64);
									let t586 = x44;
									x44 = R(core::array::from_fn(|r| vbslq_u32(t583[0], t585[r], x44[r])));
								}
							}
							let t587: R<1> = R([vandq_u32(t553[0], live[0])]);
							let t588 = x93;
							x93 = x93.wrapping_add(1u32);
						}
					}
					let t589: R<1> = R([vandq_u32(t514[0], live[0])]);
					let t590 = x88;
					x88 = x88.wrapping_add(1u32);
				}
				let t591 = splat64((x47.wrapping_add(344usize) as *const u64).read_unaligned()) + x44;
				let t592 = core::mem::transmute::<R<2>, [u32; 32]>(t591);
				let t593 = bits(&live);
				if t593 != 0 { let j = 31 - t593.leading_zeros() as usize; (x47.wrapping_add(344usize) as *mut u64).write_unaligned((t592[16 + j] as u64) << 32 | t592[j] as u64); }
			}
		}
	}
}

/// `ukl_tg_agree`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b52d316c7b8e66f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, shared: *const u8) -> u32 {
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
		    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x0)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x3 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i20df2760bcb5ce2d(l, lid0, live);
	res = x3;
	return res;
}

/// `col_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b87902b078cd66c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `k0_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6be0f6d0390ecd79(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>) -> [[u8; 168]; 16] {
	let mut live = k;
	let mut res: [[u8; 168]; 16] = [[0u8; 168]; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<1> = R([t8[0]]);
	let t10 = iede743ebd9b24640(l, lid0, live, x0, t9);
	let t11: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(t11[0], t12[0])]);
	let t14: R<1> = R([vmulq_u32(t0[0], t13[0])]);
	let t15: R<1> = R([vaddq_u32(t5[0], t14[0])]);
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x1 as *const u8, t16, 1);
	let t18: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t19 = splat(2u32);
	let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vmulq_u32(t0[0], t20[0])]);
	let t22: R<1> = R([vaddq_u32(t5[0], t21[0])]);
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x1 as *const u8, t23, 1);
	let t25: R<1> = R([t24[0]]);
	let t26 = iede743ebd9b24640(l, lid0, live, x0, t25);
	let t27: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t28 = splat(6u32);
	let t29: R<1> = R([vaddq_u32(t27[0], t28[0])]);
	let t30: R<1> = R([vmulq_u32(t0[0], t29[0])]);
	let t31: R<1> = R([vaddq_u32(t5[0], t30[0])]);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x1 as *const u8, t32, 1);
	let t34: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t35 = splat(7u32);
	let t36: R<1> = R([vaddq_u32(t34[0], t35[0])]);
	let t37: R<1> = R([vmulq_u32(t0[0], t36[0])]);
	let t38: R<1> = R([vaddq_u32(t5[0], t37[0])]);
	let t39 = ix_on(live, t38);
	let t40 = ld_u64(x1 as *const u8, t39, 1);
	let t41: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t42 = splat(3u32);
	let t43: R<1> = R([vaddq_u32(t41[0], t42[0])]);
	let t44: R<1> = R([vmulq_u32(t0[0], t43[0])]);
	let t45: R<1> = R([vaddq_u32(t5[0], t44[0])]);
	let t46 = ix_on(live, t45);
	let t47 = ld_u64(x1 as *const u8, t46, 1);
	let t48: R<1> = R([t47[0]]);
	let t49 = iede743ebd9b24640(l, lid0, live, x0, t48);
	let t50 = i5a92ac0e598f0e66(l, lid0, live, t10, t17, t26, t33, t40, t49, x2);
	for j in 0..16 { { res[j] = (((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `wave_gate_gate_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c39665b4d90697f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = id51a00574eee7703(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = id51a00574eee7703(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `consolidate_ranges_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c6a65b270ea2856(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i15cdefbe8d10e4c6(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i15cdefbe8d10e4c6(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `wave_gate_lowest_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c858212c5ec8aab(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(16 * r))));
		} else {
			let mut t14 = Z1;
			if ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				let t16 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x33 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19 = splat(1u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t21) {
				let t23 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t22 = R(core::array::from_fn(|r| vld1q_u32((t23 as *const u32).add(16 * r))));
			} else {
				let mut t24 = Z1;
				if ((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t21) {
					let t25 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t26 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t24 = ldj_u32(|j| t25.add(j * t26) as *const u8);
				} else {
					let t27: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t28 = ix_on(t21, t27);
					t24 = ld_u32(x33 as *const u8, t28, 1);
				}
				t22 = t24;
			}
			let t29 = splat(4294967295u32);
			let t30: R<1> = R([vsubq_u32(t29[0], t22[0])]);
			let t31 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t21)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x33.wrapping_add(372usize) as usize), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t30)))));
		}
	}
}

/// `part_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c86c6ff5c793c7f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> [[u8; 24]; 16] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = t2 + cat_w(t8, Z1);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(t13[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = t11 + cat_w(t18, Z1);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24: R<1> = R([vmulq_u32(t5[0], x2_0[0])]);
	let t25: R<1> = R([vaddq_u32(t23[0], t24[0])]);
	let t26: R<1> = R([t25[0]]);
	let t27 = t21 + cat_w(t26, Z1);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32: R<1> = R([vmulq_u32(t5[0], x2_4[0])]);
	let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
	let t34: R<1> = R([t33[0]]);
	let t35 = t29 + cat_w(t34, Z1);
	let t36 = lda_u32(t35, live);
	x2_12 = R([vsubq_u32(t36[0], x2_8[0])]);
	let t37: R<1> = R([vsubq_u32(x2_4[0], x2_0[0])]);
	x2_16 = R([vsubq_u32(t37[0], x2_12[0])]);
	x2_20 = R([vsubq_u32(x2_0[0], x2_8[0])]);
	let mut t38 = [[0u8; 24]; 16];
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x2_0);
	let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x2_4);
	let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2_16);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x2_20);
	for j in 0..16 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..16 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `fr_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8e98bfafafbb28(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `fx_capped`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c98676ea913e5a0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 256);
	let t3 = splat(4u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 256);
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	res = R([vandq_u32(t4[0], t8[0])]);
	return res;
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd760f636978dbc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `span_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd9c82ced3f1e84(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cedbc39518f6ed9(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 168] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = i04f0ed898ef29e43(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `probe_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cf357adfb835b57(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(280usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `clif_f17_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cfb7edb1c06b828(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ic6a2901441011803(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat64(x0 as usize as u64);
	let t2 = splat64(x1 as usize as u64);
	let t3 = splat64(x2 as usize as u64);
	let t4 = splat(x3);
	res = i93106c2f3c4efde2(l, lid0, live, t1, t2, t3, t4, t0);
	return res;
}

/// `wave_retract_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d14c53e6f06b941(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x42: bool = false;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x49: u32 = 0;
	let [mut x47, mut x48] = [Z1; 2];
	let mut x43 = Z2;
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
		x37 = i95883d5f5c3defea(l, lid0, live, x34);
		if ((x36) == (4u32)) {
			let mut t12: bool = (x34.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t12 {
				t12 = (x34.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t12 {
				return;
			}
			x38 = (x34.wrapping_add(364usize) as *const u32).read_unaligned();
			x39 = (x34.wrapping_add(368usize) as *const u32).read_unaligned();
			x40 = 0u32;
			loop {
				if !(x40 < x37) { break; }
				x41 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x42 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				let mut t13: bool = x38 == 1u32;
				if t13 {
					t13 = x41 == 1u32;
				}
				let mut t14: bool = t13;
				if t14 {
					t14 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x39;
				}
				if t14 {
					let t15: u32;
					if x42 {
						t15 = 2u32;
					} else {
						t15 = 5u32;
					}
					(x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t15);
				} else {
					let mut t16: bool = x38 == 2u32;
					if t16 {
						t16 = x41 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x42;
					}
					if t17 {
						(x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x40;
				x40 = x40.wrapping_add(1u32);
			}
		}
		x43 = splat64(0u64);
		x44 = 0u32;
		't19: loop {
			if !(x44 < 8u32) { break; }
			't20: {
				x45 = 0u32;
				x46 = 0u32;
				loop {
					if !(x46 < x37) { break; }
					let t21 = ic9750fd86458a92d(l, lid0, live, x33, x34, x46, x35, x36);
					if ((t21) == (x44)) {
						let t22 = x45;
						x45 = x45.wrapping_add(1u32);
					}
					let t23 = x46;
					x46 = x46.wrapping_add(1u32);
				}
				if ((x45) == (0u32)) {
					break 't20;
				}
				let t24: u32 = (arg1.wrapping_add((2u32.wrapping_add(x44) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), t24);
				x47 = ie0722db03522c4d4(l, lid0, live, t25, x45);
				let t26 = splat(4294967295u32);
				let t27: R<1> = R([vceqq_u32(x47[0], t26[0])]);
				let mut t28 = Z1;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				{
					let t31 = splat(268435455u32);
					t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
				}
				{
					t28 = R([vbslq_u32(t30[0], x47[0], t28[0])]);
				}
				x48 = t28;
				x49 = 0u32;
				't32: loop {
					if !(x49 < x37) { break; }
					't33: {
						let t34 = ic9750fd86458a92d(l, lid0, live, x33, x34, x49, x35, x36);
						if ((t34) != (x44)) {
							break 't33;
						}
						let t35 = bits(&live);
						if t35 != 0 {
						    let j = 31 - t35.leading_zeros() as usize;
						    (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x49).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x48)[j]);
						}
						let t36 = splat(268435455u32);
						let t37: R<1> = R([vcneq_u32(x48[0], t36[0])]);
						let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
						{
							let t39 = x48;
							x48 = R([vsubq_u32(x48[0], t38[0])]);
							let t40 = x43 + splat64(1u64);
							let t41 = x43;
							x43 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], x43[r])));
						}
					}
					let t42 = x49;
					x49 = x49.wrapping_add(1u32);
				}
			}
			let t43 = x44;
			x44 = x44.wrapping_add(1u32);
		}
		let t44 = splat64((x34.wrapping_add(344usize) as *const u64).read_unaligned()) + x43;
		let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
		let t46 = bits(&live);
		if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; (x34.wrapping_add(344usize) as *mut u64).write_unaligned((t45[16 + j] as u64) << 32 | t45[j] as u64); }
	}
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d4dcf74a42e8bc3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = x0 + splat64(8u64);
	let t6 = lda_u64(t5, live);
	let t7 = i2fe928ae9428e1b8(l, lid0, live, t3, t4, t6, x1);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10 = splat(336u32);
	let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
	let t12: R<1> = R([t11[0]]);
	let t13 = t1 + cat_w(t12, Z1);
	res = lda_u32(t13, live);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d70ed077075e1f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = Z1;
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t5 = splat(1u32);
		let t6: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t6[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9: R<1> = R([vcneq_u32(x3[0], t8[0])]);
		let t10: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t5[0], t14[0])]);
			}
			{
				let t17 = splat(224u32);
				let t18: R<1> = R([vcltq_u32(x3[0], t17[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t16[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t16[0], t18[0])]);
				{
					let t22 = splat(2u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					let t23 = splat(240u32);
					let t24: R<1> = R([vcltq_u32(x3[0], t23[0])]);
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(t21[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t21[0], t24[0])]);
					{
						let t28 = splat(3u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						let t29 = splat(4u32);
						t25 = R([vbslq_u32(t27[0], t29[0], t25[0])]);
					}
					t19 = R([vbslq_u32(t21[0], t25[0], t19[0])]);
				}
				t14 = R([vbslq_u32(t16[0], t19[0], t14[0])]);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t11[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32: R<1> = R([vcltq_u32(t31[0], x4[0])]);
				let t33: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
				let t34: R<1> = R([vandq_u32(t32[0], t33[0])]);
				t30 = R([vandq_u32(t30[0], t34[0])]);
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t36: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t36[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t40: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t39[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t40[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t41: R<1> = R([vandq_u32(t30[0], live[0])]);
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t11[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t43: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t44: R<1> = R([vandq_u32(live[0], t43[0])]);
			if any(&t44) {
				let t45 = i7d881ea48724f194(l, lid0, t44, t8, &mut (*x2));
				res = R([vbslq_u32(t44[0], t45[0], res[0])]);
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t47: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6)]);
				let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[0])]);
				let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[0])]);
				let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[0])]);
				let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[0])]);
				let t54: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[0])]);
				let t55: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t54[0])]);
				let t56 = t55;
				't57: {
					let t58: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], Z))]);
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i7d881ea48724f194(l, lid0, t58, t59, &mut (*x2));
						res = R([vbslq_u32(t58[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t58[0])]);
					}
					let t61: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(1)))]);
					if any(&t61) {
						let t62 = i7d881ea48724f194(l, lid0, t61, t8, &mut (*x2));
						res = R([vbslq_u32(t61[0], t62[0], res[0])]);
						live = R([vbicq_u32(live[0], t61[0])]);
					}
					let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(2)))]);
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i7d881ea48724f194(l, lid0, t63, t64, &mut (*x2));
						res = R([vbslq_u32(t63[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t63[0])]);
					}
					let t66: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(3)))]);
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i7d881ea48724f194(l, lid0, t66, t67, &mut (*x2));
						res = R([vbslq_u32(t66[0], t68[0], res[0])]);
						live = R([vbicq_u32(live[0], t66[0])]);
					}
					let t69: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(4)))]);
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i7d881ea48724f194(l, lid0, t69, t70, &mut (*x2));
						res = R([vbslq_u32(t69[0], t71[0], res[0])]);
						live = R([vbicq_u32(live[0], t69[0])]);
					}
					let t72: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(5)))]);
					if any(&t72) {
						let t73 = iae288bec66756869(l, lid0, t72, x0, &mut (*x1));
						x7 = R([vbslq_u32(t72[0], t73[0], x7[0])]);
						let t74 = splat(4294967295u32);
						let t75: R<1> = R([vceqq_u32(x7[0], t74[0])]);
						let mut t76 = Z1;
						let t77: R<1> = R([vandq_u32(t72[0], t75[0])]);
						let t78: R<1> = R([vbicq_u32(t72[0], t75[0])]);
						{
							t76 = R([vbslq_u32(t77[0], t74[0], t76[0])]);
						}
						if any(&t78) {
							let t79 = i7d881ea48724f194(l, lid0, t78, x7, &mut (*x2));
							t76 = R([vbslq_u32(t78[0], t79[0], t76[0])]);
						}
						res = R([vbslq_u32(t72[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
					}
					let t80: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(6)))]);
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t82: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t80[0], t82[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t83 = i7d881ea48724f194(l, lid0, t80, t8, &mut (*x2));
						res = R([vbslq_u32(t80[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
				}
			}
		}
	}
	res
}

/// `delta_r64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d83eb77cf3ec40b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	return res;
}

/// `wv_adder`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d90ad42250f2b25(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x3 = lda_u32(t4, live);
	x4 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(x4);
		let t7: R<1> = R([vcleq_u32(t6[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t7[0])]);
		if !any(&t5) { break; }
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iefafc038501827ae(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], x4);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			let t15 = splat(x4);
			t8 = ib2368cf0b08a1b61(l, lid0, t5, x0, x1, t15);
		}
		x5 = t8;
		let t16: R<1>;
		let t17 = bits(&t5);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = iad5df55d7c5124bd(l, lid0, t5, x0, x5);
		}
		let t23: R<1> = R([vceqq_u32(t16[0], x2[0])]);
		let t24: R<1> = R([vandq_u32(t5[0], t23[0])]);
		{
			res = R([vbslq_u32(t24[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		let t25: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d97c1afa317e68c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t9 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t10 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6da425032787ca5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x1, x0);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `replace_rows_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6dc3fadc94386796(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i32211e0bd1c0db60(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i32211e0bd1c0db60(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `consolidate_count_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6dff97e1aaf69be5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e091a1103951c8c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = a1 == 4u32;
	if t0 {
		t0 = a2 == 1u32;
	}
	if t0 {
		let mut t1: bool = x2 == 1u32;
		if t1 {
			t1 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == a3;
		}
		res = t1;
		return res;
	}
	if ((a1) == (4u32)) {
		res = x2 == 3u32;
		return res;
	}
	res = x2 == 0u32;
	return res;
}

/// `rec_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e2bee9bd2254070(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 352);
	let t3 = splat(2u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 352);
	let t8: R<1> = R([vmulq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(64u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `text_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e79adbd32c800ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 24] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	x3_0 = 0usize as *const u8;
	x3_8 = 0u32;
	x3_12 = 0u32;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t0 = [0u8; 24];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t0.as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16);
	(t0.as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17);
	(t0.as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	res = (t0.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}


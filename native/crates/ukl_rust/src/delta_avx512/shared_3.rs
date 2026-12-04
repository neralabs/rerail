//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_loc`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ccbb6aa19eaf48c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x1[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1: R<1> = R([vorrq_u32(x0[0], t0[0])]);
	let t2 = splat(x2.wrapping_shl(16u32 as u32));
	res = R([vorrq_u32(t1[0], t2[0])]);
	return res;
}

/// `clif_tape_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cd5d8744ce9e5bb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = ife5f5c8baf016d21(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = ie14584c07bfa1e46(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cf6bfea34c9fcbb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t4, 256);
	let t6: R<1> = R([vceqq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], t0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d0bd31cf51ae47c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(180usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x47: u32 = 0;
	let mut x56: u32 = 0;
	let mut x67: u32 = 0;
	let mut x75: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x78, mut x79, mut x80, mut x81] = [Z1; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x49, mut x63, mut x69, mut x77] = [Z2; 18];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8fa3feacaa733c84(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat(a0);
		let t6 = iota(x2);
		let t7 = Z1;
		x5 = i1c165f4b51a4f777(l, lid0, live, x0, t5, t6, t7);
		let t8 = splat(1u32);
		x6 = i1c165f4b51a4f777(l, lid0, live, x0, t5, t6, t8);
		let t9 = splat(2u32);
		x7 = i1c165f4b51a4f777(l, lid0, live, x0, t5, t6, t9);
		x8 = ib1786bb749da7e26(l, lid0, live, x0, x1, x5, x6);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 32];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t10 = splat64(t16 as u64);
		}
		x9 = t10;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 32];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[16 + j] = (t22 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t23 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
			t17 = splat64(t23 as u64);
		}
		x10 = t17;
		x11 = t1;
		x12 = t1;
		x13 = t7;
		x14 = t7;
		x15 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x16 = t24;
		x17 = t24;
		let t25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i2a61049ef008cd77(l, lid0, live, x0, x5, x6, t25, t24, t24);
		let mut t26 = live;
		loop {
			let t27: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t26 = R([vandq_u32(t26[0], t27[0])]);
			if !any(&t26) { break; }
			x16 = ib1c379ebb9adfd5b(l, lid0, t26, x0, x18);
			x17 = i253877476ae7a0e9(l, lid0, t26, x0, x18);
			x15 = 0i32 != 0;
			let t28 = splat(a1);
			let t29 = splat(4u32);
			let t30 = i1c165f4b51a4f777(l, lid0, t26, x0, t28, x18, t29);
			let t31 = ne64(t30, x9);
			let t32: R<1> = R([vandq_u32(t26[0], t31[0])]);
			{
				let t33 = x14;
				x14 = R([vsubq_u32(x14[0], t32[0])]);
				let t34 = splat(x3);
				let t35: R<1> = R([vceqq_u32(x14[0], t34[0])]);
				let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t35[0])]);
				let t37: R<1> = R([vandq_u32(t32[0], t36[0])]);
				{
					x11 = R([vbslq_u32(t37[0], x18[0], x11[0])]);
					x12 = R([vbslq_u32(t37[0], x13[0], x12[0])]);
				}
			}
			let t38 = x13;
			x13 = R([vsubq_u32(x13[0], t26[0])]);
			let t39: R<1> = R([vandq_u32(t26[0], live[0])]);
			let t40 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i2a61049ef008cd77(l, lid0, t39, x0, x5, x6, t40, x16, x17);
		}
		let t41: R<1> = R([vmvnq_u32(x8[0])]);
		let t42: R<1> = R([vaddq_u32(x14[0], t8[0])]);
		let t43 = splat(x3);
		let t44: R<1> = R([vceqq_u32(t43[0], t42[0])]);
		x19 = R([vandq_u32(t41[0], t44[0])]);
		let t45 = splat64(((-1i32) as i64) as u64);
		let t46 = splat64(((-1i32) as i64) as u64);
		x20 = i5055e43ca46c9ae2(l, lid0, live, x0, x5, x6, t45, t46);
		let t47: R<1> = R([x5[0]]);
		let t48: R<1> = R([vaddq_u32(x4[0], t7[0])]);
		let t49 = words1(t48);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t49[j] as usize * 1));
		let t50: R<1> = R([x6[0]]);
		let t51 = splat(4u32);
		let t52: R<1> = R([vaddq_u32(x4[0], t51[0])]);
		let t53 = words1(t52);
		stj_u32(live, t50, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54: R<1> = R([x7[0]]);
		let t55 = splat(8u32);
		let t56: R<1> = R([vaddq_u32(x4[0], t55[0])]);
		let t57 = words1(t56);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t57[j] as usize * 1));
		let t58 = i7dc6eaa86c8aec77(l, lid0, live, x0, x5);
		let t59 = splat(12u32);
		let t60: R<1> = R([vaddq_u32(x4[0], t59[0])]);
		let t61 = words1(t60);
		stj_u32(live, t58, |j| (x1 as *mut u8).add(t61[j] as usize * 1));
		let t62 = splat(16u32);
		let t63: R<1> = R([vaddq_u32(x4[0], t62[0])]);
		let t64 = words1(t63);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t64[j] as usize * 1));
		let mut t65 = Z1;
		let t66: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t67: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t65 = R([vbslq_u32(t66[0], t7[0], t65[0])]);
		}
		{
			let mut t68 = Z1;
			let t69: R<1> = R([vandq_u32(t67[0], x19[0])]);
			let t70: R<1> = R([vbicq_u32(t67[0], x19[0])]);
			{
				t68 = R([vbslq_u32(t69[0], t9[0], t68[0])]);
			}
			{
				t68 = R([vbslq_u32(t70[0], t8[0], t68[0])]);
			}
			t65 = R([vbslq_u32(t67[0], t68[0], t65[0])]);
		}
		let t71 = splat(20u32);
		let t72: R<1> = R([vaddq_u32(x4[0], t71[0])]);
		let t73 = words1(t72);
		stj_u32(live, t65, |j| (x1 as *mut u8).add(t73[j] as usize * 1));
		let mut t74 = Z1;
		let t75: R<1> = R([vandq_u32(live[0], x19[0])]);
		let t76: R<1> = R([vbicq_u32(live[0], x19[0])]);
		{
			t74 = R([vbslq_u32(t75[0], t8[0], t74[0])]);
		}
		{
			t74 = R([vbslq_u32(t76[0], t7[0], t74[0])]);
		}
		let t77: R<1> = R([vaddq_u32(x13[0], t74[0])]);
		let t78 = splat(24u32);
		let t79: R<1> = R([vaddq_u32(x4[0], t78[0])]);
		let t80 = words1(t79);
		stj_u32(live, t77, |j| (x1 as *mut u8).add(t80[j] as usize * 1));
		let t81 = splat(28u32);
		let t82: R<1> = R([vaddq_u32(x4[0], t81[0])]);
		let t83 = words1(t82);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
		let t84 = splat(32u32);
		let t85: R<1> = R([vaddq_u32(x4[0], t84[0])]);
		let t86 = words1(t85);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(36u32);
		let t88: R<1> = R([vaddq_u32(x4[0], t87[0])]);
		let t89 = words1(t88);
		stj_u32(live, t6, |j| (x1 as *mut u8).add(t89[j] as usize * 1));
		let t90 = splat(40u32);
		let t91: R<1> = R([vaddq_u32(x4[0], t90[0])]);
		let t92 = splat(x3);
		let t93 = words1(t91);
		stj_u32(live, t92, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
		let t94 = splat(44u32);
		let t95: R<1> = R([vaddq_u32(x4[0], t94[0])]);
		let t96 = words1(t95);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
		x21 = t59;
		x22 = t7;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t24;
		x26 = t24;
		let t97: R<1> = R([vandq_u32(live[0], x19[0])]);
		if any(&t97) {
			let t98: R<1> = R([vmulq_u32(t51[0], x21[0])]);
			let t99: R<1> = R([vaddq_u32(x4[0], t98[0])]);
			let t100 = splat(7u32);
			let t101 = words1(t99);
			stj_u32(t97, t100, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102: R<1> = R([x7[0]]);
			let t103: R<1> = R([vaddq_u32(x21[0], t8[0])]);
			let t104: R<1> = R([vmulq_u32(t51[0], t103[0])]);
			let t105: R<1> = R([vaddq_u32(x4[0], t104[0])]);
			let t106 = words1(t105);
			stj_u32(t97, t102, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
			let t107: R<1> = R([vaddq_u32(x21[0], t9[0])]);
			let t108: R<1> = R([vmulq_u32(t51[0], t107[0])]);
			let t109: R<1> = R([vaddq_u32(x4[0], t108[0])]);
			let t110 = words1(t109);
			stj_u32(t97, x20, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
			let t111 = splat(3u32);
			let t112: R<1> = R([vaddq_u32(x21[0], t111[0])]);
			let t113: R<1> = R([vmulq_u32(t51[0], t112[0])]);
			let t114: R<1> = R([vaddq_u32(x4[0], t113[0])]);
			let t115 = splat(511u32);
			let t116 = words1(t114);
			stj_u32(t97, t115, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117: R<1> = R([vaddq_u32(x21[0], t51[0])]);
			let t118: R<1> = R([vmulq_u32(t51[0], t117[0])]);
			let t119: R<1> = R([vaddq_u32(x4[0], t118[0])]);
			let t120 = words1(t119);
			stj_u32(t97, t1, |j| (x1 as *mut u8).add(t120[j] as usize * 1));
			let t121 = splat(5u32);
			let t122: R<1> = R([vaddq_u32(x21[0], t121[0])]);
			let t123: R<1> = R([vmulq_u32(t51[0], t122[0])]);
			let t124: R<1> = R([vaddq_u32(x4[0], t123[0])]);
			let t125 = words1(t124);
			stj_u32(t97, t1, |j| (x1 as *mut u8).add(t125[j] as usize * 1));
			let t126 = splat(6u32);
			let t127: R<1> = R([vaddq_u32(x21[0], t126[0])]);
			let t128: R<1> = R([vmulq_u32(t51[0], t127[0])]);
			let t129: R<1> = R([vaddq_u32(x4[0], t128[0])]);
			let t130 = words1(t129);
			stj_u32(t97, t7, |j| (x1 as *mut u8).add(t130[j] as usize * 1));
			x27 = t7;
			x28 = 0u32;
			let mut t131 = t97;
			loop {
				let t132 = splat(x28);
				let t133: R<1> = R([vcltq_u32(t132[0], x20[0])]);
				t131 = R([vandq_u32(t131[0], t133[0])]);
				if !any(&t131) { break; }
				let t134 = splat64(((-1i32) as i64) as u64);
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat(x28);
				x29 = i99734fffbbb13c35(l, lid0, t131, x0, x5, x6, t134, t135, t136);
				let t137: R<1> = R([vceqq_u32(x29[0], t1[0])]);
				let t138: R<1> = R([vandq_u32(t131[0], t137[0])]);
				{
					res = R([vbslq_u32(t138[0], t55[0], res[0])]);
					live = R([vbicq_u32(live[0], t138[0])]);
				}
				let t139: R<1> = R([vandq_u32(t131[0], live[0])]);
				if any(&t139) {
					let t140 = cat_w(lo(x29), Z1);
					x31 = i99ff6976682a4add(l, lid0, t139, x0, x5, t140, &mut x30);
					x32 = t7;
					let t141: R<1> = R([vaddq_u32(x21[0], t55[0])]);
					let t142 = splat(4u32.wrapping_mul(x28));
					x33 = R([vaddq_u32(t141[0], t142[0])]);
					let t143: R<1> = R([vmulq_u32(t51[0], x33[0])]);
					let t144: R<1> = R([vaddq_u32(x4[0], t143[0])]);
					let t145 = words1(t144);
					stj_u32(t139, t7, |j| (x1 as *mut u8).add(t145[j] as usize * 1));
					let t146: R<1> = R([vceqq_u32(x31[0], t8[0])]);
					let t147: R<1> = R([vandq_u32(t139[0], t146[0])]);
					if any(&t147) {
						let t148: R<1>;
						let t149 = bits(&t147);
						if t149.count_ones() <= 2 {
							let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
							let t152 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
							let mut t153 = [0u32; 16];
							let mut t154 = t149;
							while t154 != 0 {
								let j = t154.trailing_zeros() as usize;
								t154 &= t154 - 1;
								let t155 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t150[j], t151[j], ((t152[16 + j] as u64) << 32 | t152[j] as u64) as i64);
								t153[j] = t155;
							}
							t148 = core::mem::transmute::<[u32; 16], R<1>>(t153);
						} else {
							t148 = ib4ba6d4e10d9f135(l, lid0, t147, x1, x4, x33, x30);
						}
						x34 = t148;
						let t156: R<1> = R([vcneq_u32(x34[0], t1[0])]);
						let t157: R<1> = R([vandq_u32(t147[0], t156[0])]);
						if any(&t157) {
							x31 = R([vbslq_u32(t157[0], t111[0], x31[0])]);
							let t158: R<1> = R([vaddq_u32(x34[0], t8[0])]);
							let t159: R<1> = R([vmulq_u32(t51[0], t158[0])]);
							let t160: R<1> = R([vaddq_u32(x4[0], t159[0])]);
							let t161 = ix_on(t157, t160);
							let t162 = ld_u32(x1 as *const u8, t161, 1);
							x32 = R([vbslq_u32(t157[0], t162[0], x32[0])]);
						}
						let t163: R<1> = R([vbicq_u32(t147[0], t156[0])]);
						{
							let t164: R<1>;
							let t165 = bits(&t163);
							if t165.count_ones() <= 2 {
								let mut t166 = [0u32; 16];
								let mut t167 = t165;
								while t167 != 0 {
									let j = t167.trailing_zeros() as usize;
									t167 &= t167 - 1;
									let t168 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t166[j] = t168;
								}
								t164 = core::mem::transmute::<[u32; 16], R<1>>(t166);
							} else {
								let t169 = ia74b283322bfa4b0(l, lid0, t163, 0u32, 254u32, x28);
								t164 = splat(t169);
							}
							x32 = R([vbslq_u32(t163[0], t164[0], x32[0])]);
						}
					}
					let t170: R<1> = R([vbicq_u32(t139[0], t146[0])]);
					if any(&t170) {
						let t171: R<1> = R([vceqq_u32(x31[0], t126[0])]);
						let t172: R<1> = R([vandq_u32(t170[0], t171[0])]);
						{
							res = R([vbslq_u32(t172[0], t126[0], res[0])]);
							live = R([vbicq_u32(live[0], t172[0])]);
						}
						let t173: R<1> = R([vbicq_u32(t170[0], t171[0])]);
						if any(&t173) {
							let t174: R<1> = R([vceqq_u32(x31[0], t7[0])]);
							let t175: R<1> = R([vandq_u32(t173[0], t174[0])]);
							{
								res = R([vbslq_u32(t175[0], t55[0], res[0])]);
								live = R([vbicq_u32(live[0], t175[0])]);
							}
						}
					}
					let t176: R<1> = R([vandq_u32(t139[0], live[0])]);
					if any(&t176) {
						let t177: R<1> = R([vceqq_u32(x31[0], t51[0])]);
						let t178: R<1> = R([vceqq_u32(x31[0], t121[0])]);
						let t179: R<1> = R([vorrq_u32(t177[0], t178[0])]);
						let t180: R<1> = R([vandq_u32(t176[0], t179[0])]);
						{
							let t181 = splat(1u32.wrapping_shl(x28 as u32));
							let t182: R<1> = R([vorrq_u32(x27[0], t181[0])]);
							x27 = R([vbslq_u32(t180[0], t182[0], x27[0])]);
						}
						let t183: R<1> = R([vmulq_u32(t51[0], x33[0])]);
						let t184: R<1> = R([vaddq_u32(x4[0], t183[0])]);
						let t185 = words1(t184);
						stj_u32(t176, x31, |j| (x1 as *mut u8).add(t185[j] as usize * 1));
						let t186: R<1> = R([vaddq_u32(x33[0], t8[0])]);
						let t187: R<1> = R([vmulq_u32(t51[0], t186[0])]);
						let t188: R<1> = R([vaddq_u32(x4[0], t187[0])]);
						let t189 = words1(t188);
						stj_u32(t176, x32, |j| (x1 as *mut u8).add(t189[j] as usize * 1));
						let t190: R<1> = R([x30[0]]);
						let t191: R<1> = R([vaddq_u32(x33[0], t9[0])]);
						let t192: R<1> = R([vmulq_u32(t51[0], t191[0])]);
						let t193: R<1> = R([vaddq_u32(x4[0], t192[0])]);
						let t194 = words1(t193);
						stj_u32(t176, t190, |j| (x1 as *mut u8).add(t194[j] as usize * 1));
						let t195 = shr64(x30, 32u64 as u32);
						let t196: R<1> = R([t195[0]]);
						let t197: R<1> = R([vaddq_u32(x33[0], t111[0])]);
						let t198: R<1> = R([vmulq_u32(t51[0], t197[0])]);
						let t199: R<1> = R([vaddq_u32(x4[0], t198[0])]);
						let t200 = words1(t199);
						stj_u32(t176, t196, |j| (x1 as *mut u8).add(t200[j] as usize * 1));
					}
				}
				let t201: R<1> = R([vandq_u32(t131[0], live[0])]);
				let t202 = x28;
				x28 = x28.wrapping_add(1u32);
				t131 = R([vandq_u32(t131[0], live[0])]);
			}
			let t203: R<1> = R([vandq_u32(t97[0], live[0])]);
			if any(&t203) {
				let t204: R<1> = R([vaddq_u32(x21[0], t100[0])]);
				let t205: R<1> = R([vmulq_u32(t51[0], t204[0])]);
				let t206: R<1> = R([vaddq_u32(x4[0], t205[0])]);
				let t207 = words1(t206);
				stj_u32(t203, x27, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
				let t208: R<1> = R([vmulq_u32(t51[0], x20[0])]);
				let t209: R<1> = R([vaddq_u32(t55[0], t208[0])]);
				let t210: R<1> = R([vaddq_u32(x21[0], t209[0])]);
				x21 = R([vbslq_u32(t203[0], t210[0], x21[0])]);
				x22 = R([vbslq_u32(t203[0], t8[0], x22[0])]);
				let t211 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = R([vbslq_u32(t203[0], t211[0], x24[0])]);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t212 = live;
			loop {
				let t213 = splat(x35);
				let t214: R<1> = R([vcltq_u32(t213[0], x13[0])]);
				t212 = R([vandq_u32(t212[0], t214[0])]);
				if !any(&t212) { break; }
				let t215: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				let t216: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t215[0])]);
				let t217: R<1> = R([vandq_u32(t212[0], t216[0])]);
				{
					x36 = R([vbslq_u32(t217[0], x11[0], x36[0])]);
				}
				let t218: R<1> = R([vbicq_u32(t212[0], t216[0])]);
				if any(&t218) {
					let t219 = i2a61049ef008cd77(l, lid0, t218, x0, x5, x6, x23, x25, x26);
					x36 = R([vbslq_u32(t218[0], t219[0], x36[0])]);
					let t220: R<1> = R([vceqq_u32(x36[0], x11[0])]);
					let t221: R<1> = R([vandq_u32(t218[0], t220[0])]);
					if any(&t221) {
						let t222 = ib1c379ebb9adfd5b(l, lid0, t221, x0, x36);
						x25 = R(core::array::from_fn(|r| vbslq_u32(t221[0], t222[r], x25[r])));
						let t223 = i253877476ae7a0e9(l, lid0, t221, x0, x36);
						x26 = R(core::array::from_fn(|r| vbslq_u32(t221[0], t223[r], x26[r])));
						let t224 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = R([vbslq_u32(t221[0], t224[0], x23[0])]);
						let t225 = i2a61049ef008cd77(l, lid0, t221, x0, x5, x6, x23, x25, x26);
						x36 = R([vbslq_u32(t221[0], t225[0], x36[0])]);
					}
					let t226 = ib1c379ebb9adfd5b(l, lid0, t218, x0, x36);
					x25 = R(core::array::from_fn(|r| vbslq_u32(t218[0], t226[r], x25[r])));
					let t227 = i253877476ae7a0e9(l, lid0, t218, x0, x36);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t218[0], t227[r], x26[r])));
					let t228 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = R([vbslq_u32(t218[0], t228[0], x23[0])]);
				}
				x37 = ib1c379ebb9adfd5b(l, lid0, t212, x0, x36);
				x38 = i253877476ae7a0e9(l, lid0, t212, x0, x36);
				let t229 = splat(a1);
				x39 = i1c165f4b51a4f777(l, lid0, t212, x0, t229, x36, t51);
				let t230 = splat(5u32);
				x40 = i1c165f4b51a4f777(l, lid0, t212, x0, t229, x36, t230);
				x41 = i5055e43ca46c9ae2(l, lid0, t212, x0, x5, x6, x37, x38);
				let t231: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				x42 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t231[0])]);
				let t232: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t233 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t234: R<1> = R([vorrq_u32(t232[0], t233[0])]);
				let mut t235 = Z1;
				let t236: R<1> = R([vandq_u32(t212[0], t234[0])]);
				let t237: R<1> = R([vbicq_u32(t212[0], t234[0])]);
				{
					let t238 = splat(x35);
					t235 = R([vbslq_u32(t236[0], t238[0], t235[0])]);
				}
				{
					let t239 = splat(x35);
					let t240: R<1> = R([vcgtq_u32(t239[0], x12[0])]);
					let mut t241 = Z1;
					let t242: R<1> = R([vandq_u32(t237[0], t240[0])]);
					let t243: R<1> = R([vbicq_u32(t237[0], t240[0])]);
					{
						t241 = R([vbslq_u32(t242[0], t8[0], t241[0])]);
					}
					{
						t241 = R([vbslq_u32(t243[0], t7[0], t241[0])]);
					}
					let t244 = splat(x35.wrapping_sub(1u32));
					let t245: R<1> = R([vaddq_u32(t244[0], t241[0])]);
					t235 = R([vbslq_u32(t237[0], t245[0], t235[0])]);
				}
				x43 = t235;
				let t246: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t247 = eq64(x39, x9);
				let t248: R<1> = R([vorrq_u32(t246[0], t247[0])]);
				let mut t249 = Z1;
				let t250: R<1> = R([vandq_u32(t212[0], t248[0])]);
				let t251: R<1> = R([vbicq_u32(t212[0], t248[0])]);
				{
					t249 = R([vbslq_u32(t250[0], t7[0], t249[0])]);
				}
				{
					let mut t252 = Z1;
					let t253: R<1> = R([vandq_u32(t251[0], x42[0])]);
					let t254: R<1> = R([vbicq_u32(t251[0], x42[0])]);
					{
						t252 = R([vbslq_u32(t253[0], t9[0], t252[0])]);
					}
					{
						let t255: R<1> = R([vcltq_u32(x43[0], x12[0])]);
						let mut t256 = Z1;
						let t257: R<1> = R([vandq_u32(t254[0], t255[0])]);
						let t258: R<1> = R([vbicq_u32(t254[0], t255[0])]);
						{
							t256 = R([vbslq_u32(t257[0], t51[0], t256[0])]);
						}
						{
							let t259 = splat(3u32);
							t256 = R([vbslq_u32(t258[0], t259[0], t256[0])]);
						}
						t252 = R([vbslq_u32(t254[0], t256[0], t252[0])]);
					}
					t249 = R([vbslq_u32(t251[0], t252[0], t249[0])]);
				}
				x44 = t249;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t260 = t212;
				loop {
					let t261 = splat(x47);
					let t262: R<1> = R([vcltq_u32(t261[0], x41[0])]);
					t260 = R([vandq_u32(t260[0], t262[0])]);
					if !any(&t260) { break; }
					let t263 = splat(x47);
					x48 = i99734fffbbb13c35(l, lid0, t260, x0, x5, x6, x37, x38, t263);
					let t264: R<1> = R([vceqq_u32(x48[0], t1[0])]);
					let t265: R<1> = R([vandq_u32(t260[0], t264[0])]);
					{
						res = R([vbslq_u32(t265[0], t55[0], res[0])]);
						live = R([vbicq_u32(live[0], t265[0])]);
					}
					let t266: R<1> = R([vandq_u32(t260[0], live[0])]);
					if any(&t266) {
						let t267 = cat_w(lo(x48), Z1);
						x50 = i99ff6976682a4add(l, lid0, t266, x0, x5, t267, &mut x49);
						let t268: R<1> = R([vceqq_u32(x50[0], t7[0])]);
						let t269: R<1> = R([vandq_u32(t266[0], t268[0])]);
						{
							res = R([vbslq_u32(t269[0], t55[0], res[0])]);
							live = R([vbicq_u32(live[0], t269[0])]);
						}
						let t270: R<1> = R([vandq_u32(t266[0], live[0])]);
						if any(&t270) {
							let t271: R<1> = R([vceqq_u32(x50[0], t8[0])]);
							let t272: R<1> = R([vandq_u32(t270[0], t271[0])]);
							let mut t273: R<1> = t271;
							if any(&t272) {
								let t274: R<1>;
								let t275 = bits(&t272);
								if t275.count_ones() <= 2 {
									let t276 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t277 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t278 = core::mem::transmute::<R<2>, [u32; 32]>(x49);
									let mut t279 = [0u32; 16];
									let mut t280 = t275;
									while t280 != 0 {
										let j = t280.trailing_zeros() as usize;
										t280 &= t280 - 1;
										let t281 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t276[j], t277[j], ((t278[16 + j] as u64) << 32 | t278[j] as u64) as i64);
										t279[j] = t281;
									}
									t274 = core::mem::transmute::<[u32; 16], R<1>>(t279);
								} else {
									t274 = ib4ba6d4e10d9f135(l, lid0, t272, x1, x4, x21, x49);
								}
								let t282: R<1> = R([vceqq_u32(t274[0], t1[0])]);
								t273 = R([vbslq_u32(t272[0], t282[0], t273[0])]);
							}
							let t283: R<1> = R([vandq_u32(t270[0], t273[0])]);
							{
								let t284 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = R([vbslq_u32(t283[0], t284[0], x45[0])]);
							}
							let t285 = splat(6u32);
							let t286: R<1> = R([vceqq_u32(x50[0], t285[0])]);
							let t287: R<1> = R([vandq_u32(t270[0], t286[0])]);
							{
								let t288 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = R([vbslq_u32(t287[0], t288[0], x46[0])]);
							}
						}
					}
					let t289: R<1> = R([vandq_u32(t260[0], live[0])]);
					let t290 = x47;
					x47 = x47.wrapping_add(1u32);
					t260 = R([vandq_u32(t260[0], live[0])]);
				}
				let t291: R<1> = R([vandq_u32(t212[0], live[0])]);
				if any(&t291) {
					let t292 = eq64(x39, x9);
					let mut t293 = Z1;
					let t294: R<1> = R([vandq_u32(t291[0], t292[0])]);
					let t295: R<1> = R([vbicq_u32(t291[0], t292[0])]);
					{
						t293 = R([vbslq_u32(t294[0], t1[0], t293[0])]);
					}
					if any(&t295) {
						let t296: R<1>;
						let t297 = bits(&t295);
						if t297.count_ones() <= 2 {
							let t298 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
							let t299 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
							let mut t300 = [0u32; 16];
							let mut t301 = t297;
							while t301 != 0 {
								let j = t301.trailing_zeros() as usize;
								t301 &= t301 - 1;
								let t302 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t298[16 + j] as u64) << 32 | t298[j] as u64) as i64, t299[j]);
								t300[j] = t302;
							}
							t296 = core::mem::transmute::<[u32; 16], R<1>>(t300);
						} else {
							t296 = i7804de745f772c98(l, lid0, t295, x1, x40, x41);
						}
						t293 = R([vbslq_u32(t295[0], t296[0], t293[0])]);
					}
					x51 = t293;
					x54 = t7;
					let t303 = eq64(x39, x9);
					let t304: R<1> = R([vandq_u32(t291[0], t303[0])]);
					if any(&t304) {
						x55 = t1;
						x56 = 0u32;
						let mut t305 = t304;
						loop {
							let t306: R<1> = R([vceqq_u32(x55[0], t1[0])]);
							let t307: R<1> = R([vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t306[0])]);
							t305 = R([vandq_u32(t305[0], t307[0])]);
							if !any(&t305) { break; }
							let t308: R<2>;
							let t309 = bits(&t305);
							if t309.count_ones() <= 2 {
								let mut t310 = [0u32; 32];
								let mut t311 = t309;
								while t311 != 0 {
									let j = t311.trailing_zeros() as usize;
									t311 &= t311 - 1;
									let t312 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t313: u64 = t312 as u64;
									t310[j] = t313 as u32;
									t310[16 + j] = (t313 >> 32) as u32;
								}
								t308 = core::mem::transmute::<[u32; 32], R<2>>(t310);
							} else {
								let t314 = i33c18fc931fb820f(l, lid0, t305, x1, 7u32.wrapping_add(x56));
								t308 = splat64(t314 as u64);
							}
							let t315 = ne64(t308, splat64(0i64 as u64));
							let t316: R<1> = R([vandq_u32(t305[0], t315[0])]);
							let mut t317: R<1> = t315;
							if any(&t316) {
								let t318: R<2>;
								let t319 = bits(&t316);
								if t319.count_ones() <= 2 {
									let mut t320 = [0u32; 32];
									let mut t321 = t319;
									while t321 != 0 {
										let j = t321.trailing_zeros() as usize;
										t321 &= t321 - 1;
										let t322 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t323: u64 = t322 as u64;
										t320[j] = t323 as u32;
										t320[16 + j] = (t323 >> 32) as u32;
									}
									t318 = core::mem::transmute::<[u32; 32], R<2>>(t320);
								} else {
									let t324 = i33c18fc931fb820f(l, lid0, t316, x1, 7u32.wrapping_add(x56));
									t318 = splat64(t324 as u64);
								}
								let t325 = eq64(t318, x40);
								t317 = R([vbslq_u32(t316[0], t325[0], t317[0])]);
							}
							let t326: R<1> = R([vandq_u32(t305[0], t317[0])]);
							{
								let t327 = splat(x56);
								x55 = R([vbslq_u32(t326[0], t327[0], x55[0])]);
							}
							let t328: R<1> = R([vandq_u32(t305[0], live[0])]);
							let t329 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t330: R<1> = R([vceqq_u32(x55[0], t1[0])]);
						let t331: R<1> = R([vandq_u32(t304[0], t330[0])]);
						{
							let t332 = splat(7u32);
							res = R([vbslq_u32(t331[0], t332[0], res[0])]);
							live = R([vbicq_u32(live[0], t331[0])]);
						}
						let t333: R<1> = R([vandq_u32(t304[0], live[0])]);
						if any(&t333) {
							let t334: R<1> = R([vorrq_u32(x45[0], x46[0])]);
							let t335: R<1> = R([vandq_u32(t333[0], t334[0])]);
							{
								res = R([vbslq_u32(t335[0], t230[0], res[0])]);
								live = R([vbicq_u32(live[0], t335[0])]);
							}
							let t336: R<1> = R([vandq_u32(t333[0], live[0])]);
							if any(&t336) {
								x52 = R([vbslq_u32(t336[0], t230[0], x52[0])]);
								x53 = R([vbslq_u32(t336[0], x55[0], x53[0])]);
							}
						}
					}
					let t337: R<1> = R([vbicq_u32(t291[0], t303[0])]);
					if any(&t337) {
						let t338 = eq64(x39, x10);
						let t339: R<1> = R([vandq_u32(t337[0], t338[0])]);
						if any(&t339) {
							let t340: R<1> = R([vmvnq_u32(x42[0])]);
							let t341: R<1> = R([vandq_u32(t340[0], x45[0])]);
							let t342: R<1> = R([vandq_u32(t339[0], t341[0])]);
							{
								res = R([vbslq_u32(t342[0], t51[0], res[0])]);
								live = R([vbicq_u32(live[0], t342[0])]);
							}
							let t343: R<1> = R([vandq_u32(t339[0], live[0])]);
							if any(&t343) {
								let mut t344 = Z1;
								let t345: R<1> = R([vandq_u32(t343[0], x42[0])]);
								let t346: R<1> = R([vbicq_u32(t343[0], x42[0])]);
								{
									t344 = R([vbslq_u32(t345[0], t8[0], t344[0])]);
								}
								{
									t344 = R([vbslq_u32(t346[0], t51[0], t344[0])]);
								}
								x52 = R([vbslq_u32(t343[0], t344[0], x52[0])]);
								let t347: R<1> = R([vceqq_u32(x51[0], t1[0])]);
								let mut t348 = Z1;
								let t349: R<1> = R([vandq_u32(t343[0], t347[0])]);
								let t350: R<1> = R([vbicq_u32(t343[0], t347[0])]);
								{
									let t351 = splat(255u32);
									t348 = R([vbslq_u32(t349[0], t351[0], t348[0])]);
								}
								{
									t348 = R([vbslq_u32(t350[0], x51[0], t348[0])]);
								}
								x53 = R([vbslq_u32(t343[0], t348[0], x53[0])]);
								x54 = R([vbslq_u32(t343[0], t8[0], x54[0])]);
							}
						}
						let t352: R<1> = R([vbicq_u32(t337[0], t338[0])]);
						if any(&t352) {
							let t353: R<1> = R([vmvnq_u32(x8[0])]);
							let t354: R<1> = R([vandq_u32(x46[0], t353[0])]);
							let t355: R<1> = R([vmvnq_u32(x19[0])]);
							let t356: R<1> = R([vandq_u32(t354[0], t355[0])]);
							let t357: R<1> = R([vorrq_u32(x45[0], t356[0])]);
							let t358: R<1> = R([vbicq_u32(t352[0], t357[0])]);
							let mut t359: R<1> = t357;
							if any(&t358) {
								let t360: R<1> = R([vmvnq_u32(x8[0])]);
								let t361: R<1> = R([vandq_u32(t358[0], t360[0])]);
								let mut t362: R<1> = t360;
								if any(&t361) {
									let t363 = eq64(x40, x7);
									let t364: R<1> = R([vbicq_u32(t361[0], t363[0])]);
									let mut t365: R<1> = t363;
									if any(&t364) {
										let t366 = i65b13f04abb2b295(l, lid0, t364, x0, x40);
										t365 = R([vbslq_u32(t364[0], t366[0], t365[0])]);
									}
									t362 = R([vbslq_u32(t361[0], t365[0], t362[0])]);
								}
								t359 = R([vbslq_u32(t358[0], t362[0], t359[0])]);
							}
							x57 = t359;
							let t367: R<1> = R([vandq_u32(x57[0], x24[0])]);
							let t368: R<1> = R([vorrq_u32(x42[0], t367[0])]);
							let mut t369 = Z1;
							let t370: R<1> = R([vandq_u32(t352[0], t368[0])]);
							let t371: R<1> = R([vbicq_u32(t352[0], t368[0])]);
							{
								t369 = R([vbslq_u32(t370[0], t8[0], t369[0])]);
							}
							{
								let mut t372 = Z1;
								let t373: R<1> = R([vandq_u32(t371[0], x57[0])]);
								let t374: R<1> = R([vbicq_u32(t371[0], x57[0])]);
								{
									t372 = R([vbslq_u32(t373[0], t9[0], t372[0])]);
								}
								{
									let t375 = splat(3u32);
									t372 = R([vbslq_u32(t374[0], t375[0], t372[0])]);
								}
								t369 = R([vbslq_u32(t371[0], t372[0], t369[0])]);
							}
							x52 = R([vbslq_u32(t352[0], t369[0], x52[0])]);
							let t376: R<1> = R([vceqq_u32(x51[0], t1[0])]);
							let mut t377 = Z1;
							let t378: R<1> = R([vandq_u32(t352[0], t376[0])]);
							let t379: R<1> = R([vbicq_u32(t352[0], t376[0])]);
							{
								let t380 = splat(255u32);
								t377 = R([vbslq_u32(t378[0], t380[0], t377[0])]);
							}
							{
								t377 = R([vbslq_u32(t379[0], x51[0], t377[0])]);
							}
							x53 = R([vbslq_u32(t352[0], t377[0], x53[0])]);
						}
					}
					let t381: R<1> = R([vandq_u32(t291[0], live[0])]);
					if any(&t381) {
						x58 = t1;
						x59 = splat(255u32);
						let t382: R<1> = R([vceqq_u32(x52[0], t8[0])]);
						let t383: R<1> = R([vceqq_u32(x52[0], t9[0])]);
						let t384: R<1> = R([vorrq_u32(t382[0], t383[0])]);
						let t385: R<1> = R([vandq_u32(t381[0], t384[0])]);
						if any(&t385) {
							let t386: R<1> = R([vceqq_u32(x51[0], t1[0])]);
							let mut t387 = Z1;
							let t388: R<1> = R([vandq_u32(t385[0], t386[0])]);
							let t389: R<1> = R([vbicq_u32(t385[0], t386[0])]);
							{
								t387 = R([vbslq_u32(t388[0], t1[0], t387[0])]);
							}
							if any(&t389) {
								let t390: R<1>;
								let t391 = bits(&t389);
								if t391.count_ones() <= 2 {
									let t392 = core::mem::transmute::<R<1>, [u32; 16]>(x51);
									let mut t393 = [0u32; 16];
									let mut t394 = t391;
									while t394 != 0 {
										let j = t394.trailing_zeros() as usize;
										t394 &= t394 - 1;
										let t395 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t392[j]);
										t393[j] = t395;
									}
									t390 = core::mem::transmute::<[u32; 16], R<1>>(t393);
								} else {
									t390 = i353605ab1b6da8e1(l, lid0, t389, x51);
								}
								t387 = R([vbslq_u32(t389[0], t390[0], t387[0])]);
							}
							x60 = t387;
							x61 = t1;
							let t396: R<1> = R([vcneq_u32(x60[0], t1[0])]);
							let t397: R<1> = R([vandq_u32(t385[0], t396[0])]);
							if any(&t397) {
								x62 = i99734fffbbb13c35(l, lid0, t397, x0, x5, x6, x37, x38, x60);
								let t398: R<1> = R([vcneq_u32(x62[0], t1[0])]);
								let t399: R<1> = R([vandq_u32(t397[0], t398[0])]);
								let mut t400: R<1> = t398;
								if any(&t399) {
									let t401 = cat_w(lo(x62), Z1);
									let t402 = i99ff6976682a4add(l, lid0, t399, x0, x5, t401, &mut x63);
									let t403: R<1> = R([vceqq_u32(t402[0], t8[0])]);
									t400 = R([vbslq_u32(t399[0], t403[0], t400[0])]);
								}
								let t404: R<1> = R([vandq_u32(t397[0], t400[0])]);
								if any(&t404) {
									let t405: R<1>;
									let t406 = bits(&t404);
									if t406.count_ones() <= 2 {
										let t407 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t408 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
										let t409 = core::mem::transmute::<R<2>, [u32; 32]>(x63);
										let mut t410 = [0u32; 16];
										let mut t411 = t406;
										while t411 != 0 {
											let j = t411.trailing_zeros() as usize;
											t411 &= t411 - 1;
											let t412 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t407[j], t408[j], ((t409[16 + j] as u64) << 32 | t409[j] as u64) as i64);
											t410[j] = t412;
										}
										t405 = core::mem::transmute::<[u32; 16], R<1>>(t410);
									} else {
										t405 = ib4ba6d4e10d9f135(l, lid0, t404, x1, x4, x21, x63);
									}
									x64 = t405;
									let t413: R<1> = R([vcneq_u32(x64[0], t1[0])]);
									let t414: R<1> = R([vandq_u32(t404[0], t413[0])]);
									if any(&t414) {
										let t415: R<1> = R([vaddq_u32(x64[0], t8[0])]);
										let t416: R<1> = R([vmulq_u32(t51[0], t415[0])]);
										let t417: R<1> = R([vaddq_u32(x4[0], t416[0])]);
										let t418 = ix_on(t414, t417);
										x65 = ld_u32(x1 as *const u8, t418, 1);
										let t419: R<1>;
										let t420 = bits(&t414);
										if t420.count_ones() <= 2 {
											let t421 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
											let mut t422 = [0u32; 16];
											let mut t423 = t420;
											while t423 != 0 {
												let j = t423.trailing_zeros() as usize;
												t423 &= t423 - 1;
												let t424 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t421[j]);
												t422[j] = t424;
											}
											t419 = core::mem::transmute::<[u32; 16], R<1>>(t422);
										} else {
											t419 = i417e6678c131dda1(l, lid0, t414, x65);
										}
										let t425 = splat(6u32);
										let t426: R<1> = R([vcltq_u32(t419[0], t425[0])]);
										let t427: R<1> = R([vandq_u32(t414[0], t426[0])]);
										let mut t428: R<1> = t426;
										if any(&t427) {
											let t429: R<1>;
											let t430 = bits(&t427);
											if t430.count_ones() <= 2 {
												let t431 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
												let mut t432 = [0u32; 16];
												let mut t433 = t430;
												while t433 != 0 {
													let j = t433.trailing_zeros() as usize;
													t433 &= t433 - 1;
													let t434 = iacc2235152d60125(l, lid0, splat(u32::MAX), t431[j]);
													t432[j] = t434;
												}
												t429 = core::mem::transmute::<[u32; 16], R<1>>(t432);
											} else {
												t429 = i8befe95a94bef25a(l, lid0, t427, x65);
											}
											let t435: R<1>;
											let t436 = bits(&t427);
											if t436.count_ones() <= 2 {
												let t437 = core::mem::transmute::<R<1>, [u32; 16]>(x65);
												let mut t438 = [0u32; 16];
												let mut t439 = t436;
												while t439 != 0 {
													let j = t439.trailing_zeros() as usize;
													t439 &= t439 - 1;
													let t440 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t437[j]);
													t438[j] = t440;
												}
												t435 = core::mem::transmute::<[u32; 16], R<1>>(t438);
											} else {
												t435 = i417e6678c131dda1(l, lid0, t427, x65);
											}
											let t441: R<1>;
											let t442 = bits(&t427);
											if t442.count_ones() <= 2 {
												let t443 = core::mem::transmute::<R<1>, [u32; 16]>(t435);
												let mut t444 = [0u32; 16];
												let mut t445 = t442;
												while t445 != 0 {
													let j = t445.trailing_zeros() as usize;
													t445 &= t445 - 1;
													let t446 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t443[j]);
													t444[j] = t446;
												}
												t441 = core::mem::transmute::<[u32; 16], R<1>>(t444);
											} else {
												t441 = i353605ab1b6da8e1(l, lid0, t427, t435);
											}
											let t447: R<1> = R([vceqq_u32(t429[0], t441[0])]);
											t428 = R([vbslq_u32(t427[0], t447[0], t428[0])]);
										}
										let t448: R<1> = R([vandq_u32(t414[0], t428[0])]);
										{
											x61 = R([vbslq_u32(t448[0], x65[0], x61[0])]);
										}
									}
								}
							}
							let t449: R<1> = R([vcneq_u32(x61[0], t1[0])]);
							let t450: R<1> = R([vandq_u32(t385[0], t449[0])]);
							{
								let t451: R<1>;
								let t452 = bits(&t450);
								if t452.count_ones() <= 2 {
									let t453 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
									let mut t454 = [0u32; 16];
									let mut t455 = t452;
									while t455 != 0 {
										let j = t455.trailing_zeros() as usize;
										t455 &= t455 - 1;
										let t456 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t453[j]);
										t454[j] = t456;
									}
									t451 = core::mem::transmute::<[u32; 16], R<1>>(t454);
								} else {
									t451 = iede3aa064b7dd162(l, lid0, t450, x61);
								}
								x59 = R([vbslq_u32(t450[0], t451[0], x59[0])]);
							}
							let t457: R<1> = R([vbicq_u32(t385[0], t449[0])]);
							{
								let t458 = splat(6u32);
								let t459: R<1> = R([vceqq_u32(x51[0], t458[0])]);
								let t460: R<1> = R([vandq_u32(x8[0], t459[0])]);
								let t461: R<1> = R([vmvnq_u32(t460[0])]);
								let t462: R<1> = R([vorrq_u32(t461[0], x42[0])]);
								let t463: R<1> = R([vandq_u32(t457[0], t462[0])]);
								{
									x58 = R([vbslq_u32(t463[0], x22[0], x58[0])]);
									x59 = R([vbslq_u32(t463[0], x22[0], x59[0])]);
									let t464 = x22;
									x22 = R([vsubq_u32(x22[0], t463[0])]);
								}
							}
						}
						let t465: R<1> = R([vmulq_u32(t51[0], x21[0])]);
						let t466: R<1> = R([vaddq_u32(x4[0], t465[0])]);
						let t467 = words1(t466);
						stj_u32(t381, x52, |j| (x1 as *mut u8).add(t467[j] as usize * 1));
						let t468: R<1> = R([x40[0]]);
						let t469: R<1> = R([vaddq_u32(x21[0], t8[0])]);
						let t470: R<1> = R([vmulq_u32(t51[0], t469[0])]);
						let t471: R<1> = R([vaddq_u32(x4[0], t470[0])]);
						let t472 = words1(t471);
						stj_u32(t381, t468, |j| (x1 as *mut u8).add(t472[j] as usize * 1));
						let t473: R<1> = R([vaddq_u32(x21[0], t9[0])]);
						let t474: R<1> = R([vmulq_u32(t51[0], t473[0])]);
						let t475: R<1> = R([vaddq_u32(x4[0], t474[0])]);
						let t476 = words1(t475);
						stj_u32(t381, x41, |j| (x1 as *mut u8).add(t476[j] as usize * 1));
						let t477: R<1> = R([vshlq_u32(x44[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t478: R<1> = R([vorrq_u32(x53[0], t477[0])]);
						let t479: R<1> = R([vshlq_u32(x54[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t480: R<1> = R([vorrq_u32(t478[0], t479[0])]);
						let t481 = splat(3u32);
						let t482: R<1> = R([vaddq_u32(x21[0], t481[0])]);
						let t483: R<1> = R([vmulq_u32(t51[0], t482[0])]);
						let t484: R<1> = R([vaddq_u32(x4[0], t483[0])]);
						let t485 = words1(t484);
						stj_u32(t381, t480, |j| (x1 as *mut u8).add(t485[j] as usize * 1));
						let t486: R<1> = R([x37[0]]);
						let t487: R<1> = R([vaddq_u32(x21[0], t51[0])]);
						let t488: R<1> = R([vmulq_u32(t51[0], t487[0])]);
						let t489: R<1> = R([vaddq_u32(x4[0], t488[0])]);
						let t490 = words1(t489);
						stj_u32(t381, t486, |j| (x1 as *mut u8).add(t490[j] as usize * 1));
						let t491: R<1> = R([x38[0]]);
						let t492: R<1> = R([vaddq_u32(x21[0], t230[0])]);
						let t493: R<1> = R([vmulq_u32(t51[0], t492[0])]);
						let t494: R<1> = R([vaddq_u32(x4[0], t493[0])]);
						let t495 = words1(t494);
						stj_u32(t381, t491, |j| (x1 as *mut u8).add(t495[j] as usize * 1));
						let t496 = splat(6u32);
						let t497: R<1> = R([vaddq_u32(x21[0], t496[0])]);
						let t498: R<1> = R([vmulq_u32(t51[0], t497[0])]);
						let t499: R<1> = R([vaddq_u32(x4[0], t498[0])]);
						let t500 = words1(t499);
						stj_u32(t381, x58, |j| (x1 as *mut u8).add(t500[j] as usize * 1));
						x66 = t7;
						x67 = 0u32;
						let mut t501 = t381;
						loop {
							let t502 = splat(x67);
							let t503: R<1> = R([vcltq_u32(t502[0], x41[0])]);
							t501 = R([vandq_u32(t501[0], t503[0])]);
							if !any(&t501) { break; }
							let t504 = splat(x67);
							x68 = i99734fffbbb13c35(l, lid0, t501, x0, x5, x6, x37, x38, t504);
							let t505 = cat_w(lo(x68), Z1);
							x70 = i99ff6976682a4add(l, lid0, t501, x0, x5, t505, &mut x69);
							x71 = t7;
							let t506: R<1> = R([vaddq_u32(x21[0], t55[0])]);
							let t507 = splat(4u32.wrapping_mul(x67));
							x72 = R([vaddq_u32(t506[0], t507[0])]);
							let t508: R<1> = R([vmulq_u32(t51[0], x72[0])]);
							let t509: R<1> = R([vaddq_u32(x4[0], t508[0])]);
							let t510 = words1(t509);
							stj_u32(t501, t7, |j| (x1 as *mut u8).add(t510[j] as usize * 1));
							let t511: R<1> = R([vceqq_u32(x70[0], t8[0])]);
							let t512: R<1> = R([vandq_u32(t501[0], t511[0])]);
							if any(&t512) {
								let t513: R<1>;
								let t514 = bits(&t512);
								if t514.count_ones() <= 2 {
									let t515 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t516 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
									let t517 = core::mem::transmute::<R<2>, [u32; 32]>(x69);
									let mut t518 = [0u32; 16];
									let mut t519 = t514;
									while t519 != 0 {
										let j = t519.trailing_zeros() as usize;
										t519 &= t519 - 1;
										let t520 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t515[j], t516[j], ((t517[16 + j] as u64) << 32 | t517[j] as u64) as i64);
										t518[j] = t520;
									}
									t513 = core::mem::transmute::<[u32; 16], R<1>>(t518);
								} else {
									t513 = ib4ba6d4e10d9f135(l, lid0, t512, x1, x4, x72, x69);
								}
								x73 = t513;
								let t521: R<1> = R([vcneq_u32(x73[0], t1[0])]);
								let t522: R<1> = R([vcgeq_u32(x73[0], x21[0])]);
								let t523: R<1> = R([vandq_u32(t521[0], t522[0])]);
								let t524: R<1> = R([vandq_u32(t512[0], t523[0])]);
								if any(&t524) {
									x70 = R([vbslq_u32(t524[0], t481[0], x70[0])]);
									let t525: R<1> = R([vaddq_u32(x73[0], t8[0])]);
									let t526: R<1> = R([vmulq_u32(t51[0], t525[0])]);
									let t527: R<1> = R([vaddq_u32(x4[0], t526[0])]);
									let t528 = ix_on(t524, t527);
									let t529 = ld_u32(x1 as *const u8, t528, 1);
									x71 = R([vbslq_u32(t524[0], t529[0], x71[0])]);
								}
								let t530: R<1> = R([vbicq_u32(t512[0], t523[0])]);
								if any(&t530) {
									let t531: R<1> = R([vcneq_u32(x73[0], t1[0])]);
									let t532: R<1> = R([vandq_u32(t530[0], t531[0])]);
									if any(&t532) {
										x70 = R([vbslq_u32(t532[0], t9[0], x70[0])]);
										let t533: R<1> = R([vaddq_u32(x73[0], t8[0])]);
										let t534: R<1> = R([vmulq_u32(t51[0], t533[0])]);
										let t535: R<1> = R([vaddq_u32(x4[0], t534[0])]);
										let t536 = ix_on(t532, t535);
										let t537 = ld_u32(x1 as *const u8, t536, 1);
										x71 = R([vbslq_u32(t532[0], t537[0], x71[0])]);
									}
									let t538: R<1> = R([vbicq_u32(t530[0], t531[0])]);
									{
										let t539: R<1> = R([vcneq_u32(x51[0], t1[0])]);
										let t540: R<1> = R([vandq_u32(x8[0], t539[0])]);
										let t541 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t542: R<1> = R([vandq_u32(t540[0], t541[0])]);
										let t543: R<1> = R([vandq_u32(t538[0], t542[0])]);
										{
											let t544: R<1>;
											let t545 = bits(&t543);
											if t545.count_ones() <= 2 {
												let mut t546 = [0u32; 16];
												let mut t547 = t545;
												while t547 != 0 {
													let j = t547.trailing_zeros() as usize;
													t547 &= t547 - 1;
													let t548 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t546[j] = t548;
												}
												t544 = core::mem::transmute::<[u32; 16], R<1>>(t546);
											} else {
												let t549 = ia74b283322bfa4b0(l, lid0, t543, 255u32, 255u32, 0u32);
												t544 = splat(t549);
											}
											x71 = R([vbslq_u32(t543[0], t544[0], x71[0])]);
										}
										let t550: R<1> = R([vbicq_u32(t538[0], t542[0])]);
										{
											let t551: R<1> = R([vceqq_u32(x51[0], t1[0])]);
											let mut t552 = Z1;
											let t553: R<1> = R([vandq_u32(t550[0], t551[0])]);
											let t554: R<1> = R([vbicq_u32(t550[0], t551[0])]);
											{
												let t555 = splat(254u32);
												t552 = R([vbslq_u32(t553[0], t555[0], t552[0])]);
											}
											{
												t552 = R([vbslq_u32(t554[0], x51[0], t552[0])]);
											}
											let t556: R<1>;
											let t557 = bits(&t550);
											if t557.count_ones() <= 2 {
												let t558 = core::mem::transmute::<R<1>, [u32; 16]>(x59);
												let t559 = core::mem::transmute::<R<1>, [u32; 16]>(t552);
												let mut t560 = [0u32; 16];
												let mut t561 = t557;
												while t561 != 0 {
													let j = t561.trailing_zeros() as usize;
													t561 &= t561 - 1;
													let t562 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t558[j], t559[j], x67);
													t560[j] = t562;
												}
												t556 = core::mem::transmute::<[u32; 16], R<1>>(t560);
											} else {
												t556 = i0ccbb6aa19eaf48c(l, lid0, t550, x59, t552, x67);
											}
											x71 = R([vbslq_u32(t550[0], t556[0], x71[0])]);
										}
									}
								}
							}
							let t563: R<1> = R([vceqq_u32(x70[0], t9[0])]);
							let t564: R<1> = R([vceqq_u32(x70[0], t51[0])]);
							let t565: R<1> = R([vorrq_u32(t563[0], t564[0])]);
							let t566: R<1> = R([vceqq_u32(x70[0], t230[0])]);
							let t567: R<1> = R([vorrq_u32(t565[0], t566[0])]);
							let t568: R<1> = R([vandq_u32(t501[0], t567[0])]);
							{
								let t569 = splat(1u32.wrapping_shl(x67 as u32));
								let t570: R<1> = R([vorrq_u32(x66[0], t569[0])]);
								x66 = R([vbslq_u32(t568[0], t570[0], x66[0])]);
							}
							let t571: R<1> = R([vmulq_u32(t51[0], x72[0])]);
							let t572: R<1> = R([vaddq_u32(x4[0], t571[0])]);
							let t573 = words1(t572);
							stj_u32(t501, x70, |j| (x1 as *mut u8).add(t573[j] as usize * 1));
							let t574: R<1> = R([vaddq_u32(x72[0], t8[0])]);
							let t575: R<1> = R([vmulq_u32(t51[0], t574[0])]);
							let t576: R<1> = R([vaddq_u32(x4[0], t575[0])]);
							let t577 = words1(t576);
							stj_u32(t501, x71, |j| (x1 as *mut u8).add(t577[j] as usize * 1));
							let t578: R<1> = R([x69[0]]);
							let t579: R<1> = R([vaddq_u32(x72[0], t9[0])]);
							let t580: R<1> = R([vmulq_u32(t51[0], t579[0])]);
							let t581: R<1> = R([vaddq_u32(x4[0], t580[0])]);
							let t582 = words1(t581);
							stj_u32(t501, t578, |j| (x1 as *mut u8).add(t582[j] as usize * 1));
							let t583 = shr64(x69, 32u64 as u32);
							let t584: R<1> = R([t583[0]]);
							let t585: R<1> = R([vaddq_u32(x72[0], t481[0])]);
							let t586: R<1> = R([vmulq_u32(t51[0], t585[0])]);
							let t587: R<1> = R([vaddq_u32(x4[0], t586[0])]);
							let t588 = words1(t587);
							stj_u32(t501, t584, |j| (x1 as *mut u8).add(t588[j] as usize * 1));
							let t589: R<1> = R([vandq_u32(t501[0], live[0])]);
							let t590 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t591 = splat(7u32);
						let t592: R<1> = R([vaddq_u32(x21[0], t591[0])]);
						let t593: R<1> = R([vmulq_u32(t51[0], t592[0])]);
						let t594: R<1> = R([vaddq_u32(x4[0], t593[0])]);
						let t595 = words1(t594);
						stj_u32(t381, x66, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
						let t596: R<1> = R([vmulq_u32(t51[0], x41[0])]);
						let t597: R<1> = R([vaddq_u32(t55[0], t596[0])]);
						let t598: R<1> = R([vaddq_u32(x21[0], t597[0])]);
						x21 = R([vbslq_u32(t381[0], t598[0], x21[0])]);
						let t599 = ne64(x39, x9);
						let t600: R<1> = R([vandq_u32(t381[0], t599[0])]);
						{
							let t601 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = R([vbslq_u32(t600[0], t601[0], x24[0])]);
						}
					}
				}
				let t602: R<1> = R([vandq_u32(t212[0], live[0])]);
				let t603 = x35;
				x35 = x35.wrapping_add(1u32);
				t212 = R([vandq_u32(t212[0], live[0])]);
			}
			if any(&live) {
				let t604: R<1> = R([vandq_u32(live[0], x19[0])]);
				if any(&t604) {
					let t605: R<1> = R([vmulq_u32(t51[0], x21[0])]);
					let t606: R<1> = R([vaddq_u32(x4[0], t605[0])]);
					let t607 = words1(t606);
					stj_u32(t604, t55, |j| (x1 as *mut u8).add(t607[j] as usize * 1));
					let t608: R<1> = R([x7[0]]);
					let t609: R<1> = R([vaddq_u32(x21[0], t8[0])]);
					let t610: R<1> = R([vmulq_u32(t51[0], t609[0])]);
					let t611: R<1> = R([vaddq_u32(x4[0], t610[0])]);
					let t612 = words1(t611);
					stj_u32(t604, t608, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
					let t613: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t614: R<1> = R([vmulq_u32(t51[0], t613[0])]);
					let t615: R<1> = R([vaddq_u32(x4[0], t614[0])]);
					let t616 = words1(t615);
					stj_u32(t604, t7, |j| (x1 as *mut u8).add(t616[j] as usize * 1));
					let t617 = splat(3u32);
					let t618: R<1> = R([vaddq_u32(x21[0], t617[0])]);
					let t619: R<1> = R([vmulq_u32(t51[0], t618[0])]);
					let t620: R<1> = R([vaddq_u32(x4[0], t619[0])]);
					let t621 = splat(255u32);
					let t622 = words1(t620);
					stj_u32(t604, t621, |j| (x1 as *mut u8).add(t622[j] as usize * 1));
					let t623: R<1> = R([vaddq_u32(x21[0], t51[0])]);
					let t624: R<1> = R([vmulq_u32(t51[0], t623[0])]);
					let t625: R<1> = R([vaddq_u32(x4[0], t624[0])]);
					let t626 = words1(t625);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t626[j] as usize * 1));
					let t627 = splat(5u32);
					let t628: R<1> = R([vaddq_u32(x21[0], t627[0])]);
					let t629: R<1> = R([vmulq_u32(t51[0], t628[0])]);
					let t630: R<1> = R([vaddq_u32(x4[0], t629[0])]);
					let t631 = words1(t630);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t631[j] as usize * 1));
					let t632 = splat(6u32);
					let t633: R<1> = R([vaddq_u32(x21[0], t632[0])]);
					let t634: R<1> = R([vmulq_u32(t51[0], t633[0])]);
					let t635: R<1> = R([vaddq_u32(x4[0], t634[0])]);
					let t636 = words1(t635);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t636[j] as usize * 1));
					let t637 = splat(7u32);
					let t638: R<1> = R([vaddq_u32(x21[0], t637[0])]);
					let t639: R<1> = R([vmulq_u32(t51[0], t638[0])]);
					let t640: R<1> = R([vaddq_u32(x4[0], t639[0])]);
					let t641 = words1(t640);
					stj_u32(t604, t7, |j| (x1 as *mut u8).add(t641[j] as usize * 1));
					let t642: R<1> = R([vaddq_u32(x4[0], t81[0])]);
					let t643 = words1(t642);
					stj_u32(t604, x22, |j| (x1 as *mut u8).add(t643[j] as usize * 1));
					res = R([vbslq_u32(t604[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t604[0])]);
				}
				if any(&live) {
					let t644: R<1> = R([vmulq_u32(t51[0], x21[0])]);
					let t645: R<1> = R([vaddq_u32(x4[0], t644[0])]);
					let t646 = splat(6u32);
					let t647 = words1(t645);
					stj_u32(live, t646, |j| (x1 as *mut u8).add(t647[j] as usize * 1));
					let t648: R<1> = R([x7[0]]);
					let t649: R<1> = R([vaddq_u32(x21[0], t8[0])]);
					let t650: R<1> = R([vmulq_u32(t51[0], t649[0])]);
					let t651: R<1> = R([vaddq_u32(x4[0], t650[0])]);
					let t652 = words1(t651);
					stj_u32(live, t648, |j| (x1 as *mut u8).add(t652[j] as usize * 1));
					let t653: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t654: R<1> = R([vmulq_u32(t51[0], t653[0])]);
					let t655: R<1> = R([vaddq_u32(x4[0], t654[0])]);
					let t656 = words1(t655);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t656[j] as usize * 1));
					let t657 = splat(3u32);
					let t658: R<1> = R([vaddq_u32(x21[0], t657[0])]);
					let t659: R<1> = R([vmulq_u32(t51[0], t658[0])]);
					let t660: R<1> = R([vaddq_u32(x4[0], t659[0])]);
					let t661 = splat(255u32);
					let t662 = words1(t660);
					stj_u32(live, t661, |j| (x1 as *mut u8).add(t662[j] as usize * 1));
					let t663: R<1> = R([vaddq_u32(x21[0], t51[0])]);
					let t664: R<1> = R([vmulq_u32(t51[0], t663[0])]);
					let t665: R<1> = R([vaddq_u32(x4[0], t664[0])]);
					let t666 = words1(t665);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t666[j] as usize * 1));
					let t667 = splat(5u32);
					let t668: R<1> = R([vaddq_u32(x21[0], t667[0])]);
					let t669: R<1> = R([vmulq_u32(t51[0], t668[0])]);
					let t670: R<1> = R([vaddq_u32(x4[0], t669[0])]);
					let t671 = words1(t670);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t671[j] as usize * 1));
					let t672: R<1> = R([vaddq_u32(x21[0], t646[0])]);
					let t673: R<1> = R([vmulq_u32(t51[0], t672[0])]);
					let t674: R<1> = R([vaddq_u32(x4[0], t673[0])]);
					let t675 = words1(t674);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t675[j] as usize * 1));
					x74 = t7;
					x75 = 0u32;
					let mut t676 = live;
					loop {
						let t677 = splat(x75);
						let t678: R<1> = R([vcltq_u32(t677[0], x20[0])]);
						t676 = R([vandq_u32(t676[0], t678[0])]);
						if !any(&t676) { break; }
						let t679 = splat64(((-1i32) as i64) as u64);
						let t680 = splat64(((-1i32) as i64) as u64);
						let t681 = splat(x75);
						x76 = i99734fffbbb13c35(l, lid0, t676, x0, x5, x6, t679, t680, t681);
						let t682: R<1> = R([vceqq_u32(x76[0], t1[0])]);
						let t683: R<1> = R([vandq_u32(t676[0], t682[0])]);
						{
							res = R([vbslq_u32(t683[0], t55[0], res[0])]);
							live = R([vbicq_u32(live[0], t683[0])]);
						}
						let t684: R<1> = R([vandq_u32(t676[0], live[0])]);
						if any(&t684) {
							let t685 = cat_w(lo(x76), Z1);
							x78 = i99ff6976682a4add(l, lid0, t684, x0, x5, t685, &mut x77);
							x79 = t7;
							let t686: R<1> = R([vaddq_u32(x21[0], t55[0])]);
							let t687 = splat(4u32.wrapping_mul(x75));
							x80 = R([vaddq_u32(t686[0], t687[0])]);
							let t688: R<1> = R([vceqq_u32(x78[0], t8[0])]);
							let t689: R<1> = R([vandq_u32(t684[0], t688[0])]);
							if any(&t689) {
								let t690: R<1>;
								let t691 = bits(&t689);
								if t691.count_ones() <= 2 {
									let t692 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t693 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t694 = core::mem::transmute::<R<2>, [u32; 32]>(x77);
									let mut t695 = [0u32; 16];
									let mut t696 = t691;
									while t696 != 0 {
										let j = t696.trailing_zeros() as usize;
										t696 &= t696 - 1;
										let t697 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t692[j], t693[j], ((t694[16 + j] as u64) << 32 | t694[j] as u64) as i64);
										t695[j] = t697;
									}
									t690 = core::mem::transmute::<[u32; 16], R<1>>(t695);
								} else {
									t690 = ib4ba6d4e10d9f135(l, lid0, t689, x1, x4, x21, x77);
								}
								x81 = t690;
								let t698: R<1> = R([vceqq_u32(x81[0], t1[0])]);
								let t699: R<1> = R([vandq_u32(t689[0], t698[0])]);
								{
									res = R([vbslq_u32(t699[0], t646[0], res[0])]);
									live = R([vbicq_u32(live[0], t699[0])]);
								}
								let t700: R<1> = R([vandq_u32(t689[0], live[0])]);
								if any(&t700) {
									x78 = R([vbslq_u32(t700[0], t9[0], x78[0])]);
									let t701: R<1> = R([vaddq_u32(x81[0], t8[0])]);
									let t702: R<1> = R([vmulq_u32(t51[0], t701[0])]);
									let t703: R<1> = R([vaddq_u32(x4[0], t702[0])]);
									let t704 = ix_on(t700, t703);
									let t705 = ld_u32(x1 as *const u8, t704, 1);
									x79 = R([vbslq_u32(t700[0], t705[0], x79[0])]);
								}
							}
							let t706: R<1> = R([vbicq_u32(t684[0], t688[0])]);
							if any(&t706) {
								let t707: R<1> = R([vceqq_u32(x78[0], t646[0])]);
								let t708: R<1> = R([vandq_u32(t706[0], t707[0])]);
								{
									res = R([vbslq_u32(t708[0], t646[0], res[0])]);
									live = R([vbicq_u32(live[0], t708[0])]);
								}
								let t709: R<1> = R([vbicq_u32(t706[0], t707[0])]);
								if any(&t709) {
									let t710: R<1> = R([vceqq_u32(x78[0], t7[0])]);
									let t711: R<1> = R([vandq_u32(t709[0], t710[0])]);
									{
										res = R([vbslq_u32(t711[0], t55[0], res[0])]);
										live = R([vbicq_u32(live[0], t711[0])]);
									}
								}
							}
							let t712: R<1> = R([vandq_u32(t684[0], live[0])]);
							if any(&t712) {
								let t713 = splat(1u32.wrapping_shl(x75 as u32));
								let t714: R<1> = R([vorrq_u32(x74[0], t713[0])]);
								x74 = R([vbslq_u32(t712[0], t714[0], x74[0])]);
								let t715: R<1> = R([vmulq_u32(t51[0], x80[0])]);
								let t716: R<1> = R([vaddq_u32(x4[0], t715[0])]);
								let t717 = words1(t716);
								stj_u32(t712, x78, |j| (x1 as *mut u8).add(t717[j] as usize * 1));
								let t718: R<1> = R([vaddq_u32(x80[0], t8[0])]);
								let t719: R<1> = R([vmulq_u32(t51[0], t718[0])]);
								let t720: R<1> = R([vaddq_u32(x4[0], t719[0])]);
								let t721 = words1(t720);
								stj_u32(t712, x79, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
								let t722: R<1> = R([x77[0]]);
								let t723: R<1> = R([vaddq_u32(x80[0], t9[0])]);
								let t724: R<1> = R([vmulq_u32(t51[0], t723[0])]);
								let t725: R<1> = R([vaddq_u32(x4[0], t724[0])]);
								let t726 = words1(t725);
								stj_u32(t712, t722, |j| (x1 as *mut u8).add(t726[j] as usize * 1));
								let t727 = shr64(x77, 32u64 as u32);
								let t728: R<1> = R([t727[0]]);
								let t729: R<1> = R([vaddq_u32(x80[0], t657[0])]);
								let t730: R<1> = R([vmulq_u32(t51[0], t729[0])]);
								let t731: R<1> = R([vaddq_u32(x4[0], t730[0])]);
								let t732 = words1(t731);
								stj_u32(t712, t728, |j| (x1 as *mut u8).add(t732[j] as usize * 1));
							}
						}
						let t733: R<1> = R([vandq_u32(t676[0], live[0])]);
						let t734 = x75;
						x75 = x75.wrapping_add(1u32);
						t676 = R([vandq_u32(t676[0], live[0])]);
					}
					if any(&live) {
						let t735 = splat(7u32);
						let t736: R<1> = R([vaddq_u32(x21[0], t735[0])]);
						let t737: R<1> = R([vmulq_u32(t51[0], t736[0])]);
						let t738: R<1> = R([vaddq_u32(x4[0], t737[0])]);
						let t739 = words1(t738);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t739[j] as usize * 1));
						let t740: R<1> = R([vaddq_u32(x4[0], t81[0])]);
						let t741 = words1(t740);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t741[j] as usize * 1));
						res = R([vbslq_u32(live[0], t7[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `rr_string`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d4fb06724ee227a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i27f94065a738a2b7(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i925df3a2d2868c91(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t10 = splat(2u32);
	let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vorrq_u32(t8[0], t11[0])]);
	let t13: R<1> = R([x3_8[0]]);
	let t14 = x3_0 + cat_w(t13, Z1);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vorrq_u32(t12[0], t17[0])]);
	let t19 = splat(1u32);
	let t20: R<1> = R([vsubq_u32(x3_12[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = x3_0 + cat_w(t21, Z1);
	let t23 = lda_u8(t22, live);
	let t24: R<1> = R([vcneq_u32(t23[0], t16[0])]);
	let t25: R<1> = R([vorrq_u32(t18[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z1;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t19[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t19[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
		let t35 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t35[j] != 0 { ((((t34[16 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 16];
		let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
		let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
		let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
		for j in 0..16 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 16];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = ibb85afdaf31f09d0(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
		} else {
			t46 = i0021d13ce57999c7(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t46[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d692dfd4793cfb8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned();
	return res;
}

/// `span_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dbf0ffad259971c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x1 & (!x4.wrapping_sub(1u32))) as i64;
	let t0: i32;
	if ((x3) == (0u32)) {
		t0 = 0i32;
	} else {
		t0 = (x2 as i64).wrapping_sub(x5).checked_div(x4 as i64).unwrap_or(0) as i32;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut i32).write_unaligned(t0);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x3);
}

/// `delta_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dc02ac9b1cf1bab(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t6 = [0u32; 32];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[16 + j] = (t9 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 32], R<2>>(t6);
		} else {
			t3 = i7869d1cc3d354961(l, lid0, t0, x0b, x0i, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<1>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i5d1a84841b8001f0(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				t19 = i4bc8ee0a7dc30743(l, lid0, t18, x4);
			}
			let t25: R<1> = R([vaddq_u32(x2[0], t19[0])]);
			res = R([vbslq_u32(t18[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t26) {
			let t27: R<1>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t30 = [0u32; 16];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				t27 = ifffd04008e69d207(l, lid0, t26, x4);
			}
			let t33: R<1> = R([vaddq_u32(x2[0], t27[0])]);
			x2 = R([vbslq_u32(t26[0], t33[0], x2[0])]);
			let t34: R<1>;
			let t35 = bits(&t26);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				t34 = i096028717b329210(l, lid0, t26, x4);
			}
			x3 = t34;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0de5c4f800d229fa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i4c7764cc3039627b(l, lid0, live, x0, x1, x2, x3);
	let t1 = ibf7fe24b3024f90c(l, lid0, live, x0, x1, x2, x3);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `wv_xvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e0cef495bb0cbd5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = ix_on(live, t2);
	let t6 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t5, 256);
	let t7 = ix_on(live, t2);
	let t8 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t7, 256);
	let t9 = ix_on(live, t2);
	let t10 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t9, 256);
	let t11 = Z1;
	let t12 = i5eb6b67aede8ef98(l, lid0, live, t8, t10, t11);
	let t13: R<1> = R([t12[0]]);
	let t14 = t6 + cat_w(t13, Z1);
	let t15 = lda_u32(t14, live);
	x4 = i6d90ad42250f2b25(l, lid0, live, t4, t15, x2);
	let t16 = ix_on(live, t2);
	let t17 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t16, 256);
	let t18 = ix_on(live, t2);
	let t19 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t18, 256);
	let t20 = i7c06c1558ed043dc(l, lid0, live, t19, x4);
	x5 = id498eff907f92423(l, lid0, live, t17, t20);
	let t21 = ix_on(live, t2);
	let t22 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t21, 256);
	let t23 = i4e7f85ed6c92bde8(l, lid0, live, t22, x4);
	let t24 = splat(2u32);
	let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
	let mut t26 = Z1;
	let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
	if any(&t27) {
		let t29 = ix_on(t27, t2);
		let t30 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t29, 256);
		let t31: R<1>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t30);
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t35 = [0u32; 16];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t38 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t37, t34[j]);
				t35[j] = t38;
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t35);
		} else {
			t31 = i0cf6bfea34c9fcbb(l, lid0, t27, t30, x0b.wrapping_add(208u64 as usize), x0i, x5);
		}
		t26 = R([vbslq_u32(t27[0], t31[0], t26[0])]);
	}
	{
		let t39 = splat(4294967295u32);
		t26 = R([vbslq_u32(t28[0], t39[0], t26[0])]);
	}
	x6 = t26;
	let t40 = splat(4294967295u32);
	let t41: R<1> = R([vcneq_u32(x6[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
	if any(&t42) {
		let t43: R<2>;
		let t44 = bits(&t42);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t46 = [0u32; 32];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t49 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t48, t45[j]);
				let t50: u64 = t49 as usize as u64;
				t46[j] = t50 as u32;
				t46[16 + j] = (t50 >> 32) as u32;
			}
			t43 = core::mem::transmute::<[u32; 32], R<2>>(t46);
		} else {
			t43 = if9fed1566d49fb25(l, lid0, t42, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x6);
		}
		let t51 = ix_on(t42, t2);
		let t52 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t51, 256);
		let t53 = ix_on(t42, t2);
		let t54 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t53, 256);
		let t55 = ix_on(t42, t2);
		let t56 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t55, 256);
		let t57 = splat(4u32);
		let t58: R<1> = R([vaddq_u32(t57[0], x2[0])]);
		let t59: R<1>;
		let t60 = bits(&t42);
		if t60.count_ones() <= 2 {
			let t61 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
			let t62 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t58);
			let mut t64 = [0u32; 16];
			let mut t65 = t60;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t61[16 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j], t63[j]);
				t64[j] = t66;
			}
			t59 = core::mem::transmute::<[u32; 16], R<1>>(t64);
		} else {
			t59 = i5eb6b67aede8ef98(l, lid0, t42, t54, t56, t58);
		}
		let t67: R<1> = R([t59[0]]);
		let t68 = t52 + cat_w(t67, Z1);
		let t69 = lda_u32(t68, t42);
		let t70: R<2>;
		let t71 = bits(&t42);
		if t71.count_ones() <= 2 {
			let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
			let t73 = core::mem::transmute::<R<1>, [u32; 16]>(t69);
			let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t75 = [0u32; 32];
			let mut t76 = t71;
			while t76 != 0 {
				let j = t76.trailing_zeros() as usize;
				t76 &= t76 - 1;
				let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], t74[j]);
				let t78: u64 = t77 as u64;
				t75[j] = t78 as u32;
				t75[16 + j] = (t78 >> 32) as u32;
			}
			t70 = core::mem::transmute::<[u32; 32], R<2>>(t75);
		} else {
			t70 = ida10d64194e4ab8c(l, lid0, t42, t43, t69, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t42[0], t70[r], res[r])));
		live = R([vbicq_u32(live[0], t42[0])]);
	}
	if any(&live) {
		let t79 = ix_on(live, t2);
		let t80 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t79, 256);
		let t81 = ix_on(live, t2);
		let t82 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t81, 256);
		let t83 = ix_on(live, t2);
		let t84 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t83, 256);
		let t85: R<1>;
		let t86 = bits(&live);
		if t86.count_ones() <= 2 {
			let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t82);
			let t88 = core::mem::transmute::<R<1>, [u32; 16]>(t84);
			let mut t89 = [0u32; 16];
			let mut t90 = t86;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
				t89[j] = t91;
			}
			t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
		} else {
			t85 = i5eb6b67aede8ef98(l, lid0, live, t82, t84, t24);
		}
		let t92: R<1> = R([t85[0]]);
		let t93 = t80 + cat_w(t92, Z1);
		x7 = lda_u32(t93, live);
		let t94 = ix_on(live, t2);
		let t95 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t94, 256);
		let t96: R<1>;
		let t97 = bits(&live);
		if t97.count_ones() <= 2 {
			let t98 = core::mem::transmute::<R<2>, [u32; 32]>(t95);
			let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t100 = [0u32; 16];
			let mut t101 = t97;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t98[16 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8, t99[j]);
				t100[j] = t102;
			}
			t96 = core::mem::transmute::<[u32; 16], R<1>>(t100);
		} else {
			t96 = i4e7f85ed6c92bde8(l, lid0, live, t95, x4);
		}
		let t103: R<1> = R([vceqq_u32(t96[0], t24[0])]);
		let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
		let mut t105: R<1> = t103;
		if any(&t104) {
			let t106 = ix_on(t104, t2);
			let t107 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t106, 256);
			let t108: R<1>;
			let t109 = bits(&t104);
			if t109.count_ones() <= 2 {
				let t110 = core::mem::transmute::<R<2>, [u32; 32]>(t107);
				let t111 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t112 = [0u32; 16];
				let mut t113 = t109;
				while t113 != 0 {
					let j = t113.trailing_zeros() as usize;
					t113 &= t113 - 1;
					let t114 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t110[16 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8, t111[j]);
					t112[j] = if t114 { u32::MAX } else { 0 };
				}
				t108 = core::mem::transmute::<[u32; 16], R<1>>(t112);
			} else {
				t108 = i9b718872bf565273(l, lid0, t104, t107, x4);
			}
			t105 = R([vbslq_u32(t104[0], t108[0], t105[0])]);
		}
		let t115: R<1> = R([vandq_u32(live[0], t105[0])]);
		{
			let t116: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
			x7 = R([vbslq_u32(t115[0], t116[0], x7[0])]);
		}
		let t117 = ix_on(live, t2);
		let t118 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t117, 256);
		let t119 = ix_on(live, t2);
		let t120 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t119, 256);
		let t121 = ix_on(live, t2);
		let t122 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t121, 256);
		let t123 = splat(4u32);
		let t124: R<1> = R([vaddq_u32(t123[0], x2[0])]);
		let t125: R<1>;
		let t126 = bits(&live);
		if t126.count_ones() <= 2 {
			let t127 = core::mem::transmute::<R<2>, [u32; 32]>(t120);
			let t128 = core::mem::transmute::<R<1>, [u32; 16]>(t122);
			let t129 = core::mem::transmute::<R<1>, [u32; 16]>(t124);
			let mut t130 = [0u32; 16];
			let mut t131 = t126;
			while t131 != 0 {
				let j = t131.trailing_zeros() as usize;
				t131 &= t131 - 1;
				let t132 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t127[16 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t128[j], t129[j]);
				t130[j] = t132;
			}
			t125 = core::mem::transmute::<[u32; 16], R<1>>(t130);
		} else {
			t125 = i5eb6b67aede8ef98(l, lid0, live, t120, t122, t124);
		}
		let t133: R<1> = R([t125[0]]);
		let t134 = t118 + cat_w(t133, Z1);
		x8 = lda_u32(t134, live);
		let t135 = ix_on(live, t2);
		let t136 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t135, 256);
		let t137: R<1>;
		let t138 = bits(&live);
		if t138.count_ones() <= 2 {
			let t139 = core::mem::transmute::<R<2>, [u32; 32]>(t136);
			let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t141 = [0u32; 16];
			let mut t142 = t138;
			while t142 != 0 {
				let j = t142.trailing_zeros() as usize;
				t142 &= t142 - 1;
				let t143: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t144 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t139[16 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t143, t140[j]);
				t141[j] = t144;
			}
			t137 = core::mem::transmute::<[u32; 16], R<1>>(t141);
		} else {
			t137 = i78c69e5467424192(l, lid0, live, t136, x0b.wrapping_add(208u64 as usize), x0i, x5);
		}
		x9 = t137;
		let t145 = splat(2147483648u32);
		let t146: R<1> = R([vandq_u32(x8[0], t145[0])]);
		let t147: R<1> = R([vcneq_u32(t146[0], t11[0])]);
		let t148: R<1> = R([vcneq_u32(x9[0], t40[0])]);
		let t149: R<1> = R([vandq_u32(t147[0], t148[0])]);
		let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
		if any(&t150) {
			let t151: R<2>;
			let t152 = bits(&t150);
			if t152.count_ones() <= 2 {
				let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t156 = [0u32; 32];
				let mut t157 = t152;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t159 = i25e1400d01b3b8af(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t158, t153[j], t154[j], t155[j]);
					let t160: u64 = t159 as u64;
					t156[j] = t160 as u32;
					t156[16 + j] = (t160 >> 32) as u32;
				}
				t151 = core::mem::transmute::<[u32; 32], R<2>>(t156);
			} else {
				t151 = i8c00adee742b0d8d(l, lid0, t150, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x9, x8, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t150[0], t151[r], res[r])));
			live = R([vbicq_u32(live[0], t150[0])]);
		}
		if any(&live) {
			let t161 = ix_on(live, t2);
			let t162 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t161, 256);
			let t163: R<1>;
			let t164 = bits(&live);
			if t164.count_ones() <= 2 {
				let t165 = core::mem::transmute::<R<2>, [u32; 32]>(t162);
				let t166 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t167 = [0u32; 16];
				let mut t168 = t164;
				while t168 != 0 {
					let j = t168.trailing_zeros() as usize;
					t168 &= t168 - 1;
					let t169 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t165[16 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, t166[j]);
					t167[j] = t169;
				}
				t163 = core::mem::transmute::<[u32; 16], R<1>>(t167);
			} else {
				t163 = i4e7f85ed6c92bde8(l, lid0, live, t162, x4);
			}
			let t170: R<1>;
			let t171 = bits(&live);
			if t171.count_ones() <= 2 {
				let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t173 = core::mem::transmute::<R<1>, [u32; 16]>(t163);
				let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t175 = [0u32; 16];
				let mut t176 = t171;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i1bd9421cf38d5430(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t172[j], t173[j], t174[j] as i32);
					t175[j] = t177;
				}
				t170 = core::mem::transmute::<[u32; 16], R<1>>(t175);
			} else {
				t170 = i3a2ca23612121d7f(l, lid0, live, x0b, x0i, x5, t163, x7);
			}
			x10 = t170;
			let t178 = ix_on(live, t2);
			let t179 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t178, 256);
			let t180 = i2fda5e62ad5113b8(l, lid0, live, x0b, x0i, t179, x5, x10, x8, x3);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t180[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_semi_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e0f73260e1875f0(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i2bd7fce4ae1c4a5d(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i2bd7fce4ae1c4a5d(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `kill_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e2a76dc9c2b1481(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x6 = x4.wrapping_mul(16u32);
	x7 = x5.checked_div(x6).unwrap_or(0).wrapping_mul(x6);
	x8 = x5.checked_div(x4).unwrap_or(0).wrapping_mul(x4);
	x9 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned();
	x10 = x7.wrapping_add(x5.wrapping_sub(x8));
	let t0: u32;
	if (((x3).wrapping_sub(x7)) < (x6)) {
		t0 = x3;
	} else {
		t0 = x7.wrapping_add(x6);
	}
	x11 = t0;
	x12 = x7;
	't1: loop {
		if !(x12 < x11) { break; }
		't2: {
			if ((x12) == (x8)) {
				break 't2;
			}
			x13 = x12;
			let t3: u32;
			if (((x11).wrapping_sub(x12)) < (x4)) {
				t3 = x11;
			} else {
				t3 = x12.wrapping_add(x4);
			}
			x14 = t3;
			loop {
				if !(x13 < x14) { break; }
				x15 = x13.wrapping_add(x14).checked_div(2u32).unwrap_or(0);
				let t4: u32 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x15)) as u64) as usize) as *const u32).read_unaligned();
				let t5 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, t4, x9);
				if t5 {
					x13 = x15.wrapping_add(1u32);
				} else {
					x14 = x15;
				}
			}
			x10 = x10.wrapping_add(x13.wrapping_sub(x12));
		}
		x12 = x12.wrapping_add(x4);
	}
	res = x10;
	return res;
}

/// `consolidate_stats_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e2ef705f09e246d(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = ic0fdfb1b08be2476(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ic0fdfb1b08be2476(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `k_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e2f8fc94ddb5f59(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1 = [0u8; 32];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_enc_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e36ee69ed2777f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = if9ee2fac816f33cf(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e3fe6cefe973e8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = i3263a9b19f7c8ac8(l, lid0, live, x0, x1);
	let t0 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = i9d717b69ec7f538a(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = i62d8bbccd25488cd(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = i6561659770e00fcd(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = idb16c44b2d552bb4(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = i5d1a84841b8001f0(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ee3717ada032319(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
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
		let t3 = i224deda631a1b958(l, lid0, t0, x0b, x0i, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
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
			x3 = x4_52;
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

/// `sk_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f21845251b93e01(l: &Launch, lid0: u32, x0: *const u8) -> u8 {
	let mut live = splat(u32::MAX);
	let mut res: u8 = 0;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) >= ((x0.wrapping_add(12usize) as *const u32).read_unaligned())) {
		(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
		res = 0u8;
		return res;
	}
	let t0 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	(x0.wrapping_add(8usize) as *mut u32).write_unaligned((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0 as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned();
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f5955efebbba53e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 4u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(24u32);
	let t5: R<1> = R([vmulq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x3 = t3 + cat_w(t6, Z1);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i9b1c3f4b861184ea(l, lid0, live, x3, t8, 8u32);
	let t10: R<1> = R([t9[0]]);
	x4 = x3 + cat_w(t10, Z1);
	let t11 = addrs_w(x4, live);
	x5 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t12 = splat(4095u32);
	x6 = R([vandq_u32(x1[0], t12[0])]);
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		res = icfc42eae69312c46(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t25 = splat(64u32);
	let t26: R<1> = R([vmulq_u32(t24[0], t25[0])]);
	let t27: R<1> = R([t26[0]]);
	let t28 = x4 + cat_w(t27, Z1);
	x7 = icfc42eae69312c46(l, lid0, live, t28, x6);
	let t29: R<1> = R([vmulq_u32(t23[0], x5[0])]);
	let t30: R<1> = R([vaddq_u32(t29[0], t16[0])]);
	let t31: R<1> = R([vmulq_u32(t30[0], t25[0])]);
	let t32: R<1> = R([t31[0]]);
	let t33 = x4 + cat_w(t32, Z1);
	x8 = icfc42eae69312c46(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 16] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<1> = R([t36[0]]);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `enc_raw`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fb47ee25aec4c1c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize).wrapping_add(184usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(240usize) as *const *const u8).read_unaligned();
    let a6: u32 = (x0.wrapping_add(240usize).wrapping_add(56usize) as *const u32).read_unaligned();
    let a7: u32 = (x0.wrapping_add(240usize).wrapping_add(64usize) as *const u32).read_unaligned();
    let a8: u32 = (x0.wrapping_add(240usize).wrapping_add(52usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = i309412617593cc5f(l, lid0, live, x0, a1.wrapping_add(x2), a2);
		return res;
	}
	if ((a0) == (1u32)) {
		let t0 = id074261748cb1de5(l, lid0, live, x0, a3, x2);
		let t1 = i45ced1c6e7bab206(l, lid0, live, a4, a3);
		res = i309412617593cc5f(l, lid0, live, x0, t0, t1);
		return res;
	}
	if ((a0) == (2u32)) {
		let t2 = id074261748cb1de5(l, lid0, live, x0, a3, x2);
		res = t2 as i64;
		return res;
	}
	if ((a0) == (3u32)) {
		res = (a5.wrapping_add((a6.wrapping_add(8u32.wrapping_mul(a3.wrapping_mul(a7).wrapping_add(x2))) as u64) as usize) as *const i64).read_unaligned();
		return res;
	}
	res = (a5.wrapping_add((a8.wrapping_add(4u32.wrapping_mul(a3.wrapping_mul(a7.wrapping_add(1u32)).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `enc_clear`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fe257a76abe5928(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		(x0.wrapping_add((x1.wrapping_add(x3) as u64) as usize) as *mut u32).write_unaligned(0u32);
		x3 = x3.wrapping_add(4u32);
	}
}

/// `chains_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ff92644581f276e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: u32 = 0;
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
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i4beacd899905866e(l, lid0, live, t0.as_ptr(), arg2);
		x35 = 0u32;
		x36 = 0u32;
		x37 = 0u32;
		x38 = 0u32;
		x39 = 0u32;
		loop {
			if !(x39 < x34) { break; }
			x40 = 1200u32.wrapping_add(16u32.wrapping_mul(x39));
			x41 = (x33.wrapping_add((x40.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x42 = (x33.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x35 = x35.wrapping_add(x41);
			x36 = x36.wrapping_add(x41.wrapping_mul((x33.wrapping_add((x40 as u64) as usize) as *const u32).read_unaligned()));
			let mut t12: bool = x41 > 0u32;
			if t12 {
				t12 = (x42 & 65535u32) > x37;
			}
			if t12 {
				x37 = x42 & 65535u32;
			}
			x38 = x38.wrapping_add(x41.wrapping_mul(x42.wrapping_shr(16u32 as u32)));
			let t13 = x39;
			x39 = x39.wrapping_add(1u32);
		}
		x43 = 16u32;
		loop {
			if !(x43 < 2u32.wrapping_mul(x38)) { break; }
			x43 = x43.wrapping_mul(2u32);
		}
		x44 = 1200u32.wrapping_add(16u32.wrapping_mul(x34)).wrapping_add(7u32) & (!7u32);
		x45 = x44.wrapping_add(8u32.wrapping_mul(x43));
		x46 = x45.wrapping_add(4u32.wrapping_mul(x35));
		x47 = x46.wrapping_add(4u32.wrapping_mul(x35)).wrapping_add(7u32) & (!7u32);
		x48 = x47.wrapping_add(4u32.wrapping_mul(x36));
		let t14 = i9aee94724eddf553(l, lid0, live, arg5, 10u32, x48 as u64);
		if !(t14) {
			return;
		}
		x49 = 0u32;
		x50 = x47;
		x51 = 0u32;
		loop {
			if !(x51 < x34) { break; }
			x52 = 1200u32.wrapping_add(16u32.wrapping_mul(x51));
			x53 = (x33.wrapping_add((x52 as u64) as usize) as *const u32).read_unaligned();
			x54 = (x33.wrapping_add((x52.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			(x33.wrapping_add((x52 as u64) as usize) as *mut u32).write_unaligned(x49);
			x55 = 0u32;
			loop {
				if !(x55 < x54) { break; }
				(x33.wrapping_add((x45.wrapping_add(4u32.wrapping_mul(x49)) as u64) as usize) as *mut u32).write_unaligned(x50);
				let t15 = x49;
				x49 = x49.wrapping_add(1u32);
				x50 = x50.wrapping_add(4u32.wrapping_mul(x53));
				let t16 = x55;
				x55 = x55.wrapping_add(1u32);
			}
			let t17 = x51;
			x51 = x51.wrapping_add(1u32);
		}
		x56 = 0u32;
		loop {
			if !(x56 < 2u32.wrapping_mul(x43)) { break; }
			(x33.wrapping_add((x44.wrapping_add(4u32.wrapping_mul(x56)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t18 = x56;
			x56 = x56.wrapping_add(1u32);
		}
		(x33.wrapping_add(448usize) as *mut u32).write_unaligned(x34);
		(x33.wrapping_add(452usize) as *mut u32).write_unaligned(x35);
		(x33.wrapping_add(456usize) as *mut u32).write_unaligned(x37);
		(x33.wrapping_add(480usize) as *mut u32).write_unaligned(x43);
		(x33.wrapping_add(484usize) as *mut u32).write_unaligned(x44);
		(x33.wrapping_add(488usize) as *mut u32).write_unaligned(x45);
		(x33.wrapping_add(504usize) as *mut u32).write_unaligned(x46);
		(x33.wrapping_add(492usize) as *mut u32).write_unaligned(x48);
	}
}


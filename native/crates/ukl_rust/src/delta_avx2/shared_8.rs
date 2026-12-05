//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i266083ce6bd7e15f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32, x3: R<2>) -> [[u8; 352]; 8] {
	let mut x4 = [[0u8; 352]; 8];
	let mut live = k;
	let mut res: [[u8; 352]; 8] = [[0u8; 352]; 8];
	if !any(&live) { return res; }
	let t0 = i93e8d22d65abe178(l, lid0, live, x0b, x0i, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t4[j] as usize * 352));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t6[j] as usize * 352));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `wv_writer`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i266138b07be78a8d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 3u32);
	if (((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) != (1610612737u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x6 = i9033b74275546b8b(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t1 = ic1ed42fd1b467e8a(l, lid0, live, x6);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], x6[0], t2[0])]);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a8d1968575724a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26b24159f134c81e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = iddf9ca741f902454(l, lid0, live, x0, x1);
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
		let t16 = i51ecf05e70658470(l, lid0, live, x0, t15);
		let t17 = words1(t3);
		stj_u32(live, t16, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(live, t3);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t18, 80);
		let t20 = ifffd04008e69d207(l, lid0, live, x2);
		let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
		let t22 = words1(t3);
		stj_u32(live, t21, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t22[j] as usize * 80));
		let t23 = x2 + splat64(344u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		let t26 = words1(t3);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = x2 + splat64(348u64);
		let t28: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
		let t30 = words1(t3);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = x2 + splat64(344u64);
		let t32: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t33 = t31 + splat64(48u64);
		let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
		let t35 = words1(t3);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t35[j] as usize * 80));
		let t36 = splat64(0u64);
		let t37 = words1(t3);
		stj_u64(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = Z1;
		let t39 = words1(t3);
		stj_u32(live, t38, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t39[j] as usize * 80));
		for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t40 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t41 = words1(t3);
	stj_u8(live, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t41[j] as usize * 80));
	let t42 = x2 + splat64(336u64);
	let t43: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t44 = ldj_u64(|j| (t43[j] as *const u8) as *const u8);
	let t45 = x2 + t44;
	let t46 = words1(t3);
	stj_u64(live, t45, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t46[j] as usize * 80));
	let t47 = x2 + splat64(344u64);
	let t48: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = words1(t3);
	stj_u64(live, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t51[j] as usize * 80));
	let t52 = x2 + splat64(352u64);
	let t53: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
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
	let t62: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
	let t64 = words1(t3);
	stj_u32(live, t63, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t64[j] as usize * 80));
	let t65 = ix_on(live, t3);
	let t66 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t65, 80);
	let t67 = Z1;
	let t68: R<1> = R([vcneq_u32(t66[0], t67[0])]);
	let t69 = x2 + splat64(392u64);
	let t70: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
	let t71 = ldj_u64(|j| (t70[j] as *const u8) as *const u8);
	let t72 = ne64(t71, splat64(0u64));
	let t73: R<1> = R([vandq_u32(t68[0], t72[0])]);
	let mut t74 = Z2;
	let t75: R<1> = R([vandq_u32(live[0], t73[0])]);
	let t76: R<1> = R([vbicq_u32(live[0], t73[0])]);
	{
		let t77 = x2 + splat64(392u64);
		let t78: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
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
	let t83 = i97e67a82281a670c(l, lid0, live, x2);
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
	let t102: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t103 = ldj_u32(|j| (t102[j] as *const u8) as *const u8);
	let t104 = words1(t3);
	stj_u32(live, t103, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t104[j] as usize * 80));
	let t105 = x2 + splat64(436u64);
	let t106: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t107 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
	let t108 = words1(t3);
	stj_u32(live, t107, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t108[j] as usize * 80));
	let t109 = x2 + splat64(432u64);
	let t110: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t111 = t109 + splat64(48u64);
	let t112: [usize; 8] = core::array::from_fn(|j| t110[j].wrapping_add(48u64 as u64 as usize));
	let t113 = words1(t3);
	stj_u64(live, t111, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t113[j] as usize * 80));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `sk_group_emit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26d9e7ada845adae(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, shared: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z1; 10];
	let mut x11 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[0])]);
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<1>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 8];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14: R<1> = R(core::array::from_fn(|r| vldw_u8((t13 as *const u8).add(8 * r))));
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(t15[0], x7[0])]);
			let t17: R<1> = R([vaddq_u32(t16[0], t10[0])]);
			let t18 = words1(t17);
			stjf_u8(t14, |j| (x1 as *mut u8).add(t18[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t19 = live;
		loop {
			let t20 = iota(x8);
			let t21 = splat(256u32);
			let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
			t19 = R([vandq_u32(t19[0], t22[0])]);
			if !any(&t19) { break; }
			let t23 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t24: R<1>;
			if all(&t19) {
				t24 = R(core::array::from_fn(|r| vldw_u8((t23 as *const u8).add(8 * r))));
			} else {
				let t25 = ix_on(t19, t20);
				t24 = ld_u8(x0.wrapping_add(80usize) as *const u8, t25, 1);
			}
			let t26 = splat(x2);
			let t27: R<1> = R([vaddq_u32(t26[0], x7[0])]);
			let t28: R<1> = R([vaddq_u32(t27[0], t20[0])]);
			let t29 = words1(t28);
			stj_u8(t19, t24, |j| (x1 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t19[0], live[0])]);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t31 = splat(256u32);
	x7 = R([vaddq_u32(x7[0], t31[0])]);
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t32 = iota(x10);
		let t33: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t34 = Z2;
		let t35: R<1> = R([vmvnq_u32(t33[0])]);
		if any(&t33) {
			let mut t36: R<1>;
			if all(&t33) {
				let t37 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t36 = R([vld1q_u32(t37.add(0))]);
			} else {
				let t38 = ix_on(t33, t32);
				let t39 = x0.wrapping_add(336usize) as *const u32;
				let mut t40 = Z1;
				let t41 = words1(t38);
				t40 = ldj_u32(|j| t39.add(t41[j] as usize) as *const u8);
				t36 = t40;
			}
			let t42 = sx64(t36);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i421b93e78ad0d1d4(l, lid0, ((t45[8 + j] as u64) << 32 | t45[j] as u64) as i64);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[8 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 16], R<2>>(t46);
			} else {
				t43 = i6754608daadf64a0(l, lid0, t33, t42);
			}
			t34 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t43[r], t34[r])));
		}
		{
			let t50 = splat64(0u64);
			t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t50[r], t34[r])));
		}
		x11 = t34;
		let t51: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54: R<1>;
			let t55 = bits(&t51);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = t59;
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t57);
			} else {
				t54 = ib3659b80874182c5(l, lid0, t51, x11);
			}
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t2[0], t52[0])]);
		}
		let t60 = i396f151a39512bc3(l, lid0, splat(u32::MAX), t52, x3, x4, shared);
		let t61 = iota(0u32);
		x12_0 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t61, 8);
		x12_4 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 8);
		let t62: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let t63: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t62[0])]);
		{
			let t64 = splat(x2);
			let t65: R<1> = R([vaddq_u32(t64[0], x7[0])]);
			let t66: R<1> = R([vaddq_u32(t65[0], x12_0[0])]);
			let t67: R<1>;
			let t68 = bits(&t63);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
				let t70 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t71 = [0u32; 8];
				let mut t72 = t68;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = ic5de1b2bef998174(l, lid0, x1, t69[j], (t70[8 + j] as u64) << 32 | t70[j] as u64);
					t71[j] = t73;
				}
				t67 = core::mem::transmute::<[u32; 8], R<1>>(t71);
			} else {
				t67 = iea1ff49f07fdfdc2(l, lid0, t63, x1, t66, x11);
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = ib74f182592f6f703(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t74: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t75 = i421b93e78ad0d1d4(l, lid0, t74);
			let t76 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t75);
			let t77: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t78 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t77);
			x14 = x14.wrapping_add(t76.wrapping_add(t78));
			let t79 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t80: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t81: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t80[0])]);
		{
			let t82 = splat(x2);
			let t83: R<1> = R([vaddq_u32(t82[0], x7[0])]);
			let t84: R<1>;
			let t85 = bits(&t81);
			let t86 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
			let mut t87 = [0u32; 8];
			let mut t88 = t85;
			while t88 != 0 {
				let j = t88.trailing_zeros() as usize;
				t88 &= t88 - 1;
				let t89 = ic5de1b2bef998174(l, lid0, x1, t86[j], x13 as u64);
				t87[j] = t89;
			}
			t84 = core::mem::transmute::<[u32; 8], R<1>>(t87);
			x16 = t84;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t90: R<2>;
				let t91 = bits(&t81);
				let mut t92 = [0u32; 16];
				let mut t93 = t91;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t95 = i421b93e78ad0d1d4(l, lid0, t94);
					let t96: u64 = t95;
					t92[j] = t96 as u32;
					t92[8 + j] = (t96 >> 32) as u32;
				}
				t90 = core::mem::transmute::<[u32; 16], R<2>>(t92);
				let t97: R<1>;
				let t98 = bits(&t81);
				let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t90);
				let mut t101 = [0u32; 8];
				let mut t102 = t98;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ic5de1b2bef998174(l, lid0, x1, t99[j], (t100[8 + j] as u64) << 32 | t100[j] as u64);
					t101[j] = t103;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t101);
				let t104: R<1>;
				let t105 = bits(&t81);
				let t106 = core::mem::transmute::<R<1>, [u32; 8]>(t97);
				let mut t107 = [0u32; 8];
				let mut t108 = t105;
				while t108 != 0 {
					let j = t108.trailing_zeros() as usize;
					t108 &= t108 - 1;
					let t109: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t110 = ic5de1b2bef998174(l, lid0, x1, t106[j], t109);
					t107[j] = t110;
				}
				t104 = core::mem::transmute::<[u32; 8], R<1>>(t107);
				x16 = t104;
				let t111 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t112 = splat(x14);
		res = R([vaddq_u32(x7[0], t112[0])]);
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t113 = iota(x20);
			let t114 = splat(x18);
			let t115: R<1> = R([vcltq_u32(t113[0], t114[0])]);
			if !all(&t115) { break; }
			let t116 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t117 = ne64(t116, splat64((-1i64) as u64));
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t119 = lt64s(splat64(0i64 as u64), t118);
			let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
			let mut t121 = Z1;
			let t122: R<1> = R([vmvnq_u32(t120[0])]);
			{
				let t123 = splat(1u32);
				t121 = R([vbslq_u32(t120[0], t123[0], t121[0])]);
			}
			{
				t121 = R([vbslq_u32(t122[0], t2[0], t121[0])]);
			}
			x19 = R([vaddq_u32(x19[0], t121[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let mut t124 = live;
		loop {
			let t125 = iota(x20);
			let t126 = splat(x18);
			let t127: R<1> = R([vcltq_u32(t125[0], t126[0])]);
			t124 = R([vandq_u32(t124[0], t127[0])]);
			if !any(&t124) { break; }
			let t128 = bits(&t124);
			if t128.count_ones() <= 2 {
				let mut t129 = t128;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let mut x19_j: u32 = t130[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t131: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t131 {
							t131 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t132: u32;
						if t131 {
							t132 = 1u32;
						} else {
							t132 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t132);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t133 = words1(x19);
					t133[j] = x19_j as u32;
					x19 = regs1(t133);
				}
				break;
			}
			let t134 = ix_on(t124, t125);
			let t135 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t134, 16);
			let t136 = ne64(t135, splat64((-1i64) as u64));
			let t137 = ix_on(t124, t125);
			let t138 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t137, 16);
			let t139 = lt64s(splat64(0i64 as u64), t138);
			let t140: R<1> = R([vandq_u32(t136[0], t139[0])]);
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t124[0], t140[0])]);
			let t143: R<1> = R([vbicq_u32(t124[0], t140[0])]);
			{
				let t144 = splat(1u32);
				t141 = R([vbslq_u32(t142[0], t144[0], t141[0])]);
			}
			{
				t141 = R([vbslq_u32(t143[0], t2[0], t141[0])]);
			}
			let t145: R<1> = R([vaddq_u32(x19[0], t141[0])]);
			x19 = R([vbslq_u32(t124[0], t145[0], x19[0])]);
			let t146: R<1> = R([vandq_u32(t124[0], live[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let t147 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), x19, x3, x4, shared);
		x19 = splat(t147);
		let t148: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t149: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t148[0])]);
		{
			let t150 = splat(x2);
			let t151: R<1> = R([vaddq_u32(t150[0], x7[0])]);
			let t152: R<1>;
			let t153 = bits(&t149);
			let t154 = core::mem::transmute::<R<1>, [u32; 8]>(t151);
			let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
			let mut t156 = [0u32; 8];
			let mut t157 = t153;
			while t157 != 0 {
				let j = t157.trailing_zeros() as usize;
				t157 &= t157 - 1;
				let t158 = ic5de1b2bef998174(l, lid0, x1, t154[j], (t155[j] as usize).wrapping_mul(1) as u64);
				t156[j] = t158;
			}
			t152 = core::mem::transmute::<[u32; 8], R<1>>(t156);
		}
		let t159 = cat_w(lo(x19), Z1);
		let t160 = ib3659b80874182c5(l, lid0, splat(u32::MAX), t159);
		x7 = R([vaddq_u32(x7[0], t160[0])]);
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t161 = iota(x22);
			let t162 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t163 = ne64(t162, splat64((-1i64) as u64));
			let t164 = splat(x18);
			let t165: R<1> = R([vcltq_u32(t161[0], t164[0])]);
			let t166: R<1> = R([vandq_u32(t165[0], t163[0])]);
			let t167 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t168 = lt64s(splat64(0i64 as u64), t167);
			x23 = R([vandq_u32(t166[0], t168[0])]);
			let mut t169 = Z1;
			let t170: R<1> = R([vmvnq_u32(x23[0])]);
			if any(&x23) {
				let t171 = ix_on(x23, t161);
				let t172 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t171, 16);
				let t173: R<1>;
				let t174 = bits(&x23);
				if t174.count_ones() <= 2 {
					let t175 = core::mem::transmute::<R<2>, [u32; 16]>(t172);
					let mut t176 = [0u32; 8];
					let mut t177 = t174;
					while t177 != 0 {
						let j = t177.trailing_zeros() as usize;
						t177 &= t177 - 1;
						let t178 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t175[8 + j] as u64) << 32 | t175[j] as u64);
						t176[j] = t178;
					}
					t173 = core::mem::transmute::<[u32; 8], R<1>>(t176);
				} else {
					t173 = ib3659b80874182c5(l, lid0, x23, t172);
				}
				let t179 = ix_on(x23, t161);
				let t180 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t179, 16);
				let t181: R<1>;
				let t182 = bits(&x23);
				if t182.count_ones() <= 2 {
					let t183 = core::mem::transmute::<R<2>, [u32; 16]>(t180);
					let mut t184 = [0u32; 8];
					let mut t185 = t182;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t183[8 + j] as u64) << 32 | t183[j] as u64);
						t184[j] = t186;
					}
					t181 = core::mem::transmute::<[u32; 8], R<1>>(t184);
				} else {
					t181 = ib3659b80874182c5(l, lid0, x23, t180);
				}
				let t187: R<1> = R([vaddq_u32(t173[0], t181[0])]);
				t169 = R([vbslq_u32(x23[0], t187[0], t169[0])]);
			}
			{
				t169 = R([vbslq_u32(t170[0], t2[0], t169[0])]);
			}
			let t188 = i396f151a39512bc3(l, lid0, splat(u32::MAX), t169, x3, x4, shared);
			let t189 = iota(0u32);
			x24_0 = ld_u32((t188.as_ptr() as *const u8) as *const u8, t189, 8);
			x24_4 = ld_u32((t188.as_ptr() as *const u8).wrapping_add(4) as *const u8, t189, 8);
			let t190: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[0])]);
			if any(&t190) {
				let t191 = splat(x2);
				let t192: R<1> = R([vaddq_u32(t191[0], x7[0])]);
				let t193: R<1> = R([vaddq_u32(t192[0], x24_0[0])]);
				let t194 = ix_on(t190, t161);
				let t195 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t194, 16);
				let t196: R<1>;
				let t197 = bits(&t190);
				if t197.count_ones() <= 2 {
					let t198 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
					let t199 = core::mem::transmute::<R<2>, [u32; 16]>(t195);
					let mut t200 = [0u32; 8];
					let mut t201 = t197;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = ic5de1b2bef998174(l, lid0, x1, t198[j], (t199[8 + j] as u64) << 32 | t199[j] as u64);
						t200[j] = t202;
					}
					t196 = core::mem::transmute::<[u32; 8], R<1>>(t200);
				} else {
					t196 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t193, t195);
				}
				let t203 = ix_on(t190, t161);
				let t204 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t203, 16);
				let t205: R<1>;
				let t206 = bits(&t190);
				if t206.count_ones() <= 2 {
					let t207 = core::mem::transmute::<R<1>, [u32; 8]>(t196);
					let t208 = core::mem::transmute::<R<2>, [u32; 16]>(t204);
					let mut t209 = [0u32; 8];
					let mut t210 = t206;
					while t210 != 0 {
						let j = t210.trailing_zeros() as usize;
						t210 &= t210 - 1;
						let t211 = ic5de1b2bef998174(l, lid0, x1, t207[j], (t208[8 + j] as u64) << 32 | t208[j] as u64);
						t209[j] = t211;
					}
					t205 = core::mem::transmute::<[u32; 8], R<1>>(t209);
				} else {
					t205 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t196, t204);
				}
			}
			x7 = R([vaddq_u32(x7[0], x24_4[0])]);
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t212: *const u8;
	if x25 {
		t212 = x0.wrapping_add(2384usize);
	} else {
		t212 = x0.wrapping_add(51536usize);
	}
	x26 = t212;
	let t213: u32;
	if x25 {
		t213 = 4096u32;
	} else {
		t213 = 8192u32;
	}
	x27 = t213;
	x28 = t2;
	x29 = x3;
	loop {
		let t214 = iota(x29);
		let t215 = splat(x27);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		if !all(&t216) { break; }
		let t217 = (x26 as *const u32).add(x29 as usize);
		let t218: R<1> = R([vld1q_u32(t217.add(0))]);
		let t219: R<1> = R([vcneq_u32(t218[0], t2[0])]);
		let mut t220 = Z1;
		let t221: R<1> = R([vmvnq_u32(t219[0])]);
		{
			let t222 = splat(1u32);
			t220 = R([vbslq_u32(t219[0], t222[0], t220[0])]);
		}
		{
			t220 = R([vbslq_u32(t221[0], t2[0], t220[0])]);
		}
		x28 = R([vaddq_u32(x28[0], t220[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let mut t223 = live;
	loop {
		let t224 = iota(x29);
		let t225 = splat(x27);
		let t226: R<1> = R([vcltq_u32(t224[0], t225[0])]);
		t223 = R([vandq_u32(t223[0], t226[0])]);
		if !any(&t223) { break; }
		let t227 = bits(&t223);
		if t227.count_ones() <= 2 {
			let mut t228 = t227;
			while t228 != 0 {
				let j = t228.trailing_zeros() as usize;
				t228 &= t228 - 1;
				let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
				let mut x28_j: u32 = t229[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t230: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t230 = 1u32;
					} else {
						t230 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t230);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t231 = words1(x28);
				t231[j] = x28_j as u32;
				x28 = regs1(t231);
			}
			break;
		}
		let mut t232: R<1>;
		if all(&t223) {
			let t233 = (x26 as *const u32).add(x29 as usize);
			t232 = R([vld1q_u32(t233.add(0))]);
		} else {
			let t234 = ix_on(t223, t224);
			let t235 = x26 as *const u32;
			let mut t236 = Z1;
			let t237 = words1(t234);
			t236 = ldj_u32(|j| t235.add(t237[j] as usize) as *const u8);
			t232 = t236;
		}
		let t238: R<1> = R([vcneq_u32(t232[0], t2[0])]);
		let mut t239 = Z1;
		let t240: R<1> = R([vandq_u32(t223[0], t238[0])]);
		let t241: R<1> = R([vbicq_u32(t223[0], t238[0])]);
		{
			let t242 = splat(1u32);
			t239 = R([vbslq_u32(t240[0], t242[0], t239[0])]);
		}
		{
			t239 = R([vbslq_u32(t241[0], t2[0], t239[0])]);
		}
		let t243: R<1> = R([vaddq_u32(x28[0], t239[0])]);
		x28 = R([vbslq_u32(t223[0], t243[0], x28[0])]);
		let t244: R<1> = R([vandq_u32(t223[0], live[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let t245 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), x28, x3, x4, shared);
	x28 = splat(t245);
	let t246: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t247: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t246[0])]);
	{
		let t248 = splat(x2);
		let t249: R<1> = R([vaddq_u32(t248[0], x7[0])]);
		let t250: R<1>;
		let t251 = bits(&t247);
		let t252 = core::mem::transmute::<R<1>, [u32; 8]>(t249);
		let t253 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
		let mut t254 = [0u32; 8];
		let mut t255 = t251;
		while t255 != 0 {
			let j = t255.trailing_zeros() as usize;
			t255 &= t255 - 1;
			let t256 = ic5de1b2bef998174(l, lid0, x1, t252[j], (t253[j] as usize).wrapping_mul(1) as u64);
			t254[j] = t256;
		}
		t250 = core::mem::transmute::<[u32; 8], R<1>>(t254);
		x30 = t250;
		if x25 {
			let t257: R<2>;
			let t258 = bits(&t247);
			let mut t259 = [0u32; 16];
			let mut t260 = t258;
			while t260 != 0 {
				let j = t260.trailing_zeros() as usize;
				t260 &= t260 - 1;
				let t261 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t262: u64 = t261;
				t259[j] = t262 as u32;
				t259[8 + j] = (t262 >> 32) as u32;
			}
			t257 = core::mem::transmute::<[u32; 16], R<2>>(t259);
			let t263: R<1>;
			let t264 = bits(&t247);
			let t265 = core::mem::transmute::<R<1>, [u32; 8]>(x30);
			let t266 = core::mem::transmute::<R<2>, [u32; 16]>(t257);
			let mut t267 = [0u32; 8];
			let mut t268 = t264;
			while t268 != 0 {
				let j = t268.trailing_zeros() as usize;
				t268 &= t268 - 1;
				let t269 = ic5de1b2bef998174(l, lid0, x1, t265[j], (t266[8 + j] as u64) << 32 | t266[j] as u64);
				t267[j] = t269;
			}
			t263 = core::mem::transmute::<[u32; 8], R<1>>(t267);
		}
	}
	let t270 = cat_w(lo(x28), Z1);
	let t271 = ib3659b80874182c5(l, lid0, splat(u32::MAX), t270);
	let t272: u32;
	if x25 {
		let t273 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t272 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t273);
	} else {
		t272 = 0u32;
	}
	let t274 = splat(t272);
	let t275: R<1> = R([vaddq_u32(t271[0], t274[0])]);
	x7 = R([vaddq_u32(x7[0], t275[0])]);
	res = ifc7287ff78dde2d8(l, lid0, x26, x27, x1, x2, x7, x3, x4, shared);
	return res;
}

/// `wv_map_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26e0925fa6004ac3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 256);
		let t11 = splat(8u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t5[0])]);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(448u32);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t10 + cat_w(t18, Z1);
		x8 = lda_u32(t19, t7);
		let t20: R<1>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 256);
		let t29: R<1> = R([vmulq_u32(t11[0], x7[0])]);
		let t30: R<1> = R([vaddq_u32(t29[0], t2[0])]);
		let t31: R<1> = R([vmulq_u32(t14[0], t30[0])]);
		let t32: R<1> = R([vaddq_u32(t16[0], t31[0])]);
		let t33: R<1> = R([t32[0]]);
		let t34 = t28 + cat_w(t33, Z1);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37: R<1> = R([vcltq_u32(t36[0], x6[0])]);
			t35 = R([vandq_u32(t35[0], t37[0])]);
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i87b34815b3e2b351(l, lid0, t35, x0b, x0i, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42: R<1> = R([vandq_u32(t35[0], t41[0])]);
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t42[0], t43[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t44: R<1> = R([vandq_u32(t35[0], live[0])]);
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = R([vandq_u32(t35[0], live[0])]);
		}
		let t46: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t46[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
	}
	if any(&live) {
		let t48: R<2>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t51 = [0u32; 16];
			let mut t52 = t49;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				let t53 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t50[j]);
				let t54: u64 = t53 as usize as u64;
				t51[j] = t54 as u32;
				t51[8 + j] = (t54 >> 32) as u32;
			}
			t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
		} else {
			t48 = i6e0352c6bf79f6ca(l, lid0, live, x0b, x0i, x2b, x2i, x3);
		}
		x12 = t48;
		let t55 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t56 = live;
		loop {
			let t57 = splat(x13);
			let t58: R<1> = R([vcltq_u32(t57[0], x6[0])]);
			t56 = R([vandq_u32(t56[0], t58[0])]);
			if !any(&t56) { break; }
			let t59: R<2>;
			let t60 = bits(&t56);
			if t60.count_ones() <= 2 {
				let t61 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t63 = [0u32; 16];
				let mut t64 = t60;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j], x13);
					let t66: u64 = t65 as u64;
					t63[j] = t66 as u32;
					t63[8 + j] = (t66 >> 32) as u32;
				}
				t59 = core::mem::transmute::<[u32; 16], R<2>>(t63);
			} else {
				let t67 = splat(x13);
				t59 = ida10d64194e4ab8c(l, lid0, t56, x12, x7, t67);
			}
			let t68 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t69 = ne64(t59, (*x5)[t68]);
			let t70: R<1> = R([vandq_u32(t56[0], t69[0])]);
			{
				let t71 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t70[0], t71[0], res[0])]);
				live = R([vbicq_u32(live[0], t70[0])]);
			}
			let t72: R<1> = R([vandq_u32(t56[0], live[0])]);
			let t73 = x13;
			x13 = x13.wrapping_add(1u32);
			t56 = R([vandq_u32(t56[0], live[0])]);
		}
		if any(&live) {
			let t74 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t74[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `i128_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26eb9fbcfa37d8df(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = x0;
	x1_8 = sar64(x0, 63i64 as u32);
	let mut t0 = [[0u8; 16]; 8];
	let t1 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(x1_8);
	for j in 0..8 { (t0[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t1[8 + j] as u64) << 32 | t1[j] as u64); (t0[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f39c9d10c08b24(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = i7951f63b382b448e(l, lid0, live, x0, x1, x2, 3u32);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x5 = i362aa42edd4b3eca(l, lid0, live, x0, x1, x2, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(8u32))));
	let t5 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x4)))));
	res = t4 & t5;
	return res;
}

/// `wave_gate_gate_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f8753f8cb0a5cb(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = id51a00574eee7703(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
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

/// `wv_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2712ce8cca0279a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = i71e0454f40234285(l, lid0, live, t5, t4, t6);
	let t7 = ia53339eb93255292(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = i6b371e870e33c626(l, lid0, t9, t17, x13);
		}
		let t18: R<1>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = i6b371e870e33c626(l, lid0, t9, t24, x8);
		}
		let t25: R<1> = R([vceqq_u32(t11[0], t18[0])]);
		t10 = R([vbslq_u32(t9[0], t25[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<1>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = i6b371e870e33c626(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35: R<1> = R([vcltq_u32(t34[0], t27[0])]);
		let t36: R<1> = R([vandq_u32(t35[0], x14[0])]);
		t26 = R([vandq_u32(t26[0], t36[0])]);
		if !any(&t26) { break; }
		let t37 = ibc31e0c056c2255e(l, lid0, t26, x0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = ibc31e0c056c2255e(l, lid0, t26, x0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = R([vbslq_u32(t26[0], t39[0], x14[0])]);
		let t40: R<1> = R([vandq_u32(t26[0], live[0])]);
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `clif_f17_field`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i271c37d58de52cd7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(x3);
	let t3: R<1> = R([vmulq_u32(t2[0], t1[0])]);
	let t4 = splat(4u32);
	res = R([vaddq_u32(t4[0], t3[0])]);
	return res;
}

/// `wv_rhead`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2722dd1bd5f61a12(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x1, 4u32);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5: R<1>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, t7[j], 2u32);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = i5fc9e3d704c246fd(l, lid0, t4, t0, x1, 2u32);
		}
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), x0.wrapping_add(208usize));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = ic95fc8ed205069ce(l, lid0, live, x0.wrapping_add(208usize));
			t11 = splat(if t16 { u32::MAX } else { 0 });
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, t21[j], 3u32);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t19 = i5fc9e3d704c246fd(l, lid0, t18, t0, x1, 3u32);
			}
			res = R([vbslq_u32(t18[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t25: R<1>;
			let t26 = bits(&live);
			if t26.count_ones() <= 2 {
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t30 = [0u32; 8];
				let mut t31 = t26;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i470b51067f3ebedb(l, lid0, splat(u32::MAX), a0, t27[j], t28[j], t29[j] as i32);
					t30[j] = t32;
				}
				t25 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				t25 = i6f8c143ff36b8025(l, lid0, live, t0, x1, x2, x3);
			}
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `cands_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i272fde0b87765343(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8) -> [[u8; 24]; 8] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i8f98563fb7bd1dc3(l, lid0, splat(u32::MAX), x0, a0);
	x2_12 = i8f98563fb7bd1dc3(l, lid0, splat(u32::MAX), x0, a1);
	x3 = splat(a1);
	x4 = Z1;
	loop {
		let t0 = splat(4294967295u32);
		let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
		let t2 = splat(a0);
		let t3: R<1> = R([vcneq_u32(x3[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t4) { break; }
		let t5 = i26b24159f134c81e(l, lid0, splat(u32::MAX), x0, x3);
		let t6 = iefc2991f4b74ac65(l, lid0, splat(u32::MAX), t5.as_ptr() as *const u8, 0u32);
		x4 = R([vaddq_u32(x4[0], t6[0])]);
		let t7 = iota(0u32);
		x3 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	}
	let t8 = splat(a0);
	let t9: R<1> = R([vcneq_u32(x3[0], t8[0])]);
	x2_20 = R([vorrq_u32(vdupq_n_u32(if a0 == 4294967295u32 { u32::MAX } else { 0 }), t9[0])]);
	let mut t10 = Z1;
	let t11: R<1> = R([vmvnq_u32(x2_20[0])]);
	{
		let t12: u32;
		if ((x2_8) > (x2_12)) {
			t12 = x2_8;
		} else {
			t12 = x2_12;
		}
		let t13 = splat(t12);
		t10 = R([vbslq_u32(x2_20[0], t13[0], t10[0])]);
	}
	{
		let t14 = splat(x2_12.wrapping_sub(x2_8));
		let t15: R<1> = R([vaddq_u32(t14[0], x4[0])]);
		t10 = R([vbslq_u32(t11[0], t15[0], t10[0])]);
	}
	x2_16 = t10;
	let mut t16 = [[0u8; 24]; 8];
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x2_16);
	let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x2_20);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t16[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t16[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t16[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t16[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t17[j]); (t16[j].as_mut_ptr().add(20) as *mut bool).write_unaligned(t18[j] != 0); (t16[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t16[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..8 { { res[j] = (((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2768344955b9b038(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x3) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27d61b5102dfdb40(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = i9088a8601a161943(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = ica260b2a5c934bf0(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `clif_f17_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27d8af03296d16a1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6fc0ee0da136267b(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat64(x0 as usize as u64);
	let t2 = splat64(x1 as usize as u64);
	let t3 = splat64(x2 as usize as u64);
	let t4 = splat(x3);
	res = i3bd9fc818d52edd8(l, lid0, live, t1, t2, t3, t4, t0);
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2861a96a8207ee9b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = i6a3b185cb4f89f60(l, lid0, live, x0, &mut (*x1), x2, 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x3[0], t2[0])]);
	let t4 = i0dfe37f9850f1cc0(l, lid0, live, x0, &mut (*x1), x2, t1, t3, 1u32);
	x4 = R([t4[0]]);
	x5 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 76u32);
	let t5: R<1> = R([vcltq_u32(x4[0], x5[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = ia033c228e032c932(l, lid0, live, x0, &mut (*x1), x2, 0u32, x3);
		x6 = R([t7[0]]);
		let t8: R<1> = R([vsubq_u32(x4[0], x5[0])]);
		let t9 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 80u32);
		let t10: R<1> = R([vmulq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vaddq_u32(x5[0], t10[0])]);
		let t12: R<1> = R([vaddq_u32(t11[0], x6[0])]);
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2867dd084d188769(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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

/// `merge_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i288d0eea45a14127(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `blk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28af708c8d57af23(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 256);
	let t3 = ie7baaccf3d7af67f(l, lid0, live, t2, x1);
	let t4 = t3 + splat64(16u64);
	x2 = lda_u64(t4, live);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t5, 256);
	let t7 = t6 + splat64(0u64.wrapping_mul(4u64));
	let t8 = lda_u32(t7, live);
	let t9 = shr64(x2, 32u64 as u32);
	let t10: R<1> = R([t9[0]]);
	let t11: R<1> = R([vceqq_u32(t8[0], t10[0])]);
	let mut t12 = Z2;
	let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t13) {
		let t15 = ix_on(t13, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 256);
		let t17 = ix_on(t13, t0);
		let t18 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t17, 256);
		let t19 = t18 + splat64(1u64.wrapping_mul(4u64));
		let t20 = lda_u32(t19, t13);
		let t21: R<1> = R([t20[0]]);
		let t22 = t16 - cat_w(t21, Z1);
		t12 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t22[r], t12[r])));
	}
	if any(&t14) {
		let t23 = ix_on(t14, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t23, 256);
		let t25 = t24 + splat64(0u64.wrapping_mul(4u64));
		let t26 = lda_u32(t25, t14);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let mut t29 = Z2;
		let t30: R<1> = R([vandq_u32(t14[0], t28[0])]);
		let t31: R<1> = R([vbicq_u32(t14[0], t28[0])]);
		{
			let t32 = splat64(0u64);
			t29 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t32[r], t29[r])));
		}
		if any(&t31) {
			let t33 = ix_on(t31, t0);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t33, 256);
			let t35 = t34 + splat64(2u64.wrapping_mul(4u64));
			let t36 = lda_u32(t35, t31);
			let t37 = shr64(x2, 32u64 as u32);
			let t38: R<1> = R([t37[0]]);
			let t39: R<1> = R([vceqq_u32(t36[0], t38[0])]);
			let mut t40 = Z2;
			let t41: R<1> = R([vandq_u32(t31[0], t39[0])]);
			let t42: R<1> = R([vbicq_u32(t31[0], t39[0])]);
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t43, 256);
				let t45 = ix_on(t41, t0);
				let t46 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t45, 256);
				let t47 = t46 + splat64(3u64.wrapping_mul(4u64));
				let t48 = lda_u32(t47, t41);
				let t49: R<1> = R([t48[0]]);
				let t50 = t44 - cat_w(t49, Z1);
				t40 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t50[r], t40[r])));
			}
			if any(&t42) {
				let t51 = ix_on(t42, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t51, 256);
				let t53 = t52 + splat64(2u64.wrapping_mul(4u64));
				let t54 = lda_u32(t53, t42);
				let t55: R<1> = R([vceqq_u32(t54[0], t27[0])]);
				let mut t56 = Z2;
				let t57: R<1> = R([vandq_u32(t42[0], t55[0])]);
				let t58: R<1> = R([vbicq_u32(t42[0], t55[0])]);
				{
					let t59 = splat64(0u64);
					t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t59[r], t56[r])));
				}
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t60, 256);
					let t62 = t61 + splat64(4u64.wrapping_mul(4u64));
					let t63 = lda_u32(t62, t58);
					let t64 = shr64(x2, 32u64 as u32);
					let t65: R<1> = R([t64[0]]);
					let t66: R<1> = R([vceqq_u32(t63[0], t65[0])]);
					let mut t67 = Z2;
					let t68: R<1> = R([vandq_u32(t58[0], t66[0])]);
					let t69: R<1> = R([vbicq_u32(t58[0], t66[0])]);
					if any(&t68) {
						let t70 = ix_on(t68, t0);
						let t71 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t70, 256);
						let t72 = ix_on(t68, t0);
						let t73 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t72, 256);
						let t74 = t73 + splat64(5u64.wrapping_mul(4u64));
						let t75 = lda_u32(t74, t68);
						let t76: R<1> = R([t75[0]]);
						let t77 = t71 - cat_w(t76, Z1);
						t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t77[r], t67[r])));
					}
					if any(&t69) {
						let t78 = ix_on(t69, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t78, 256);
						let t80 = t79 + splat64(4u64.wrapping_mul(4u64));
						let t81 = lda_u32(t80, t69);
						let t82: R<1> = R([vceqq_u32(t81[0], t27[0])]);
						let mut t83 = Z2;
						let t84: R<1> = R([vandq_u32(t69[0], t82[0])]);
						let t85: R<1> = R([vbicq_u32(t69[0], t82[0])]);
						{
							let t86 = splat64(0u64);
							t83 = R(core::array::from_fn(|r| vbslq_u32(t84[0], t86[r], t83[r])));
						}
						if any(&t85) {
							let t87 = ix_on(t85, t0);
							let t88 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t87, 256);
							let t89 = t88 + splat64(6u64.wrapping_mul(4u64));
							let t90 = lda_u32(t89, t85);
							let t91 = shr64(x2, 32u64 as u32);
							let t92: R<1> = R([t91[0]]);
							let t93: R<1> = R([vceqq_u32(t90[0], t92[0])]);
							let mut t94 = Z2;
							let t95: R<1> = R([vandq_u32(t85[0], t93[0])]);
							let t96: R<1> = R([vbicq_u32(t85[0], t93[0])]);
							if any(&t95) {
								let t97 = ix_on(t95, t0);
								let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t97, 256);
								let t99 = ix_on(t95, t0);
								let t100 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t99, 256);
								let t101 = t100 + splat64(7u64.wrapping_mul(4u64));
								let t102 = lda_u32(t101, t95);
								let t103: R<1> = R([t102[0]]);
								let t104 = t98 - cat_w(t103, Z1);
								t94 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t104[r], t94[r])));
							}
							if any(&t96) {
								let t105 = ix_on(t96, t0);
								let t106 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t105, 256);
								let t107 = t106 + splat64(6u64.wrapping_mul(4u64));
								let t108 = lda_u32(t107, t96);
								let t109: R<1> = R([vceqq_u32(t108[0], t27[0])]);
								let mut t110 = Z2;
								let t111: R<1> = R([vandq_u32(t96[0], t109[0])]);
								let t112: R<1> = R([vbicq_u32(t96[0], t109[0])]);
								{
									let t113 = splat64(0u64);
									t110 = R(core::array::from_fn(|r| vbslq_u32(t111[0], t113[r], t110[r])));
								}
								if any(&t112) {
									let t114 = ix_on(t112, t0);
									let t115 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t114, 256);
									let t116 = t115 + splat64(8u64.wrapping_mul(4u64));
									let t117 = lda_u32(t116, t112);
									let t118 = shr64(x2, 32u64 as u32);
									let t119: R<1> = R([t118[0]]);
									let t120: R<1> = R([vceqq_u32(t117[0], t119[0])]);
									let mut t121 = Z2;
									let t122: R<1> = R([vandq_u32(t112[0], t120[0])]);
									let t123: R<1> = R([vbicq_u32(t112[0], t120[0])]);
									if any(&t122) {
										let t124 = ix_on(t122, t0);
										let t125 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t124, 256);
										let t126 = ix_on(t122, t0);
										let t127 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t126, 256);
										let t128 = t127 + splat64(9u64.wrapping_mul(4u64));
										let t129 = lda_u32(t128, t122);
										let t130: R<1> = R([t129[0]]);
										let t131 = t125 - cat_w(t130, Z1);
										t121 = R(core::array::from_fn(|r| vbslq_u32(t122[0], t131[r], t121[r])));
									}
									if any(&t123) {
										let t132 = ix_on(t123, t0);
										let t133 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t132, 256);
										let t134 = t133 + splat64(8u64.wrapping_mul(4u64));
										let t135 = lda_u32(t134, t123);
										let t136: R<1> = R([vceqq_u32(t135[0], t27[0])]);
										let mut t137 = Z2;
										let t138: R<1> = R([vandq_u32(t123[0], t136[0])]);
										let t139: R<1> = R([vbicq_u32(t123[0], t136[0])]);
										{
											let t140 = splat64(0u64);
											t137 = R(core::array::from_fn(|r| vbslq_u32(t138[0], t140[r], t137[r])));
										}
										if any(&t139) {
											let t141 = ix_on(t139, t0);
											let t142 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t141, 256);
											let t143 = t142 + splat64(10u64.wrapping_mul(4u64));
											let t144 = lda_u32(t143, t139);
											let t145 = shr64(x2, 32u64 as u32);
											let t146: R<1> = R([t145[0]]);
											let t147: R<1> = R([vceqq_u32(t144[0], t146[0])]);
											let mut t148 = Z2;
											let t149: R<1> = R([vandq_u32(t139[0], t147[0])]);
											let t150: R<1> = R([vbicq_u32(t139[0], t147[0])]);
											if any(&t149) {
												let t151 = ix_on(t149, t0);
												let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t151, 256);
												let t153 = ix_on(t149, t0);
												let t154 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t153, 256);
												let t155 = t154 + splat64(11u64.wrapping_mul(4u64));
												let t156 = lda_u32(t155, t149);
												let t157: R<1> = R([t156[0]]);
												let t158 = t152 - cat_w(t157, Z1);
												t148 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t158[r], t148[r])));
											}
											if any(&t150) {
												let t159 = ix_on(t150, t0);
												let t160 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t159, 256);
												let t161 = t160 + splat64(10u64.wrapping_mul(4u64));
												let t162 = lda_u32(t161, t150);
												let t163: R<1> = R([vceqq_u32(t162[0], t27[0])]);
												let mut t164 = Z2;
												let t165: R<1> = R([vandq_u32(t150[0], t163[0])]);
												let t166: R<1> = R([vbicq_u32(t150[0], t163[0])]);
												{
													let t167 = splat64(0u64);
													t164 = R(core::array::from_fn(|r| vbslq_u32(t165[0], t167[r], t164[r])));
												}
												if any(&t166) {
													let t168 = ix_on(t166, t0);
													let t169 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t168, 256);
													let t170 = t169 + splat64(12u64.wrapping_mul(4u64));
													let t171 = lda_u32(t170, t166);
													let t172 = shr64(x2, 32u64 as u32);
													let t173: R<1> = R([t172[0]]);
													let t174: R<1> = R([vceqq_u32(t171[0], t173[0])]);
													let mut t175 = Z2;
													let t176: R<1> = R([vandq_u32(t166[0], t174[0])]);
													let t177: R<1> = R([vbicq_u32(t166[0], t174[0])]);
													if any(&t176) {
														let t178 = ix_on(t176, t0);
														let t179 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t178, 256);
														let t180 = ix_on(t176, t0);
														let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t180, 256);
														let t182 = t181 + splat64(13u64.wrapping_mul(4u64));
														let t183 = lda_u32(t182, t176);
														let t184: R<1> = R([t183[0]]);
														let t185 = t179 - cat_w(t184, Z1);
														t175 = R(core::array::from_fn(|r| vbslq_u32(t176[0], t185[r], t175[r])));
													}
													if any(&t177) {
														let t186 = ix_on(t177, t0);
														let t187 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t186, 256);
														let t188 = t187 + splat64(12u64.wrapping_mul(4u64));
														let t189 = lda_u32(t188, t177);
														let t190: R<1> = R([vceqq_u32(t189[0], t27[0])]);
														let mut t191 = Z2;
														let t192: R<1> = R([vandq_u32(t177[0], t190[0])]);
														let t193: R<1> = R([vbicq_u32(t177[0], t190[0])]);
														{
															let t194 = splat64(0u64);
															t191 = R(core::array::from_fn(|r| vbslq_u32(t192[0], t194[r], t191[r])));
														}
														if any(&t193) {
															let t195 = ix_on(t193, t0);
															let t196 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t195, 256);
															let t197 = t196 + splat64(14u64.wrapping_mul(4u64));
															let t198 = lda_u32(t197, t193);
															let t199 = shr64(x2, 32u64 as u32);
															let t200: R<1> = R([t199[0]]);
															let t201: R<1> = R([vceqq_u32(t198[0], t200[0])]);
															let mut t202 = Z2;
															let t203: R<1> = R([vandq_u32(t193[0], t201[0])]);
															let t204: R<1> = R([vbicq_u32(t193[0], t201[0])]);
															if any(&t203) {
																let t205 = ix_on(t203, t0);
																let t206 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t205, 256);
																let t207 = ix_on(t203, t0);
																let t208 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t207, 256);
																let t209 = t208 + splat64(15u64.wrapping_mul(4u64));
																let t210 = lda_u32(t209, t203);
																let t211: R<1> = R([t210[0]]);
																let t212 = t206 - cat_w(t211, Z1);
																t202 = R(core::array::from_fn(|r| vbslq_u32(t203[0], t212[r], t202[r])));
															}
															if any(&t204) {
																let t213 = ix_on(t204, t0);
																let t214 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t213, 256);
																let t215 = t214 + splat64(14u64.wrapping_mul(4u64));
																let t216 = lda_u32(t215, t204);
																let t217: R<1> = R([vceqq_u32(t216[0], t27[0])]);
																let mut t218 = Z2;
																let t219: R<1> = R([vandq_u32(t204[0], t217[0])]);
																let t220: R<1> = R([vbicq_u32(t204[0], t217[0])]);
																{
																	let t221 = splat64(0u64);
																	t218 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t221[r], t218[r])));
																}
																if any(&t220) {
																	let t222 = ix_on(t220, t0);
																	let t223 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t222, 256);
																	let t224 = t223 + splat64(16u64.wrapping_mul(4u64));
																	let t225 = lda_u32(t224, t220);
																	let t226 = shr64(x2, 32u64 as u32);
																	let t227: R<1> = R([t226[0]]);
																	let t228: R<1> = R([vceqq_u32(t225[0], t227[0])]);
																	let mut t229 = Z2;
																	let t230: R<1> = R([vandq_u32(t220[0], t228[0])]);
																	let t231: R<1> = R([vbicq_u32(t220[0], t228[0])]);
																	if any(&t230) {
																		let t232 = ix_on(t230, t0);
																		let t233 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t232, 256);
																		let t234 = ix_on(t230, t0);
																		let t235 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t234, 256);
																		let t236 = t235 + splat64(17u64.wrapping_mul(4u64));
																		let t237 = lda_u32(t236, t230);
																		let t238: R<1> = R([t237[0]]);
																		let t239 = t233 - cat_w(t238, Z1);
																		t229 = R(core::array::from_fn(|r| vbslq_u32(t230[0], t239[r], t229[r])));
																	}
																	if any(&t231) {
																		let t240 = ix_on(t231, t0);
																		let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t240, 256);
																		let t242 = t241 + splat64(16u64.wrapping_mul(4u64));
																		let t243 = lda_u32(t242, t231);
																		let t244: R<1> = R([vceqq_u32(t243[0], t27[0])]);
																		let mut t245 = Z2;
																		let t246: R<1> = R([vandq_u32(t231[0], t244[0])]);
																		let t247: R<1> = R([vbicq_u32(t231[0], t244[0])]);
																		{
																			let t248 = splat64(0u64);
																			t245 = R(core::array::from_fn(|r| vbslq_u32(t246[0], t248[r], t245[r])));
																		}
																		if any(&t247) {
																			let t249 = ix_on(t247, t0);
																			let t250 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t249, 256);
																			let t251 = t250 + splat64(18u64.wrapping_mul(4u64));
																			let t252 = lda_u32(t251, t247);
																			let t253 = shr64(x2, 32u64 as u32);
																			let t254: R<1> = R([t253[0]]);
																			let t255: R<1> = R([vceqq_u32(t252[0], t254[0])]);
																			let mut t256 = Z2;
																			let t257: R<1> = R([vandq_u32(t247[0], t255[0])]);
																			let t258: R<1> = R([vbicq_u32(t247[0], t255[0])]);
																			if any(&t257) {
																				let t259 = ix_on(t257, t0);
																				let t260 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t259, 256);
																				let t261 = ix_on(t257, t0);
																				let t262 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t261, 256);
																				let t263 = t262 + splat64(19u64.wrapping_mul(4u64));
																				let t264 = lda_u32(t263, t257);
																				let t265: R<1> = R([t264[0]]);
																				let t266 = t260 - cat_w(t265, Z1);
																				t256 = R(core::array::from_fn(|r| vbslq_u32(t257[0], t266[r], t256[r])));
																			}
																			if any(&t258) {
																				let t267 = ix_on(t258, t0);
																				let t268 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t267, 256);
																				let t269 = t268 + splat64(18u64.wrapping_mul(4u64));
																				let t270 = lda_u32(t269, t258);
																				let t271: R<1> = R([vceqq_u32(t270[0], t27[0])]);
																				let mut t272 = Z2;
																				let t273: R<1> = R([vandq_u32(t258[0], t271[0])]);
																				let t274: R<1> = R([vbicq_u32(t258[0], t271[0])]);
																				{
																					let t275 = splat64(0u64);
																					t272 = R(core::array::from_fn(|r| vbslq_u32(t273[0], t275[r], t272[r])));
																				}
																				if any(&t274) {
																					let t276 = ix_on(t274, t0);
																					let t277 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t276, 256);
																					let t278 = t277 + splat64(20u64.wrapping_mul(4u64));
																					let t279 = lda_u32(t278, t274);
																					let t280 = shr64(x2, 32u64 as u32);
																					let t281: R<1> = R([t280[0]]);
																					let t282: R<1> = R([vceqq_u32(t279[0], t281[0])]);
																					let mut t283 = Z2;
																					let t284: R<1> = R([vandq_u32(t274[0], t282[0])]);
																					let t285: R<1> = R([vbicq_u32(t274[0], t282[0])]);
																					if any(&t284) {
																						let t286 = ix_on(t284, t0);
																						let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t286, 256);
																						let t288 = ix_on(t284, t0);
																						let t289 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t288, 256);
																						let t290 = t289 + splat64(21u64.wrapping_mul(4u64));
																						let t291 = lda_u32(t290, t284);
																						let t292: R<1> = R([t291[0]]);
																						let t293 = t287 - cat_w(t292, Z1);
																						t283 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t293[r], t283[r])));
																					}
																					if any(&t285) {
																						let t294 = ix_on(t285, t0);
																						let t295 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t294, 256);
																						let t296 = t295 + splat64(20u64.wrapping_mul(4u64));
																						let t297 = lda_u32(t296, t285);
																						let t298: R<1> = R([vceqq_u32(t297[0], t27[0])]);
																						let mut t299 = Z2;
																						let t300: R<1> = R([vandq_u32(t285[0], t298[0])]);
																						let t301: R<1> = R([vbicq_u32(t285[0], t298[0])]);
																						{
																							let t302 = splat64(0u64);
																							t299 = R(core::array::from_fn(|r| vbslq_u32(t300[0], t302[r], t299[r])));
																						}
																						if any(&t301) {
																							let t303 = ix_on(t301, t0);
																							let t304 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t303, 256);
																							let t305 = t304 + splat64(22u64.wrapping_mul(4u64));
																							let t306 = lda_u32(t305, t301);
																							let t307 = shr64(x2, 32u64 as u32);
																							let t308: R<1> = R([t307[0]]);
																							let t309: R<1> = R([vceqq_u32(t306[0], t308[0])]);
																							let mut t310 = Z2;
																							let t311: R<1> = R([vandq_u32(t301[0], t309[0])]);
																							let t312: R<1> = R([vbicq_u32(t301[0], t309[0])]);
																							if any(&t311) {
																								let t313 = ix_on(t311, t0);
																								let t314 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t313, 256);
																								let t315 = ix_on(t311, t0);
																								let t316 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t315, 256);
																								let t317 = t316 + splat64(23u64.wrapping_mul(4u64));
																								let t318 = lda_u32(t317, t311);
																								let t319: R<1> = R([t318[0]]);
																								let t320 = t314 - cat_w(t319, Z1);
																								t310 = R(core::array::from_fn(|r| vbslq_u32(t311[0], t320[r], t310[r])));
																							}
																							if any(&t312) {
																								let t321 = ix_on(t312, t0);
																								let t322 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t321, 256);
																								let t323 = t322 + splat64(22u64.wrapping_mul(4u64));
																								let t324 = lda_u32(t323, t312);
																								let t325: R<1> = R([vceqq_u32(t324[0], t27[0])]);
																								let mut t326 = Z2;
																								let t327: R<1> = R([vandq_u32(t312[0], t325[0])]);
																								let t328: R<1> = R([vbicq_u32(t312[0], t325[0])]);
																								{
																									let t329 = splat64(0u64);
																									t326 = R(core::array::from_fn(|r| vbslq_u32(t327[0], t329[r], t326[r])));
																								}
																								if any(&t328) {
																									let t330 = ix_on(t328, t0);
																									let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t330, 256);
																									let t332 = t331 + splat64(24u64.wrapping_mul(4u64));
																									let t333 = lda_u32(t332, t328);
																									let t334 = shr64(x2, 32u64 as u32);
																									let t335: R<1> = R([t334[0]]);
																									let t336: R<1> = R([vceqq_u32(t333[0], t335[0])]);
																									let mut t337 = Z2;
																									let t338: R<1> = R([vandq_u32(t328[0], t336[0])]);
																									let t339: R<1> = R([vbicq_u32(t328[0], t336[0])]);
																									if any(&t338) {
																										let t340 = ix_on(t338, t0);
																										let t341 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t340, 256);
																										let t342 = ix_on(t338, t0);
																										let t343 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t342, 256);
																										let t344 = t343 + splat64(25u64.wrapping_mul(4u64));
																										let t345 = lda_u32(t344, t338);
																										let t346: R<1> = R([t345[0]]);
																										let t347 = t341 - cat_w(t346, Z1);
																										t337 = R(core::array::from_fn(|r| vbslq_u32(t338[0], t347[r], t337[r])));
																									}
																									if any(&t339) {
																										let t348 = ix_on(t339, t0);
																										let t349 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t348, 256);
																										let t350 = t349 + splat64(24u64.wrapping_mul(4u64));
																										let t351 = lda_u32(t350, t339);
																										let t352: R<1> = R([vceqq_u32(t351[0], t27[0])]);
																										let mut t353 = Z2;
																										let t354: R<1> = R([vandq_u32(t339[0], t352[0])]);
																										let t355: R<1> = R([vbicq_u32(t339[0], t352[0])]);
																										{
																											let t356 = splat64(0u64);
																											t353 = R(core::array::from_fn(|r| vbslq_u32(t354[0], t356[r], t353[r])));
																										}
																										if any(&t355) {
																											let t357 = ix_on(t355, t0);
																											let t358 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t357, 256);
																											let t359 = t358 + splat64(26u64.wrapping_mul(4u64));
																											let t360 = lda_u32(t359, t355);
																											let t361 = shr64(x2, 32u64 as u32);
																											let t362: R<1> = R([t361[0]]);
																											let t363: R<1> = R([vceqq_u32(t360[0], t362[0])]);
																											let mut t364 = Z2;
																											let t365: R<1> = R([vandq_u32(t355[0], t363[0])]);
																											let t366: R<1> = R([vbicq_u32(t355[0], t363[0])]);
																											if any(&t365) {
																												let t367 = ix_on(t365, t0);
																												let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t367, 256);
																												let t369 = ix_on(t365, t0);
																												let t370 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t369, 256);
																												let t371 = t370 + splat64(27u64.wrapping_mul(4u64));
																												let t372 = lda_u32(t371, t365);
																												let t373: R<1> = R([t372[0]]);
																												let t374 = t368 - cat_w(t373, Z1);
																												t364 = R(core::array::from_fn(|r| vbslq_u32(t365[0], t374[r], t364[r])));
																											}
																											if any(&t366) {
																												let t375 = ix_on(t366, t0);
																												let t376 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t375, 256);
																												let t377 = t376 + splat64(26u64.wrapping_mul(4u64));
																												let t378 = lda_u32(t377, t366);
																												let t379: R<1> = R([vceqq_u32(t378[0], t27[0])]);
																												let mut t380 = Z2;
																												let t381: R<1> = R([vandq_u32(t366[0], t379[0])]);
																												let t382: R<1> = R([vbicq_u32(t366[0], t379[0])]);
																												{
																													let t383 = splat64(0u64);
																													t380 = R(core::array::from_fn(|r| vbslq_u32(t381[0], t383[r], t380[r])));
																												}
																												if any(&t382) {
																													let t384 = ix_on(t382, t0);
																													let t385 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t384, 256);
																													let t386 = t385 + splat64(28u64.wrapping_mul(4u64));
																													let t387 = lda_u32(t386, t382);
																													let t388 = shr64(x2, 32u64 as u32);
																													let t389: R<1> = R([t388[0]]);
																													let t390: R<1> = R([vceqq_u32(t387[0], t389[0])]);
																													let mut t391 = Z2;
																													let t392: R<1> = R([vandq_u32(t382[0], t390[0])]);
																													let t393: R<1> = R([vbicq_u32(t382[0], t390[0])]);
																													if any(&t392) {
																														let t394 = ix_on(t392, t0);
																														let t395 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t394, 256);
																														let t396 = ix_on(t392, t0);
																														let t397 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t396, 256);
																														let t398 = t397 + splat64(29u64.wrapping_mul(4u64));
																														let t399 = lda_u32(t398, t392);
																														let t400: R<1> = R([t399[0]]);
																														let t401 = t395 - cat_w(t400, Z1);
																														t391 = R(core::array::from_fn(|r| vbslq_u32(t392[0], t401[r], t391[r])));
																													}
																													if any(&t393) {
																														let t402 = ix_on(t393, t0);
																														let t403 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t402, 256);
																														let t404 = t403 + splat64(28u64.wrapping_mul(4u64));
																														let t405 = lda_u32(t404, t393);
																														let t406: R<1> = R([vceqq_u32(t405[0], t27[0])]);
																														let mut t407 = Z2;
																														let t408: R<1> = R([vandq_u32(t393[0], t406[0])]);
																														let t409: R<1> = R([vbicq_u32(t393[0], t406[0])]);
																														{
																															let t410 = splat64(0u64);
																															t407 = R(core::array::from_fn(|r| vbslq_u32(t408[0], t410[r], t407[r])));
																														}
																														if any(&t409) {
																															let t411 = ix_on(t409, t0);
																															let t412 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t411, 256);
																															let t413 = t412 + splat64(30u64.wrapping_mul(4u64));
																															let t414 = lda_u32(t413, t409);
																															let t415 = shr64(x2, 32u64 as u32);
																															let t416: R<1> = R([t415[0]]);
																															let t417: R<1> = R([vceqq_u32(t414[0], t416[0])]);
																															let mut t418 = Z2;
																															let t419: R<1> = R([vandq_u32(t409[0], t417[0])]);
																															let t420: R<1> = R([vbicq_u32(t409[0], t417[0])]);
																															if any(&t419) {
																																let t421 = ix_on(t419, t0);
																																let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t421, 256);
																																let t423 = ix_on(t419, t0);
																																let t424 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t423, 256);
																																let t425 = t424 + splat64(31u64.wrapping_mul(4u64));
																																let t426 = lda_u32(t425, t419);
																																let t427: R<1> = R([t426[0]]);
																																let t428 = t422 - cat_w(t427, Z1);
																																t418 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t428[r], t418[r])));
																															}
																															if any(&t420) {
																																let t429 = ix_on(t420, t0);
																																let t430 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t429, 256);
																																let t431 = t430 + splat64(30u64.wrapping_mul(4u64));
																																let t432 = lda_u32(t431, t420);
																																let t433: R<1> = R([vceqq_u32(t432[0], t27[0])]);
																																let mut t434 = Z2;
																																let t435: R<1> = R([vandq_u32(t420[0], t433[0])]);
																																let t436: R<1> = R([vbicq_u32(t420[0], t433[0])]);
																																{
																																	let t437 = splat64(0u64);
																																	t434 = R(core::array::from_fn(|r| vbslq_u32(t435[0], t437[r], t434[r])));
																																}
																																if any(&t436) {
																																	let t438 = ix_on(t436, t0);
																																	let t439 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t438, 256);
																																	let t440 = t439 + splat64(32u64.wrapping_mul(4u64));
																																	let t441 = lda_u32(t440, t436);
																																	let t442 = shr64(x2, 32u64 as u32);
																																	let t443: R<1> = R([t442[0]]);
																																	let t444: R<1> = R([vceqq_u32(t441[0], t443[0])]);
																																	let mut t445 = Z2;
																																	let t446: R<1> = R([vandq_u32(t436[0], t444[0])]);
																																	let t447: R<1> = R([vbicq_u32(t436[0], t444[0])]);
																																	if any(&t446) {
																																		let t448 = ix_on(t446, t0);
																																		let t449 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t448, 256);
																																		let t450 = ix_on(t446, t0);
																																		let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t450, 256);
																																		let t452 = t451 + splat64(33u64.wrapping_mul(4u64));
																																		let t453 = lda_u32(t452, t446);
																																		let t454: R<1> = R([t453[0]]);
																																		let t455 = t449 - cat_w(t454, Z1);
																																		t445 = R(core::array::from_fn(|r| vbslq_u32(t446[0], t455[r], t445[r])));
																																	}
																																	if any(&t447) {
																																		let t456 = ix_on(t447, t0);
																																		let t457 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t456, 256);
																																		let t458 = t457 + splat64(32u64.wrapping_mul(4u64));
																																		let t459 = lda_u32(t458, t447);
																																		let t460: R<1> = R([vceqq_u32(t459[0], t27[0])]);
																																		let mut t461 = Z2;
																																		let t462: R<1> = R([vandq_u32(t447[0], t460[0])]);
																																		let t463: R<1> = R([vbicq_u32(t447[0], t460[0])]);
																																		{
																																			let t464 = splat64(0u64);
																																			t461 = R(core::array::from_fn(|r| vbslq_u32(t462[0], t464[r], t461[r])));
																																		}
																																		if any(&t463) {
																																			let t465 = ix_on(t463, t0);
																																			let t466 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t465, 256);
																																			let t467 = t466 + splat64(34u64.wrapping_mul(4u64));
																																			let t468 = lda_u32(t467, t463);
																																			let t469 = shr64(x2, 32u64 as u32);
																																			let t470: R<1> = R([t469[0]]);
																																			let t471: R<1> = R([vceqq_u32(t468[0], t470[0])]);
																																			let mut t472 = Z2;
																																			let t473: R<1> = R([vandq_u32(t463[0], t471[0])]);
																																			let t474: R<1> = R([vbicq_u32(t463[0], t471[0])]);
																																			if any(&t473) {
																																				let t475 = ix_on(t473, t0);
																																				let t476 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t475, 256);
																																				let t477 = ix_on(t473, t0);
																																				let t478 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t477, 256);
																																				let t479 = t478 + splat64(35u64.wrapping_mul(4u64));
																																				let t480 = lda_u32(t479, t473);
																																				let t481: R<1> = R([t480[0]]);
																																				let t482 = t476 - cat_w(t481, Z1);
																																				t472 = R(core::array::from_fn(|r| vbslq_u32(t473[0], t482[r], t472[r])));
																																			}
																																			if any(&t474) {
																																				let t483 = ix_on(t474, t0);
																																				let t484 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t483, 256);
																																				let t485 = t484 + splat64(34u64.wrapping_mul(4u64));
																																				let t486 = lda_u32(t485, t474);
																																				let t487: R<1> = R([vceqq_u32(t486[0], t27[0])]);
																																				let mut t488 = Z2;
																																				let t489: R<1> = R([vandq_u32(t474[0], t487[0])]);
																																				let t490: R<1> = R([vbicq_u32(t474[0], t487[0])]);
																																				{
																																					let t491 = splat64(0u64);
																																					t488 = R(core::array::from_fn(|r| vbslq_u32(t489[0], t491[r], t488[r])));
																																				}
																																				if any(&t490) {
																																					let t492 = ix_on(t490, t0);
																																					let t493 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t492, 256);
																																					let t494 = t493 + splat64(36u64.wrapping_mul(4u64));
																																					let t495 = lda_u32(t494, t490);
																																					let t496 = shr64(x2, 32u64 as u32);
																																					let t497: R<1> = R([t496[0]]);
																																					let t498: R<1> = R([vceqq_u32(t495[0], t497[0])]);
																																					let mut t499 = Z2;
																																					let t500: R<1> = R([vandq_u32(t490[0], t498[0])]);
																																					let t501: R<1> = R([vbicq_u32(t490[0], t498[0])]);
																																					if any(&t500) {
																																						let t502 = ix_on(t500, t0);
																																						let t503 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t502, 256);
																																						let t504 = ix_on(t500, t0);
																																						let t505 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t504, 256);
																																						let t506 = t505 + splat64(37u64.wrapping_mul(4u64));
																																						let t507 = lda_u32(t506, t500);
																																						let t508: R<1> = R([t507[0]]);
																																						let t509 = t503 - cat_w(t508, Z1);
																																						t499 = R(core::array::from_fn(|r| vbslq_u32(t500[0], t509[r], t499[r])));
																																					}
																																					if any(&t501) {
																																						let t510 = ix_on(t501, t0);
																																						let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t510, 256);
																																						let t512 = t511 + splat64(36u64.wrapping_mul(4u64));
																																						let t513 = lda_u32(t512, t501);
																																						let t514: R<1> = R([vceqq_u32(t513[0], t27[0])]);
																																						let mut t515 = Z2;
																																						let t516: R<1> = R([vandq_u32(t501[0], t514[0])]);
																																						let t517: R<1> = R([vbicq_u32(t501[0], t514[0])]);
																																						{
																																							let t518 = splat64(0u64);
																																							t515 = R(core::array::from_fn(|r| vbslq_u32(t516[0], t518[r], t515[r])));
																																						}
																																						if any(&t517) {
																																							let t519 = ix_on(t517, t0);
																																							let t520 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t519, 256);
																																							let t521 = t520 + splat64(38u64.wrapping_mul(4u64));
																																							let t522 = lda_u32(t521, t517);
																																							let t523 = shr64(x2, 32u64 as u32);
																																							let t524: R<1> = R([t523[0]]);
																																							let t525: R<1> = R([vceqq_u32(t522[0], t524[0])]);
																																							let mut t526 = Z2;
																																							let t527: R<1> = R([vandq_u32(t517[0], t525[0])]);
																																							let t528: R<1> = R([vbicq_u32(t517[0], t525[0])]);
																																							if any(&t527) {
																																								let t529 = ix_on(t527, t0);
																																								let t530 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t529, 256);
																																								let t531 = ix_on(t527, t0);
																																								let t532 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t531, 256);
																																								let t533 = t532 + splat64(39u64.wrapping_mul(4u64));
																																								let t534 = lda_u32(t533, t527);
																																								let t535: R<1> = R([t534[0]]);
																																								let t536 = t530 - cat_w(t535, Z1);
																																								t526 = R(core::array::from_fn(|r| vbslq_u32(t527[0], t536[r], t526[r])));
																																							}
																																							if any(&t528) {
																																								let t537 = ix_on(t528, t0);
																																								let t538 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t537, 256);
																																								let t539 = t538 + splat64(38u64.wrapping_mul(4u64));
																																								let t540 = lda_u32(t539, t528);
																																								let t541: R<1> = R([vceqq_u32(t540[0], t27[0])]);
																																								let mut t542 = Z2;
																																								let t543: R<1> = R([vandq_u32(t528[0], t541[0])]);
																																								let t544: R<1> = R([vbicq_u32(t528[0], t541[0])]);
																																								{
																																									let t545 = splat64(0u64);
																																									t542 = R(core::array::from_fn(|r| vbslq_u32(t543[0], t545[r], t542[r])));
																																								}
																																								{
																																									let t546 = splat64(0u64);
																																									t542 = R(core::array::from_fn(|r| vbslq_u32(t544[0], t546[r], t542[r])));
																																								}
																																								t526 = R(core::array::from_fn(|r| vbslq_u32(t528[0], t542[r], t526[r])));
																																							}
																																							t515 = R(core::array::from_fn(|r| vbslq_u32(t517[0], t526[r], t515[r])));
																																						}
																																						t499 = R(core::array::from_fn(|r| vbslq_u32(t501[0], t515[r], t499[r])));
																																					}
																																					t488 = R(core::array::from_fn(|r| vbslq_u32(t490[0], t499[r], t488[r])));
																																				}
																																				t472 = R(core::array::from_fn(|r| vbslq_u32(t474[0], t488[r], t472[r])));
																																			}
																																			t461 = R(core::array::from_fn(|r| vbslq_u32(t463[0], t472[r], t461[r])));
																																		}
																																		t445 = R(core::array::from_fn(|r| vbslq_u32(t447[0], t461[r], t445[r])));
																																	}
																																	t434 = R(core::array::from_fn(|r| vbslq_u32(t436[0], t445[r], t434[r])));
																																}
																																t418 = R(core::array::from_fn(|r| vbslq_u32(t420[0], t434[r], t418[r])));
																															}
																															t407 = R(core::array::from_fn(|r| vbslq_u32(t409[0], t418[r], t407[r])));
																														}
																														t391 = R(core::array::from_fn(|r| vbslq_u32(t393[0], t407[r], t391[r])));
																													}
																													t380 = R(core::array::from_fn(|r| vbslq_u32(t382[0], t391[r], t380[r])));
																												}
																												t364 = R(core::array::from_fn(|r| vbslq_u32(t366[0], t380[r], t364[r])));
																											}
																											t353 = R(core::array::from_fn(|r| vbslq_u32(t355[0], t364[r], t353[r])));
																										}
																										t337 = R(core::array::from_fn(|r| vbslq_u32(t339[0], t353[r], t337[r])));
																									}
																									t326 = R(core::array::from_fn(|r| vbslq_u32(t328[0], t337[r], t326[r])));
																								}
																								t310 = R(core::array::from_fn(|r| vbslq_u32(t312[0], t326[r], t310[r])));
																							}
																							t299 = R(core::array::from_fn(|r| vbslq_u32(t301[0], t310[r], t299[r])));
																						}
																						t283 = R(core::array::from_fn(|r| vbslq_u32(t285[0], t299[r], t283[r])));
																					}
																					t272 = R(core::array::from_fn(|r| vbslq_u32(t274[0], t283[r], t272[r])));
																				}
																				t256 = R(core::array::from_fn(|r| vbslq_u32(t258[0], t272[r], t256[r])));
																			}
																			t245 = R(core::array::from_fn(|r| vbslq_u32(t247[0], t256[r], t245[r])));
																		}
																		t229 = R(core::array::from_fn(|r| vbslq_u32(t231[0], t245[r], t229[r])));
																	}
																	t218 = R(core::array::from_fn(|r| vbslq_u32(t220[0], t229[r], t218[r])));
																}
																t202 = R(core::array::from_fn(|r| vbslq_u32(t204[0], t218[r], t202[r])));
															}
															t191 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t202[r], t191[r])));
														}
														t175 = R(core::array::from_fn(|r| vbslq_u32(t177[0], t191[r], t175[r])));
													}
													t164 = R(core::array::from_fn(|r| vbslq_u32(t166[0], t175[r], t164[r])));
												}
												t148 = R(core::array::from_fn(|r| vbslq_u32(t150[0], t164[r], t148[r])));
											}
											t137 = R(core::array::from_fn(|r| vbslq_u32(t139[0], t148[r], t137[r])));
										}
										t121 = R(core::array::from_fn(|r| vbslq_u32(t123[0], t137[r], t121[r])));
									}
									t110 = R(core::array::from_fn(|r| vbslq_u32(t112[0], t121[r], t110[r])));
								}
								t94 = R(core::array::from_fn(|r| vbslq_u32(t96[0], t110[r], t94[r])));
							}
							t83 = R(core::array::from_fn(|r| vbslq_u32(t85[0], t94[r], t83[r])));
						}
						t67 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t83[r], t67[r])));
					}
					t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t67[r], t56[r])));
				}
				t40 = R(core::array::from_fn(|r| vbslq_u32(t42[0], t56[r], t40[r])));
			}
			t29 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t40[r], t29[r])));
		}
		t12 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t29[r], t12[r])));
	}
	let t547: R<1> = R([x2[0]]);
	let t548: R<1> = R([t547[0]]);
	res = t12 + cat_w(t548, Z1);
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28f82decfa22eb9a(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = (*x0)[1];
	let t2 = i93933d409939119e(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), t1, x1);
	let t3 = splat(4u32);
	let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
	let t5 = splat(336u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = (*x0)[3] + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29748e4104ce3d49(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ibe217721c28e2e56(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ibe217721c28e2e56(l, lid0, t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}


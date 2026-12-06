//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f13e460f4056634(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ie1eeaa6b4dd15968(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t3, 56);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t10, 56);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vaddq_u32(t13[0], x3[0])]);
		let t15: R<1>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t15 = i34384edc517d1117(l, lid0, t8, x0, t14);
		}
		t9 = R([vbslq_u32(t8[0], t15[0], t9[0])]);
	}
	let mut t22 = Z1;
	let t23: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		t22 = R([vbslq_u32(t23[0], x3[0], t22[0])]);
	}
	{
		t22 = R([vbslq_u32(t24[0], t0[0], t22[0])]);
	}
	res = t22;
	return res;
}

/// `probe_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f205a375607f2a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32, x3: R<2>) -> [[u8; 208]; 8] {
	let mut x4 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = if1b2eeaec2bb13ac(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `wv_head_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f2e4282c89d0505(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x2 as usize as u64);
	let t1 = splat64(x3 as usize as u64);
	let t2 = splat64(x4 as usize as u64);
	let t3 = i059a587612f496b9(l, lid0, live, arg0, x1, t0, t1, t2, x5, x6, x7);
	let t4 = i76407ef7fb0397e1(l, lid0, live, x8, x9);
	res = i8684673a253f5959(l, lid0, live, t3.as_ptr() as *const u8, 0u32, t4);
	return res;
}

/// `po_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f65212f1be2ebd5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>) -> [[u8; 48]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4 = [[0u8; 48]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x15, mut x16, mut x18, mut x21, mut x22] = [Z1; 14];
	let [mut x13, mut x17, mut x19, mut x20, mut x23, mut x24] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 48));
	let t3 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t3[j] as usize * 48));
	let t4 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t4[j] as usize * 48));
	let t5 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t5[j] as usize * 48));
	let t6 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t6[j] as usize * 48));
	let t7 = Z1;
	let t8 = words1(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t8[j] as usize * 48));
	let t9 = words1(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t9[j] as usize * 48));
	x5 = i7b01f2ac2bfbaf36(l, lid0, live, x0, x1b, x1i, x2);
	x8 = i2e9ab732d7aaed49(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x6);
	let t10 = splat(4294967295u32);
	x9 = t10;
	x10 = if457c4ae5e2cc5db(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x9);
	let t11 = iota(x1i);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t12, 128);
	let t14 = ix_on(live, t11);
	let t15 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t14, 128);
	let t16 = splat(1448u32);
	let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
	let t18 = splat(4u32);
	let t19: R<1> = R([vmulq_u32(t18[0], x2[0])]);
	let t20: R<1> = R([vaddq_u32(t17[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = t13 + cat_w(t21, Z1);
	let t23 = lda_u32(t22, live);
	x11 = R([vceqq_u32(t23[0], x8[0])]);
	let t24 = ix_on(live, t11);
	let t25 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t24, 128);
	let t26 = ix_on(live, t11);
	let t27 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t26, 128);
	let t28: R<1> = R([vaddq_u32(t27[0], t16[0])]);
	let t29: R<1> = R([vmulq_u32(t18[0], x2[0])]);
	let t30: R<1> = R([vaddq_u32(t28[0], t29[0])]);
	let t31: R<1> = R([t30[0]]);
	let t32 = t25 + cat_w(t31, Z1);
	let t33 = lda_u32(t32, live);
	let t34: R<1> = R([vcneq_u32(x10[0], t10[0])]);
	let mut t35 = Z1;
	let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
	let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
	{
		let t38 = splat(2147483648u32);
		t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
	}
	{
		t35 = R([vbslq_u32(t37[0], t7[0], t35[0])]);
	}
	let t39: R<1> = R([vorrq_u32(x8[0], t35[0])]);
	x12 = R([vceqq_u32(t33[0], t39[0])]);
	let t40 = ix_on(live, t11);
	let t41 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t40, 128);
	let t42 = ix_on(live, t11);
	let t43 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t42, 128);
	let t44 = splat(936u32);
	let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
	let t46 = splat(8u32);
	let t47: R<1> = R([vmulq_u32(t46[0], x2[0])]);
	let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
	let t49: R<1> = R([t48[0]]);
	let t50 = t41 + cat_w(t49, Z1);
	x13 = lda_u64(t50, live);
	let t51 = ia25ace247d6cfb46(l, lid0, live, x0, x1b, x1i, x2);
	let t52: R<1> = R([vmvnq_u32(t51[0])]);
	let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
	let mut t54: R<1> = t52;
	if any(&t53) {
		let t55 = ix_on(t53, t11);
		let t56 = ld_u64(x1b as *const u8, t55, 128);
		let t57 = i8685deecc548af0a(l, lid0, t53, x0, x1b, x1i, x2);
		let t58: R<1>;
		let t59 = bits(&t53);
		if t59.count_ones() <= 2 {
			let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
			let t61 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
			let mut t62 = [0u32; 8];
			let mut t63 = t59;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = i2010b12be95456c5(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, ((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64);
				t62[j] = if t64 { u32::MAX } else { 0 };
			}
			t58 = core::mem::transmute::<[u32; 8], R<1>>(t62);
		} else {
			t58 = idc24d06265ef9807(l, lid0, t53, t56, t57);
		}
		t54 = R([vbslq_u32(t53[0], t58[0], t54[0])]);
	}
	let t65: R<1> = R([vandq_u32(live[0], t54[0])]);
	if any(&t65) {
		let t66 = splat(1u32);
		let t67 = words1(t1);
		stj_u32(t65, t66, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t67[j] as usize * 48));
		let mut t68 = Z2;
		let t69: R<1> = R([vandq_u32(t65[0], x11[0])]);
		let t70: R<1> = R([vbicq_u32(t65[0], x11[0])]);
		{
			let t71 = lt64(x13, splat64(65536u64));
			let mut t72 = Z2;
			let t73: R<1> = R([vandq_u32(t69[0], t71[0])]);
			let t74: R<1> = R([vbicq_u32(t69[0], t71[0])]);
			{
				t72 = R(core::array::from_fn(|r| vbslq_u32(t73[0], x13[r], t72[r])));
			}
			{
				let t75 = splat64(65536u64);
				t72 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t75[r], t72[r])));
			}
			t68 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t72[r], t68[r])));
		}
		{
			let t76 = splat64(65536u64);
			t68 = R(core::array::from_fn(|r| vbslq_u32(t70[0], t76[r], t68[r])));
		}
		let t77 = words1(t1);
		stj_u64(t65, t68, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t77[j] as usize * 48));
		let mut t78 = Z1;
		let t79: R<1> = R([vandq_u32(t65[0], x11[0])]);
		let t80: R<1> = R([vbicq_u32(t65[0], x11[0])]);
		{
			let t81 = splat(7u32);
			t78 = R([vbslq_u32(t79[0], t81[0], t78[0])]);
		}
		{
			let t82 = splat(5u32);
			t78 = R([vbslq_u32(t80[0], t82[0], t78[0])]);
		}
		let t83 = splat(128u32);
		let t84: R<1> = R([vorrq_u32(t78[0], t83[0])]);
		let t85 = words1(t1);
		stj_u32(t65, t84, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 48));
		let t86 = ix_on(t65, t1);
		let t87 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t86, 48);
		let t88 = words1(t1);
		stj_u64(t65, t87, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t88[j] as usize * 48));
		let t89 = core::mem::transmute::<R<1>, [u32; 8]>(t65);
		for j in 0..8 { if t89[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t90 = i8bda7011fb24be45(l, lid0, live, x0, x1b, x1i, x2, &mut x14, &mut x15);
		let t91: R<1> = R([vceqq_u32(t90[0], t10[0])]);
		let t92: R<1> = R([vandq_u32(live[0], t91[0])]);
		let mut t93: R<1> = t91;
		if any(&t92) {
			let t94 = ix_on(t92, t11);
			let t95 = ld_u64(x1b as *const u8, t94, 128);
			let t96 = i9c16d0930b1dc95d(l, lid0, t92, x0, x1b, x1i, x2);
			let t97 = i7b01f2ac2bfbaf36(l, lid0, t92, x0, x1b, x1i, x2);
			let t98: R<1>;
			let t99 = bits(&t92);
			if t99.count_ones() <= 2 {
				let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t95);
				let t101 = core::mem::transmute::<R<2>, [u32; 16]>(t96);
				let t102 = core::mem::transmute::<R<1>, [u32; 8]>(t97);
				let mut t103 = [0u32; 8];
				let mut t104 = t99;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, ((t101[8 + j] as u64) << 32 | t101[j] as u64) as i64, t102[j]);
					t103[j] = t105;
				}
				t98 = core::mem::transmute::<[u32; 8], R<1>>(t103);
			} else {
				t98 = if1a36b5535dd44a3(l, lid0, t92, t95, t96, t97);
			}
			let t106: R<1> = R([vcneq_u32(t98[0], t10[0])]);
			t93 = R([vbslq_u32(t92[0], t106[0], t93[0])]);
		}
		let t107: R<1> = R([vandq_u32(live[0], t93[0])]);
		{
			let t108 = core::mem::transmute::<R<1>, [u32; 8]>(t107);
			for j in 0..8 { if t108[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t107[0])]);
		}
		if any(&live) {
			let t109: R<1> = R([vcneq_u32(x15[0], t10[0])]);
			let mut t110 = Z1;
			let t111: R<1> = R([vandq_u32(live[0], t109[0])]);
			let t112: R<1> = R([vbicq_u32(live[0], t109[0])]);
			{
				t110 = R([vbslq_u32(t111[0], x15[0], t110[0])]);
			}
			{
				t110 = R([vbslq_u32(t112[0], x14[0], t110[0])]);
			}
			x16 = t110;
			x17 = i1bd796c3afc4e9c0(l, lid0, live, x5, x8, &mut x7);
			let t113 = splat(1u32);
			let t114 = words1(t1);
			stj_u32(live, t113, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t114[j] as usize * 48));
			let t115: R<2>;
			let t116 = bits(&live);
			if t116.count_ones() <= 2 {
				let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let mut t118 = [0u32; 16];
				let mut t119 = t116;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i7f8d55becd14de51(l, lid0, splat(u32::MAX), a0, t117[j], 0u64, 0u32);
					t118[j] = vgetq_lane_u32::<0>(t120[0]);
					t118[8 + j] = vgetq_lane_u32::<0>(t120[1]);
				}
				t115 = core::mem::transmute::<[u32; 16], R<2>>(t118);
			} else {
				t115 = i1ba972e6b1c11e16(l, lid0, live, a0, x16, t0, t7);
			}
			let t121 = words1(t1);
			stj_u64(live, t115, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t121[j] as usize * 48));
			let t122: R<1> = R([vcneq_u32(x10[0], t10[0])]);
			let mut t123 = Z2;
			let t124: R<1> = R([vandq_u32(live[0], t122[0])]);
			let t125: R<1> = R([vbicq_u32(live[0], t122[0])]);
			if any(&t124) {
				let t126: R<1> = R([vmulq_u32(t18[0], x7[0])]);
				let t127: R<1> = R([x9[0]]);
				let t128: R<1> = R([t126[0]]);
				let t129 = shlv64(cat_w(t127, Z1), t128);
				let t130 = x17 | t129;
				let t131: R<1> = R([vaddq_u32(x7[0], t113[0])]);
				let t132: R<2>;
				let t133 = bits(&t124);
				if t133.count_ones() <= 2 {
					let t134 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let t135 = core::mem::transmute::<R<2>, [u32; 16]>(t130);
					let t136 = core::mem::transmute::<R<1>, [u32; 8]>(t131);
					let mut t137 = [0u32; 16];
					let mut t138 = t133;
					while t138 != 0 {
						let j = t138.trailing_zeros() as usize;
						t138 &= t138 - 1;
						let t139: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
						let t140 = i91c4a7721397c5cf(l, lid0, a0, t134[j], (t135[8 + j] as u64) << 32 | t135[j] as u64, t136[j], t139);
						t137[j] = vgetq_lane_u32::<0>(t140[0]);
						t137[8 + j] = vgetq_lane_u32::<0>(t140[1]);
					}
					t132 = core::mem::transmute::<[u32; 16], R<2>>(t137);
				} else {
					t132 = i04085ba3d74aa502(l, lid0, t124, a0, x16, t130, t131, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
				}
				t123 = R(core::array::from_fn(|r| vbslq_u32(t124[0], t132[r], t123[r])));
			}
			if any(&t125) {
				let t141: R<2>;
				let t142 = bits(&t125);
				if t142.count_ones() <= 2 {
					let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let t144 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
					let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t146 = [0u32; 16];
					let mut t147 = t142;
					while t147 != 0 {
						let j = t147.trailing_zeros() as usize;
						t147 &= t147 - 1;
						let t148: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
						let t149 = i91c4a7721397c5cf(l, lid0, a0, t143[j], (t144[8 + j] as u64) << 32 | t144[j] as u64, t145[j], t148);
						t146[j] = vgetq_lane_u32::<0>(t149[0]);
						t146[8 + j] = vgetq_lane_u32::<0>(t149[1]);
					}
					t141 = core::mem::transmute::<[u32; 16], R<2>>(t146);
				} else {
					t141 = i04085ba3d74aa502(l, lid0, t125, a0, x16, x17, x7, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
				}
				t123 = R(core::array::from_fn(|r| vbslq_u32(t125[0], t141[r], t123[r])));
			}
			let t150 = words1(t1);
			stj_u64(live, t123, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t150[j] as usize * 48));
			let t151 = ia25ace247d6cfb46(l, lid0, live, x0, x1b, x1i, x2);
			let t152: R<1> = R([vmvnq_u32(t151[0])]);
			let t153: R<1> = R([vandq_u32(live[0], t152[0])]);
			if any(&t153) {
				let t154 = splat64(65536u64);
				let t155 = words1(t1);
				stj_u64(t153, t154, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t155[j] as usize * 48));
				let t156 = splat(5u32);
				let t157 = words1(t1);
				stj_u32(t153, t156, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t157[j] as usize * 48));
				let t158: R<1> = R([vandq_u32(t153[0], x11[0])]);
				{
					let t159 = lt64(x13, splat64(65536u64));
					let mut t160 = Z2;
					let t161: R<1> = R([vandq_u32(t158[0], t159[0])]);
					let t162: R<1> = R([vbicq_u32(t158[0], t159[0])]);
					{
						t160 = R(core::array::from_fn(|r| vbslq_u32(t161[0], x13[r], t160[r])));
					}
					{
						t160 = R(core::array::from_fn(|r| vbslq_u32(t162[0], t154[r], t160[r])));
					}
					let t163 = words1(t1);
					stj_u64(t158, t160, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t163[j] as usize * 48));
					let t164 = splat(7u32);
					let t165 = words1(t1);
					stj_u32(t158, t164, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t165[j] as usize * 48));
				}
				let t166 = ix_on(t153, t1);
				let t167 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t166, 48);
				let t168 = splat(128u32);
				let t169: R<1> = R([vorrq_u32(t167[0], t168[0])]);
				let t170 = words1(t1);
				stj_u32(t153, t169, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t170[j] as usize * 48));
				let t171 = ix_on(t153, t1);
				let t172 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t171, 48);
				let t173 = words1(t1);
				stj_u64(t153, t172, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t173[j] as usize * 48));
				let t174 = core::mem::transmute::<R<1>, [u32; 8]>(t153);
				for j in 0..8 { if t174[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t153[0])]);
			}
			if any(&live) {
				let t175 = ix_on(live, t1);
				let t176 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t175, 48);
				x19 = i4feca8d990d69406(l, lid0, live, x0, x1b, x1i, x2, x16, x8, t176, &mut x18);
				let mut t177 = Z2;
				let t178: R<1> = R([vandq_u32(live[0], x12[0])]);
				let t179: R<1> = R([vbicq_u32(live[0], x12[0])]);
				{
					t177 = R(core::array::from_fn(|r| vbslq_u32(t178[0], x13[r], t177[r])));
				}
				{
					t177 = R(core::array::from_fn(|r| vbslq_u32(t179[0], x19[r], t177[r])));
				}
				let t180 = words1(t1);
				stj_u64(live, t177, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t180[j] as usize * 48));
				let mut t181 = Z1;
				let t182: R<1> = R([vandq_u32(live[0], x12[0])]);
				let t183: R<1> = R([vbicq_u32(live[0], x12[0])]);
				{
					let t184 = splat(7u32);
					t181 = R([vbslq_u32(t182[0], t184[0], t181[0])]);
				}
				{
					t181 = R([vbslq_u32(t183[0], x18[0], t181[0])]);
				}
				let t185 = words1(t1);
				stj_u32(live, t181, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t185[j] as usize * 48));
				let t186: R<1> = R([vcneq_u32(x6[0], t7[0])]);
				let t187: R<1> = R([vandq_u32(live[0], t186[0])]);
				if any(&t187) {
					let t188 = ix_on(t187, t1);
					let t189 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t188, 48);
					let t190 = lt64(splat64(65536u64), t189);
					let t191: R<1> = R([vandq_u32(t187[0], t190[0])]);
					{
						let t192 = splat64(65536u64);
						let t193 = words1(t1);
						stj_u64(t191, t192, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t193[j] as usize * 48));
					}
					let t194 = ix_on(t187, t1);
					let t195 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t194, 48);
					let t196 = splat(128u32);
					let t197: R<1> = R([vorrq_u32(t195[0], t196[0])]);
					let t198 = words1(t1);
					stj_u32(t187, t197, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t198[j] as usize * 48));
				}
				let t199 = splat64(65536u64);
				x20 = t199;
				let t200: R<1> = R([vcneq_u32(x10[0], t10[0])]);
				let t201: R<1> = R([vandq_u32(live[0], t200[0])]);
				if any(&t201) {
					let t202: R<1> = R([x2[0]]);
					let t203 = shlv64(splat64(1u64), t202);
					let t204 = x3 | t203;
					x22 = i2e9ab732d7aaed49(l, lid0, t201, x0, x1b, x1i, x10, t204, &mut x21);
					let t205 = ix_on(t201, t11);
					let t206 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t205, 128);
					let t207 = ix_on(t201, t11);
					let t208 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t207, 128);
					let t209: R<1> = R([vaddq_u32(t208[0], t16[0])]);
					let t210: R<1> = R([vmulq_u32(t18[0], x10[0])]);
					let t211: R<1> = R([vaddq_u32(t209[0], t210[0])]);
					let t212: R<1> = R([t211[0]]);
					let t213 = t206 + cat_w(t212, Z1);
					let t214 = lda_u32(t213, t201);
					let t215: R<1> = R([vceqq_u32(t214[0], x22[0])]);
					let t216: R<1> = R([vandq_u32(t201[0], t215[0])]);
					if any(&t216) {
						let t217 = ix_on(t216, t11);
						let t218 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t217, 128);
						let t219 = ix_on(t216, t11);
						let t220 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t219, 128);
						let t221: R<1> = R([vaddq_u32(t220[0], t44[0])]);
						let t222: R<1> = R([vmulq_u32(t46[0], x10[0])]);
						let t223: R<1> = R([vaddq_u32(t221[0], t222[0])]);
						let t224: R<1> = R([t223[0]]);
						let t225 = t218 + cat_w(t224, Z1);
						x23 = lda_u64(t225, t216);
						let t226 = lt64(x23, splat64(65536u64));
						let mut t227 = Z2;
						let t228: R<1> = R([vandq_u32(t216[0], t226[0])]);
						let t229: R<1> = R([vbicq_u32(t216[0], t226[0])]);
						{
							t227 = R(core::array::from_fn(|r| vbslq_u32(t228[0], x23[r], t227[r])));
						}
						{
							t227 = R(core::array::from_fn(|r| vbslq_u32(t229[0], t199[r], t227[r])));
						}
						x20 = R(core::array::from_fn(|r| vbslq_u32(t216[0], t227[r], x20[r])));
					}
				}
				let t230 = ix_on(live, t1);
				let t231 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t230, 48);
				let t232: R<2>;
				let t233 = bits(&live);
				if t233.count_ones() <= 2 {
					let t234 = core::mem::transmute::<R<2>, [u32; 16]>(t231);
					let t235 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
					let mut t236 = [0u32; 16];
					let mut t237 = t233;
					while t237 != 0 {
						let j = t237.trailing_zeros() as usize;
						t237 &= t237 - 1;
						let t238 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t234[8 + j] as u64) << 32 | t234[j] as u64, (t235[8 + j] as u64) << 32 | t235[j] as u64);
						let t239: u64 = t238;
						t236[j] = t239 as u32;
						t236[8 + j] = (t239 >> 32) as u32;
					}
					t232 = core::mem::transmute::<[u32; 16], R<2>>(t236);
				} else {
					t232 = i20b42e3bc53d17de(l, lid0, live, t231, x20);
				}
				let t240 = words1(t1);
				stj_u64(live, t232, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t240[j] as usize * 48));
				let t241: R<1> = R([vcneq_u32(x6[0], t7[0])]);
				let mut t242 = Z2;
				let t243: R<1> = R([vandq_u32(live[0], t241[0])]);
				let t244: R<1> = R([vbicq_u32(live[0], t241[0])]);
				{
					let t245 = splat64(18446744073709551615u64);
					t242 = R(core::array::from_fn(|r| vbslq_u32(t243[0], t245[r], t242[r])));
				}
				if any(&t244) {
					let t246 = i9e06c4ab5888d82a(l, lid0, t244, x0, x1b, x1i, x2, x3, x19);
					t242 = R(core::array::from_fn(|r| vbslq_u32(t244[0], t246[r], t242[r])));
				}
				x24 = t242;
				let t247 = ne64(x24, splat64(18446744073709551615u64));
				let t248: R<1> = R([vandq_u32(live[0], t247[0])]);
				{
					let t249 = words1(t1);
					stj_u64(t248, x24, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t249[j] as usize * 48));
				}
				let t250 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t250[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `sk_register`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f6b5b8a9d68cfaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `parts_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `wave_gate_pick_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f8c22e78badfcdb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: bool = false;
	let mut x9: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = (x2 as *const u32).read_unaligned();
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

/// `ch_pv_head_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fa90781a53aff27(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 56);
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 56);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, t12[j], 8u32);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = splat64(x0 as usize as u64);
			t10 = ie9dee7158312ecf0(l, lid0, live, t16, t9, 8u32);
		}
		x2 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 56);
		let t19: R<1>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, t21[j], 4u32);
				t22[j] = t24;
			}
			t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			t19 = ie9dee7158312ecf0(l, lid0, live, t25, t18, 4u32);
		}
		x3 = t19;
		let t26 = ix_on(live, t0);
		let t27 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t26, 56);
		let t28 = splat(1u32);
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = ix_on(t30, t0);
			let t32 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t31, 56);
			let t33: R<1>;
			let t34 = bits(&t30);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t32);
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ifb675e8bacc06e11(l, lid0, splat(u32::MAX), t35[j], t36[j], 2u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(2u32);
				t33 = iac93a5ecc9e9f7cf(l, lid0, t30, t32, x2, t40);
			}
			let t41 = cat_w(lo(t33), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t30[0], t41[r], res[r])));
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t42 = ix_on(live, t0);
			let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 56);
			let t44 = splat(3u32);
			let t45: R<1> = R([vceqq_u32(x3[0], t44[0])]);
			let t46 = splat(4u32);
			let t47: R<1> = R([vceqq_u32(x3[0], t46[0])]);
			let t48: R<1> = R([vorrq_u32(t45[0], t47[0])]);
			let mut t49 = Z1;
			let t50: R<1> = R([vandq_u32(live[0], t48[0])]);
			let t51: R<1> = R([vbicq_u32(live[0], t48[0])]);
			{
				t49 = R([vbslq_u32(t50[0], t28[0], t49[0])]);
			}
			{
				t49 = R([vbslq_u32(t51[0], t3[0], t49[0])]);
			}
			let t52: R<1>;
			let t53 = bits(&live);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
				let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t56 = core::mem::transmute::<R<1>, [u32; 8]>(t49);
				let mut t57 = [0u32; 8];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ifb675e8bacc06e11(l, lid0, splat(u32::MAX), t54[j], t55[j], t56[j]);
					t57[j] = t59;
				}
				t52 = core::mem::transmute::<[u32; 8], R<1>>(t57);
			} else {
				t52 = iac93a5ecc9e9f7cf(l, lid0, live, t43, x2, t49);
			}
			let t60 = cat_w(lo(t52), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `span_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fda202160dbcb07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>, x4: u32) {
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	x5 = cat_w(lo(t1), Z1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat(0i32 as u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t8, Z1) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[1]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<1> = R([vld1q_u32(t13xl.as_ptr().add(0))]);
		let t15: R<1> = R([vld1q_u32(t13xh.as_ptr().add(0))]);
		let t16 = cat_w(t14, t15);
		let t17: R<1> = R([t16[0]]);
		t4 = R([vbslq_u32(t6[0], t17[0], t4[0])]);
	}
	let t18 = words1(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20: R<1> = R([vaddq_u32(x1[0], t19[0])]);
	let t21 = words1(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `wv_row_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fe3d9757982ae7c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x10 = R([veorq_u32(t0[0], x9[0])]);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<1>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			t2 = ifbdf1c5eaa55e07d(l, lid0, t1, x1, x8);
		}
		let t8 = splat(x11);
		let t9: R<1> = R([vcltq_u32(t8[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t9[0])]);
		if !any(&t1) { break; }
		let t10 = splat(x11);
		x12 = ie8666bb713acc52c(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t10);
		let t11: R<1> = R([x12[0]]);
		let t12: R<1> = R([veorq_u32(x10[0], t11[0])]);
		let t13 = splat(2246822519u32);
		let t14: R<1> = R([vmulq_u32(t12[0], t13[0])]);
		x10 = R([vbslq_u32(t1[0], t14[0], x10[0])]);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([veorq_u32(x10[0], t16[0])]);
		let t18 = splat(3266489917u32);
		let t19: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		x10 = R([vbslq_u32(t1[0], t19[0], x10[0])]);
		let t20: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x10[0], t22[0])]);
	return res;
}

/// `wv_ekey`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ff3089c96a645d5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>, x5: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(x5);
		let t6 = i6883986c801583a5(l, lid0, t3, x0b, x0i, x1, t5);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t6[r], t2[r])));
	}
	if any(&t4) {
		let t7 = iota(x0i);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u64(x0b as *const u8, t8, 144);
		let t10 = ix_on(t4, t7);
		let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 144);
		let t12 = splat(x5);
		let t13 = ica9710b0a36b9977(l, lid0, t4, t9, t11, x2, x3, x4, t12);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t13[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `text_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ff67a7144aecab2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> [[u8; 24]; 8] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	x3_0 = 0usize as *const u8;
	let t0 = Z1;
	x3_8 = t0;
	x3_12 = t0;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 8];
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x3_8);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x3_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i300c81d8d784a442(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x10 = R([veorq_u32(t0[0], x9[0])]);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<1>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			t2 = ifbdf1c5eaa55e07d(l, lid0, t1, x1, x8);
		}
		let t8 = splat(x11);
		let t9: R<1> = R([vcltq_u32(t8[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t9[0])]);
		if !any(&t1) { break; }
		let t10 = splat(x11);
		x12 = i2f2e4282c89d0505(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t10);
		let t11: R<1> = R([x12[0]]);
		let t12: R<1> = R([veorq_u32(x10[0], t11[0])]);
		let t13 = splat(2246822519u32);
		let t14: R<1> = R([vmulq_u32(t12[0], t13[0])]);
		x10 = R([vbslq_u32(t1[0], t14[0], x10[0])]);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([veorq_u32(x10[0], t16[0])]);
		let t18 = splat(3266489917u32);
		let t19: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		x10 = R([vbslq_u32(t1[0], t19[0], x10[0])]);
		let t20: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x10[0], t22[0])]);
	return res;
}

/// `text_ok`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i302f6e1bb6f336e2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i322f4ff78994b22e(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z1;
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vandq_u32(t2[0], t5[0])]);
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i303338d114a2f49b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = ic7abe6beb690d881(l, lid0, live, x0, x1, x2);
	res = i4f183bad7316eb74(l, lid0, live, t0, x3 & 268435455u32, x4);
	return res;
}

/// `layer_part`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30ce89e133ba0158(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i33913ec16f0e851f(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t4[0], vdupq_n_s32(-1))]);
		let t5: R<2>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[8 + j] = vgetq_lane_u32::<0>(t10[1]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z1;
			t5 = i8662c43f4e55a1aa(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14: R<1> = R([vandq_u32(t2[0], t13[0])]);
		{
			let t15 = splat(1u32);
			let t16: R<1> = R([vaddq_u32(x5[0], t15[0])]);
			x2 = R([vbslq_u32(t14[0], t16[0], x2[0])]);
		}
		let t17: R<1> = R([vbicq_u32(t2[0], t13[0])]);
		{
			x3 = R([vbslq_u32(t17[0], x5[0], x3[0])]);
		}
	}
	let t18: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	let mut t20: R<1> = t18;
	if any(&t19) {
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[8 + j] = vgetq_lane_u32::<0>(t26[1]);
			}
			t21 = core::mem::transmute::<[u32; 16], R<2>>(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z1;
			t21 = i8662c43f4e55a1aa(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = R([vbslq_u32(t19[0], t29[0], t20[0])]);
	}
	let mut t30 = Z1;
	let t31: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		t30 = R([vbslq_u32(t31[0], x2[0], t30[0])]);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
	}
	res = t30;
	return res;
}

/// `merge_encsum_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30d3db8d9022ddec(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `wv_flips`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30e5f0f8b2735be3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: i32) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = i9b718872bf565273(l, lid0, live, t2, x1);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 144);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t10 = i5fc9e3d704c246fd(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 144);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t18);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = ifd9a00c6344d4363(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		let mut t31: R<1> = t29;
		if any(&t30) {
			let t32 = ifd9a00c6344d4363(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33: R<1> = R([vceqq_u32(t32[0], x3[0])]);
			t31 = R([vbslq_u32(t30[0], t33[0], t31[0])]);
		}
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_name`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3101405974d17494(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64);
	let t1 = lda_u32(t0, live);
	res = cat_w(lo(t1), Z1);
	return res;
}

/// `n_out`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31094903b6b44f74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_grp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31330b7cb19c69ff(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: &mut R<1>, x5: &mut R<2>, x6: &mut R<1>, x7: &mut R<2>, x8: &mut R<1>) -> R<1> {
	let [mut x9, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(if 0i32 != 0 { 1 } else { 0 });
	(*x4) = t0;
	let t1 = splat(if 0i32 != 0 { 1 } else { 0 });
	(*x6) = t1;
	let t2 = splat(if 0i32 != 0 { 1 } else { 0 });
	(*x8) = t2;
	let t3 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(x2[0], t4[0])]);
	let t6 = splat(8u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8: R<1> = R([vaddq_u32(t3[0], t7[0])]);
	let t9 = ix_on(live, t8);
	let t10 = ld_u64(x0 as *const u8, t9, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t10[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
	let t11 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t12 = splat(7u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14: R<1> = R([vmulq_u32(t6[0], t13[0])]);
	let t15: R<1> = R([vaddq_u32(t11[0], t14[0])]);
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x0 as *const u8, t16, 1);
	(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0].0[r])));
	if ((x3) == (6u32)) {
		res = Z1;
		return res;
	}
	let t18 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t19 = Z1;
	let t20: R<1> = R([vaddq_u32(x2[0], t19[0])]);
	let t21: R<1> = R([vmulq_u32(t6[0], t20[0])]);
	let t22: R<1> = R([vaddq_u32(t18[0], t21[0])]);
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x0 as *const u8, t23, 1);
	let t25 = t24 & splat64(2i64 as u64);
	x9 = ne64(t25, splat64(0i64 as u64));
	let t26 = i2566268ce603d243(l, lid0, live, x0, x1);
	let t27: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t28: R<1> = R([vmulq_u32(t6[0], t27[0])]);
	let t29: R<1> = R([vaddq_u32(t26[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	x10 = R([t31[0]]);
	let t32 = splat(1u32);
	let t33: R<1> = R([vceqq_u32(x10[0], t32[0])]);
	let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
	{
		let t35: R<1> = R([vshrq_n_u32::<31>(x9[0])]);
		(*x4) = R([vbslq_u32(t34[0], t35[0], (*x4)[0])]);
	}
	let t36: R<1> = R([vbicq_u32(live[0], t33[0])]);
	{
		let t37 = splat(2u32);
		let t38: R<1> = R([vceqq_u32(x10[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(t36[0], t38[0])]);
		{
			let t40 = splat(if 1i32 != 0 { 1 } else { 0 });
			(*x8) = R([vbslq_u32(t39[0], t40[0], (*x8)[0])]);
		}
		let t41: R<1> = R([vbicq_u32(t36[0], t38[0])]);
		{
			let t42 = eq64((*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
			let t43: R<1> = R([vandq_u32(x9[0], t42[0])]);
			let t44: R<1> = R([vmvnq_u32(t43[0])]);
			let t45: R<1> = R([vandq_u32(t41[0], t44[0])]);
			{
				let t46: R<1> = R([vshrq_n_u32::<31>(x9[0])]);
				(*x4) = R([vbslq_u32(t45[0], t46[0], (*x4)[0])]);
				let t47 = splat(if 1i32 != 0 { 1 } else { 0 });
				(*x6) = R([vbslq_u32(t45[0], t47[0], (*x6)[0])]);
			}
		}
	}
	let mut t48 = Z1;
	let t49: R<1> = R([vandq_u32(live[0], (*x4)[0])]);
	let t50: R<1> = R([vbicq_u32(live[0], (*x4)[0])]);
	{
		t48 = R([vbslq_u32(t49[0], t32[0], t48[0])]);
	}
	{
		t48 = R([vbslq_u32(t50[0], t19[0], t48[0])]);
	}
	let mut t51 = Z1;
	let t52: R<1> = R([vandq_u32(live[0], (*x6)[0])]);
	let t53: R<1> = R([vbicq_u32(live[0], (*x6)[0])]);
	{
		t51 = R([vbslq_u32(t52[0], t32[0], t51[0])]);
	}
	{
		t51 = R([vbslq_u32(t53[0], t19[0], t51[0])]);
	}
	res = R([vaddq_u32(t48[0], t51[0])]);
	return res;
}

/// `delta_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i315cf881aa9a2649(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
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
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			t3 = i46ba30499d95dd4a(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<1>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			t12 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t18: R<1> = R([vmvnq_u32(t12[0])]);
		let t19: R<1> = R([vandq_u32(t0[0], t18[0])]);
		if any(&t19) {
			let t20: R<1>;
			let t21 = bits(&t19);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t20 = i0922cf7e065fdad3(l, lid0, t19, x4);
			}
			let t26: R<1> = R([vaddq_u32(x2[0], t20[0])]);
			res = R([vbslq_u32(t19[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t27: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t27) {
			let t28: R<1>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t31 = [0u32; 8];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
			} else {
				t28 = ifffd04008e69d207(l, lid0, t27, x4);
			}
			let t34: R<1> = R([vaddq_u32(x2[0], t28[0])]);
			x2 = R([vbslq_u32(t27[0], t34[0], x2[0])]);
			let t35: R<1>;
			let t36 = bits(&t27);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				t35 = i096028717b329210(l, lid0, t27, x4);
			}
			x3 = t35;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_pass_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31824f56a58a3c93(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ic9b2a2b6cf15b18b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9b2a2b6cf15b18b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `delta_work`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3190d2aeec91e013(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 != 0u64;
	if t0 {
		t0 = (x2 as *const u32).read_unaligned() == 4294967295u32;
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(320usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31bbb7e581059498(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 208);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i3ae6ded38415a018(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 208);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i3ae6ded38415a018(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `anti_rows_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31bedf81ad9d637a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = idce2665280f603ee(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idce2665280f603ee(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `wv_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31d1c5582f2ce772(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x1);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(5u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t7 = ie3f59bb709e17b41(l, lid0, t5, t13, x1);
		}
		let t14: R<1>;
		let t15 = bits(&t5);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = id46bae68a696b38f(l, lid0, splat(u32::MAX), t16[j]);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			t14 = if6b32ef2b360713a(l, lid0, t5, t7);
		}
		t3 = R([vbslq_u32(t5[0], t14[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31f7530610fb2bd1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = ibda38fae827ca1ee(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = ibda38fae827ca1ee(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i322f4ff78994b22e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = i8f7167808e13c519(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `merge_encplan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i325a55d5095593e2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i39bffd854542be58(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i39bffd854542be58(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `ch_pv_term`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32816739e65cf974(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: &mut R<2>) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
	let t1 = splat(4294967294u32);
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = iota(x2i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t5, 56);
		let t7: R<2>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i7e17651cd0fc679f(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = i90e793ab3b0995cb(l, lid0, t3, x1, t6, x4);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t3[0], t7[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		let t16 = splat(1u32);
		res = R([vbslq_u32(t3[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x6 = ie8cd3526ec4f212f(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t17 = splat(4294967295u32);
		let t18: R<1> = R([vcneq_u32(x6[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21: R<1>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 12u32);
					t25[j] = t27;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				t21 = ie9dee7158312ecf0(l, lid0, t19, x1, x6, 12u32);
			}
			let t28: R<1> = R([vcltq_u32(x4[0], t21[0])]);
			t20 = R([vbslq_u32(t19[0], t28[0], t20[0])]);
		}
		let t29: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t29) {
			let t30: R<2>;
			let t31 = bits(&t29);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t35 = [0u32; 16];
				let mut t36 = t31;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], t34[j]);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t35);
			} else {
				t30 = if30d68ace53489cf(l, lid0, t29, x1, x6, x4);
			}
			(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t29[0], t30[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
			let t39 = splat(1u32);
			res = R([vbslq_u32(t29[0], t39[0], res[0])]);
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vcneq_u32(x6[0], t17[0])]);
			let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
			if any(&t41) {
				let t42 = iota(x2i);
				let t43 = ix_on(t41, t42);
				let t44 = ld_u64(x2b as *const u8, t43, 56);
				let t45 = ix_on(t41, t42);
				let t46 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t45, 56);
				let t47: R<2>;
				let t48 = bits(&t41);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t51 = [0u32; 16];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t47 = i8349fdfae9a40bd4(l, lid0, t41, x1, x6);
				}
				let t55 = splat64(((-1i32) as i64) as u64);
				let t56 = splat64(((-1i32) as i64) as u64);
				x7 = i8879e90130c64060(l, lid0, t41, x0, t44, t46, t47, t55, t56);
				let t57: R<1> = R([vceqq_u32(x7[0], t17[0])]);
				let mut t58 = Z1;
				let t59: R<1> = R([vandq_u32(t41[0], t57[0])]);
				let t60: R<1> = R([vbicq_u32(t41[0], t57[0])]);
				{
					let t61 = Z1;
					t58 = R([vbslq_u32(t59[0], t61[0], t58[0])]);
				}
				if any(&t60) {
					let t62 = ix_on(t60, t42);
					let t63 = ld_u64(x2b as *const u8, t62, 56);
					let t64 = cat_w(lo(x7), Z1);
					let t65 = i3fa33d6c9ecdfd8b(l, lid0, t60, x0, t63, t64, &mut (*x5));
					t58 = R([vbslq_u32(t60[0], t65[0], t58[0])]);
				}
				res = R([vbslq_u32(t41[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			if any(&live) {
				let t66 = iota(x2i);
				let t67 = ix_on(live, t66);
				let t68 = ld_u64(x2b as *const u8, t67, 56);
				let t69 = ix_on(live, t66);
				let t70 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t69, 56);
				let t71 = ifeac7376d74af133(l, lid0, live, x0, x1, t68, t70, x3, x4, &mut (*x5));
				res = R([vbslq_u32(live[0], t71[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_xtrace`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i329abd6a778b845b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(40usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = splat(253u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(t7[0], x2[0])]);
		let t9: R<1>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t11[j]);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat64(a1 as usize as u64);
			let t16 = splat(a2);
			t9 = i5eb6b67aede8ef98(l, lid0, t6, t15, t16, t8);
		}
		let t17 = ix_on(t6, t9);
		let t18 = ld_u32(a1 as *const u8, t17, 1);
		let t19: R<2>;
		let t20 = bits(&t6);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t18);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i358eb926e38b5413(l, lid0, splat(u32::MAX), a0, t21[j]);
				let t25: u64 = t24 as u64;
				t22[j] = t25 as u32;
				t22[8 + j] = (t25 >> 32) as u32;
			}
			t19 = core::mem::transmute::<[u32; 16], R<2>>(t22);
		} else {
			let t26 = splat64(a0 as usize as u64);
			t19 = i161679ae21517bdb(l, lid0, t6, t26, t18);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t19[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, 0u32);
				t29[j] = t31;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			let t32 = ida1ddee9d697f8f3(l, lid0, live, a1, a2, 0u32);
			t27 = splat(t32);
		}
		let t33 = ix_on(live, t27);
		let t34 = ld_u32(a1 as *const u8, t33, 1);
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
			let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t39 = [0u32; 8];
			let mut t40 = t36;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = ia06e5af14cd1ace5(l, lid0, splat(u32::MAX), a3, t37[j], t38[j]);
				t39[j] = t41;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t39);
		} else {
			let t42 = splat64(a3 as usize as u64);
			t35 = i2719a3e073455259(l, lid0, live, t42, t34, x2);
		}
		x4 = t35;
		let t43: R<1>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t46 = [0u32; 8];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), a3, t45[j]);
				t46[j] = t48;
			}
			t43 = core::mem::transmute::<[u32; 8], R<1>>(t46);
		} else {
			let t49 = splat64(a3 as usize as u64);
			t43 = i7c06c1558ed043dc(l, lid0, live, t49, x4);
		}
		let t50: R<1>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let mut t53 = [0u32; 8];
			let mut t54 = t51;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = i0eef5517b0747716(l, lid0, splat(u32::MAX), a4, t52[j]);
				t53[j] = vgetq_lane_u32::<0>(t55[0]);
			}
			t50 = core::mem::transmute::<[u32; 8], R<1>>(t53);
		} else {
			let t56 = splat64(a4 as usize as u64);
			t50 = id5731f759ce68c43(l, lid0, live, t56, t43);
		}
		x5 = t50;
		let t57: R<1>;
		let t58 = bits(&live);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t59[j]);
				t60[j] = t62;
			}
			t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
		} else {
			let t63 = splat64(a3 as usize as u64);
			t57 = i4e7f85ed6c92bde8(l, lid0, live, t63, x4);
		}
		let t64 = splat(2u32);
		let t65: R<1> = R([vceqq_u32(t57[0], t64[0])]);
		let mut t66 = Z1;
		let t67: R<1> = R([vandq_u32(live[0], t65[0])]);
		let t68: R<1> = R([vbicq_u32(live[0], t65[0])]);
		if any(&t67) {
			let t69: R<1>;
			let t70 = bits(&t67);
			if t70.count_ones() <= 2 {
				let t71 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t72 = [0u32; 8];
				let mut t73 = t70;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t71[j]);
					t72[j] = t74;
				}
				t69 = core::mem::transmute::<[u32; 8], R<1>>(t72);
			} else {
				let t75 = splat64(a4 as usize as u64);
				t69 = i0634ea037a392563(l, lid0, t67, t75, x0.wrapping_add(40usize), x5);
			}
			t66 = R([vbslq_u32(t67[0], t69[0], t66[0])]);
		}
		{
			let t76 = splat(4294967295u32);
			t66 = R([vbslq_u32(t68[0], t76[0], t66[0])]);
		}
		x6 = t66;
		let t77 = splat(4294967295u32);
		let t78: R<1> = R([vcneq_u32(x6[0], t77[0])]);
		let t79: R<1> = R([vandq_u32(live[0], t78[0])]);
		if any(&t79) {
			let t80: R<2>;
			let t81 = bits(&t79);
			if t81.count_ones() <= 2 {
				let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t83 = [0u32; 16];
				let mut t84 = t81;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t82[j]);
					let t86: u64 = t85 as usize as u64;
					t83[j] = t86 as u32;
					t83[8 + j] = (t86 >> 32) as u32;
				}
				t80 = core::mem::transmute::<[u32; 16], R<2>>(t83);
			} else {
				let t87 = splat64(a5 as usize as u64);
				t80 = id0e6af1afcc94e57(l, lid0, t79, t87, x0.wrapping_add(40usize), x6);
			}
			let t88 = splat(4u32);
			let t89: R<1> = R([vaddq_u32(t88[0], x2[0])]);
			let t90: R<1>;
			let t91 = bits(&t79);
			if t91.count_ones() <= 2 {
				let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t92[j]);
					t93[j] = t95;
				}
				t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
			} else {
				let t96 = splat64(a1 as usize as u64);
				let t97 = splat(a2);
				t90 = i5eb6b67aede8ef98(l, lid0, t79, t96, t97, t89);
			}
			let t98 = ix_on(t79, t90);
			let t99 = ld_u32(a1 as *const u8, t98, 1);
			let t100: R<2>;
			let t101 = bits(&t79);
			if t101.count_ones() <= 2 {
				let t102 = core::mem::transmute::<R<2>, [u32; 16]>(t80);
				let t103 = core::mem::transmute::<R<1>, [u32; 8]>(t99);
				let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t105 = [0u32; 16];
				let mut t106 = t101;
				while t106 != 0 {
					let j = t106.trailing_zeros() as usize;
					t106 &= t106 - 1;
					let t107 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t102[8 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t103[j], t104[j]);
					let t108: u64 = t107 as u64;
					t105[j] = t108 as u32;
					t105[8 + j] = (t108 >> 32) as u32;
				}
				t100 = core::mem::transmute::<[u32; 16], R<2>>(t105);
			} else {
				t100 = ida10d64194e4ab8c(l, lid0, t79, t80, t99, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t79[0], t100[r], res[r])));
			live = R([vbicq_u32(live[0], t79[0])]);
		}
		if any(&live) {
			let t109: R<1>;
			let t110 = bits(&live);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 8];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, 2u32);
					t111[j] = t113;
				}
				t109 = core::mem::transmute::<[u32; 8], R<1>>(t111);
			} else {
				let t114 = ida1ddee9d697f8f3(l, lid0, live, a1, a2, 2u32);
				t109 = splat(t114);
			}
			let t115 = ix_on(live, t109);
			x7 = ld_u32(a1 as *const u8, t115, 1);
			let t116: R<1>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t119 = [0u32; 8];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t118[j]);
					t119[j] = t121;
				}
				t116 = core::mem::transmute::<[u32; 8], R<1>>(t119);
			} else {
				let t122 = splat64(a3 as usize as u64);
				t116 = i4e7f85ed6c92bde8(l, lid0, live, t122, x4);
			}
			let t123: R<1> = R([vceqq_u32(t116[0], t64[0])]);
			let t124: R<1> = R([vandq_u32(live[0], t123[0])]);
			let mut t125: R<1> = t123;
			if any(&t124) {
				let t126: R<1>;
				let t127 = bits(&t124);
				if t127.count_ones() <= 2 {
					let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t129 = [0u32; 8];
					let mut t130 = t127;
					while t130 != 0 {
						let j = t130.trailing_zeros() as usize;
						t130 &= t130 - 1;
						let t131 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), a3, t128[j]);
						t129[j] = if t131 { u32::MAX } else { 0 };
					}
					t126 = core::mem::transmute::<[u32; 8], R<1>>(t129);
				} else {
					let t132 = splat64(a3 as usize as u64);
					t126 = i9b718872bf565273(l, lid0, t124, t132, x4);
				}
				t125 = R([vbslq_u32(t124[0], t126[0], t125[0])]);
			}
			let t133: R<1> = R([vandq_u32(live[0], t125[0])]);
			{
				let t134: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t133[0], t134[0], x7[0])]);
			}
			let t135 = splat(4u32);
			let t136: R<1> = R([vaddq_u32(t135[0], x2[0])]);
			let t137: R<1>;
			let t138 = bits(&live);
			if t138.count_ones() <= 2 {
				let t139 = core::mem::transmute::<R<1>, [u32; 8]>(t136);
				let mut t140 = [0u32; 8];
				let mut t141 = t138;
				while t141 != 0 {
					let j = t141.trailing_zeros() as usize;
					t141 &= t141 - 1;
					let t142 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), a1, a2, t139[j]);
					t140[j] = t142;
				}
				t137 = core::mem::transmute::<[u32; 8], R<1>>(t140);
			} else {
				let t143 = splat64(a1 as usize as u64);
				let t144 = splat(a2);
				t137 = i5eb6b67aede8ef98(l, lid0, live, t143, t144, t136);
			}
			let t145 = ix_on(live, t137);
			x8 = ld_u32(a1 as *const u8, t145, 1);
			let t146: R<1>;
			let t147 = bits(&live);
			if t147.count_ones() <= 2 {
				let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t149 = [0u32; 8];
				let mut t150 = t147;
				while t150 != 0 {
					let j = t150.trailing_zeros() as usize;
					t150 &= t150 - 1;
					let t151 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t148[j]);
					t149[j] = t151;
				}
				t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
			} else {
				let t152 = splat64(a4 as usize as u64);
				t146 = i7e355091b6acf7f2(l, lid0, live, t152, x0.wrapping_add(40usize), x5);
			}
			x9 = t146;
			let t153 = splat(2147483648u32);
			let t154: R<1> = R([vandq_u32(x8[0], t153[0])]);
			let t155 = Z1;
			let t156: R<1> = R([vcneq_u32(t154[0], t155[0])]);
			let t157: R<1> = R([vcneq_u32(x9[0], t77[0])]);
			let t158: R<1> = R([vandq_u32(t156[0], t157[0])]);
			let t159: R<1> = R([vandq_u32(live[0], t158[0])]);
			if any(&t159) {
				let t160: R<2>;
				let t161 = bits(&t159);
				if t161.count_ones() <= 2 {
					let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let t163 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t165 = [0u32; 16];
					let mut t166 = t161;
					while t166 != 0 {
						let j = t166.trailing_zeros() as usize;
						t166 &= t166 - 1;
						let t167 = i303338d114a2f49b(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t162[j], t163[j], t164[j]);
						let t168: u64 = t167 as u64;
						t165[j] = t168 as u32;
						t165[8 + j] = (t168 >> 32) as u32;
					}
					t160 = core::mem::transmute::<[u32; 16], R<2>>(t165);
				} else {
					let t169 = splat64(a5 as usize as u64);
					t160 = icb7eddaec0f9dc7d(l, lid0, t159, t169, x0.wrapping_add(40usize), x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t159[0], t160[r], res[r])));
				live = R([vbicq_u32(live[0], t159[0])]);
			}
			if any(&live) {
				let t170 = splat(12u32);
				let t171: R<1> = R([vaddq_u32(x4[0], t170[0])]);
				let t172 = ix_on(live, t171);
				let t173 = ld_u32(a3 as *const u8, t172, 1);
				let t174 = splat(536870912u32);
				let t175: R<1> = R([vandq_u32(t173[0], t174[0])]);
				let t176: R<1> = R([vcneq_u32(t175[0], t155[0])]);
				let t177 = splat(1073741824u32);
				let t178: R<1> = R([vandq_u32(x8[0], t177[0])]);
				let t179: R<1> = R([vcneq_u32(t178[0], t155[0])]);
				let t180: R<1> = R([vandq_u32(t176[0], t179[0])]);
				let t181: R<1> = R([vandq_u32(live[0], t180[0])]);
				if any(&t181) {
					let t182: R<1>;
					let t183 = bits(&t181);
					if t183.count_ones() <= 2 {
						let t184 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t185 = [0u32; 8];
						let mut t186 = t183;
						while t186 != 0 {
							let j = t186.trailing_zeros() as usize;
							t186 &= t186 - 1;
							let t187 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), a3, t184[j]);
							t185[j] = t187;
						}
						t182 = core::mem::transmute::<[u32; 8], R<1>>(t185);
					} else {
						let t188 = splat64(a3 as usize as u64);
						t182 = i6b371e870e33c626(l, lid0, t181, t188, x4);
					}
					let t189 = splat(1u32);
					let t190: R<1> = R([vsubq_u32(t182[0], t189[0])]);
					let t191: R<1> = R([vceqq_u32(x3[0], t190[0])]);
					let t192 = splat(2147483647u32);
					let t193: R<1> = R([vceqq_u32(x8[0], t192[0])]);
					let t194: R<1> = R([vorrq_u32(t191[0], t193[0])]);
					let t195: R<1> = R([vandq_u32(t181[0], t194[0])]);
					{
						let t196 = splat64(0i64 as u64);
						res = R(core::array::from_fn(|r| vbslq_u32(t195[0], t196[r], res[r])));
						live = R([vbicq_u32(live[0], t195[0])]);
					}
					let t197: R<1> = R([vandq_u32(t181[0], live[0])]);
					if any(&t197) {
						let t198: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
						x7 = R([vbslq_u32(t197[0], t198[0], x7[0])]);
						let t199 = splat(1073741823u32);
						let t200: R<1> = R([vandq_u32(x8[0], t199[0])]);
						x8 = R([vbslq_u32(t197[0], t200[0], x8[0])]);
					}
				}
				if any(&live) {
					let t201: R<1>;
					let t202 = bits(&live);
					if t202.count_ones() <= 2 {
						let t203 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t204 = [0u32; 8];
						let mut t205 = t202;
						while t205 != 0 {
							let j = t205.trailing_zeros() as usize;
							t205 &= t205 - 1;
							let t206 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), a3, t203[j]);
							t204[j] = t206;
						}
						t201 = core::mem::transmute::<[u32; 8], R<1>>(t204);
					} else {
						let t207 = splat64(a3 as usize as u64);
						t201 = i4e7f85ed6c92bde8(l, lid0, live, t207, x4);
					}
					let t208: R<1>;
					let t209 = bits(&live);
					if t209.count_ones() <= 2 {
						let t210 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let t211 = core::mem::transmute::<R<1>, [u32; 8]>(t201);
						let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t213 = [0u32; 8];
						let mut t214 = t209;
						while t214 != 0 {
							let j = t214.trailing_zeros() as usize;
							t214 &= t214 - 1;
							let t215 = i754bee682957cf06(l, lid0, splat(u32::MAX), x0, t210[j], t211[j], t212[j] as i32);
							t213[j] = t215;
						}
						t208 = core::mem::transmute::<[u32; 8], R<1>>(t213);
					} else {
						t208 = i4cc054573dd6d17e(l, lid0, live, x0, x5, t201, x7);
					}
					x10 = t208;
					let t216 = splat64(a5 as usize as u64);
					let t217 = splat64(a4 as usize as u64);
					let t218 = ie7bc6ad64b2728e5(l, lid0, live, t216, t217, x5, x10, x8, x3);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t218[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}


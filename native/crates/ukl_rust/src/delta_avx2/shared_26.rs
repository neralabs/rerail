//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65bbfe188214a4d1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>) -> [[u8; 48]; 8] {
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
	x5 = ibba1d7bf6bf72d15(l, lid0, live, x0, x1b, x1i, x2);
	x8 = i63dfb18f0b78293a(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x6);
	let t10 = splat(4294967295u32);
	x9 = t10;
	x10 = ib805bffa44fad979(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x9);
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
	let t51 = ifa96581282ccd82c(l, lid0, live, x0, x1b, x1i, x2);
	let t52: R<1> = R([vmvnq_u32(t51[0])]);
	let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
	let mut t54: R<1> = t52;
	if any(&t53) {
		let t55 = ix_on(t53, t11);
		let t56 = ld_u64(x1b as *const u8, t55, 128);
		let t57 = i680e3cc58a4fda2e(l, lid0, t53, x0, x1b, x1i, x2);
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
		let t90 = if515d2c7d84ff812(l, lid0, live, x0, x1b, x1i, x2, &mut x14, &mut x15);
		let t91: R<1> = R([vceqq_u32(t90[0], t10[0])]);
		let t92: R<1> = R([vandq_u32(live[0], t91[0])]);
		let mut t93: R<1> = t91;
		if any(&t92) {
			let t94 = ix_on(t92, t11);
			let t95 = ld_u64(x1b as *const u8, t94, 128);
			let t96 = i840db88c44579785(l, lid0, t92, x0, x1b, x1i, x2);
			let t97 = ibba1d7bf6bf72d15(l, lid0, t92, x0, x1b, x1i, x2);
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
			let t151 = ifa96581282ccd82c(l, lid0, live, x0, x1b, x1i, x2);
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
				x19 = i244dc59003a71216(l, lid0, live, x0, x1b, x1i, x2, x16, x8, t176, &mut x18);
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
					x22 = i63dfb18f0b78293a(l, lid0, t201, x0, x1b, x1i, x10, t204, &mut x21);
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
					let t246 = i4ec585cd371c0172(l, lid0, t244, x0, x1b, x1i, x2, x3, x19);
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

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65e9edabd4d55458(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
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
		let t2 = id7f62e59ff03d75f(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
		let t3 = (bits(&live).trailing_zeros() as usize).min(7);
		let t4 = core::mem::transmute::<R<2>, [u32; 16]>(t2);
		t0 = { let j = t3; (((t4[8 + j] as u64) << 32 | t4[j] as u64) as i64) };
	} else {
		let t5 = i7a883994139c7412(l, lid0, live, a3, a4, x1, x2);
		let t6 = (bits(&live).trailing_zeros() as usize).min(7);
		let t7 = core::mem::transmute::<R<2>, [u32; 16]>(t5);
		t0 = { let j = t6; (((t7[8 + j] as u64) << 32 | t7[j] as u64) as i64) };
	}
	res = t0;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6630dbb93a430624(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 312);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 312);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i4de264f04be4aa27(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
			let t24 = i726eb9c947aab882(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i40203ab05b57a920(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_count`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66552f1da0295475(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>, x4: &mut R<2>) -> R<1> {
	let mut x5 = [[0u8; 24]; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let mut x16: u64 = 0;
	let mut x18: u64 = 0;
	let mut x6 = Z1;
	let [mut x9, mut x10, mut x12, mut x13, mut x14, mut x15, mut x17, mut x19, mut x20] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words1(t0);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words1(t0);
	stj_u8(live, t4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x6 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t11 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = 0u32;
		loop {
			if !(x7 < 256u32) { break; }
			let t18 = ic6e841ff9eba1675(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x8 = 0u32;
		loop {
			if !(x8 < 256u32) { break; }
			let t20: R<2>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 16];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t25 = i5ad7abb50c6bcaf2(l, lid0, t24);
					let t26: u64 = t25;
					t22[j] = t26 as u32;
					t22[8 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<2>>(t22);
			} else {
				t20 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			}
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t33 = i5ad7abb50c6bcaf2(l, lid0, t32);
				let t34: u64 = t33;
				t30[j] = t34 as u32;
				t30[8 + j] = (t34 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			t28 = i1420ba1b9add0390(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		}
		x9 = t28;
		let t35 = splat64(0u64);
		x10 = t35;
		let t36 = ix_on(live, t0);
		let t37 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t36, 24);
		let t38: R<1> = R([vceqzq_u32(t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		{
			let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		if any(&live) {
			let t41 = Z1;
			let t42: R<1> = R([vceqq_u32(x6[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			if any(&t43) {
				x11 = 0u64;
				let mut t44 = t43;
				loop {
					let t45 = lt64(splat64(x11), x9);
					let t46 = ix_on(t44, t0);
					let t47 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t46, 24);
					let t48: R<1> = R([vtstq_u32(t47[0], t47[0])]);
					let t49: R<1> = R([vandq_u32(t45[0], t48[0])]);
					t44 = R([vandq_u32(t44[0], t49[0])]);
					if !any(&t44) { break; }
					let t50: R<2>;
					let t51 = bits(&t44);
					if t51.count_ones() <= 2 {
						let mut t52 = [0u32; 16];
						let mut t53 = t51;
						while t53 != 0 {
							let j = t53.trailing_zeros() as usize;
							t53 &= t53 - 1;
							let t54: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t55 = i5ad7abb50c6bcaf2(l, lid0, t54);
							let t56: u64 = t55;
							t52[j] = t56 as u32;
							t52[8 + j] = (t56 >> 32) as u32;
						}
						t50 = core::mem::transmute::<[u32; 16], R<2>>(t52);
					} else {
						t50 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t57: R<2>;
					let t58 = bits(&t44);
					if t58.count_ones() <= 2 {
						let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
						let mut t60 = [0u32; 16];
						let mut t61 = t58;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t59[8 + j] as u64) << 32 | t59[j] as u64);
							let t63: u64 = t62 as u64;
							t60[j] = t63 as u32;
							t60[8 + j] = (t63 >> 32) as u32;
						}
						t57 = core::mem::transmute::<[u32; 16], R<2>>(t60);
					} else {
						t57 = icf9216f333892545(l, lid0, t44, t50);
					}
					x12 = t57;
					let t64: R<2>;
					let t65 = bits(&t44);
					if t65.count_ones() <= 2 {
						let mut t66 = [0u32; 16];
						let mut t67 = t65;
						while t67 != 0 {
							let j = t67.trailing_zeros() as usize;
							t67 &= t67 - 1;
							let t68: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t69 = i5ad7abb50c6bcaf2(l, lid0, t68);
							let t70: u64 = t69;
							t66[j] = t70 as u32;
							t66[8 + j] = (t70 >> 32) as u32;
						}
						t64 = core::mem::transmute::<[u32; 16], R<2>>(t66);
					} else {
						t64 = i1420ba1b9add0390(l, lid0, t44, x5.as_mut_ptr() as *const u8, 0u32);
					}
					x13 = t64;
					let t71 = eq64(x12, x3);
					let t72: R<1> = R([vandq_u32(t44[0], t71[0])]);
					{
						x10 = R(core::array::from_fn(|r| vbslq_u32(t72[0], x13[r], x10[r])));
					}
					let t73: R<1> = R([vandq_u32(t44[0], live[0])]);
					let t74 = x11;
					x11 = x11.wrapping_add(1u64);
				}
			}
			let t75: R<1> = R([vbicq_u32(live[0], t42[0])]);
			if any(&t75) {
				let t76: R<1> = R([vceqq_u32(x6[0], t7[0])]);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				if any(&t77) {
					let t78: R<2>;
					let t79 = bits(&t77);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 16];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t83 = i5ad7abb50c6bcaf2(l, lid0, t82);
							let t84: u64 = t83;
							t80[j] = t84 as u32;
							t80[8 + j] = (t84 >> 32) as u32;
						}
						t78 = core::mem::transmute::<[u32; 16], R<2>>(t80);
					} else {
						t78 = i1420ba1b9add0390(l, lid0, t77, x5.as_mut_ptr() as *const u8, 0u32);
					}
					let t85: R<2>;
					let t86 = bits(&t77);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t78);
						let mut t88 = [0u32; 16];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t87[8 + j] as u64) << 32 | t87[j] as u64);
							let t91: u64 = t90 as u64;
							t88[j] = t91 as u32;
							t88[8 + j] = (t91 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 16], R<2>>(t88);
					} else {
						t85 = icf9216f333892545(l, lid0, t77, t78);
					}
					x14 = t85;
					x15 = t35;
					x16 = 0u64;
					let mut t92 = t77;
					loop {
						let t93 = lt64(splat64(x16), x9);
						let t94 = ix_on(t92, t0);
						let t95 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t94, 24);
						let t96: R<1> = R([vtstq_u32(t95[0], t95[0])]);
						let t97: R<1> = R([vandq_u32(t93[0], t96[0])]);
						t92 = R([vandq_u32(t92[0], t97[0])]);
						if !any(&t92) { break; }
						let t98: R<2>;
						let t99 = bits(&t92);
						if t99.count_ones() <= 2 {
							let mut t100 = [0u32; 16];
							let mut t101 = t99;
							while t101 != 0 {
								let j = t101.trailing_zeros() as usize;
								t101 &= t101 - 1;
								let t102: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t103 = i5ad7abb50c6bcaf2(l, lid0, t102);
								let t104: u64 = t103;
								t100[j] = t104 as u32;
								t100[8 + j] = (t104 >> 32) as u32;
							}
							t98 = core::mem::transmute::<[u32; 16], R<2>>(t100);
						} else {
							t98 = i1420ba1b9add0390(l, lid0, t92, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x15 = x15 + t98;
						let t105: R<2>;
						let t106 = bits(&t92);
						if t106.count_ones() <= 2 {
							let mut t107 = [0u32; 16];
							let mut t108 = t106;
							while t108 != 0 {
								let j = t108.trailing_zeros() as usize;
								t108 &= t108 - 1;
								let t109: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t110 = i5ad7abb50c6bcaf2(l, lid0, t109);
								let t111: u64 = t110;
								t107[j] = t111 as u32;
								t107[8 + j] = (t111 >> 32) as u32;
							}
							t105 = core::mem::transmute::<[u32; 16], R<2>>(t107);
						} else {
							t105 = i1420ba1b9add0390(l, lid0, t92, x5.as_mut_ptr() as *const u8, 0u32);
						}
						x17 = t105;
						let t112 = x14 + x15;
						let t113 = eq64(t112, x3);
						let t114: R<1> = R([vandq_u32(t92[0], t113[0])]);
						{
							x10 = R(core::array::from_fn(|r| vbslq_u32(t114[0], x17[r], x10[r])));
						}
						let t115: R<1> = R([vandq_u32(t92[0], live[0])]);
						let t116 = x16;
						x16 = x16.wrapping_add(1u64);
					}
				}
				let t117: R<1> = R([vbicq_u32(t75[0], t76[0])]);
				if any(&t117) {
					let t118 = splat(2u32);
					let t119: R<1> = R([vceqq_u32(x6[0], t118[0])]);
					let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
					if any(&t120) {
						x18 = 0u64;
						let mut t121 = t120;
						loop {
							let t122 = lt64(splat64(x18), x9);
							let t123 = ix_on(t121, t0);
							let t124 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t123, 24);
							let t125: R<1> = R([vtstq_u32(t124[0], t124[0])]);
							let t126: R<1> = R([vandq_u32(t122[0], t125[0])]);
							t121 = R([vandq_u32(t121[0], t126[0])]);
							if !any(&t121) { break; }
							let t127: R<2>;
							let t128 = bits(&t121);
							if t128.count_ones() <= 2 {
								let mut t129 = [0u32; 16];
								let mut t130 = t128;
								while t130 != 0 {
									let j = t130.trailing_zeros() as usize;
									t130 &= t130 - 1;
									let t131: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t132 = i5ad7abb50c6bcaf2(l, lid0, t131);
									let t133: u64 = t132;
									t129[j] = t133 as u32;
									t129[8 + j] = (t133 >> 32) as u32;
								}
								t127 = core::mem::transmute::<[u32; 16], R<2>>(t129);
							} else {
								t127 = i1420ba1b9add0390(l, lid0, t121, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x19 = t127;
							let t134: R<2>;
							let t135 = bits(&t121);
							if t135.count_ones() <= 2 {
								let mut t136 = [0u32; 16];
								let mut t137 = t135;
								while t137 != 0 {
									let j = t137.trailing_zeros() as usize;
									t137 &= t137 - 1;
									let t138: *const u8 = ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t139 = i5ad7abb50c6bcaf2(l, lid0, t138);
									let t140: u64 = t139;
									t136[j] = t140 as u32;
									t136[8 + j] = (t140 >> 32) as u32;
								}
								t134 = core::mem::transmute::<[u32; 16], R<2>>(t136);
							} else {
								t134 = i1420ba1b9add0390(l, lid0, t121, x5.as_mut_ptr() as *const u8, 0u32);
							}
							x20 = t134;
							let t141 = eq64(x19, x3);
							let t142: R<1> = R([vandq_u32(t121[0], t141[0])]);
							{
								x10 = R(core::array::from_fn(|r| vbslq_u32(t142[0], x20[r], x10[r])));
							}
							let t143: R<1> = R([vandq_u32(t121[0], live[0])]);
							let t144 = x18;
							x18 = x18.wrapping_add(1u64);
						}
					}
					let t145: R<1> = R([vbicq_u32(t117[0], t119[0])]);
					{
						let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t145[0], t146[0], res[0])]);
						live = R([vbicq_u32(live[0], t145[0])]);
					}
				}
			}
			if any(&live) {
				let t147 = ix_on(live, t0);
				let t148 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t147, 24);
				let t149: R<1> = R([vceqzq_u32(t148[0])]);
				let t150: R<1> = R([vandq_u32(live[0], t149[0])]);
				{
					let t151 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t150[0], t151[0], res[0])]);
					live = R([vbicq_u32(live[0], t150[0])]);
				}
				if any(&live) {
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
					let t152 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t152[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `fx_lo`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6690f53b58199138(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `ch_rules`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66cbcdea38c251b5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> u32 {
    let a0: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6753cef51633a2d(l, lid0, live, a0);
	let t1: u32;
	if ((t0) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		let t2 = if6753cef51633a2d(l, lid0, live, a0);
		t1 = i79a67b89af92e6ed(l, lid0, live, arg0, t2);
	}
	res = t1;
	return res;
}

/// `ch_pv_head_agg`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66f89e2a27971f46(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = splat(2u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t5, 56);
	let t7 = Z1;
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(t4[0], t8[0])]);
	let mut t10 = Z1;
	let t11: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t12: R<1> = R([vbicq_u32(live[0], t9[0])]);
	if any(&t11) {
		let t13 = ix_on(t11, t0);
		let t14 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t13, 56);
		let t15: R<1>;
		let t16 = bits(&t11);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t18 = [0u32; 8];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, t17[j], 4u32);
				t18[j] = t20;
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			let t21 = splat64(x0 as usize as u64);
			t15 = ie9dee7158312ecf0(l, lid0, t11, t21, t14, 4u32);
		}
		let t22: R<1> = R([vshlq_u32(t15[0], vdupq_n_s32((25u32 & 31) as i32))]);
		t10 = R([vbslq_u32(t11[0], t22[0], t10[0])]);
	}
	{
		t10 = R([vbslq_u32(t12[0], t7[0], t10[0])]);
	}
	res = t10;
	return res;
}

/// `fx_wants`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66fbb463a08bfaf3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 144);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t7, 144);
		let t9 = splat(1u32);
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12: R<1> = R([vmvnq_u32(x2[0])]);
			let t13 = ix_on(t11, t0);
			let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 144);
			let t15: R<1> = R([vcneq_u32(t14[0], t9[0])]);
			let t16: R<1> = R([vorrq_u32(t12[0], t15[0])]);
			let t17 = splat(0i32 as u32);
			let t18: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x1[0]), vreinterpretq_s32_u32(t17[0]))]);
			let t19: R<1> = R([vorrq_u32(t16[0], t18[0])]);
			res = R([vbslq_u32(t11[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t20 = ix_on(live, t0);
			let t21 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t20, 144);
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(x2[0], t23[0])]);
			let t25 = splat(0i32 as u32);
			let t26: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x1[0]), vreinterpretq_s32_u32(t25[0]))]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_settled`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6703dce0e501dc3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i096e30986a79374c(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x5 == 4294967295u32;
	if !t1 {
		t1 = x5.checked_div(8u32).unwrap_or(0) != x3;
	}
	if t1 {
		res = 4294967295u32;
		return res;
	}
	let t2: i32;
	if ((x4) == (4u32)) {
		let mut t3: bool = x6 == 5u32;
		if !t3 {
			t3 = x6 == 6u32;
		}
		let mut t4: bool = t3;
		if !t4 {
			t4 = x6 == 7u32;
		}
		t2 = t4 as i32;
	} else {
		let mut t5: bool = x4 == 3u32;
		if t5 {
			t5 = x6 == 0u32;
		}
		let mut t6: bool = t5;
		if t6 {
			t6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t6 as i32;
	}
	x7 = t2 != 0;
	let t7: u32;
	if x7 {
		t7 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t7 = 4294967295u32;
	}
	res = t7;
	return res;
}

/// `delta_key_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67207689baed5b99(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `ch_single_wave`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6760414fdb03f201(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(5u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	let t4: R<1> = R([vorrq_u32(t1[0], t3[0])]);
	let t5 = splat(6u32);
	let t6: R<1> = R([vceqq_u32(x0[0], t5[0])]);
	let t7: R<1> = R([vorrq_u32(t4[0], t6[0])]);
	let t8 = splat(10u32);
	let t9: R<1> = R([vceqq_u32(x0[0], t8[0])]);
	let t10: R<1> = R([vorrq_u32(t7[0], t9[0])]);
	let t11 = splat(11u32);
	let t12: R<1> = R([vceqq_u32(x0[0], t11[0])]);
	res = R([vorrq_u32(t10[0], t12[0])]);
	return res;
}

/// `wn_live_end`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i678effb51a701f20(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>, x7: bool, x8: &mut R<1>, x9: &mut R<2>) -> R<1> {
	let mut x10: u64 = 0;
	let mut x12 = Z1;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i6fdfea794f07005c(l, lid0, live, x0, x3, x4);
	let mut t1 = live;
	loop {
		let t2 = Z1;
		let t3: R<1> = R([vcgtq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: R<2>;
		if x7 {
			let t5 = iota(0u32);
			let t6 = ix_on(t1, t5);
			let t7 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t6, 8);
			let t8: R<1> = R([vaddq_u32(t7[0], t2[0])]);
			let t9 = ix_on(t1, t8);
			t4 = ld_u64(x0 as *const u8, t9, 1);
		} else {
			let t10 = iota(0u32);
			let t11 = ix_on(t1, t10);
			let t12 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t11, 8);
			let t13 = splat(1u32);
			let t14: R<1> = R([vcgtq_u32((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0], t13[0])]);
			let mut t15 = Z1;
			let t16: R<1> = R([vandq_u32(t1[0], t14[0])]);
			let t17: R<1> = R([vbicq_u32(t1[0], t14[0])]);
			{
				t15 = R([vbslq_u32(t16[0], t13[0], t15[0])]);
			}
			{
				t15 = R([vbslq_u32(t17[0], t2[0], t15[0])]);
			}
			let t18 = splat(8u32);
			let t19: R<1> = R([vmulq_u32(t18[0], t15[0])]);
			let t20: R<1> = R([vaddq_u32(t12[0], t19[0])]);
			let t21 = ix_on(t1, t20);
			t4 = ld_u64(x0 as *const u8, t21, 1);
		}
		x11 = t4;
		let t22: R<1>;
		let t23 = bits(&t1);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
			let mut t28 = [0u32; 8];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ie82216b5310b9cc4(l, lid0, x0, x1, t24[j], t25[j], t26[j], ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			let t31 = splat64(x0 as usize as u64);
			t22 = if7052acd7f6e292e(l, lid0, t1, t31, x1, x2, x5, x6, x11);
		}
		x12 = t22;
		let t32 = splat(8u32);
		let t33: R<1> = R([vaddq_u32(x12[0], t32[0])]);
		let t34: R<1>;
		let t35 = bits(&t1);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 0u32);
				t36[j] = t38;
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			let t39 = i10464fd7240d0ad5(l, lid0, t1, x0, 0u32);
			t34 = splat(t39);
		}
		let t40 = splat(1u32);
		let t41: R<1> = R([vaddq_u32(t34[0], t40[0])]);
		let t42: R<1> = R([vmulq_u32(t32[0], t41[0])]);
		let t43: R<1> = R([vaddq_u32(t33[0], t42[0])]);
		let t44 = ix_on(t1, t43);
		let t45 = ld_u32(x0 as *const u8, t44, 1);
		let t46: R<1> = R([vcgtq_u32(t45[0], t2[0])]);
		let t47: R<1> = R([vandq_u32(t1[0], t46[0])]);
		if any(&t47) {
			(*(core::ptr::addr_of_mut!(*x9) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], (*(core::ptr::addr_of_mut!(*x9) as *mut [R<2>; 1]))[0].0[r])));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t47[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], t47[0])]);
		}
		let t49: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t49) {
			i3d06648cb9f16103(l, lid0, t49, x0, x12);
			let t50: R<1>;
			if x7 {
				let t51: R<1>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0]);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
						let t57 = iab71a76677715b23(l, lid0, splat(u32::MAX), x0, t56, t53[j]);
						t54[j] = t57;
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t54);
				} else {
					t51 = i1cea641c74e215b6(l, lid0, t49, x0, t0.as_ptr() as *const u8, 0u32, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0]);
				}
				t50 = t51;
			} else {
				let t58: R<1>;
				let t59 = bits(&t49);
				if t59.count_ones() <= 2 {
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>((*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0]);
					let mut t61 = [0u32; 8];
					let mut t62 = t59;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
						let t64 = ic52704c0f7a0921d(l, lid0, x0, t63, t60[j]);
						t61[j] = t64;
					}
					t58 = core::mem::transmute::<[u32; 8], R<1>>(t61);
				} else {
					t58 = i472403d5dcdf7775(l, lid0, t49, x0, t0.as_ptr() as *const u8, 0u32, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0]);
				}
				t50 = t58;
			}
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t49[0], t50[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t65[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67c9a7e51fc23746(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i0b75d94be9ee3ff3(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			ib68f5da431c4ed70(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = id5ea74a56baa53b1(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i1e40c1fd8bb51811(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = idb0608be361c9111(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i5bed1daace9e24c3(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = id5ea74a56baa53b1(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i88dabee63633c43e(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `wv_of_run`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67f1f91b2089a4c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: bool = false;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	x5 = iee1d838fefbc5380(l, lid0, live, x0, x2);
	x6 = ifa5503f0c537b9ed(l, lid0, live, x0, x2);
	let mut t0: bool = x4 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() != x4;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) != ((x1.wrapping_add(332usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = x3 == 6u32;
	if t1 {
		let t2 = icacbdad8549add57(l, lid0, live, x0, x2);
		t1 = !t2;
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	let mut t3: bool = x3 == 1u32;
	if !t3 {
		t3 = x3 == 6u32;
	}
	x7 = t3;
	x8 = (x0.wrapping_add((x5.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	let t4: i32;
	if ((x8) == (7u32)) {
		t4 = (x3 == 5u32) as i32;
	} else {
		let t5 = ibb72e794eb1cf2e8(l, lid0, live, x0, x2);
		let t6: i32;
		if t5 {
			t6 = (x3 == 0u32) as i32;
		} else {
			t6 = ((((x0.wrapping_add((x5.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned() == 4294967295u32) as i32) == (x7 as i32)) as i32;
		}
		t4 = t6;
	}
	x9 = t4 != 0;
	let mut t7: bool = x6 == 0u32;
	if !t7 {
		t7 = x9;
	}
	let mut t8: bool = t7;
	if t8 {
		t8 = i553df56ee07428b6(l, lid0, live, x0, x2);
	}
	res = t8;
	return res;
}

/// `po_kind`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i680e3cc58a4fda2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i2402dc71617e3cf6(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	res = i9aec6ffaeb57f43e(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, t5);
	return res;
}

/// `enc_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i680f40e23bf96747(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, arg5: *const u8) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12, mut x15, mut x16, mut x17] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = icc6aaa53443cdadb(l, lid0, live, x0);
	let t0: u32;
	if ((x4) > (1u32)) {
		t0 = x4;
	} else {
		t0 = 1u32;
	}
	x5 = t0;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (2u32)) {
		x6 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
		let t1: u32;
		if ((x6) > (1u32)) {
			t1 = x6;
		} else {
			t1 = 1u32;
		}
		x7 = t1;
		x8 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 16u32, 4u32);
		x9 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 24u32.wrapping_mul(x5), 4u32);
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vceqq_u32(x8[0], t2[0])]);
		let t4: R<1> = R([vceqq_u32(x9[0], t2[0])]);
		let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t2[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = bits(&live);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t8[j], 16u32);
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x8, 16u32);
			}
			let t10 = bits(&live);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let mut t12 = t10;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t11[j], 24u32.wrapping_mul(x5));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x9, 24u32.wrapping_mul(x5));
			}
			let t13 = Z1;
			let t14: R<1> = R([vaddq_u32(x8[0], t13[0])]);
			let t15 = splat(x4);
			let t16 = words1(t14);
			stj_u32(live, t15, |j| (x1 as *mut u8).add(t16[j] as usize * 1));
			let t17 = splat(4u32);
			let t18: R<1> = R([vaddq_u32(x8[0], t17[0])]);
			let t19 = splat(x2);
			let t20 = words1(t18);
			stj_u32(live, t19, |j| (x1 as *mut u8).add(t20[j] as usize * 1));
			x10 = 0u32;
			let mut t21 = live;
			loop {
				let t22 = splat(if x10 < x4 { u32::MAX } else { 0 });
				t21 = R([vandq_u32(t21[0], t22[0])]);
				if !any(&t21) { break; }
				let t23 = splat(x10.wrapping_mul(24u32));
				x11 = R([vaddq_u32(x9[0], t23[0])]);
				x12 = ifbf29e6a87ce9f48(l, lid0, t21, arg5, 1u32, 64u32.wrapping_mul(x7), 8u32);
				let t24: R<1> = R([vceqq_u32(x12[0], t2[0])]);
				let t25: R<1> = R([vandq_u32(t21[0], t24[0])]);
				{
					res = R([vbslq_u32(t25[0], t2[0], res[0])]);
					live = R([vbicq_u32(live[0], t25[0])]);
				}
				let t26: R<1> = R([vandq_u32(t21[0], live[0])]);
				if any(&t26) {
					let t27 = bits(&t26);
					if t27.count_ones() <= 2 {
						let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t29 = t27;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t28[j], 64u32.wrapping_mul(x7));
						}
					} else {
						i8f08f289654886fb(l, lid0, t26, x1, x12, 64u32.wrapping_mul(x7));
					}
					let t30: R<1> = R([vaddq_u32(x11[0], t13[0])]);
					let t31 = splat(x2);
					let t32 = words1(t30);
					stj_u32(t26, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
					let t33 = splat(8u32);
					let t34: R<1> = R([vaddq_u32(x11[0], t33[0])]);
					let t35 = splat(1u32);
					let t36 = words1(t34);
					stj_u32(t26, t35, |j| (x1 as *mut u8).add(t36[j] as usize * 1));
					let t37 = splat(16u32);
					let t38: R<1> = R([vaddq_u32(x11[0], t37[0])]);
					let t39 = bits(&t26);
					if t39.count_ones() <= 2 {
						let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
						let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t42 = t39;
						while t42 != 0 {
							let j = t42.trailing_zeros() as usize;
							t42 &= t42 - 1;
							i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t40[j], t41[j], x6, 8u32);
						}
					} else {
						let t43 = splat(x6);
						i2fda202160dbcb07(l, lid0, t26, x1, t38, x12, t43, 8u32);
					}
				}
				let t44: R<1> = R([vandq_u32(t21[0], live[0])]);
				let t45 = x10;
				x10 = x10.wrapping_add(1u32);
				t21 = R([vandq_u32(t21[0], live[0])]);
			}
			if any(&live) {
				let t46 = splat(8u32);
				let t47: R<1> = R([vaddq_u32(x8[0], t46[0])]);
				let t48 = bits(&live);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t49[j], t50[j], x4, 4u32);
					}
				} else {
					let t52 = splat(x4);
					i2fda202160dbcb07(l, lid0, live, x1, t47, x9, t52, 4u32);
				}
				res = R([vbslq_u32(live[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	if any(&live) {
		let t53 = i7e18a80d14e51ea7(l, lid0, live, x0);
		x13 = (t53.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
		let t54: u32;
		if ((x13) > (1u32)) {
			t54 = x13;
		} else {
			t54 = 1u32;
		}
		x14 = t54;
		x15 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 112u32, 8u32);
		x16 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 136u32.wrapping_mul(x5), 8u32);
		x17 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 200u32.wrapping_mul(x14), 8u32);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x15[0], t55[0])]);
		let t57: R<1> = R([vceqq_u32(x16[0], t55[0])]);
		let t58: R<1> = R([vorrq_u32(t56[0], t57[0])]);
		let t59: R<1> = R([vceqq_u32(x17[0], t55[0])]);
		let t60: R<1> = R([vorrq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vandq_u32(live[0], t60[0])]);
		{
			res = R([vbslq_u32(t61[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t61[0])]);
		}
		if any(&live) {
			let t62 = bits(&live);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t63[j], 112u32);
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x15, 112u32);
			}
			let t65 = bits(&live);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let mut t67 = t65;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t66[j], 136u32.wrapping_mul(x5));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x16, 136u32.wrapping_mul(x5));
			}
			let t68 = bits(&live);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t69[j], 200u32.wrapping_mul(x14));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x17, 200u32.wrapping_mul(x14));
			}
			let t71: u32;
			if ((x4) < (8u32)) {
				t71 = x4;
			} else {
				t71 = 8u32;
			}
			x18 = t71;
			let t72 = Z1;
			let t73: R<1> = R([vaddq_u32(x15[0], t72[0])]);
			let t74 = splat(x4);
			let t75 = words1(t73);
			stj_u32(live, t74, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
			let t76 = splat(4u32);
			let t77: R<1> = R([vaddq_u32(x15[0], t76[0])]);
			let t78 = splat(x2);
			let t79 = words1(t77);
			stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
			let t80 = splat(8u32);
			let t81: R<1> = R([vaddq_u32(x15[0], t80[0])]);
			let t82 = splat(x18);
			let t83 = words1(t81);
			stj_u32(live, t82, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
			x19 = 0u32;
			loop {
				if !(x19 < x18) { break; }
				let t84 = splat(((a0.wrapping_add((48u32.wrapping_add(x19) as u64) as usize) as *const u8).read_unaligned() as u16) as u32);
				let t85 = words1(x15);
				stj_u16(live, t84, |j| (x1.wrapping_add(16u64 as usize).wrapping_add((2u32.wrapping_mul(x19) as u64) as usize) as *mut u8).add(t85[j] as usize * 1));
				let t86 = x19;
				x19 = x19.wrapping_add(1u32);
			}
			x20 = 0u32;
			loop {
				if !(x20 < x13) { break; }
				let t87: R<1>;
				let t88 = bits(&live);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 8];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), a0, x20);
						t89[j] = t91;
					}
					t87 = core::mem::transmute::<[u32; 8], R<1>>(t89);
				} else {
					let t92 = i45ced1c6e7bab206(l, lid0, live, a0, x20);
					t87 = splat(t92);
				}
				let t93 = splat(x20.wrapping_mul(200u32));
				let t94: R<1> = R([vaddq_u32(x17[0], t93[0])]);
				let t95: R<1> = R([vaddq_u32(t94[0], t72[0])]);
				let t96 = words1(t95);
				stj_u32(live, t87, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
				let t97 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t98 = splat(12u32);
			let t99: R<1> = R([vaddq_u32(x15[0], t98[0])]);
			let t100 = splat(x13);
			let t101 = words1(t99);
			stj_u32(live, t100, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102 = splat(32u32);
			let t103: R<1> = R([vaddq_u32(x15[0], t102[0])]);
			let t104 = bits(&live);
			if t104.count_ones() <= 2 {
				let t105 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
				let t106 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
				let mut t107 = t104;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t105[j], t106[j], x4, 8u32);
				}
			} else {
				let t108 = splat(x4);
				i2fda202160dbcb07(l, lid0, live, x1, t103, x16, t108, 8u32);
			}
			let t109 = splat(40u32);
			let t110: R<1> = R([vaddq_u32(x15[0], t109[0])]);
			let t111 = bits(&live);
			if t111.count_ones() <= 2 {
				let t112 = core::mem::transmute::<R<1>, [u32; 8]>(t110);
				let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
				let mut t114 = t111;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t112[j], t113[j], x13, 8u32);
				}
			} else {
				let t115 = splat(x13);
				i2fda202160dbcb07(l, lid0, live, x1, t110, x17, t115, 8u32);
			}
			res = R([vbslq_u32(live[0], x15[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_ranges_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68291fe86e2fd7c3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iff71cd70d00991e6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iff71cd70d00991e6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wn_nearer`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i683642ad3f58906b(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0: i32;
	if ((x0) == (3u32)) {
		t0 = (x1 < x2) as i32;
	} else {
		t0 = (x1 > x2) as i32;
	}
	res = t0 != 0;
	return res;
}

/// `own_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i684d0cbb6b58b1b1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x4 = Z1;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = idaf11e0ce7804221(l, lid0, live, x1, x2);
	let t0 = ic011848b981a63cb(l, lid0, live, x1, x2, 0u32);
	x5 = ia76361ed1946403f(l, lid0, live, x0b, x0i, x3, t0);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		x6 = splat64(2611923443488327891u64);
		x7 = 0u32;
		let mut t4 = t3;
		loop {
			let t5 = splat(x7);
			let t6: R<1> = R([vcltq_u32(t5[0], x4[0])]);
			t4 = R([vandq_u32(t4[0], t6[0])]);
			if !any(&t4) { break; }
			let t7: R<1>;
			let t8 = bits(&t4);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i45a7f71f59c91c44(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x7);
					t11[j] = t13;
				}
				t7 = core::mem::transmute::<[u32; 8], R<1>>(t11);
			} else {
				t7 = ic011848b981a63cb(l, lid0, t4, x1, x2, x7);
			}
			let t14 = ia76361ed1946403f(l, lid0, t4, x0b, x0i, x3, t7);
			let t15: R<2>;
			let t16 = bits(&t4);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
				let mut t19 = [0u32; 16];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t17[8 + j] as u64) << 32 | t17[j] as u64, (t18[8 + j] as u64) << 32 | t18[j] as u64);
					let t22: u64 = t21;
					t19[j] = t22 as u32;
					t19[8 + j] = (t22 >> 32) as u32;
				}
				t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
			} else {
				let t23 = splat64(0u64);
				t15 = i9746db4fcee249a6(l, lid0, t4, t23, 0u32, x6, t14);
			}
			x6 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t15[r], x6[r])));
			let t24: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t26: R<2>;
		let t27 = bits(&t3);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t28[8 + j] as u64) << 32 | t28[j] as u64, 24301u64);
				let t32: u64 = t31;
				t29[j] = t32 as u32;
				t29[8 + j] = (t32 >> 32) as u32;
			}
			t26 = core::mem::transmute::<[u32; 16], R<2>>(t29);
		} else {
			let t33 = splat64(0u64);
			let t34 = splat64(24301u64);
			t26 = i9746db4fcee249a6(l, lid0, t3, t33, 0u32, x6, t34);
		}
		x5 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t26[r], x5[r])));
	}
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x5);
	return res;
}

/// `sk_page_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6872a027d986fbe8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i59dd0bb06de017a5(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68924594b9faf908(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9d7d5c5c7e3eed44(l, lid0, live, x0, x1, x2);
	let t1 = iccf92246b536d40a(l, lid0, live, x0, t0);
	res = i08122297cd4b3b1b(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `wave_head_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68c5bfd9c0ca28a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `wv_own_set_chain`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68d6a0e176631844(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 144);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 144);
	let t7 = Z1;
	let t8 = i5eb6b67aede8ef98(l, lid0, live, t4, t6, t7);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 144);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 144);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 144);
	let t17 = i3efa102eeb2d1d20(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t14 + cat_w(t20, Z1);
	let t22 = lda_u32(t21, live);
	x2 = ibc0c30cbf3bd0e8e(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 144);
	let t25 = ie3f59bb709e17b41(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27: R<1> = R([vcneq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t27[0])]);
	let mut t29: R<1> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t30, 144);
		let t32: R<1>;
		let t33 = bits(&t28);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, t35[j]);
				t36[j] = if t38 { u32::MAX } else { 0 };
			}
			t32 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			t32 = ie8d2e14df6c802c5(l, lid0, t28, t31, x2);
		}
		t29 = R([vbslq_u32(t28[0], t32[0], t29[0])]);
	}
	let t39: R<1> = R([vandq_u32(live[0], t29[0])]);
	{
		let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t39[0], t40[0], res[0])]);
		live = R([vbicq_u32(live[0], t39[0])]);
	}
	if any(&live) {
		let t41 = ix_on(live, t0);
		let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 144);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t43, 144);
		let t45: R<1>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t49 = [0u32; 8];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
				t49[j] = t51;
			}
			t45 = core::mem::transmute::<[u32; 8], R<1>>(t49);
		} else {
			t45 = i7c06c1558ed043dc(l, lid0, live, t44, x2);
		}
		let t52: R<1>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
			let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
			let mut t56 = [0u32; 8];
			let mut t57 = t53;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i0eef5517b0747716(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j]);
				t56[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t52 = core::mem::transmute::<[u32; 8], R<1>>(t56);
		} else {
			t52 = id5731f759ce68c43(l, lid0, live, t42, t45);
		}
		x3 = t52;
		let t59 = splat(4294967295u32);
		let t60: R<1> = R([vceqq_u32(x3[0], t59[0])]);
		let mut t61 = Z1;
		let t62: R<1> = R([vandq_u32(live[0], t60[0])]);
		let t63: R<1> = R([vbicq_u32(live[0], t60[0])]);
		{
			t61 = R([vbslq_u32(t62[0], t59[0], t61[0])]);
		}
		if any(&t63) {
			let t64 = ix_on(t63, t0);
			let t65 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t64, 144);
			let t66: R<1>;
			let t67 = bits(&t63);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t70 = [0u32; 8];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t73 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t70);
			} else {
				t66 = i9de3ebb6eb66c3a8(l, lid0, t63, t65, x0b.wrapping_add(40u64 as usize), x0i, x3);
			}
			t61 = R([vbslq_u32(t63[0], t66[0], t61[0])]);
		}
		x4 = t61;
		let t74: R<1> = R([vcneq_u32(x4[0], t59[0])]);
		let t75: R<1> = R([vandq_u32(live[0], t74[0])]);
		let mut t76: R<1> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t77, 144);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(36u64 as usize) as *const u8, t79, 144);
			let t81 = splat(8u32);
			let t82: R<1> = R([vmulq_u32(t80[0], t81[0])]);
			let t83: R<1> = R([vaddq_u32(t82[0], x4[0])]);
			let t84: R<1>;
			let t85 = bits(&t75);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t78);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j]);
					t88[j] = if t90 { u32::MAX } else { 0 };
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i34384edc517d1117(l, lid0, t75, t78, t83);
			}
			t76 = R([vbslq_u32(t75[0], t84[0], t76[0])]);
		}
		res = R([vbslq_u32(live[0], t76[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6916e5a333186ecc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = ie6dfbb56dc12d7be(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `consolidate_pscan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6926a5a0eb9ee8ec(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = ice8caa1ae42aa2e5(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	ic652fa61e81613c7(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	idec5723a36beba07(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `ch_range_candidate`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i697136f59540b4c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i997dc84347e70e5b(l, lid0, live, x0, x1);
	if !(t0) {
		res = 0u32;
		return res;
	}
	x3 = i5b5ab549180cda2f(l, lid0, live, x0, x1);
	x6 = 1u32;
	't1: loop {
		let mut t2: bool = x6 <= x2;
		if t2 {
			t2 = x6 <= 7u32;
		}
		if !t2 { break; }
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) != (5u32)) {
			res = 0u32;
			return res;
		}
		let t3 = splat64(x0 as usize as u64);
		let t4 = splat(x1);
		let t5 = splat(x3);
		let t6 = i6c0395fce1b75d19(l, lid0, live, t3, t4, t5, &mut x4, &mut x5);
		if t6 {
			res = x6;
			return res;
		}
		x3 = i5b5ab549180cda2f(l, lid0, live, x0, x3);
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0u32;
	return res;
}

/// `runs_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i697a1fbef7f4797d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i1c5d84544a6fd7f4(l, lid0, live, x0, x1);
	i072aa7279677628a(l, lid0, live);
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(x8[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t21: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x1[0], t24[0])]);
			let t26 = ifa235788f3a6c942(l, lid0, t19, t23, t17, t25);
			x8 = R([vbslq_u32(t19[0], t26[0], x8[0])]);
			let t27: R<1> = R([vceqq_u32(x8[0], t17[0])]);
			let t28: R<1> = R([vandq_u32(t19[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t28[0], t29[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t28[0])]);
			}
			let t30: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t19[0], live[0]), t4[0]), t6[0])]);
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32: R<1> = R([vceqq_u32(x8[0], t31[0])]);
				let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
				if any(&t33) {
					t6 = R([vorrq_u32(t6[0], t33[0])]);
				}
			}
		}
		let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(x8[0], t37[0])]);
			let t39: R<1>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				t39 = i39d22d4a3cbc8516(l, lid0, t34, x0, t38, x1);
			}
			let t47: R<1> = R([vandq_u32(t34[0], t39[0])]);
			if any(&t47) {
				t4 = R([vorrq_u32(t4[0], t47[0])]);
			}
			let t48: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t34[0], live[0]), t4[0]), t6[0])]);
			if any(&t48) {
				let t49: R<1> = R([vaddq_u32(x6[0], t37[0])]);
				let t50: R<1> = R([vandq_u32(t49[0], x5[0])]);
				x6 = R([vbslq_u32(t48[0], t50[0], x6[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55: R<1> = R([vmulq_u32(t54[0], x1[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t53 + cat_w(t56, Z1);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t59) {
		x9 = 0u32;
		let t60: R<1>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		loop {
			let t66 = splat(x9);
			let t67: R<1> = R([vcltq_u32(t66[0], x10[0])]);
			let t68: R<1> = R([vandq_u32(t67[0], t59[0])]);
			if !any(&t68) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t59);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t71[0], t59[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t59[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t59[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 16], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = ie38ad06321b9039b(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t101);
				} else {
					t97 = i37f75ddbc29308b4(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t110 = splat(0i32 as u32);
	let t111: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t110[0]))]);
	let t112: R<1> = R([vandq_u32(live[0], t111[0])]);
	{
		x13 = 0u32;
		let t113: R<1>;
		let t114 = bits(&t112);
		if t114.count_ones() <= 2 {
			let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t116 = [0u32; 8];
			let mut t117 = t114;
			while t117 != 0 {
				let j = t117.trailing_zeros() as usize;
				t117 &= t117 - 1;
				let t118 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
				t116[j] = t118;
			}
			t113 = core::mem::transmute::<[u32; 8], R<1>>(t116);
		} else {
			t113 = i6cd760f636978dbc(l, lid0, t112, x0);
		}
		x14 = t113;
		loop {
			let t119 = splat(x13);
			let t120: R<1> = R([vcltq_u32(t119[0], x14[0])]);
			let t121: R<1> = R([vandq_u32(t120[0], t112[0])]);
			if !any(&t121) { break; }
			let t122: R<2>;
			let t123 = bits(&t112);
			if t123.count_ones() <= 2 {
				let t124 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t126 = [0u32; 16];
				let mut t127 = t123;
				while t127 != 0 {
					let j = t127.trailing_zeros() as usize;
					t127 &= t127 - 1;
					let t128 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j], x13);
					let t129: u64 = t128 as u64;
					t126[j] = t129 as u32;
					t126[8 + j] = (t129 >> 32) as u32;
				}
				t122 = core::mem::transmute::<[u32; 16], R<2>>(t126);
			} else {
				let t130 = splat(x13);
				t122 = ida10d64194e4ab8c(l, lid0, t112, x0, x1, t130);
			}
			x15 = t122;
			let t131 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t132 = lda_u8(t131, t112);
			let t133 = splat(1u32);
			x16 = R([vceqq_u32(t132[0], t133[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t134 = Z1;
			let t135: R<1> = R([vandq_u32(t112[0], x16[0])]);
			let t136: R<1> = R([vbicq_u32(t112[0], x16[0])]);
			{
				let t137: R<1> = R([x17[0]]);
				t134 = R([vbslq_u32(t135[0], t137[0], t134[0])]);
			}
			{
				let t138: R<1> = R([x15[0]]);
				let t139 = splat(2147483648u32);
				let t140: R<1> = R([veorq_u32(t138[0], t139[0])]);
				t134 = R([vbslq_u32(t136[0], t140[0], t134[0])]);
			}
			x18 = t134;
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t112[0], x16[0])]);
			let t143: R<1> = R([vbicq_u32(t112[0], x16[0])]);
			{
				let t144 = shr64(x17, 32u64 as u32);
				let t145: R<1> = R([t144[0]]);
				t141 = R([vbslq_u32(t142[0], t145[0], t141[0])]);
			}
			{
				let t146 = Z1;
				t141 = R([vbslq_u32(t143[0], t146[0], t141[0])]);
			}
			x19 = t141;
			let t147 = x0 + splat64(776u64);
			x20 = t147 + splat64(16u32.wrapping_mul(x13) as u64);
			let t148 = addrs_w(x20, t112);
			let t149: R<1>;
			let t150 = bits(&t112);
			if t150.count_ones() <= 2 {
				let t151 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t152 = [0u32; 8];
				let mut t153 = t150;
				while t153 != 0 {
					let j = t153.trailing_zeros() as usize;
					t153 &= t153 - 1;
					let t154 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8);
					t152[j] = t154;
				}
				t149 = core::mem::transmute::<[u32; 8], R<1>>(t152);
			} else {
				t149 = i37864869d0862691(l, lid0, t112, x20);
			}
			let t155: R<1> = R([vcltq_u32(x18[0], t149[0])]);
			let t156: R<1> = R([vandq_u32(t112[0], t155[0])]);
			{
				let t157 = ief8cf77f0f135748(l, lid0, t156, x20, x18);
			}
			let t158 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t159: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t160: R<1>;
			let t161 = bits(&t112);
			if t161.count_ones() <= 2 {
				let t162 = core::mem::transmute::<R<2>, [u32; 16]>(t158);
				let mut t163 = [0u32; 8];
				let mut t164 = t161;
				while t164 != 0 {
					let j = t164.trailing_zeros() as usize;
					t164 &= t164 - 1;
					let t165 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t162[8 + j] as u64) << 32 | t162[j] as u64) as u64 as usize as *const u8);
					t163[j] = t165;
				}
				t160 = core::mem::transmute::<[u32; 8], R<1>>(t163);
			} else {
				t160 = i37864869d0862691(l, lid0, t112, t158);
			}
			let t166: R<1> = R([vcgtq_u32(x18[0], t160[0])]);
			let t167: R<1> = R([vandq_u32(t112[0], t166[0])]);
			{
				let t168 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t169: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t170 = i44b6f6fa60418a4c(l, lid0, t167, t168, x18);
			}
			let t171 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t172: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t173: R<1>;
			let t174 = bits(&t112);
			if t174.count_ones() <= 2 {
				let t175 = core::mem::transmute::<R<2>, [u32; 16]>(t171);
				let mut t176 = [0u32; 8];
				let mut t177 = t174;
				while t177 != 0 {
					let j = t177.trailing_zeros() as usize;
					t177 &= t177 - 1;
					let t178 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as u64 as usize as *const u8);
					t176[j] = t178;
				}
				t173 = core::mem::transmute::<[u32; 8], R<1>>(t176);
			} else {
				t173 = i37864869d0862691(l, lid0, t112, t171);
			}
			let t179: R<1> = R([vcltq_u32(x19[0], t173[0])]);
			let t180: R<1> = R([vandq_u32(t112[0], t179[0])]);
			{
				let t181 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t182: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t183 = ief8cf77f0f135748(l, lid0, t180, t181, x19);
			}
			let t184 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t185: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t186: R<1>;
			let t187 = bits(&t112);
			if t187.count_ones() <= 2 {
				let t188 = core::mem::transmute::<R<2>, [u32; 16]>(t184);
				let mut t189 = [0u32; 8];
				let mut t190 = t187;
				while t190 != 0 {
					let j = t190.trailing_zeros() as usize;
					t190 &= t190 - 1;
					let t191 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as u64 as usize as *const u8);
					t189[j] = t191;
				}
				t186 = core::mem::transmute::<[u32; 8], R<1>>(t189);
			} else {
				t186 = i37864869d0862691(l, lid0, t112, t184);
			}
			let t192: R<1> = R([vcgtq_u32(x19[0], t186[0])]);
			let t193: R<1> = R([vandq_u32(t112[0], t192[0])]);
			{
				let t194 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t195: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t196 = i44b6f6fa60418a4c(l, lid0, t193, t194, x19);
			}
			let t197 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t198 = if3dd915c981a8c52(l, lid0, live, x0);
	let t199: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t200: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t201 = cat_w(t199, t200);
	let t202 = t198 + t201;
	x21 = i71bb1b75f391f696(l, lid0, live, t202, x2);
	let t203: R<1> = R([vceqq_u32(x21[0], t110[0])]);
	let t204: R<1> = R([vcneq_u32(x2[0], t110[0])]);
	let t205: R<1> = R([vandq_u32(t203[0], t204[0])]);
	let mut t206 = Z1;
	let t207: R<1> = R([vandq_u32(live[0], t205[0])]);
	let t208: R<1> = R([vbicq_u32(live[0], t205[0])]);
	{
		let t209 = splat(1i32 as u32);
		t206 = R([vbslq_u32(t207[0], t209[0], t206[0])]);
	}
	{
		t206 = R([vbslq_u32(t208[0], t110[0], t206[0])]);
	}
	let t210: R<1> = R([vcneq_u32(x21[0], t110[0])]);
	let t211: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t212: R<1> = R([vceqq_u32(t211[0], t110[0])]);
	let t213: R<1> = R([vandq_u32(t210[0], t212[0])]);
	let mut t214 = Z1;
	let t215: R<1> = R([vandq_u32(live[0], t213[0])]);
	let t216: R<1> = R([vbicq_u32(live[0], t213[0])]);
	{
		let t217 = splat(1i32 as u32);
		t214 = R([vbslq_u32(t215[0], t217[0], t214[0])]);
	}
	{
		t214 = R([vbslq_u32(t216[0], t110[0], t214[0])]);
	}
	x22 = R([vsubq_u32(t206[0], t214[0])]);
	let t218: R<1> = R([vcneq_u32(x22[0], t110[0])]);
	let t219: R<1> = R([vandq_u32(live[0], t218[0])]);
	{
		let t220 = x0 + splat64(644u64);
		let t221 = i71bb1b75f391f696(l, lid0, t219, t220, x22);
	}
	let t222 = sx64(x2);
	x23 = x3 * t222;
	let t223 = x0 + splat64(636u64);
	let t224: R<1> = R([x23[0]]);
	x24 = i71bb1b75f391f696(l, lid0, live, t223, t224);
	let t225: R<1> = R([x23[0]]);
	let t226: R<1> = R([vaddq_u32(x24[0], t225[0])]);
	let t227: R<1> = R([vcltq_u32(t226[0], x24[0])]);
	let mut t228 = Z1;
	let t229: R<1> = R([vandq_u32(live[0], t227[0])]);
	let t230: R<1> = R([vbicq_u32(live[0], t227[0])]);
	{
		let t231 = splat(1u32);
		t228 = R([vbslq_u32(t229[0], t231[0], t228[0])]);
	}
	{
		let t232 = Z1;
		t228 = R([vbslq_u32(t230[0], t232[0], t228[0])]);
	}
	x25 = t228;
	let t233 = x0 + splat64(640u64);
	let t234 = shr64(x23, 32u64 as u32);
	let t235: R<1> = R([t234[0]]);
	let t236: R<1> = R([vaddq_u32(t235[0], x25[0])]);
	let t237 = i71bb1b75f391f696(l, lid0, live, t233, t236);
}

/// `order_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69a0d59cfc76dad6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [0u8; 144];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t11.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i09bfa32b7b3a4511(l, lid0, live, x12);
		let t13: u64 = ((x11.as_mut_ptr() as *const u8).wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned())).wrapping_add(t12) as u64;
		let t14 = ia847df80af381a4b(l, lid0, live, arg5, 1u32, t13);
		if !(t14) {
			return;
		}
		i82f4f665ae52fb72(l, lid0, live, x12);
		let t15 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t15.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		x13 = 0u32;
		loop {
			if !(x13 < 4u32) { break; }
			(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x13) as u64) as usize) as *mut u16).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t16 = x13;
			x13 = x13.wrapping_add(1u32);
		}
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
		i15b47feaab53df79(l, lid0, live, x12, ((x11.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned());
	}
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69a44e433973f62c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i9ffee97708748c7e(l, lid0, live, x0, &mut (*x1), x2);
	res = i1fb3a5771bc99bc8(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}


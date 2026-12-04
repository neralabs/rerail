//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4ff7b7f88a15175(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>) -> [[u8; 48]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4 = [[0u8; 48]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15] = [Z1; 9];
	let [mut x12, mut x14, mut x16, mut x17] = [Z2; 4];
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
	x5 = ibfa241751286abf6(l, lid0, live, x0, x1b, x1i, x2);
	let t10 = i91e58d59fda22b63(l, lid0, live, x0, x1b, x1i, x2, &mut x6, &mut x7);
	let t11 = splat(4294967295u32);
	let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
	{
		let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
		for j in 0..8 { if t14[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t13[0])]);
	}
	if any(&live) {
		let t15: R<1> = R([vcneq_u32(x7[0], t11[0])]);
		let mut t16 = Z1;
		let t17: R<1> = R([vandq_u32(live[0], t15[0])]);
		let t18: R<1> = R([vbicq_u32(live[0], t15[0])]);
		{
			t16 = R([vbslq_u32(t17[0], x7[0], t16[0])]);
		}
		{
			t16 = R([vbslq_u32(t18[0], x6[0], t16[0])]);
		}
		x8 = t16;
		x11 = i537746ae4a313595(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x9);
		x12 = i1bd796c3afc4e9c0(l, lid0, live, x5, x11, &mut x10);
		let t19 = iota(x1i);
		let t20 = ix_on(live, t19);
		let t21 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t20, 64);
		let t22 = ix_on(live, t19);
		let t23 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t22, 64);
		let t24 = splat(1448u32);
		let t25: R<1> = R([vaddq_u32(t23[0], t24[0])]);
		let t26 = splat(4u32);
		let t27: R<1> = R([vmulq_u32(t26[0], x2[0])]);
		let t28: R<1> = R([vaddq_u32(t25[0], t27[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = t21 + cat_w(t29, Z1);
		let t31 = lda_u32(t30, live);
		x13 = R([vceqq_u32(t31[0], x11[0])]);
		let t32 = ix_on(live, t19);
		let t33 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t32, 64);
		let t34 = ix_on(live, t19);
		let t35 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t34, 64);
		let t36 = splat(936u32);
		let t37: R<1> = R([vaddq_u32(t35[0], t36[0])]);
		let t38 = splat(8u32);
		let t39: R<1> = R([vmulq_u32(t38[0], x2[0])]);
		let t40: R<1> = R([vaddq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([t40[0]]);
		let t42 = t33 + cat_w(t41, Z1);
		x14 = lda_u64(t42, live);
		let t43 = splat(1u32);
		let t44 = words1(t1);
		stj_u32(live, t43, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t44[j] as usize * 48));
		let t45: R<2>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t48 = [0u32; 16];
			let mut t49 = t46;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i7f8d55becd14de51(l, lid0, splat(u32::MAX), a0, t47[j], 0u64, 0u32);
				t48[j] = vgetq_lane_u32::<0>(t50[0]);
				t48[8 + j] = vgetq_lane_u32::<0>(t50[1]);
			}
			t45 = core::mem::transmute::<[u32; 16], R<2>>(t48);
		} else {
			t45 = i1ba972e6b1c11e16(l, lid0, live, a0, x8, t0, t7);
		}
		let t51 = words1(t1);
		stj_u64(live, t45, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t51[j] as usize * 48));
		let t52: R<2>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
			let t56 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
			let mut t57 = [0u32; 16];
			let mut t58 = t53;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
				let t60 = i91c4a7721397c5cf(l, lid0, a0, t54[j], (t55[8 + j] as u64) << 32 | t55[j] as u64, t56[j], t59);
				t57[j] = vgetq_lane_u32::<0>(t60[0]);
				t57[8 + j] = vgetq_lane_u32::<0>(t60[1]);
			}
			t52 = core::mem::transmute::<[u32; 16], R<2>>(t57);
		} else {
			t52 = i04085ba3d74aa502(l, lid0, live, a0, x8, x12, x10, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
		}
		let t61 = words1(t1);
		stj_u64(live, t52, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t61[j] as usize * 48));
		let t62 = ia7251fdb7d38006b(l, lid0, live, x0, x1b, x1i, x2);
		let t63: R<1> = R([vmvnq_u32(t62[0])]);
		let t64: R<1> = R([vandq_u32(live[0], t63[0])]);
		if any(&t64) {
			let t65 = ia6d6a997a6cc13bb(l, lid0, t64, x0, x1b, x1i, x2);
			let t66 = ix_on(t64, t19);
			let t67 = ld_u64(x1b as *const u8, t66, 64);
			let t68: R<2>;
			let t69 = bits(&t64);
			if t69.count_ones() <= 2 {
				let t70 = core::mem::transmute::<R<2>, [u32; 16]>(t67);
				let mut t71 = [0u32; 16];
				let mut t72 = t69;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8, 26u32);
					let t74: u64 = t73 as u64;
					t71[j] = t74 as u32;
					t71[8 + j] = (t74 >> 32) as u32;
				}
				t68 = core::mem::transmute::<[u32; 16], R<2>>(t71);
			} else {
				t68 = i3101405974d17494(l, lid0, t64, t67, 26u32);
			}
			let t75 = eq64(t65, t68);
			let t76: R<1> = R([vandq_u32(t64[0], t75[0])]);
			{
				let t77 = words1(t1);
				stj_u64(t76, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t77[j] as usize * 48));
				let t78 = words1(t1);
				stj_u64(t76, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t78[j] as usize * 48));
			}
			let t79 = splat64(65536u64);
			let t80 = words1(t1);
			stj_u64(t64, t79, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t80[j] as usize * 48));
			let t81 = splat(5u32);
			let t82 = words1(t1);
			stj_u32(t64, t81, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t82[j] as usize * 48));
			let t83: R<1> = R([vandq_u32(t64[0], x13[0])]);
			{
				let t84 = lt64(x14, splat64(65536u64));
				let mut t85 = Z2;
				let t86: R<1> = R([vandq_u32(t83[0], t84[0])]);
				let t87: R<1> = R([vbicq_u32(t83[0], t84[0])]);
				{
					t85 = R(core::array::from_fn(|r| vbslq_u32(t86[0], x14[r], t85[r])));
				}
				{
					t85 = R(core::array::from_fn(|r| vbslq_u32(t87[0], t79[r], t85[r])));
				}
				let t88 = words1(t1);
				stj_u64(t83, t85, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t88[j] as usize * 48));
				let t89 = splat(7u32);
				let t90 = words1(t1);
				stj_u32(t83, t89, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t90[j] as usize * 48));
			}
			let t91 = ix_on(t64, t1);
			let t92 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t91, 48);
			let t93 = splat(128u32);
			let t94: R<1> = R([vorrq_u32(t92[0], t93[0])]);
			let t95 = words1(t1);
			stj_u32(t64, t94, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t95[j] as usize * 48));
			let t96 = ix_on(t64, t1);
			let t97 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t96, 48);
			let t98 = words1(t1);
			stj_u64(t64, t97, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t98[j] as usize * 48));
			let t99 = core::mem::transmute::<R<1>, [u32; 8]>(t64);
			for j in 0..8 { if t99[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t64[0])]);
		}
		if any(&live) {
			let t100 = ix_on(live, t1);
			let t101 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t100, 48);
			x16 = i382448d7348f23b5(l, lid0, live, x0, x1b, x1i, x2, x8, x11, t101, &mut x15);
			let mut t102 = Z2;
			let t103: R<1> = R([vandq_u32(live[0], x13[0])]);
			let t104: R<1> = R([vbicq_u32(live[0], x13[0])]);
			{
				t102 = R(core::array::from_fn(|r| vbslq_u32(t103[0], x14[r], t102[r])));
			}
			{
				t102 = R(core::array::from_fn(|r| vbslq_u32(t104[0], x16[r], t102[r])));
			}
			let t105 = words1(t1);
			stj_u64(live, t102, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t105[j] as usize * 48));
			let mut t106 = Z1;
			let t107: R<1> = R([vandq_u32(live[0], x13[0])]);
			let t108: R<1> = R([vbicq_u32(live[0], x13[0])]);
			{
				let t109 = splat(7u32);
				t106 = R([vbslq_u32(t107[0], t109[0], t106[0])]);
			}
			{
				t106 = R([vbslq_u32(t108[0], x15[0], t106[0])]);
			}
			let t110 = words1(t1);
			stj_u32(live, t106, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t110[j] as usize * 48));
			let t111: R<1> = R([vcneq_u32(x9[0], t7[0])]);
			let t112: R<1> = R([vandq_u32(live[0], t111[0])]);
			if any(&t112) {
				let t113 = ix_on(t112, t1);
				let t114 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t113, 48);
				let t115 = lt64(splat64(65536u64), t114);
				let t116: R<1> = R([vandq_u32(t112[0], t115[0])]);
				{
					let t117 = splat64(65536u64);
					let t118 = words1(t1);
					stj_u64(t116, t117, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t118[j] as usize * 48));
				}
				let t119 = ix_on(t112, t1);
				let t120 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t119, 48);
				let t121 = splat(128u32);
				let t122: R<1> = R([vorrq_u32(t120[0], t121[0])]);
				let t123 = words1(t1);
				stj_u32(t112, t122, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t123[j] as usize * 48));
			}
			let t124 = ix_on(live, t1);
			let t125 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t124, 48);
			let t126 = words1(t1);
			stj_u64(live, t125, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t126[j] as usize * 48));
			let t127: R<1> = R([vcneq_u32(x9[0], t7[0])]);
			let mut t128 = Z2;
			let t129: R<1> = R([vandq_u32(live[0], t127[0])]);
			let t130: R<1> = R([vbicq_u32(live[0], t127[0])]);
			{
				let t131 = splat64(18446744073709551615u64);
				t128 = R(core::array::from_fn(|r| vbslq_u32(t129[0], t131[r], t128[r])));
			}
			if any(&t130) {
				let t132 = ie0cf529fc89bd4e8(l, lid0, t130, x0, x1b, x1i, x2, x3, x16);
				t128 = R(core::array::from_fn(|r| vbslq_u32(t130[0], t132[r], t128[r])));
			}
			x17 = t128;
			let t133 = ne64(x17, splat64(18446744073709551615u64));
			let t134: R<1> = R([vandq_u32(live[0], t133[0])]);
			{
				let t135 = words1(t1);
				stj_u64(t134, x17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t135[j] as usize * 48));
			}
			let t136 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t136[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_xfits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5055d37a0e0748f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 112);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x5);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat(x5);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x6 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 112);
		let t22: R<1> = R([x6[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 112);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 112);
			let t32 = splat(x5);
			let t33 = i63bb7d88164dfb91(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 112);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 112);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 112);
			let t40 = splat(4u32);
			let t41: R<1> = R([vaddq_u32(x6[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t39 + cat_w(t42, Z1);
			let t44 = lda_u32(t43, t27);
			let t45: R<1> = R([vshlq_u32(t44[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t46 = splat(255u32);
			let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
			let t48 = i63bb7d88164dfb91(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50: R<1> = R([vandq_u32(t27[0], t49[0])]);
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		let t52: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t52) {
			let t53: R<1>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t56 = [0u32; 8];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i85d4cfe69b256139(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t55[j], x5);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
				}
				t53 = core::mem::transmute::<[u32; 8], R<1>>(t56);
			} else {
				t53 = id069bb596a1c75fb(l, lid0, t52, x0b, x0i, x1, x5);
			}
			let t59: R<1> = R([vandq_u32(t52[0], t53[0])]);
			let mut t60: R<1> = t53;
			if any(&t59) {
				let t61 = ix_on(t59, t1);
				let t62 = ld_u64(x0b as *const u8, t61, 112);
				let t63 = ix_on(t59, t1);
				let t64 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t63, 112);
				let t65 = splat(x5);
				let t66 = i63bb7d88164dfb91(l, lid0, t59, t62, t64, x2, x3, x4, t65);
				let t67 = ic734de71056dc5b3(l, lid0, t59, x0b, x0i, x1, x5);
				let t68 = ne64(t66, t67);
				t60 = R([vbslq_u32(t59[0], t68[0], t60[0])]);
			}
			let t69: R<1> = R([vandq_u32(t52[0], t60[0])]);
			{
				let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t69[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], t69[0])]);
			}
		}
		let t71: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t72 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t73[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id54357cdfcf8d192(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = if247f00e12432f3f(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id551aee7ca9441a6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	res = i7e35253d2e06e481(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5600cd83245ccad(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i8acf57bc1134448a(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `rl_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5731f759ce68c43(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(4294967295u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<1>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				t5 = i7565f67111ae4a23(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12: R<1> = R([vcltq_u32(t11[0], t5[0])]);
			t4 = R([vandq_u32(t4[0], t12[0])]);
			if !any(&t4) { break; }
			let t13: R<1>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t16 = [0u32; 8];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
			} else {
				let t19 = splat(x2);
				t13 = i5fc9e3d704c246fd(l, lid0, t4, x0, t19, 0u32);
			}
			let t20: R<1> = R([vceqq_u32(t13[0], x1[0])]);
			let t21: R<1> = R([vandq_u32(t4[0], t20[0])]);
			{
				let t22 = splat(x2);
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `layer_entries`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58af15ebada9a13(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `parts_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58c46b49e6c4cec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t5 = (8u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `choice_const`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5b56aa1e377c4f9(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64) -> [u8; 64] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: i64 = 0;
	let mut x2_32: i64 = 0;
	let mut x2_40: i64 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2_0 = 0u32;
	x2_4 = 0u32;
	x2_8 = 0u32;
	x2_12 = 0u32;
	x2_16 = x0;
	x2_24 = x1;
	x2_32 = 0i64;
	x2_40 = 0i64;
	x2_48 = 1u64;
	x2_56 = 0u64;
	let mut t0 = [0u8; 64];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut i64).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(32) as *mut i64).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(40) as *mut i64).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t0.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t0.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `ch_stratum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5d36c007492e1e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = icd92f255d937ba05(l, lid0, live, a1, a0, 0u32, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(1u32);
		let t8 = ie66e47c31f67939d(l, lid0, t4, t5, t6, x2, t7);
		let t9: R<1> = R([t8[0]]);
		t2 = R([vbslq_u32(t4[0], t9[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `ix_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5ea74a56baa53b1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 312]; 8] {
	let mut x2 = [[0u8; 312]; 8];
	let mut live = k;
	let mut res: [[u8; 312]; 8] = [[0u8; 312]; 8];
	if !any(&live) { return res; }
	let t0 = i0dde794b64ee3e35(l, lid0, live, x0b, x0i);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 216); } }
	let t2 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *mut u8).add(t5[j] as usize * 312));
	let t6 = i7f67053ae8df059c(l, lid0, live, x0b, x0i, x1);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t7[j] != 0 { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 80); } }
	let t8 = i8fe1953b96dea81d(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize), 0u32);
	let t9 = words1(t4);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *mut u8).add(t9[j] as usize * 312));
	let t10 = ix_on(live, t4);
	let t11 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *const u8, t10, 312);
	let t12 = splat(8u32);
	let t13: R<1> = R([vaddq_u32(t11[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x1 as *const u8, t14, 1);
	let t16 = words1(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(224u64 as usize) as *mut u8).add(t16[j] as usize * 312));
	let t17 = splat(1u32);
	let t18 = words1(t4);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t18[j] as usize * 312));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t4);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t20, 312);
		let t22 = ix_on(t19, t4);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *const u8, t22, 312);
		let t24: R<1> = R([vcltq_u32(t21[0], t23[0])]);
		t19 = R([vandq_u32(t19[0], t24[0])]);
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t4);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t25, 312);
		let t27 = splat(2u32);
		let t28: R<1> = R([vmulq_u32(t26[0], t27[0])]);
		let t29 = words1(t4);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t29[j] as usize * 312));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *const [u8; 312]).read_unaligned(); } }
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5fca817e27ac488(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = ibec2856a1e328437(l, lid0, live, x0, x1, 40u32);
	let t1: R<1> = R([vmulq_u32(x3[0], t0[0])]);
	let t2 = ib498fee022009f6d(l, lid0, live, x0, x1, 0u32);
	x4 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ibec2856a1e328437(l, lid0, live, x0, x1, 4u32);
	let t4: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	let t6 = splat(1024u32);
	x5 = idac1e0f63776b4cc(l, lid0, live, t5, t6);
	let t7 = ib498fee022009f6d(l, lid0, live, x0, x1, x2);
	let t8: R<1> = R([vmulq_u32(x5[0], t7[0])]);
	res = R([vaddq_u32(x4[0], t8[0])]);
	return res;
}

/// `plan_order_patterns_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5fcf8ed9112f9b0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id60255e2188474b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = i40fa696889852631(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t13[0], t14[0], x8[0])]);
		let t15: R<1> = R([vcneq_u32(t14[0], t0[0])]);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vcneq_u32(x8[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		t13 = R([vandq_u32(t13[0], t18[0])]);
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21: R<1> = R([vcltq_u32(t20[0], x8[0])]);
			t19 = R([vandq_u32(t19[0], t21[0])]);
			if !any(&t19) { break; }
			let t22: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t23 = splat(x3);
			let t24: R<1> = R([vaddq_u32(t23[0], x4[0])]);
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t28 = splat(255u32);
			let t29: R<1> = R([vandq_u32(t27[0], t28[0])]);
			let t30: R<1> = R([vcneq_u32(t26[0], t29[0])]);
			let t31: R<1> = R([vorrq_u32(t22[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t19[0], t31[0])]);
			{
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t32[0], t33[0], res[0])]);
				live = R([vbicq_u32(live[0], t32[0])]);
			}
			let t34: R<1> = R([vandq_u32(t19[0], live[0])]);
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t34[0])]);
			t19 = R([vandq_u32(t19[0], live[0])]);
		}
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t37: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t38: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t39: R<1> = R([vandq_u32(t37[0], t38[0])]);
		res = R([vbslq_u32(live[0], t39[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id61b9d55f7610add(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x18: bool = false;
	let mut x29: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x56: u32 = 0;
	let mut x65: u32 = 0;
	let mut x76: u32 = 0;
	let mut x84: u32 = 0;
	let [mut x11, mut x14, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x30, mut x32, mut x33, mut x34, mut x35, mut x37, mut x38, mut x40, mut x44, mut x46, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x59, mut x60, mut x61, mut x62, mut x63, mut x64, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x73, mut x74, mut x75, mut x77, mut x79, mut x80, mut x81, mut x82, mut x83, mut x85, mut x87, mut x88, mut x89, mut x90] = [Z1; 54];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x19, mut x20, mut x27, mut x31, mut x42, mut x45, mut x47, mut x48, mut x49, mut x50, mut x58, mut x72, mut x78, mut x86] = [Z2; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ibf5e303eb96b96e9(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = Z1;
		x8 = ie66e47c31f67939d(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = ie66e47c31f67939d(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = ie66e47c31f67939d(l, lid0, live, t5, t6, x2, t9);
		x11 = if8cae38b135db5ff(l, lid0, live, x0, x1, x8, x9);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 25u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t23 = i33c18fc931fb820f(l, lid0, live, x1, 25u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		x14 = t1;
		x15 = t1;
		x16 = t7;
		x17 = t7;
		x18 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x19 = t24;
		x20 = t24;
		x21 = icca1fcad25473cfd(l, lid0, live, x0, x8, x9, 1i32 != 0, t24, t24);
		let mut t25 = live;
		loop {
			let t26: R<1> = R([vcneq_u32(x21[0], t1[0])]);
			t25 = R([vandq_u32(t25[0], t26[0])]);
			if !any(&t25) { break; }
			x19 = i28f2cc2fe7408237(l, lid0, t25, x0, x21);
			x20 = ia88efc4e3f2d8073(l, lid0, t25, x0, x21);
			x18 = 0i32 != 0;
			let t27 = splat(a2);
			let t28 = splat(4u32);
			let t29 = ie66e47c31f67939d(l, lid0, t25, t5, t27, x21, t28);
			let t30 = ne64(t29, x12);
			let t31: R<1> = R([vandq_u32(t25[0], t30[0])]);
			{
				let t32 = x17;
				x17 = R([vsubq_u32(x17[0], t31[0])]);
				let t33: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
				let t34: R<1> = R([vceqq_u32(x17[0], x3[0])]);
				let t35: R<1> = R([vandq_u32(t33[0], t34[0])]);
				let t36: R<1> = R([vandq_u32(t31[0], t35[0])]);
				{
					x14 = R([vbslq_u32(t36[0], x21[0], x14[0])]);
					x15 = R([vbslq_u32(t36[0], x16[0], x15[0])]);
				}
			}
			let t37 = x16;
			x16 = R([vsubq_u32(x16[0], t25[0])]);
			let t38: R<1> = R([vandq_u32(t25[0], live[0])]);
			x21 = icca1fcad25473cfd(l, lid0, t38, x0, x8, x9, x18, x19, x20);
		}
		let t39: R<1> = R([vmvnq_u32(x11[0])]);
		let t40: R<1> = R([vaddq_u32(x17[0], t8[0])]);
		let t41: R<1> = R([vceqq_u32(x3[0], t40[0])]);
		x22 = R([vandq_u32(t39[0], t41[0])]);
		let t42 = splat64(((-1i32) as i64) as u64);
		let t43 = splat64(((-1i32) as i64) as u64);
		x23 = i1a5493a2aded57ce(l, lid0, live, x0, x8, x9, t42, t43);
		let t44: R<1> = R([x8[0]]);
		let t45: R<1> = R([vaddq_u32(x4[0], t7[0])]);
		let t46 = words1(t45);
		stj_u32(live, t44, |j| (x1 as *mut u8).add(t46[j] as usize * 1));
		let t47: R<1> = R([x9[0]]);
		let t48 = splat(4u32);
		let t49: R<1> = R([vaddq_u32(x4[0], t48[0])]);
		let t50 = words1(t49);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<1> = R([x10[0]]);
		let t52 = splat(8u32);
		let t53: R<1> = R([vaddq_u32(x4[0], t52[0])]);
		let t54 = words1(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55 = id5d36c007492e1e9(l, lid0, live, x0, x8);
		let t56 = splat(12u32);
		let t57: R<1> = R([vaddq_u32(x4[0], t56[0])]);
		let t58 = words1(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = splat(16u32);
		let t60: R<1> = R([vaddq_u32(x4[0], t59[0])]);
		let t61 = words1(t60);
		stj_u32(live, x15, |j| (x1 as *mut u8).add(t61[j] as usize * 1));
		let mut t62 = Z1;
		let t63: R<1> = R([vandq_u32(live[0], x11[0])]);
		let t64: R<1> = R([vbicq_u32(live[0], x11[0])]);
		{
			t62 = R([vbslq_u32(t63[0], t7[0], t62[0])]);
		}
		{
			let mut t65 = Z1;
			let t66: R<1> = R([vandq_u32(t64[0], x22[0])]);
			let t67: R<1> = R([vbicq_u32(t64[0], x22[0])]);
			{
				t65 = R([vbslq_u32(t66[0], t9[0], t65[0])]);
			}
			{
				t65 = R([vbslq_u32(t67[0], t8[0], t65[0])]);
			}
			t62 = R([vbslq_u32(t64[0], t65[0], t62[0])]);
		}
		let t68 = splat(20u32);
		let t69: R<1> = R([vaddq_u32(x4[0], t68[0])]);
		let t70 = words1(t69);
		stj_u32(live, t62, |j| (x1 as *mut u8).add(t70[j] as usize * 1));
		let mut t71 = Z1;
		let t72: R<1> = R([vandq_u32(live[0], x22[0])]);
		let t73: R<1> = R([vbicq_u32(live[0], x22[0])]);
		{
			t71 = R([vbslq_u32(t72[0], t8[0], t71[0])]);
		}
		{
			t71 = R([vbslq_u32(t73[0], t7[0], t71[0])]);
		}
		let t74: R<1> = R([vaddq_u32(x16[0], t71[0])]);
		let t75 = splat(24u32);
		let t76: R<1> = R([vaddq_u32(x4[0], t75[0])]);
		let t77 = words1(t76);
		stj_u32(live, t74, |j| (x1 as *mut u8).add(t77[j] as usize * 1));
		let t78 = splat(28u32);
		let t79: R<1> = R([vaddq_u32(x4[0], t78[0])]);
		let t80 = words1(t79);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t80[j] as usize * 1));
		let t81 = splat(32u32);
		let t82: R<1> = R([vaddq_u32(x4[0], t81[0])]);
		let t83 = words1(t82);
		stj_u32(live, x23, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
		let t84 = splat(36u32);
		let t85: R<1> = R([vaddq_u32(x4[0], t84[0])]);
		let t86 = words1(t85);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(40u32);
		let t88: R<1> = R([vaddq_u32(x4[0], t87[0])]);
		let t89 = words1(t88);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t89[j] as usize * 1));
		let t90 = splat(44u32);
		let t91: R<1> = R([vaddq_u32(x4[0], t90[0])]);
		let t92 = words1(t91);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t92[j] as usize * 1));
		x24 = t56;
		x25 = t7;
		x26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x27 = splat64(0u64);
		let t93: R<1> = R([vandq_u32(live[0], x22[0])]);
		if any(&t93) {
			let t94: R<1> = R([vmulq_u32(t48[0], x24[0])]);
			let t95: R<1> = R([vaddq_u32(x4[0], t94[0])]);
			let t96 = splat(7u32);
			let t97 = words1(t95);
			stj_u32(t93, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
			let t98: R<1> = R([x10[0]]);
			let t99: R<1> = R([vaddq_u32(x24[0], t8[0])]);
			let t100: R<1> = R([vmulq_u32(t48[0], t99[0])]);
			let t101: R<1> = R([vaddq_u32(x4[0], t100[0])]);
			let t102 = words1(t101);
			stj_u32(t93, t98, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<1> = R([vaddq_u32(x24[0], t9[0])]);
			let t104: R<1> = R([vmulq_u32(t48[0], t103[0])]);
			let t105: R<1> = R([vaddq_u32(x4[0], t104[0])]);
			let t106 = words1(t105);
			stj_u32(t93, x23, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
			let t107 = splat(3u32);
			let t108: R<1> = R([vaddq_u32(x24[0], t107[0])]);
			let t109: R<1> = R([vmulq_u32(t48[0], t108[0])]);
			let t110: R<1> = R([vaddq_u32(x4[0], t109[0])]);
			let t111 = splat(511u32);
			let t112 = words1(t110);
			stj_u32(t93, t111, |j| (x1 as *mut u8).add(t112[j] as usize * 1));
			let t113: R<1> = R([vaddq_u32(x24[0], t48[0])]);
			let t114: R<1> = R([vmulq_u32(t48[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(x4[0], t114[0])]);
			let t116 = words1(t115);
			stj_u32(t93, t1, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117 = splat(5u32);
			let t118: R<1> = R([vaddq_u32(x24[0], t117[0])]);
			let t119: R<1> = R([vmulq_u32(t48[0], t118[0])]);
			let t120: R<1> = R([vaddq_u32(x4[0], t119[0])]);
			let t121 = words1(t120);
			stj_u32(t93, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(6u32);
			let t123: R<1> = R([vaddq_u32(x24[0], t122[0])]);
			let t124: R<1> = R([vmulq_u32(t48[0], t123[0])]);
			let t125: R<1> = R([vaddq_u32(x4[0], t124[0])]);
			let t126 = words1(t125);
			stj_u32(t93, t7, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			x28 = t7;
			x29 = 0u32;
			let mut t127 = t93;
			loop {
				let t128 = splat(x29);
				let t129: R<1> = R([vcltq_u32(t128[0], x23[0])]);
				t127 = R([vandq_u32(t127[0], t129[0])]);
				if !any(&t127) { break; }
				let t130 = splat64(((-1i32) as i64) as u64);
				let t131 = splat64(((-1i32) as i64) as u64);
				let t132 = splat(x29);
				x30 = i5df711292f71c72e(l, lid0, t127, x0, x8, x9, t130, t131, t132);
				let t133: R<1> = R([vceqq_u32(x30[0], t1[0])]);
				let t134: R<1> = R([vandq_u32(t127[0], t133[0])]);
				{
					res = R([vbslq_u32(t134[0], t52[0], res[0])]);
					live = R([vbicq_u32(live[0], t134[0])]);
				}
				let t135: R<1> = R([vandq_u32(t127[0], live[0])]);
				if any(&t135) {
					let t136 = cat_w(lo(x30), Z1);
					x32 = ic528e7dee18a5e47(l, lid0, t135, x0, x8, t136, &mut x31);
					x33 = t7;
					let t137: R<1> = R([vaddq_u32(x24[0], t52[0])]);
					let t138 = splat(4u32.wrapping_mul(x29));
					x34 = R([vaddq_u32(t137[0], t138[0])]);
					let t139: R<1> = R([vmulq_u32(t48[0], x34[0])]);
					let t140: R<1> = R([vaddq_u32(x4[0], t139[0])]);
					let t141 = words1(t140);
					stj_u32(t135, t7, |j| (x1 as *mut u8).add(t141[j] as usize * 1));
					let t142: R<1> = R([vceqq_u32(x32[0], t8[0])]);
					let t143: R<1> = R([vandq_u32(t135[0], t142[0])]);
					if any(&t143) {
						let t144: R<1>;
						let t145 = bits(&t143);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
							let t148 = core::mem::transmute::<R<2>, [u32; 16]>(x31);
							let mut t149 = [0u32; 8];
							let mut t150 = t145;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t146[j], t147[j], ((t148[8 + j] as u64) << 32 | t148[j] as u64) as i64);
								t149[j] = t151;
							}
							t144 = core::mem::transmute::<[u32; 8], R<1>>(t149);
						} else {
							t144 = i942dc814623c258a(l, lid0, t143, x1, x4, x34, x31);
						}
						x35 = t144;
						let t152: R<1> = R([vcneq_u32(x35[0], t1[0])]);
						let t153: R<1> = R([vandq_u32(t143[0], t152[0])]);
						if any(&t153) {
							x32 = R([vbslq_u32(t153[0], t107[0], x32[0])]);
							let t154: R<1> = R([vaddq_u32(x35[0], t8[0])]);
							let t155: R<1> = R([vmulq_u32(t48[0], t154[0])]);
							let t156: R<1> = R([vaddq_u32(x4[0], t155[0])]);
							let t157 = ix_on(t153, t156);
							let t158 = ld_u32(x1 as *const u8, t157, 1);
							x33 = R([vbslq_u32(t153[0], t158[0], x33[0])]);
						}
						let t159: R<1> = R([vbicq_u32(t143[0], t152[0])]);
						{
							let t160: R<1>;
							let t161 = bits(&t159);
							if t161.count_ones() <= 2 {
								let mut t162 = [0u32; 8];
								let mut t163 = t161;
								while t163 != 0 {
									let j = t163.trailing_zeros() as usize;
									t163 &= t163 - 1;
									let t164 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x29);
									t162[j] = t164;
								}
								t160 = core::mem::transmute::<[u32; 8], R<1>>(t162);
							} else {
								let t165 = ia74b283322bfa4b0(l, lid0, t159, 0u32, 254u32, x29);
								t160 = splat(t165);
							}
							x33 = R([vbslq_u32(t159[0], t160[0], x33[0])]);
						}
					}
					let t166: R<1> = R([vbicq_u32(t135[0], t142[0])]);
					if any(&t166) {
						let t167: R<1> = R([vceqq_u32(x32[0], t122[0])]);
						let t168: R<1> = R([vandq_u32(t166[0], t167[0])]);
						{
							res = R([vbslq_u32(t168[0], t122[0], res[0])]);
							live = R([vbicq_u32(live[0], t168[0])]);
						}
						let t169: R<1> = R([vbicq_u32(t166[0], t167[0])]);
						if any(&t169) {
							let t170: R<1> = R([vceqq_u32(x32[0], t7[0])]);
							let t171: R<1> = R([vandq_u32(t169[0], t170[0])]);
							{
								res = R([vbslq_u32(t171[0], t52[0], res[0])]);
								live = R([vbicq_u32(live[0], t171[0])]);
							}
						}
					}
					let t172: R<1> = R([vandq_u32(t135[0], live[0])]);
					if any(&t172) {
						let t173: R<1> = R([vceqq_u32(x32[0], t48[0])]);
						let t174: R<1> = R([vceqq_u32(x32[0], t117[0])]);
						let t175: R<1> = R([vorrq_u32(t173[0], t174[0])]);
						let t176: R<1> = R([vandq_u32(t172[0], t175[0])]);
						{
							let t177 = splat(1u32.wrapping_shl(x29 as u32));
							let t178: R<1> = R([vorrq_u32(x28[0], t177[0])]);
							x28 = R([vbslq_u32(t176[0], t178[0], x28[0])]);
						}
						let t179: R<1> = R([vmulq_u32(t48[0], x34[0])]);
						let t180: R<1> = R([vaddq_u32(x4[0], t179[0])]);
						let t181 = words1(t180);
						stj_u32(t172, x32, |j| (x1 as *mut u8).add(t181[j] as usize * 1));
						let t182: R<1> = R([vaddq_u32(x34[0], t8[0])]);
						let t183: R<1> = R([vmulq_u32(t48[0], t182[0])]);
						let t184: R<1> = R([vaddq_u32(x4[0], t183[0])]);
						let t185 = words1(t184);
						stj_u32(t172, x33, |j| (x1 as *mut u8).add(t185[j] as usize * 1));
						let t186: R<1> = R([x31[0]]);
						let t187: R<1> = R([vaddq_u32(x34[0], t9[0])]);
						let t188: R<1> = R([vmulq_u32(t48[0], t187[0])]);
						let t189: R<1> = R([vaddq_u32(x4[0], t188[0])]);
						let t190 = words1(t189);
						stj_u32(t172, t186, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191 = shr64(x31, 32u64 as u32);
						let t192: R<1> = R([t191[0]]);
						let t193: R<1> = R([vaddq_u32(x34[0], t107[0])]);
						let t194: R<1> = R([vmulq_u32(t48[0], t193[0])]);
						let t195: R<1> = R([vaddq_u32(x4[0], t194[0])]);
						let t196 = words1(t195);
						stj_u32(t172, t192, |j| (x1 as *mut u8).add(t196[j] as usize * 1));
					}
				}
				let t197: R<1> = R([vandq_u32(t127[0], live[0])]);
				let t198 = x29;
				x29 = x29.wrapping_add(1u32);
				t127 = R([vandq_u32(t127[0], live[0])]);
			}
			let t199: R<1> = R([vandq_u32(t93[0], live[0])]);
			if any(&t199) {
				let t200: R<1> = R([vaddq_u32(x24[0], t96[0])]);
				let t201: R<1> = R([vmulq_u32(t48[0], t200[0])]);
				let t202: R<1> = R([vaddq_u32(x4[0], t201[0])]);
				let t203 = words1(t202);
				stj_u32(t199, x28, |j| (x1 as *mut u8).add(t203[j] as usize * 1));
				let t204: R<1> = R([vmulq_u32(t48[0], x23[0])]);
				let t205: R<1> = R([vaddq_u32(t52[0], t204[0])]);
				let t206: R<1> = R([vaddq_u32(x24[0], t205[0])]);
				x24 = R([vbslq_u32(t199[0], t206[0], x24[0])]);
				x25 = R([vbslq_u32(t199[0], t8[0], x25[0])]);
				let t207 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x26 = R([vbslq_u32(t199[0], t207[0], x26[0])]);
			}
		}
		if any(&live) {
			x36 = 0u32;
			let mut t208 = live;
			loop {
				let t209 = splat(x36);
				let t210: R<1> = R([vcltq_u32(t209[0], x16[0])]);
				t208 = R([vandq_u32(t208[0], t210[0])]);
				if !any(&t208) { break; }
				x37 = t1;
				let t211: R<1> = R([vcneq_u32(x14[0], t1[0])]);
				let t212: R<1> = R([vandq_u32(vdupq_n_u32(if x36 == 0u32 { u32::MAX } else { 0 }), t211[0])]);
				let t213: R<1> = R([vandq_u32(t208[0], t212[0])]);
				{
					x37 = R([vbslq_u32(t213[0], x15[0], x37[0])]);
				}
				let t214: R<1> = R([vbicq_u32(t208[0], t212[0])]);
				if any(&t214) {
					let t215: R<1> = R([vcneq_u32(x14[0], t1[0])]);
					let t216: R<1> = R([vorrq_u32(vdupq_n_u32(if x36 > 0u32 { u32::MAX } else { 0 }), t215[0])]);
					x38 = R([vorrq_u32(t216[0], x22[0])]);
					x39 = 0u32;
					let mut t217 = t214;
					loop {
						let t218 = splat(x39);
						let t219: R<1> = R([vcltq_u32(t218[0], x16[0])]);
						let t220: R<1> = R([vceqq_u32(x37[0], t1[0])]);
						let t221: R<1> = R([vandq_u32(t219[0], t220[0])]);
						let t222: R<1> = R([vandq_u32(t221[0], x38[0])]);
						t217 = R([vandq_u32(t217[0], t222[0])]);
						if !any(&t217) { break; }
						let t223 = shr64(x27, (x39 as u64) as u32);
						let t224: R<1> = R([vandq_u32(t223[0], t8[0])]);
						let t225 = eq64(cat_w(t224, Z1), splat64(0u64));
						let t226: R<1> = R([vandq_u32(t217[0], t225[0])]);
						let mut t227: R<1> = t225;
						if any(&t226) {
							let t228 = splat(x39);
							let t229 = i26b403a8f3a1de7b(l, lid0, t226, x0, x8, x9, t228);
							let t230 = i50d95a6f9278736e(l, lid0, t226, x0, x1, x4, x24, x8, x9, t229, x11, x22, x10);
							t227 = R([vbslq_u32(t226[0], t230[0], t227[0])]);
						}
						let t231: R<1> = R([vandq_u32(t217[0], t227[0])]);
						{
							let t232 = splat(x39);
							x37 = R([vbslq_u32(t231[0], t232[0], x37[0])]);
						}
						let t233: R<1> = R([vandq_u32(t217[0], live[0])]);
						let t234 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					x40 = R([vcneq_u32(x37[0], t1[0])]);
					x41 = 0u32;
					let mut t235 = t214;
					loop {
						let t236 = bits(&t235);
						if t236.count_ones() <= 2 {
							let mut t237 = t236;
							while t237 != 0 {
								let j = t237.trailing_zeros() as usize;
								t237 &= t237 - 1;
								let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
								let mut x16_j: u32 = t238[j];
								let t239 = core::mem::transmute::<R<2>, [u32; 16]>(x27);
								let mut x27_j: u64 = (t239[8 + j] as u64) << 32 | t239[j] as u64;
								let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
								let mut x37_j: u32 = t240[j];
								let mut x41_j: u32 = x41;
								loop {
									let mut t241: bool = x41_j < x16_j;
									if t241 {
										t241 = x37_j == 4294967295u32;
									}
									if !t241 { break; }
									if (((((x27_j).wrapping_shr((((x41_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x37_j = x41_j;
									}
									let t242 = x41_j;
									x41_j = x41_j.wrapping_add(1u32);
								}
								let mut t243 = words1(x37);
								t243[j] = x37_j as u32;
								x37 = regs1(t243);
							}
							break;
						}
						let t244 = splat(x41);
						let t245: R<1> = R([vcltq_u32(t244[0], x16[0])]);
						let t246: R<1> = R([vceqq_u32(x37[0], t1[0])]);
						let t247: R<1> = R([vandq_u32(t245[0], t246[0])]);
						t235 = R([vandq_u32(t235[0], t247[0])]);
						if !any(&t235) { break; }
						let t248 = shr64(x27, (x41 as u64) as u32);
						let t249: R<1> = R([vandq_u32(t248[0], t8[0])]);
						let t250 = eq64(cat_w(t249, Z1), splat64(0u64));
						let t251: R<1> = R([vandq_u32(t235[0], t250[0])]);
						{
							let t252 = splat(x41);
							x37 = R([vbslq_u32(t251[0], t252[0], x37[0])]);
						}
						let t253: R<1> = R([vandq_u32(t235[0], live[0])]);
						let t254 = x41;
						x41 = x41.wrapping_add(1u32);
					}
					let t255: R<1> = R([vcneq_u32(x37[0], t1[0])]);
					let t256 = splat(if x7 { u32::MAX } else { 0 });
					let t257: R<1> = R([vandq_u32(t255[0], t256[0])]);
					let t258: R<1> = R([vmvnq_u32(x40[0])]);
					let t259: R<1> = R([vandq_u32(t257[0], t258[0])]);
					let t260: R<1> = R([vandq_u32(t214[0], t259[0])]);
					if any(&t260) {
						let t261 = i26b403a8f3a1de7b(l, lid0, t260, x0, x8, x9, x37);
						let t262 = splat(a2);
						x42 = ie66e47c31f67939d(l, lid0, t260, t5, t262, t261, t48);
						let t263 = ne64(x42, x12);
						let t264 = ne64(x42, x13);
						let t265: R<1> = R([vandq_u32(t263[0], t264[0])]);
						let t266: R<1> = R([vandq_u32(t260[0], t265[0])]);
						if any(&t266) {
							x37 = R([vbslq_u32(t266[0], t1[0], x37[0])]);
							x43 = 0u32;
							let mut t267 = t266;
							loop {
								let t268: R<1> = R([vceqq_u32(x37[0], t1[0])]);
								let t269: R<1> = R([vandq_u32(vdupq_n_u32(if x43 < 64u32 { u32::MAX } else { 0 }), t268[0])]);
								t267 = R([vandq_u32(t267[0], t269[0])]);
								if !any(&t267) { break; }
								let t270 = splat(x43);
								let t271: R<1> = R([vaddq_u32(x6[0], t270[0])]);
								let t272 = ix_on(t267, t271);
								x44 = ld_u8(x5 as *const u8, t272, 1);
								let t273: R<1> = R([vcltq_u32(x44[0], x16[0])]);
								let mut t274 = Z2;
								let t275: R<1> = R([vandq_u32(t267[0], t273[0])]);
								let t276: R<1> = R([vbicq_u32(t267[0], t273[0])]);
								if any(&t275) {
									let t277 = i26b403a8f3a1de7b(l, lid0, t275, x0, x8, x9, x44);
									let t278 = ie66e47c31f67939d(l, lid0, t275, t5, t262, t277, t48);
									t274 = R(core::array::from_fn(|r| vbslq_u32(t275[0], t278[r], t274[r])));
								}
								{
									t274 = R(core::array::from_fn(|r| vbslq_u32(t276[0], x12[r], t274[r])));
								}
								x45 = t274;
								let t279: R<1> = R([vcltq_u32(x44[0], x16[0])]);
								let t280: R<1> = R([x44[0]]);
								let t281 = shrv64(x27, t280);
								let t282: R<1> = R([vandq_u32(t281[0], t8[0])]);
								let t283 = eq64(cat_w(t282, Z1), splat64(0u64));
								let t284: R<1> = R([vandq_u32(t279[0], t283[0])]);
								let t285 = ne64(x45, x12);
								let t286: R<1> = R([vandq_u32(t284[0], t285[0])]);
								let t287 = ne64(x45, x13);
								let t288: R<1> = R([vandq_u32(t286[0], t287[0])]);
								let t289: R<1> = R([vandq_u32(t267[0], t288[0])]);
								{
									x37 = R([vbslq_u32(t289[0], x44[0], x37[0])]);
								}
								let t290: R<1> = R([vandq_u32(t267[0], live[0])]);
								let t291 = x43;
								x43 = x43.wrapping_add(1u32);
							}
						}
					}
				}
				let t292: R<1> = R([x37[0]]);
				let t293 = shlv64(splat64(1u64), t292);
				x27 = x27 | t293;
				x46 = i26b403a8f3a1de7b(l, lid0, t208, x0, x8, x9, x37);
				x47 = i28f2cc2fe7408237(l, lid0, t208, x0, x46);
				x48 = ia88efc4e3f2d8073(l, lid0, t208, x0, x46);
				let t294 = splat(a2);
				x49 = ie66e47c31f67939d(l, lid0, t208, t5, t294, x46, t48);
				let t295 = splat(5u32);
				x50 = ie66e47c31f67939d(l, lid0, t208, t5, t294, x46, t295);
				x51 = i1a5493a2aded57ce(l, lid0, t208, x0, x8, x9, x47, x48);
				let t296: R<1> = R([vcneq_u32(x14[0], t1[0])]);
				x52 = R([vandq_u32(vdupq_n_u32(if x36 == 0u32 { u32::MAX } else { 0 }), t296[0])]);
				let t297: R<1> = R([vceqq_u32(x14[0], t1[0])]);
				let t298 = eq64(x49, x12);
				let t299: R<1> = R([vorrq_u32(t297[0], t298[0])]);
				let mut t300 = Z1;
				let t301: R<1> = R([vandq_u32(t208[0], t299[0])]);
				let t302: R<1> = R([vbicq_u32(t208[0], t299[0])]);
				{
					t300 = R([vbslq_u32(t301[0], t7[0], t300[0])]);
				}
				{
					let mut t303 = Z1;
					let t304: R<1> = R([vandq_u32(t302[0], x52[0])]);
					let t305: R<1> = R([vbicq_u32(t302[0], x52[0])]);
					{
						t303 = R([vbslq_u32(t304[0], t9[0], t303[0])]);
					}
					{
						let t306: R<1> = R([vcltq_u32(x37[0], x15[0])]);
						let mut t307 = Z1;
						let t308: R<1> = R([vandq_u32(t305[0], t306[0])]);
						let t309: R<1> = R([vbicq_u32(t305[0], t306[0])]);
						{
							t307 = R([vbslq_u32(t308[0], t48[0], t307[0])]);
						}
						{
							let t310 = splat(3u32);
							t307 = R([vbslq_u32(t309[0], t310[0], t307[0])]);
						}
						t303 = R([vbslq_u32(t305[0], t307[0], t303[0])]);
					}
					t300 = R([vbslq_u32(t302[0], t303[0], t300[0])]);
				}
				x53 = t300;
				x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x56 = 0u32;
				let mut t311 = t208;
				loop {
					let t312 = splat(x56);
					let t313: R<1> = R([vcltq_u32(t312[0], x51[0])]);
					t311 = R([vandq_u32(t311[0], t313[0])]);
					if !any(&t311) { break; }
					let t314 = splat(x56);
					x57 = i5df711292f71c72e(l, lid0, t311, x0, x8, x9, x47, x48, t314);
					let t315: R<1> = R([vceqq_u32(x57[0], t1[0])]);
					let t316: R<1> = R([vandq_u32(t311[0], t315[0])]);
					{
						res = R([vbslq_u32(t316[0], t52[0], res[0])]);
						live = R([vbicq_u32(live[0], t316[0])]);
					}
					let t317: R<1> = R([vandq_u32(t311[0], live[0])]);
					if any(&t317) {
						let t318 = cat_w(lo(x57), Z1);
						x59 = ic528e7dee18a5e47(l, lid0, t317, x0, x8, t318, &mut x58);
						let t319: R<1> = R([vceqq_u32(x59[0], t7[0])]);
						let t320: R<1> = R([vandq_u32(t317[0], t319[0])]);
						{
							res = R([vbslq_u32(t320[0], t52[0], res[0])]);
							live = R([vbicq_u32(live[0], t320[0])]);
						}
						let t321: R<1> = R([vandq_u32(t317[0], live[0])]);
						if any(&t321) {
							let t322: R<1> = R([vceqq_u32(x59[0], t8[0])]);
							let t323: R<1> = R([vandq_u32(t321[0], t322[0])]);
							let mut t324: R<1> = t322;
							if any(&t323) {
								let t325: R<1>;
								let t326 = bits(&t323);
								if t326.count_ones() <= 2 {
									let t327 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t328 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t329 = core::mem::transmute::<R<2>, [u32; 16]>(x58);
									let mut t330 = [0u32; 8];
									let mut t331 = t326;
									while t331 != 0 {
										let j = t331.trailing_zeros() as usize;
										t331 &= t331 - 1;
										let t332 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t327[j], t328[j], ((t329[8 + j] as u64) << 32 | t329[j] as u64) as i64);
										t330[j] = t332;
									}
									t325 = core::mem::transmute::<[u32; 8], R<1>>(t330);
								} else {
									t325 = i942dc814623c258a(l, lid0, t323, x1, x4, x24, x58);
								}
								let t333: R<1> = R([vceqq_u32(t325[0], t1[0])]);
								t324 = R([vbslq_u32(t323[0], t333[0], t324[0])]);
							}
							let t334: R<1> = R([vandq_u32(t321[0], t324[0])]);
							{
								let t335 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = R([vbslq_u32(t334[0], t335[0], x54[0])]);
							}
							let t336 = splat(6u32);
							let t337: R<1> = R([vceqq_u32(x59[0], t336[0])]);
							let t338: R<1> = R([vandq_u32(t321[0], t337[0])]);
							{
								let t339 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x55 = R([vbslq_u32(t338[0], t339[0], x55[0])]);
							}
						}
					}
					let t340: R<1> = R([vandq_u32(t311[0], live[0])]);
					let t341 = x56;
					x56 = x56.wrapping_add(1u32);
					t311 = R([vandq_u32(t311[0], live[0])]);
				}
				let t342: R<1> = R([vandq_u32(t208[0], live[0])]);
				if any(&t342) {
					let t343 = eq64(x49, x12);
					let mut t344 = Z1;
					let t345: R<1> = R([vandq_u32(t342[0], t343[0])]);
					let t346: R<1> = R([vbicq_u32(t342[0], t343[0])]);
					{
						t344 = R([vbslq_u32(t345[0], t1[0], t344[0])]);
					}
					if any(&t346) {
						let t347: R<1>;
						let t348 = bits(&t346);
						if t348.count_ones() <= 2 {
							let t349 = core::mem::transmute::<R<2>, [u32; 16]>(x50);
							let t350 = core::mem::transmute::<R<1>, [u32; 8]>(x51);
							let mut t351 = [0u32; 8];
							let mut t352 = t348;
							while t352 != 0 {
								let j = t352.trailing_zeros() as usize;
								t352 &= t352 - 1;
								let t353 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t349[8 + j] as u64) << 32 | t349[j] as u64) as i64, t350[j]);
								t351[j] = t353;
							}
							t347 = core::mem::transmute::<[u32; 8], R<1>>(t351);
						} else {
							let t354 = splat64(x1 as usize as u64);
							t347 = if1a36b5535dd44a3(l, lid0, t346, t354, x50, x51);
						}
						t344 = R([vbslq_u32(t346[0], t347[0], t344[0])]);
					}
					x60 = t344;
					x63 = t7;
					let t355 = eq64(x49, x12);
					let t356: R<1> = R([vandq_u32(t342[0], t355[0])]);
					if any(&t356) {
						x64 = t1;
						x65 = 0u32;
						let mut t357 = t356;
						loop {
							let t358: R<1> = R([vceqq_u32(x64[0], t1[0])]);
							let t359: R<1> = R([vandq_u32(vdupq_n_u32(if x65 < 6u32 { u32::MAX } else { 0 }), t358[0])]);
							t357 = R([vandq_u32(t357[0], t359[0])]);
							if !any(&t357) { break; }
							let t360: R<2>;
							let t361 = bits(&t357);
							if t361.count_ones() <= 2 {
								let mut t362 = [0u32; 16];
								let mut t363 = t361;
								while t363 != 0 {
									let j = t363.trailing_zeros() as usize;
									t363 &= t363 - 1;
									let t364 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x65));
									let t365: u64 = t364 as u64;
									t362[j] = t365 as u32;
									t362[8 + j] = (t365 >> 32) as u32;
								}
								t360 = core::mem::transmute::<[u32; 16], R<2>>(t362);
							} else {
								let t366 = i33c18fc931fb820f(l, lid0, t357, x1, 7u32.wrapping_add(x65));
								t360 = splat64(t366 as u64);
							}
							let t367 = ne64(t360, splat64(0i64 as u64));
							let t368: R<1> = R([vandq_u32(t357[0], t367[0])]);
							let mut t369: R<1> = t367;
							if any(&t368) {
								let t370: R<2>;
								let t371 = bits(&t368);
								if t371.count_ones() <= 2 {
									let mut t372 = [0u32; 16];
									let mut t373 = t371;
									while t373 != 0 {
										let j = t373.trailing_zeros() as usize;
										t373 &= t373 - 1;
										let t374 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x65));
										let t375: u64 = t374 as u64;
										t372[j] = t375 as u32;
										t372[8 + j] = (t375 >> 32) as u32;
									}
									t370 = core::mem::transmute::<[u32; 16], R<2>>(t372);
								} else {
									let t376 = i33c18fc931fb820f(l, lid0, t368, x1, 7u32.wrapping_add(x65));
									t370 = splat64(t376 as u64);
								}
								let t377 = eq64(t370, x50);
								t369 = R([vbslq_u32(t368[0], t377[0], t369[0])]);
							}
							let t378: R<1> = R([vandq_u32(t357[0], t369[0])]);
							{
								let t379 = splat(x65);
								x64 = R([vbslq_u32(t378[0], t379[0], x64[0])]);
							}
							let t380: R<1> = R([vandq_u32(t357[0], live[0])]);
							let t381 = x65;
							x65 = x65.wrapping_add(1u32);
						}
						let t382: R<1> = R([vceqq_u32(x64[0], t1[0])]);
						let t383: R<1> = R([vandq_u32(t356[0], t382[0])]);
						{
							let t384 = splat(7u32);
							res = R([vbslq_u32(t383[0], t384[0], res[0])]);
							live = R([vbicq_u32(live[0], t383[0])]);
						}
						let t385: R<1> = R([vandq_u32(t356[0], live[0])]);
						if any(&t385) {
							let t386: R<1> = R([vorrq_u32(x54[0], x55[0])]);
							let t387: R<1> = R([vandq_u32(t385[0], t386[0])]);
							{
								res = R([vbslq_u32(t387[0], t295[0], res[0])]);
								live = R([vbicq_u32(live[0], t387[0])]);
							}
							let t388: R<1> = R([vandq_u32(t385[0], live[0])]);
							if any(&t388) {
								x61 = R([vbslq_u32(t388[0], t295[0], x61[0])]);
								x62 = R([vbslq_u32(t388[0], x64[0], x62[0])]);
							}
						}
					}
					let t389: R<1> = R([vbicq_u32(t342[0], t355[0])]);
					if any(&t389) {
						let t390 = eq64(x49, x13);
						let t391: R<1> = R([vandq_u32(t389[0], t390[0])]);
						if any(&t391) {
							let t392: R<1> = R([vmvnq_u32(x52[0])]);
							let t393: R<1> = R([vandq_u32(t392[0], x54[0])]);
							let t394: R<1> = R([vandq_u32(t391[0], t393[0])]);
							{
								res = R([vbslq_u32(t394[0], t48[0], res[0])]);
								live = R([vbicq_u32(live[0], t394[0])]);
							}
							let t395: R<1> = R([vandq_u32(t391[0], live[0])]);
							if any(&t395) {
								let mut t396 = Z1;
								let t397: R<1> = R([vandq_u32(t395[0], x52[0])]);
								let t398: R<1> = R([vbicq_u32(t395[0], x52[0])]);
								{
									t396 = R([vbslq_u32(t397[0], t8[0], t396[0])]);
								}
								{
									t396 = R([vbslq_u32(t398[0], t48[0], t396[0])]);
								}
								x61 = R([vbslq_u32(t395[0], t396[0], x61[0])]);
								let t399: R<1> = R([vceqq_u32(x60[0], t1[0])]);
								let mut t400 = Z1;
								let t401: R<1> = R([vandq_u32(t395[0], t399[0])]);
								let t402: R<1> = R([vbicq_u32(t395[0], t399[0])]);
								{
									let t403 = splat(255u32);
									t400 = R([vbslq_u32(t401[0], t403[0], t400[0])]);
								}
								{
									t400 = R([vbslq_u32(t402[0], x60[0], t400[0])]);
								}
								x62 = R([vbslq_u32(t395[0], t400[0], x62[0])]);
								x63 = R([vbslq_u32(t395[0], t8[0], x63[0])]);
							}
						}
						let t404: R<1> = R([vbicq_u32(t389[0], t390[0])]);
						if any(&t404) {
							let t405: R<1> = R([vmvnq_u32(x11[0])]);
							let t406: R<1> = R([vandq_u32(x55[0], t405[0])]);
							let t407: R<1> = R([vmvnq_u32(x22[0])]);
							let t408: R<1> = R([vandq_u32(t406[0], t407[0])]);
							let t409: R<1> = R([vorrq_u32(x54[0], t408[0])]);
							let t410: R<1> = R([vbicq_u32(t404[0], t409[0])]);
							let mut t411: R<1> = t409;
							if any(&t410) {
								let t412: R<1> = R([vmvnq_u32(x11[0])]);
								let t413: R<1> = R([vandq_u32(t410[0], t412[0])]);
								let mut t414: R<1> = t412;
								if any(&t413) {
									let t415 = eq64(x50, x10);
									let t416: R<1> = R([vbicq_u32(t413[0], t415[0])]);
									let mut t417: R<1> = t415;
									if any(&t416) {
										let t418 = i754acf1eb9c44677(l, lid0, t416, x0, x50);
										t417 = R([vbslq_u32(t416[0], t418[0], t417[0])]);
									}
									t414 = R([vbslq_u32(t413[0], t417[0], t414[0])]);
								}
								t411 = R([vbslq_u32(t410[0], t414[0], t411[0])]);
							}
							x66 = t411;
							let t419: R<1> = R([vandq_u32(x66[0], x26[0])]);
							let t420: R<1> = R([vorrq_u32(x52[0], t419[0])]);
							let mut t421 = Z1;
							let t422: R<1> = R([vandq_u32(t404[0], t420[0])]);
							let t423: R<1> = R([vbicq_u32(t404[0], t420[0])]);
							{
								t421 = R([vbslq_u32(t422[0], t8[0], t421[0])]);
							}
							{
								let mut t424 = Z1;
								let t425: R<1> = R([vandq_u32(t423[0], x66[0])]);
								let t426: R<1> = R([vbicq_u32(t423[0], x66[0])]);
								{
									t424 = R([vbslq_u32(t425[0], t9[0], t424[0])]);
								}
								{
									let t427 = splat(3u32);
									t424 = R([vbslq_u32(t426[0], t427[0], t424[0])]);
								}
								t421 = R([vbslq_u32(t423[0], t424[0], t421[0])]);
							}
							x61 = R([vbslq_u32(t404[0], t421[0], x61[0])]);
							let t428: R<1> = R([vceqq_u32(x60[0], t1[0])]);
							let mut t429 = Z1;
							let t430: R<1> = R([vandq_u32(t404[0], t428[0])]);
							let t431: R<1> = R([vbicq_u32(t404[0], t428[0])]);
							{
								let t432 = splat(255u32);
								t429 = R([vbslq_u32(t430[0], t432[0], t429[0])]);
							}
							{
								t429 = R([vbslq_u32(t431[0], x60[0], t429[0])]);
							}
							x62 = R([vbslq_u32(t404[0], t429[0], x62[0])]);
						}
					}
					let t433: R<1> = R([vandq_u32(t342[0], live[0])]);
					if any(&t433) {
						x67 = t1;
						x68 = splat(255u32);
						let t434: R<1> = R([vceqq_u32(x61[0], t8[0])]);
						let t435: R<1> = R([vceqq_u32(x61[0], t9[0])]);
						let t436: R<1> = R([vorrq_u32(t434[0], t435[0])]);
						let t437: R<1> = R([vandq_u32(t433[0], t436[0])]);
						if any(&t437) {
							let t438: R<1> = R([vceqq_u32(x60[0], t1[0])]);
							let mut t439 = Z1;
							let t440: R<1> = R([vandq_u32(t437[0], t438[0])]);
							let t441: R<1> = R([vbicq_u32(t437[0], t438[0])]);
							{
								t439 = R([vbslq_u32(t440[0], t1[0], t439[0])]);
							}
							if any(&t441) {
								let t442: R<1>;
								let t443 = bits(&t441);
								if t443.count_ones() <= 2 {
									let t444 = core::mem::transmute::<R<1>, [u32; 8]>(x60);
									let mut t445 = [0u32; 8];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t444[j]);
										t445[j] = t447;
									}
									t442 = core::mem::transmute::<[u32; 8], R<1>>(t445);
								} else {
									t442 = i353605ab1b6da8e1(l, lid0, t441, x60);
								}
								t439 = R([vbslq_u32(t441[0], t442[0], t439[0])]);
							}
							x69 = t439;
							x70 = t1;
							let t448: R<1> = R([vcneq_u32(x69[0], t1[0])]);
							let t449: R<1> = R([vandq_u32(t437[0], t448[0])]);
							if any(&t449) {
								x71 = i5df711292f71c72e(l, lid0, t449, x0, x8, x9, x47, x48, x69);
								let t450: R<1> = R([vcneq_u32(x71[0], t1[0])]);
								let t451: R<1> = R([vandq_u32(t449[0], t450[0])]);
								let mut t452: R<1> = t450;
								if any(&t451) {
									let t453 = cat_w(lo(x71), Z1);
									let t454 = ic528e7dee18a5e47(l, lid0, t451, x0, x8, t453, &mut x72);
									let t455: R<1> = R([vceqq_u32(t454[0], t8[0])]);
									t452 = R([vbslq_u32(t451[0], t455[0], t452[0])]);
								}
								let t456: R<1> = R([vandq_u32(t449[0], t452[0])]);
								if any(&t456) {
									let t457: R<1>;
									let t458 = bits(&t456);
									if t458.count_ones() <= 2 {
										let t459 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t460 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
										let t461 = core::mem::transmute::<R<2>, [u32; 16]>(x72);
										let mut t462 = [0u32; 8];
										let mut t463 = t458;
										while t463 != 0 {
											let j = t463.trailing_zeros() as usize;
											t463 &= t463 - 1;
											let t464 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t459[j], t460[j], ((t461[8 + j] as u64) << 32 | t461[j] as u64) as i64);
											t462[j] = t464;
										}
										t457 = core::mem::transmute::<[u32; 8], R<1>>(t462);
									} else {
										t457 = i942dc814623c258a(l, lid0, t456, x1, x4, x24, x72);
									}
									x73 = t457;
									let t465: R<1> = R([vcneq_u32(x73[0], t1[0])]);
									let t466: R<1> = R([vandq_u32(t456[0], t465[0])]);
									if any(&t466) {
										let t467: R<1> = R([vaddq_u32(x73[0], t8[0])]);
										let t468: R<1> = R([vmulq_u32(t48[0], t467[0])]);
										let t469: R<1> = R([vaddq_u32(x4[0], t468[0])]);
										let t470 = ix_on(t466, t469);
										x74 = ld_u32(x1 as *const u8, t470, 1);
										let t471: R<1>;
										let t472 = bits(&t466);
										if t472.count_ones() <= 2 {
											let t473 = core::mem::transmute::<R<1>, [u32; 8]>(x74);
											let mut t474 = [0u32; 8];
											let mut t475 = t472;
											while t475 != 0 {
												let j = t475.trailing_zeros() as usize;
												t475 &= t475 - 1;
												let t476 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t473[j]);
												t474[j] = t476;
											}
											t471 = core::mem::transmute::<[u32; 8], R<1>>(t474);
										} else {
											t471 = i417e6678c131dda1(l, lid0, t466, x74);
										}
										let t477 = splat(6u32);
										let t478: R<1> = R([vcltq_u32(t471[0], t477[0])]);
										let t479: R<1> = R([vandq_u32(t466[0], t478[0])]);
										let mut t480: R<1> = t478;
										if any(&t479) {
											let t481: R<1>;
											let t482 = bits(&t479);
											if t482.count_ones() <= 2 {
												let t483 = core::mem::transmute::<R<1>, [u32; 8]>(x74);
												let mut t484 = [0u32; 8];
												let mut t485 = t482;
												while t485 != 0 {
													let j = t485.trailing_zeros() as usize;
													t485 &= t485 - 1;
													let t486 = iacc2235152d60125(l, lid0, splat(u32::MAX), t483[j]);
													t484[j] = t486;
												}
												t481 = core::mem::transmute::<[u32; 8], R<1>>(t484);
											} else {
												t481 = i8befe95a94bef25a(l, lid0, t479, x74);
											}
											let t487: R<1>;
											let t488 = bits(&t479);
											if t488.count_ones() <= 2 {
												let t489 = core::mem::transmute::<R<1>, [u32; 8]>(x74);
												let mut t490 = [0u32; 8];
												let mut t491 = t488;
												while t491 != 0 {
													let j = t491.trailing_zeros() as usize;
													t491 &= t491 - 1;
													let t492 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t489[j]);
													t490[j] = t492;
												}
												t487 = core::mem::transmute::<[u32; 8], R<1>>(t490);
											} else {
												t487 = i417e6678c131dda1(l, lid0, t479, x74);
											}
											let t493: R<1>;
											let t494 = bits(&t479);
											if t494.count_ones() <= 2 {
												let t495 = core::mem::transmute::<R<1>, [u32; 8]>(t487);
												let mut t496 = [0u32; 8];
												let mut t497 = t494;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t495[j]);
													t496[j] = t498;
												}
												t493 = core::mem::transmute::<[u32; 8], R<1>>(t496);
											} else {
												t493 = i353605ab1b6da8e1(l, lid0, t479, t487);
											}
											let t499: R<1> = R([vceqq_u32(t481[0], t493[0])]);
											t480 = R([vbslq_u32(t479[0], t499[0], t480[0])]);
										}
										let t500: R<1> = R([vandq_u32(t466[0], t480[0])]);
										{
											x70 = R([vbslq_u32(t500[0], x74[0], x70[0])]);
										}
									}
								}
							}
							let t501: R<1> = R([vcneq_u32(x70[0], t1[0])]);
							let t502: R<1> = R([vandq_u32(t437[0], t501[0])]);
							{
								let t503: R<1>;
								let t504 = bits(&t502);
								if t504.count_ones() <= 2 {
									let t505 = core::mem::transmute::<R<1>, [u32; 8]>(x70);
									let mut t506 = [0u32; 8];
									let mut t507 = t504;
									while t507 != 0 {
										let j = t507.trailing_zeros() as usize;
										t507 &= t507 - 1;
										let t508 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t505[j]);
										t506[j] = t508;
									}
									t503 = core::mem::transmute::<[u32; 8], R<1>>(t506);
								} else {
									t503 = iede3aa064b7dd162(l, lid0, t502, x70);
								}
								x68 = R([vbslq_u32(t502[0], t503[0], x68[0])]);
							}
							let t509: R<1> = R([vbicq_u32(t437[0], t501[0])]);
							{
								let t510 = splat(6u32);
								let t511: R<1> = R([vceqq_u32(x60[0], t510[0])]);
								let t512: R<1> = R([vandq_u32(x11[0], t511[0])]);
								let t513: R<1> = R([vmvnq_u32(t512[0])]);
								let t514: R<1> = R([vorrq_u32(t513[0], x52[0])]);
								let t515: R<1> = R([vandq_u32(t509[0], t514[0])]);
								{
									x67 = R([vbslq_u32(t515[0], x25[0], x67[0])]);
									x68 = R([vbslq_u32(t515[0], x25[0], x68[0])]);
									let t516 = x25;
									x25 = R([vsubq_u32(x25[0], t515[0])]);
								}
							}
						}
						let t517: R<1> = R([vmulq_u32(t48[0], x24[0])]);
						let t518: R<1> = R([vaddq_u32(x4[0], t517[0])]);
						let t519 = words1(t518);
						stj_u32(t433, x61, |j| (x1 as *mut u8).add(t519[j] as usize * 1));
						let t520: R<1> = R([x50[0]]);
						let t521: R<1> = R([vaddq_u32(x24[0], t8[0])]);
						let t522: R<1> = R([vmulq_u32(t48[0], t521[0])]);
						let t523: R<1> = R([vaddq_u32(x4[0], t522[0])]);
						let t524 = words1(t523);
						stj_u32(t433, t520, |j| (x1 as *mut u8).add(t524[j] as usize * 1));
						let t525: R<1> = R([vaddq_u32(x24[0], t9[0])]);
						let t526: R<1> = R([vmulq_u32(t48[0], t525[0])]);
						let t527: R<1> = R([vaddq_u32(x4[0], t526[0])]);
						let t528 = words1(t527);
						stj_u32(t433, x51, |j| (x1 as *mut u8).add(t528[j] as usize * 1));
						let t529: R<1> = R([vshlq_u32(x53[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t530: R<1> = R([vorrq_u32(x62[0], t529[0])]);
						let t531: R<1> = R([vshlq_u32(x63[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t532: R<1> = R([vorrq_u32(t530[0], t531[0])]);
						let t533 = splat(3u32);
						let t534: R<1> = R([vaddq_u32(x24[0], t533[0])]);
						let t535: R<1> = R([vmulq_u32(t48[0], t534[0])]);
						let t536: R<1> = R([vaddq_u32(x4[0], t535[0])]);
						let t537 = words1(t536);
						stj_u32(t433, t532, |j| (x1 as *mut u8).add(t537[j] as usize * 1));
						let t538: R<1> = R([x47[0]]);
						let t539: R<1> = R([vaddq_u32(x24[0], t48[0])]);
						let t540: R<1> = R([vmulq_u32(t48[0], t539[0])]);
						let t541: R<1> = R([vaddq_u32(x4[0], t540[0])]);
						let t542 = words1(t541);
						stj_u32(t433, t538, |j| (x1 as *mut u8).add(t542[j] as usize * 1));
						let t543: R<1> = R([x48[0]]);
						let t544: R<1> = R([vaddq_u32(x24[0], t295[0])]);
						let t545: R<1> = R([vmulq_u32(t48[0], t544[0])]);
						let t546: R<1> = R([vaddq_u32(x4[0], t545[0])]);
						let t547 = words1(t546);
						stj_u32(t433, t543, |j| (x1 as *mut u8).add(t547[j] as usize * 1));
						let t548 = splat(6u32);
						let t549: R<1> = R([vaddq_u32(x24[0], t548[0])]);
						let t550: R<1> = R([vmulq_u32(t48[0], t549[0])]);
						let t551: R<1> = R([vaddq_u32(x4[0], t550[0])]);
						let t552 = words1(t551);
						stj_u32(t433, x67, |j| (x1 as *mut u8).add(t552[j] as usize * 1));
						x75 = t7;
						x76 = 0u32;
						let mut t553 = t433;
						loop {
							let t554 = splat(x76);
							let t555: R<1> = R([vcltq_u32(t554[0], x51[0])]);
							t553 = R([vandq_u32(t553[0], t555[0])]);
							if !any(&t553) { break; }
							let t556 = splat(x76);
							x77 = i5df711292f71c72e(l, lid0, t553, x0, x8, x9, x47, x48, t556);
							let t557 = cat_w(lo(x77), Z1);
							x79 = ic528e7dee18a5e47(l, lid0, t553, x0, x8, t557, &mut x78);
							x80 = t7;
							let t558: R<1> = R([vaddq_u32(x24[0], t52[0])]);
							let t559 = splat(4u32.wrapping_mul(x76));
							x81 = R([vaddq_u32(t558[0], t559[0])]);
							let t560: R<1> = R([vmulq_u32(t48[0], x81[0])]);
							let t561: R<1> = R([vaddq_u32(x4[0], t560[0])]);
							let t562 = words1(t561);
							stj_u32(t553, t7, |j| (x1 as *mut u8).add(t562[j] as usize * 1));
							let t563: R<1> = R([vceqq_u32(x79[0], t8[0])]);
							let t564: R<1> = R([vandq_u32(t553[0], t563[0])]);
							if any(&t564) {
								let t565: R<1>;
								let t566 = bits(&t564);
								if t566.count_ones() <= 2 {
									let t567 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t568 = core::mem::transmute::<R<1>, [u32; 8]>(x81);
									let t569 = core::mem::transmute::<R<2>, [u32; 16]>(x78);
									let mut t570 = [0u32; 8];
									let mut t571 = t566;
									while t571 != 0 {
										let j = t571.trailing_zeros() as usize;
										t571 &= t571 - 1;
										let t572 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t567[j], t568[j], ((t569[8 + j] as u64) << 32 | t569[j] as u64) as i64);
										t570[j] = t572;
									}
									t565 = core::mem::transmute::<[u32; 8], R<1>>(t570);
								} else {
									t565 = i942dc814623c258a(l, lid0, t564, x1, x4, x81, x78);
								}
								x82 = t565;
								let t573: R<1> = R([vcneq_u32(x82[0], t1[0])]);
								let t574: R<1> = R([vcgeq_u32(x82[0], x24[0])]);
								let t575: R<1> = R([vandq_u32(t573[0], t574[0])]);
								let t576: R<1> = R([vandq_u32(t564[0], t575[0])]);
								if any(&t576) {
									x79 = R([vbslq_u32(t576[0], t533[0], x79[0])]);
									let t577: R<1> = R([vaddq_u32(x82[0], t8[0])]);
									let t578: R<1> = R([vmulq_u32(t48[0], t577[0])]);
									let t579: R<1> = R([vaddq_u32(x4[0], t578[0])]);
									let t580 = ix_on(t576, t579);
									let t581 = ld_u32(x1 as *const u8, t580, 1);
									x80 = R([vbslq_u32(t576[0], t581[0], x80[0])]);
								}
								let t582: R<1> = R([vbicq_u32(t564[0], t575[0])]);
								if any(&t582) {
									let t583: R<1> = R([vcneq_u32(x82[0], t1[0])]);
									let t584: R<1> = R([vandq_u32(t582[0], t583[0])]);
									if any(&t584) {
										x79 = R([vbslq_u32(t584[0], t9[0], x79[0])]);
										let t585: R<1> = R([vaddq_u32(x82[0], t8[0])]);
										let t586: R<1> = R([vmulq_u32(t48[0], t585[0])]);
										let t587: R<1> = R([vaddq_u32(x4[0], t586[0])]);
										let t588 = ix_on(t584, t587);
										let t589 = ld_u32(x1 as *const u8, t588, 1);
										x80 = R([vbslq_u32(t584[0], t589[0], x80[0])]);
									}
									let t590: R<1> = R([vbicq_u32(t582[0], t583[0])]);
									{
										let t591: R<1> = R([vcneq_u32(x60[0], t1[0])]);
										let t592: R<1> = R([vandq_u32(x11[0], t591[0])]);
										let t593 = splat(if x76 == 0u32 { u32::MAX } else { 0 });
										let t594: R<1> = R([vandq_u32(t592[0], t593[0])]);
										let t595: R<1> = R([vandq_u32(t590[0], t594[0])]);
										{
											let t596: R<1>;
											let t597 = bits(&t595);
											if t597.count_ones() <= 2 {
												let mut t598 = [0u32; 8];
												let mut t599 = t597;
												while t599 != 0 {
													let j = t599.trailing_zeros() as usize;
													t599 &= t599 - 1;
													let t600 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t598[j] = t600;
												}
												t596 = core::mem::transmute::<[u32; 8], R<1>>(t598);
											} else {
												let t601 = ia74b283322bfa4b0(l, lid0, t595, 255u32, 255u32, 0u32);
												t596 = splat(t601);
											}
											x80 = R([vbslq_u32(t595[0], t596[0], x80[0])]);
										}
										let t602: R<1> = R([vbicq_u32(t590[0], t594[0])]);
										{
											let t603: R<1> = R([vceqq_u32(x60[0], t1[0])]);
											let mut t604 = Z1;
											let t605: R<1> = R([vandq_u32(t602[0], t603[0])]);
											let t606: R<1> = R([vbicq_u32(t602[0], t603[0])]);
											{
												let t607 = splat(254u32);
												t604 = R([vbslq_u32(t605[0], t607[0], t604[0])]);
											}
											{
												t604 = R([vbslq_u32(t606[0], x60[0], t604[0])]);
											}
											let t608: R<1>;
											let t609 = bits(&t602);
											if t609.count_ones() <= 2 {
												let t610 = core::mem::transmute::<R<1>, [u32; 8]>(x68);
												let t611 = core::mem::transmute::<R<1>, [u32; 8]>(t604);
												let mut t612 = [0u32; 8];
												let mut t613 = t609;
												while t613 != 0 {
													let j = t613.trailing_zeros() as usize;
													t613 &= t613 - 1;
													let t614 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t610[j], t611[j], x76);
													t612[j] = t614;
												}
												t608 = core::mem::transmute::<[u32; 8], R<1>>(t612);
											} else {
												t608 = i0ccbb6aa19eaf48c(l, lid0, t602, x68, t604, x76);
											}
											x80 = R([vbslq_u32(t602[0], t608[0], x80[0])]);
										}
									}
								}
							}
							let t615: R<1> = R([vceqq_u32(x79[0], t9[0])]);
							let t616: R<1> = R([vceqq_u32(x79[0], t48[0])]);
							let t617: R<1> = R([vorrq_u32(t615[0], t616[0])]);
							let t618: R<1> = R([vceqq_u32(x79[0], t295[0])]);
							let t619: R<1> = R([vorrq_u32(t617[0], t618[0])]);
							let t620: R<1> = R([vandq_u32(t553[0], t619[0])]);
							{
								let t621 = splat(1u32.wrapping_shl(x76 as u32));
								let t622: R<1> = R([vorrq_u32(x75[0], t621[0])]);
								x75 = R([vbslq_u32(t620[0], t622[0], x75[0])]);
							}
							let t623: R<1> = R([vmulq_u32(t48[0], x81[0])]);
							let t624: R<1> = R([vaddq_u32(x4[0], t623[0])]);
							let t625 = words1(t624);
							stj_u32(t553, x79, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
							let t626: R<1> = R([vaddq_u32(x81[0], t8[0])]);
							let t627: R<1> = R([vmulq_u32(t48[0], t626[0])]);
							let t628: R<1> = R([vaddq_u32(x4[0], t627[0])]);
							let t629 = words1(t628);
							stj_u32(t553, x80, |j| (x1 as *mut u8).add(t629[j] as usize * 1));
							let t630: R<1> = R([x78[0]]);
							let t631: R<1> = R([vaddq_u32(x81[0], t9[0])]);
							let t632: R<1> = R([vmulq_u32(t48[0], t631[0])]);
							let t633: R<1> = R([vaddq_u32(x4[0], t632[0])]);
							let t634 = words1(t633);
							stj_u32(t553, t630, |j| (x1 as *mut u8).add(t634[j] as usize * 1));
							let t635 = shr64(x78, 32u64 as u32);
							let t636: R<1> = R([t635[0]]);
							let t637: R<1> = R([vaddq_u32(x81[0], t533[0])]);
							let t638: R<1> = R([vmulq_u32(t48[0], t637[0])]);
							let t639: R<1> = R([vaddq_u32(x4[0], t638[0])]);
							let t640 = words1(t639);
							stj_u32(t553, t636, |j| (x1 as *mut u8).add(t640[j] as usize * 1));
							let t641: R<1> = R([vandq_u32(t553[0], live[0])]);
							let t642 = x76;
							x76 = x76.wrapping_add(1u32);
						}
						let t643 = splat(7u32);
						let t644: R<1> = R([vaddq_u32(x24[0], t643[0])]);
						let t645: R<1> = R([vmulq_u32(t48[0], t644[0])]);
						let t646: R<1> = R([vaddq_u32(x4[0], t645[0])]);
						let t647 = words1(t646);
						stj_u32(t433, x75, |j| (x1 as *mut u8).add(t647[j] as usize * 1));
						let t648: R<1> = R([vmulq_u32(t48[0], x51[0])]);
						let t649: R<1> = R([vaddq_u32(t52[0], t648[0])]);
						let t650: R<1> = R([vaddq_u32(x24[0], t649[0])]);
						x24 = R([vbslq_u32(t433[0], t650[0], x24[0])]);
						let t651 = ne64(x49, x12);
						let t652: R<1> = R([vandq_u32(t433[0], t651[0])]);
						{
							let t653 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x26 = R([vbslq_u32(t652[0], t653[0], x26[0])]);
						}
					}
				}
				let t654: R<1> = R([vandq_u32(t208[0], live[0])]);
				let t655 = x36;
				x36 = x36.wrapping_add(1u32);
				t208 = R([vandq_u32(t208[0], live[0])]);
			}
			if any(&live) {
				let t656: R<1> = R([vandq_u32(live[0], x22[0])]);
				if any(&t656) {
					let t657: R<1> = R([vmulq_u32(t48[0], x24[0])]);
					let t658: R<1> = R([vaddq_u32(x4[0], t657[0])]);
					let t659 = words1(t658);
					stj_u32(t656, t52, |j| (x1 as *mut u8).add(t659[j] as usize * 1));
					let t660: R<1> = R([x10[0]]);
					let t661: R<1> = R([vaddq_u32(x24[0], t8[0])]);
					let t662: R<1> = R([vmulq_u32(t48[0], t661[0])]);
					let t663: R<1> = R([vaddq_u32(x4[0], t662[0])]);
					let t664 = words1(t663);
					stj_u32(t656, t660, |j| (x1 as *mut u8).add(t664[j] as usize * 1));
					let t665: R<1> = R([vaddq_u32(x24[0], t9[0])]);
					let t666: R<1> = R([vmulq_u32(t48[0], t665[0])]);
					let t667: R<1> = R([vaddq_u32(x4[0], t666[0])]);
					let t668 = words1(t667);
					stj_u32(t656, t7, |j| (x1 as *mut u8).add(t668[j] as usize * 1));
					let t669 = splat(3u32);
					let t670: R<1> = R([vaddq_u32(x24[0], t669[0])]);
					let t671: R<1> = R([vmulq_u32(t48[0], t670[0])]);
					let t672: R<1> = R([vaddq_u32(x4[0], t671[0])]);
					let t673 = splat(255u32);
					let t674 = words1(t672);
					stj_u32(t656, t673, |j| (x1 as *mut u8).add(t674[j] as usize * 1));
					let t675: R<1> = R([vaddq_u32(x24[0], t48[0])]);
					let t676: R<1> = R([vmulq_u32(t48[0], t675[0])]);
					let t677: R<1> = R([vaddq_u32(x4[0], t676[0])]);
					let t678 = words1(t677);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t678[j] as usize * 1));
					let t679 = splat(5u32);
					let t680: R<1> = R([vaddq_u32(x24[0], t679[0])]);
					let t681: R<1> = R([vmulq_u32(t48[0], t680[0])]);
					let t682: R<1> = R([vaddq_u32(x4[0], t681[0])]);
					let t683 = words1(t682);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t683[j] as usize * 1));
					let t684 = splat(6u32);
					let t685: R<1> = R([vaddq_u32(x24[0], t684[0])]);
					let t686: R<1> = R([vmulq_u32(t48[0], t685[0])]);
					let t687: R<1> = R([vaddq_u32(x4[0], t686[0])]);
					let t688 = words1(t687);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t688[j] as usize * 1));
					let t689 = splat(7u32);
					let t690: R<1> = R([vaddq_u32(x24[0], t689[0])]);
					let t691: R<1> = R([vmulq_u32(t48[0], t690[0])]);
					let t692: R<1> = R([vaddq_u32(x4[0], t691[0])]);
					let t693 = words1(t692);
					stj_u32(t656, t7, |j| (x1 as *mut u8).add(t693[j] as usize * 1));
					let t694: R<1> = R([vaddq_u32(x4[0], t78[0])]);
					let t695 = words1(t694);
					stj_u32(t656, x25, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
					res = R([vbslq_u32(t656[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t656[0])]);
				}
				if any(&live) {
					let t696: R<1> = R([vmulq_u32(t48[0], x24[0])]);
					let t697: R<1> = R([vaddq_u32(x4[0], t696[0])]);
					let t698 = splat(6u32);
					let t699 = words1(t697);
					stj_u32(live, t698, |j| (x1 as *mut u8).add(t699[j] as usize * 1));
					let t700: R<1> = R([x10[0]]);
					let t701: R<1> = R([vaddq_u32(x24[0], t8[0])]);
					let t702: R<1> = R([vmulq_u32(t48[0], t701[0])]);
					let t703: R<1> = R([vaddq_u32(x4[0], t702[0])]);
					let t704 = words1(t703);
					stj_u32(live, t700, |j| (x1 as *mut u8).add(t704[j] as usize * 1));
					let t705: R<1> = R([vaddq_u32(x24[0], t9[0])]);
					let t706: R<1> = R([vmulq_u32(t48[0], t705[0])]);
					let t707: R<1> = R([vaddq_u32(x4[0], t706[0])]);
					let t708 = words1(t707);
					stj_u32(live, x23, |j| (x1 as *mut u8).add(t708[j] as usize * 1));
					let t709 = splat(3u32);
					let t710: R<1> = R([vaddq_u32(x24[0], t709[0])]);
					let t711: R<1> = R([vmulq_u32(t48[0], t710[0])]);
					let t712: R<1> = R([vaddq_u32(x4[0], t711[0])]);
					let t713 = splat(255u32);
					let t714 = words1(t712);
					stj_u32(live, t713, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
					let t715: R<1> = R([vaddq_u32(x24[0], t48[0])]);
					let t716: R<1> = R([vmulq_u32(t48[0], t715[0])]);
					let t717: R<1> = R([vaddq_u32(x4[0], t716[0])]);
					let t718 = words1(t717);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
					let t719 = splat(5u32);
					let t720: R<1> = R([vaddq_u32(x24[0], t719[0])]);
					let t721: R<1> = R([vmulq_u32(t48[0], t720[0])]);
					let t722: R<1> = R([vaddq_u32(x4[0], t721[0])]);
					let t723 = words1(t722);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t723[j] as usize * 1));
					let t724: R<1> = R([vaddq_u32(x24[0], t698[0])]);
					let t725: R<1> = R([vmulq_u32(t48[0], t724[0])]);
					let t726: R<1> = R([vaddq_u32(x4[0], t725[0])]);
					let t727 = words1(t726);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
					x83 = t7;
					x84 = 0u32;
					let mut t728 = live;
					loop {
						let t729 = splat(x84);
						let t730: R<1> = R([vcltq_u32(t729[0], x23[0])]);
						t728 = R([vandq_u32(t728[0], t730[0])]);
						if !any(&t728) { break; }
						let t731 = splat64(((-1i32) as i64) as u64);
						let t732 = splat64(((-1i32) as i64) as u64);
						let t733 = splat(x84);
						x85 = i5df711292f71c72e(l, lid0, t728, x0, x8, x9, t731, t732, t733);
						let t734: R<1> = R([vceqq_u32(x85[0], t1[0])]);
						let t735: R<1> = R([vandq_u32(t728[0], t734[0])]);
						{
							res = R([vbslq_u32(t735[0], t52[0], res[0])]);
							live = R([vbicq_u32(live[0], t735[0])]);
						}
						let t736: R<1> = R([vandq_u32(t728[0], live[0])]);
						if any(&t736) {
							let t737 = cat_w(lo(x85), Z1);
							x87 = ic528e7dee18a5e47(l, lid0, t736, x0, x8, t737, &mut x86);
							x88 = t7;
							let t738: R<1> = R([vaddq_u32(x24[0], t52[0])]);
							let t739 = splat(4u32.wrapping_mul(x84));
							x89 = R([vaddq_u32(t738[0], t739[0])]);
							let t740: R<1> = R([vceqq_u32(x87[0], t8[0])]);
							let t741: R<1> = R([vandq_u32(t736[0], t740[0])]);
							if any(&t741) {
								let t742: R<1>;
								let t743 = bits(&t741);
								if t743.count_ones() <= 2 {
									let t744 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t745 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t746 = core::mem::transmute::<R<2>, [u32; 16]>(x86);
									let mut t747 = [0u32; 8];
									let mut t748 = t743;
									while t748 != 0 {
										let j = t748.trailing_zeros() as usize;
										t748 &= t748 - 1;
										let t749 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t744[j], t745[j], ((t746[8 + j] as u64) << 32 | t746[j] as u64) as i64);
										t747[j] = t749;
									}
									t742 = core::mem::transmute::<[u32; 8], R<1>>(t747);
								} else {
									t742 = i942dc814623c258a(l, lid0, t741, x1, x4, x24, x86);
								}
								x90 = t742;
								let t750: R<1> = R([vceqq_u32(x90[0], t1[0])]);
								let t751: R<1> = R([vandq_u32(t741[0], t750[0])]);
								{
									res = R([vbslq_u32(t751[0], t698[0], res[0])]);
									live = R([vbicq_u32(live[0], t751[0])]);
								}
								let t752: R<1> = R([vandq_u32(t741[0], live[0])]);
								if any(&t752) {
									x87 = R([vbslq_u32(t752[0], t9[0], x87[0])]);
									let t753: R<1> = R([vaddq_u32(x90[0], t8[0])]);
									let t754: R<1> = R([vmulq_u32(t48[0], t753[0])]);
									let t755: R<1> = R([vaddq_u32(x4[0], t754[0])]);
									let t756 = ix_on(t752, t755);
									let t757 = ld_u32(x1 as *const u8, t756, 1);
									x88 = R([vbslq_u32(t752[0], t757[0], x88[0])]);
								}
							}
							let t758: R<1> = R([vbicq_u32(t736[0], t740[0])]);
							if any(&t758) {
								let t759: R<1> = R([vceqq_u32(x87[0], t698[0])]);
								let t760: R<1> = R([vandq_u32(t758[0], t759[0])]);
								{
									res = R([vbslq_u32(t760[0], t698[0], res[0])]);
									live = R([vbicq_u32(live[0], t760[0])]);
								}
								let t761: R<1> = R([vbicq_u32(t758[0], t759[0])]);
								if any(&t761) {
									let t762: R<1> = R([vceqq_u32(x87[0], t7[0])]);
									let t763: R<1> = R([vandq_u32(t761[0], t762[0])]);
									{
										res = R([vbslq_u32(t763[0], t52[0], res[0])]);
										live = R([vbicq_u32(live[0], t763[0])]);
									}
								}
							}
							let t764: R<1> = R([vandq_u32(t736[0], live[0])]);
							if any(&t764) {
								let t765 = splat(1u32.wrapping_shl(x84 as u32));
								let t766: R<1> = R([vorrq_u32(x83[0], t765[0])]);
								x83 = R([vbslq_u32(t764[0], t766[0], x83[0])]);
								let t767: R<1> = R([vmulq_u32(t48[0], x89[0])]);
								let t768: R<1> = R([vaddq_u32(x4[0], t767[0])]);
								let t769 = words1(t768);
								stj_u32(t764, x87, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
								let t770: R<1> = R([vaddq_u32(x89[0], t8[0])]);
								let t771: R<1> = R([vmulq_u32(t48[0], t770[0])]);
								let t772: R<1> = R([vaddq_u32(x4[0], t771[0])]);
								let t773 = words1(t772);
								stj_u32(t764, x88, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
								let t774: R<1> = R([x86[0]]);
								let t775: R<1> = R([vaddq_u32(x89[0], t9[0])]);
								let t776: R<1> = R([vmulq_u32(t48[0], t775[0])]);
								let t777: R<1> = R([vaddq_u32(x4[0], t776[0])]);
								let t778 = words1(t777);
								stj_u32(t764, t774, |j| (x1 as *mut u8).add(t778[j] as usize * 1));
								let t779 = shr64(x86, 32u64 as u32);
								let t780: R<1> = R([t779[0]]);
								let t781: R<1> = R([vaddq_u32(x89[0], t709[0])]);
								let t782: R<1> = R([vmulq_u32(t48[0], t781[0])]);
								let t783: R<1> = R([vaddq_u32(x4[0], t782[0])]);
								let t784 = words1(t783);
								stj_u32(t764, t780, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
							}
						}
						let t785: R<1> = R([vandq_u32(t728[0], live[0])]);
						let t786 = x84;
						x84 = x84.wrapping_add(1u32);
						t728 = R([vandq_u32(t728[0], live[0])]);
					}
					if any(&live) {
						let t787 = splat(7u32);
						let t788: R<1> = R([vaddq_u32(x24[0], t787[0])]);
						let t789: R<1> = R([vmulq_u32(t48[0], t788[0])]);
						let t790: R<1> = R([vaddq_u32(x4[0], t789[0])]);
						let t791 = words1(t790);
						stj_u32(live, x83, |j| (x1 as *mut u8).add(t791[j] as usize * 1));
						let t792: R<1> = R([vaddq_u32(x4[0], t78[0])]);
						let t793 = words1(t792);
						stj_u32(live, x25, |j| (x1 as *mut u8).add(t793[j] as usize * 1));
						res = R([vbslq_u32(live[0], t7[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `kept_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6736421695a755d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i1b10311cb0d47a03(l, lid0, live, t0, t1, x2, x4);
	x12 = Z1;
	x13 = iefd3aa7c79041492(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x13[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = i7e300b3693a53b33(l, lid0, t3, arg0, x1, x13);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t3[0], t8[0])]);
		if any(&t9) {
			t6 = R([vorrq_u32(t6[0], t9[0])]);
		}
		let t10: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t10) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t11: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t12 = splat64(arg0 as usize as u64);
					let t13 = splat(x14);
					let t14 = iec7d8b25d6ee4b51(l, lid0, t10, t12, t1, x13, t13);
					let t15 = bits(&t10);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
						let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t16[j], x14, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64);
						}
					} else {
						let t19 = splat64(x6 as usize as u64);
						let t20 = splat(x14);
						ib268247b768f5e80(l, lid0, t10, t19, t11, t20, t14);
					}
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t23 = splat64(x6 as usize as u64);
				i7180a5603ce6cfe3(l, lid0, t10, t23, t22, x5);
			}
			let t24 = splat(x10);
			let t25: R<1> = R([vceqq_u32(x5[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t25[0])]);
			let t27: R<1> = R([vandq_u32(t26[0], t10[0])]);
			if any(&t27) {
				let t28: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t29 = bits(&t10);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
					let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t30[j], ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t10, x8, t28, x4);
				}
			}
			let t33 = x12;
			x12 = R([vsubq_u32(x12[0], t10[0])]);
		}
		let t34: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t35 = iefd3aa7c79041492(l, lid0, t34, t2.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t34[0], t35[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `wv_match_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id67bac8229ae6200(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: u32, x5: R<1>) -> R<1> {
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	x6 = ia6edcf8b6f2f322f(l, lid0, live, x0, x1, x2, x3, x4, x5);
	x7 = R([x6[0]]);
	let t0 = shr64(x6, 32u64 as u32);
	x8 = R([t0[0]]);
	x9 = Z1;
	let t1 = splat(1u32);
	let t2: R<1> = R([vceqq_u32(x8[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t1[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = splat(3u32);
		let t5: R<1> = R([vceqq_u32(x8[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let t7: R<1>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t10 = [0u32; 8];
				let mut t11 = t8;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = ia4c1d4f3cd918378(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
					t10[j] = t12;
				}
				t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
			} else {
				t7 = i0b2a266bb5bf8137(l, lid0, t6, x1);
			}
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t13 = splat(2u32);
			let t14: R<1> = R([vceqq_u32(x8[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16: R<1>;
				let t17 = bits(&t15);
				if t17.count_ones() <= 2 {
					let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t20 = [0u32; 8];
					let mut t21 = t17;
					while t21 != 0 {
						let j = t21.trailing_zeros() as usize;
						t21 &= t21 - 1;
						let t22 = i4340704f39043bdc(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
						t20[j] = vgetq_lane_u32::<0>(t22[0]);
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
				} else {
					t16 = i2089b3824962714d(l, lid0, t15, x1, x7);
				}
				x10 = t16;
				let mut t23 = t15;
				loop {
					let t24 = splat(4294967295u32);
					let t25: R<1> = R([vcneq_u32(x10[0], t24[0])]);
					t23 = R([vandq_u32(t23[0], t25[0])]);
					if !any(&t23) { break; }
					let t26 = x9;
					x9 = R([vsubq_u32(x9[0], t23[0])]);
					let t27: R<1> = R([vandq_u32(t23[0], live[0])]);
					let t28: R<1>;
					let t29 = bits(&t27);
					if t29.count_ones() <= 2 {
						let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
						let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let mut t33 = [0u32; 8];
						let mut t34 = t29;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i8ebc453f0db6e1bb(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], t32[j]);
							t33[j] = vgetq_lane_u32::<0>(t35[0]);
						}
						t28 = core::mem::transmute::<[u32; 8], R<1>>(t33);
					} else {
						t28 = i3ebe48fc856acef7(l, lid0, t27, x1, x7, x10);
					}
					x10 = t28;
				}
			}
			res = R([vbslq_u32(live[0], x9[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `cache_index_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6889acb74cad66e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x5: [R<1>; 4] = [Z1; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = iedeb92724043aa38(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = R([vbslq_u32(live[0], t2[0], x5[t1][0])]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i80d297bd6c8e7a1c(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t5[0], t6[0])]);
	loop {
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], x7[0])]);
		let t9 = splat(x3);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = R([vandq_u32(t17[0], t18[0])]);
	}
	let t19 = splat(4u32);
	let t20: R<1> = R([vmulq_u32(t19[0], x7[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(t21[0], t20[0])]);
	let t23 = splat(x1);
	let t24 = words1(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `sk_ranks_made`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id69a61805849c379(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = i2f6b5b8a9d68cfaf(l, lid0, live, x0, x1);
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(t0);
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `kill_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c3322b79c14b0c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = t2 + cat_w(t8, Z1);
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14: R<1> = R([vmulq_u32(t5[0], x2[0])]);
	let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([t15[0]]);
	let t17 = t11 + cat_w(t16, Z1);
	x4 = lda_u32(t17, live);
	let t18: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25: R<1> = R([vmulq_u32(t5[0], x1[0])]);
		let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = t22 + cat_w(t27, Z1);
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33: R<1> = R([vmulq_u32(t5[0], x2[0])]);
		let t34: R<1> = R([vaddq_u32(t32[0], t33[0])]);
		let t35: R<1> = R([t34[0]]);
		let t36 = t30 + cat_w(t35, Z1);
		x6 = lda_u32(t36, live);
		let t37: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			let t39: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t38[0], t39[0], res[0])]);
			live = R([vbicq_u32(live[0], t38[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `house_places`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6cb6480bc2e3961(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg0: *const u8, x2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = t0.wrapping_add((x2 as *const u64).read_unaligned() as usize);
	return res;
}

/// `fx_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6d9d7f177de3d35(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = splat(4u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `wave_seed_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6ed5cdb6623b172(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_size`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7315d13f6bff8b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = ib6bcd47123af6601(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `gone_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id736f5b3d36abc98(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1>;
	if ((x5) != (0u32)) {
		t0 = iafc50be540692ada(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i38082426ed09e3d7(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `enc_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7694b18c1ef7a03(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) -> [u8; 192] {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 192];
	let mut live = k;
	let mut res: [u8; 192] = [0u8; 192];
	if !any(&live) { return res; }
	let t0 = ide03f4a4ce2de1df(l, lid0, live, x0, x2);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	if any(&live) { core::ptr::copy(x3, (x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u8, 104); }
	let t1 = ied48224a11c59d7f(l, lid0, live, a0, 32u32, a1, a2);
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(t1);
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 192]).read_unaligned();
	return res;
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id784ef1eaf21fd18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: *const u8) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = i20fdf11b68c7cc01(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = R([vandq_u32(t0[0], t1[0])]);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x6[0])]);
		let t6 = splat(x5);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x7[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			let t12 = splat(4294967295u32);
			res = R([vbslq_u32(t11[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t13: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t13) {
			let t14: R<1>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i811c2976aac694ba(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 8], R<1>>(t18);
			} else {
				t14 = i5fdcc3a4e723e22d(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21: R<1> = R([vandq_u32(t13[0], t14[0])]);
			{
				res = R([vbslq_u32(t21[0], x7[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
		}
		let t22: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vaddq_u32(x6[0], t23[0])]);
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = R([vandq_u32(t24[0], t25[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `replace_rows_replace_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id794cb7958a00c47(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i51499d663f91626f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i51499d663f91626f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7d7f69100d8cba3(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}


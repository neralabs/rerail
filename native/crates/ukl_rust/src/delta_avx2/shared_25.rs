//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_of_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i856fb27ebe2b8ee5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 200]; 8] {
	let mut x6 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i051a1a05b59ad809(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t3[j] as usize * 200));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `room_of_room_of_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c291d689c0386b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8606449c724b172b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i46ba30499d95dd4a(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i69fd804c4ed87f4a(l, lid0, live, x0);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words1(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words1(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<1>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i096028717b329210(l, lid0, t5, x2);
		}
		let t17 = words1(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<1>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i2caa2bd41f18fd1a(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i315cf881aa9a2649(l, lid0, t5, x0, t19);
		}
		let t27 = words1(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = ix_on(t5, t2);
		let t29 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t28, 80);
		let t30: R<1>;
		let t31 = bits(&t5);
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
			t30 = ifffd04008e69d207(l, lid0, t5, x2);
		}
		let t36: R<1> = R([vaddq_u32(t29[0], t30[0])]);
		let t37 = words1(t2);
		stj_u32(t5, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = x2 + splat64(344u64);
		let t39: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
		let t41 = words1(t2);
		stj_u32(t5, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t41[j] as usize * 80));
		let t42 = x2 + splat64(348u64);
		let t43: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
		let t45 = words1(t2);
		stj_u32(t5, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t45[j] as usize * 80));
		let t46 = x2 + splat64(344u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t48 = t46 + splat64(48u64);
		let t49: [usize; 8] = core::array::from_fn(|j| t47[j].wrapping_add(48u64 as u64 as usize));
		let t50 = words1(t2);
		stj_u64(t5, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t50[j] as usize * 80));
		let t51 = splat64(0u64);
		let t52 = words1(t2);
		stj_u64(t5, t51, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t52[j] as usize * 80));
		let t53 = Z1;
		let t54 = words1(t2);
		stj_u32(t5, t53, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t54[j] as usize * 80));
		let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t5);
		for j in 0..8 { if t55[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t56 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t57 = words1(t2);
		stj_u8(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t57[j] as usize * 80));
		let t58 = x2 + splat64(336u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61 = x2 + t60;
		let t62 = words1(t2);
		stj_u64(live, t61, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t62[j] as usize * 80));
		let t63 = x2 + splat64(344u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words1(t2);
		stj_u64(live, t66, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t67[j] as usize * 80));
		let t68 = x2 + splat64(352u64);
		let t69: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = x2 + t70;
		let t72 = words1(t2);
		stj_u64(live, t71, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t72[j] as usize * 80));
		let t73 = ix_on(live, t2);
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
		let t81 = words1(t2);
		stj_u32(live, t75, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t81[j] as usize * 80));
		let t82 = x2 + splat64(444u64);
		let t83: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
		let t85 = words1(t2);
		stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 80));
		let t86 = ix_on(live, t2);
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
		let t103 = words1(t2);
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
				let t109 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
				t107[j] = t109;
			}
			t104 = core::mem::transmute::<[u32; 8], R<1>>(t107);
		} else {
			t104 = i0922cf7e065fdad3(l, lid0, live, x2);
		}
		let t110 = words1(t2);
		stj_u32(live, t104, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t110[j] as usize * 80));
		let t111 = ix_on(live, t2);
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
			let t121 = ix_on(t119, t2);
			let t122 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t121, 80);
			let t123 = t122 + splat64(208u64);
			let t124 = lda_u32(t123, t119);
			t118 = R([vbslq_u32(t119[0], t124[0], t118[0])]);
		}
		{
			let t125 = splat(4294967295u32);
			t118 = R([vbslq_u32(t120[0], t125[0], t118[0])]);
		}
		let t126 = words1(t2);
		stj_u32(live, t118, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t126[j] as usize * 80));
		let t127 = x2 + splat64(432u64);
		let t128: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t129 = ldj_u32(|j| (t128[j] as *const u8) as *const u8);
		let t130 = words1(t2);
		stj_u32(live, t129, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t130[j] as usize * 80));
		let t131 = x2 + splat64(436u64);
		let t132: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t133 = ldj_u32(|j| (t132[j] as *const u8) as *const u8);
		let t134 = words1(t2);
		stj_u32(live, t133, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t134[j] as usize * 80));
		let t135 = x2 + splat64(432u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t137 = t135 + splat64(48u64);
		let t138: [usize; 8] = core::array::from_fn(|j| t136[j].wrapping_add(48u64 as u64 as usize));
		let t139 = words1(t2);
		stj_u64(live, t137, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t139[j] as usize * 80));
		let t140 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t140[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_ranges`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8628cea1664101a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x4 = t0;
	x5 = iota(x3);
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x4);
				t8[j] = x4_j as u32;
				x4 = regs1(t8);
				let mut t9 = words1(x5);
				t9[j] = x5_j as u32;
				x5 = regs1(t9);
				let mut t10 = words1(x6);
				t10[j] = x6_j as u32;
				x6 = regs1(t10);
			}
			break;
		}
		let t11 = iota(x2i);
		let t12: R<1> = R([vmulq_u32(t11[0], vdupq_n_u32(112))]);
		let t13: R<1> = R([vmulhiq_u32(t11[0], vdupq_n_u32(112))]);
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t14;
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t18: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t19 = cat_w(t17, t18);
		let t20 = t16 + t19;
		let t21 = lda_u32(t20, t1);
		let t22: R<1> = R([vcgeq_u32(x5[0], t21[0])]);
		t1 = R([vandq_u32(t1[0], t22[0])]);
		if !any(&t1) { break; }
		let t23: R<1> = R([vmulq_u32(t11[0], vdupq_n_u32(112))]);
		let t24: R<1> = R([vmulhiq_u32(t11[0], vdupq_n_u32(112))]);
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t25;
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t29: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = lda_u32(t31, t1);
		let t33: R<1> = R([vmulq_u32(t11[0], vdupq_n_u32(112))]);
		let t34: R<1> = R([vmulhiq_u32(t11[0], vdupq_n_u32(112))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t1);
		let t43: R<1> = R([vmulq_u32(t32[0], t42[0])]);
		let t44: R<1> = R([vaddq_u32(x6[0], t43[0])]);
		x6 = R([vbslq_u32(t1[0], t44[0], x6[0])]);
		let t45: R<1> = R([vmulq_u32(t11[0], vdupq_n_u32(112))]);
		let t46: R<1> = R([vmulhiq_u32(t11[0], vdupq_n_u32(112))]);
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t47;
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t51: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t52 = cat_w(t50, t51);
		let t53 = t49 + t52;
		let t54 = lda_u32(t53, t1);
		let t55: R<1> = R([vsubq_u32(x5[0], t54[0])]);
		x5 = R([vbslq_u32(t1[0], t55[0], x5[0])]);
		let t56 = x4;
		x4 = R([vsubq_u32(x4[0], t1[0])]);
	}
	let t57 = iota(x2i);
	let t58: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(112))]);
	let t59: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(112))]);
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t60;
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
	let t64: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
	let t65 = cat_w(t63, t64);
	let t66 = t62 + t65;
	let t67 = lda_u32(t66, live);
	let t68: R<1> = R([vmulq_u32(x5[0], t67[0])]);
	x6 = R([vaddq_u32(x6[0], t68[0])]);
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = bits(&t69);
		if t70.count_ones() <= 2 {
			let mut t71 = t70;
			while t71 != 0 {
				let j = t71.trailing_zeros() as usize;
				t71 &= t71 - 1;
				let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t72[j];
				let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t73[j];
				let t74 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut x7_j: i64 = ((t74[8 + j] as u64) << 32 | t74[j] as u64) as i64;
				let t75 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let mut x8_j: i64 = ((t75[8 + j] as u64) << 32 | t75[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t76 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
				let mut x10_j: i64 = ((t76[8 + j] as u64) << 32 | t76[j] as u64) as i64;
				let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut x11_j: i64 = ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t78: i64;
					if ((x10_j) < (x7_j)) {
						t78 = x10_j;
					} else {
						t78 = x7_j;
					}
					x7_j = t78;
					let t79: i64;
					if ((x11_j) > (x8_j)) {
						t79 = x11_j;
					} else {
						t79 = x8_j;
					}
					x8_j = t79;
					let t80 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t81 = words2(x7);
				t81[j] = x7_j as u32;
				t81[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs2(t81);
				let mut t82 = words2(x8);
				t82[j] = x8_j as u32;
				t82[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs2(t82);
				let mut t83 = words2(x10);
				t83[j] = x10_j as u32;
				t83[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs2(t83);
				let mut t84 = words2(x11);
				t84[j] = x11_j as u32;
				t84[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs2(t84);
			}
			break;
		}
		let t85: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(112))]);
		let t86: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(112))]);
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t87;
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t91: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t92 = cat_w(t90, t91);
		let t93 = t89 + t92;
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96: R<1> = R([vcltq_u32(t95[0], t94[0])]);
		t69 = R([vandq_u32(t69[0], t96[0])]);
		if !any(&t69) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 104);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 104);
		let t102 = splat(x9);
		let t103: R<1> = R([vaddq_u32(x6[0], t102[0])]);
		let t104 = splat(16u32);
		let t105: R<1> = R([vmulq_u32(t104[0], t103[0])]);
		let t106: R<1> = R([vaddq_u32(t101[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t99 + cat_w(t107, Z1);
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 104);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 104);
		let t113 = splat(x9);
		let t114: R<1> = R([vaddq_u32(x6[0], t113[0])]);
		let t115: R<1> = R([vmulq_u32(t104[0], t114[0])]);
		let t116: R<1> = R([vaddq_u32(t112[0], t115[0])]);
		let t117 = splat(8u32);
		let t118: R<1> = R([vaddq_u32(t116[0], t117[0])]);
		let t119: R<1> = R([t118[0]]);
		let t120 = t110 + cat_w(t119, Z1);
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = Z2;
		let t123: R<1> = R([vandq_u32(t69[0], t121[0])]);
		let t124: R<1> = R([vbicq_u32(t69[0], t121[0])]);
		{
			t122 = R(core::array::from_fn(|r| vbslq_u32(t123[0], x10[r], t122[r])));
		}
		{
			t122 = R(core::array::from_fn(|r| vbslq_u32(t124[0], x7[r], t122[r])));
		}
		x7 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t122[r], x7[r])));
		let t125 = lt64s(x8, x11);
		let mut t126 = Z2;
		let t127: R<1> = R([vandq_u32(t69[0], t125[0])]);
		let t128: R<1> = R([vbicq_u32(t69[0], t125[0])]);
		{
			t126 = R(core::array::from_fn(|r| vbslq_u32(t127[0], x11[r], t126[r])));
		}
		{
			t126 = R(core::array::from_fn(|r| vbslq_u32(t128[0], x8[r], t126[r])));
		}
		x8 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t126[r], x8[r])));
		let t129: R<1> = R([vandq_u32(t69[0], live[0])]);
		let t130 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t131: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(112))]);
	let t132: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(112))]);
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = splat64(x2b as usize as u64) + t133;
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
	let t137: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
	let t138 = cat_w(t136, t137);
	let t139 = t135 + t138;
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142: R<1> = R([vaddq_u32(t140[0], t141[0])]);
	let t143 = splat64(x0 as usize as u64);
	x12 = i9b1c3f4b861184ea(l, lid0, live, t143, t142, 8u32);
	let t144 = splat(16u32);
	let t145: R<1> = R([vmulq_u32(t144[0], x5[0])]);
	let t146: R<1> = R([vaddq_u32(x12[0], t145[0])]);
	let t147 = words1(t146);
	stj_u64(live, x7, |j| (x0 as *mut u8).add(t147[j] as usize * 1));
	let t148: R<1> = R([vmulq_u32(t144[0], x5[0])]);
	let t149: R<1> = R([vaddq_u32(x12[0], t148[0])]);
	let t150 = splat(8u32);
	let t151: R<1> = R([vaddq_u32(t149[0], t150[0])]);
	let t152 = words1(t151);
	stj_u64(live, x8, |j| (x0 as *mut u8).add(t152[j] as usize * 1));
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865fa900732b7e2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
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
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = (x7 as i32) as u32;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	x11 = x8.wrapping_mul(8u32);
	x12 = x10.wrapping_add(x11);
	x13 = x5;
	x14 = x13.wrapping_mul(120u32);
	x15 = x12.wrapping_add(x14);
	x16 = (x0.wrapping_add((x15.wrapping_add(40u32) as u64) as usize) as *const u32).read_unaligned();
	x17 = (x16 as i32) as u32;
	x18 = x15.wrapping_add(40u32);
	x19 = x18 & (18446744073709551612u64 as u32);
	x20 = x17.wrapping_mul(4u32);
	x21 = x19.wrapping_add(x20);
	x22 = x6;
	x23 = x22.wrapping_mul(4u32);
	x24 = x21.wrapping_add(x23);
	x25 = (x0.wrapping_add((x24 as u64) as usize) as *const u32).read_unaligned();
	res = x25;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8662c43f4e55a1aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i8cdcd4922b1d51e5(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `probe_of_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8685ff645d03de6f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>) -> [[u8; 200]; 8] {
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	x5 = splat64(0u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t3[j];
				let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let mut x5_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let mut x6_j: u32 = x6;
				loop {
					if !(x6_j < x4_j) { break; }
					x5_j = x5_j | (x6_j as u64).wrapping_shl((4u32.wrapping_mul(x6_j) as u64) as u32);
					let t5 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t6 = words2(x5);
				t6[j] = x5_j as u32;
				t6[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t6);
			}
			break;
		}
		let t7 = splat(x6);
		let t8: R<1> = R([vcltq_u32(t7[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9 = x5 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		x5 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t9[r], x5[r])));
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12 = i856fb27ebe2b8ee5(l, lid0, live, x0, x1, x2, x3, x5, x4);
	for j in 0..8 { { res[j] = (((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `delta_sort_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869658fcd4733343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z1;
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x2[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86bd19840e42dfa3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `kctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86bfd904adce98a5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z1; 2];
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86d4fec5def1f68e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x45, mut x48, mut x49, mut x50, mut x43_0, mut x44_0, mut x43_4, mut x44_4] = [Z1; 17];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x15.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 8u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x21);
		x23 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 64u32;
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t17 = iota(x27);
			let t18 = splat(x22);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20: R<1> = t19;
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 16];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t26: u64 = t25 as u64;
						t23[j] = t26 as u32;
						t23[8 + j] = (t26 >> 32) as u32;
					}
					t21 = core::mem::transmute::<[u32; 16], R<2>>(t23);
				} else {
					t21 = iad27f547e8f12d89(l, lid0, t19, x21, t17);
				}
				let t27: R<1> = R([t21[0]]);
				let t28: R<1>;
				let t29 = bits(&t19);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t30[j]);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
				} else {
					t28 = i6a103a4328dcae84(l, lid0, t19, x16, t27);
				}
				let t34 = splat(4294967295u32);
				let t35: R<1> = R([vceqq_u32(t28[0], t34[0])]);
				t20 = R([vbslq_u32(t19[0], t35[0], t20[0])]);
			}
			x28 = t20;
			let mut t36 = Z1;
			let t37: R<1> = R([vmvnq_u32(x28[0])]);
			{
				let t38 = splat(1u32);
				t36 = R([vbslq_u32(x28[0], t38[0], t36[0])]);
			}
			{
				let t39 = Z1;
				t36 = R([vbslq_u32(t37[0], t39[0], t36[0])]);
			}
			let t40 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t36, x9, x10, arg8);
			x25 = x25.wrapping_add(t40);
			x26 = x26.wrapping_add(x10);
		}
		let t41 = splat(x25);
		x25 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t41, x9, arg8);
		let t42 = Z1;
		x29 = t42;
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t43 = iota(x9);
			let t44: R<1> = R([vceqq_u32(t43[0], t42[0])]);
			let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
			{
				let t46: R<1>;
				let t47 = bits(&t45);
				let mut t48 = [0u32; 8];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = if4a789fdf7d52a3e(l, lid0, x16, x25);
					t48[j] = t50;
				}
				t46 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				x29 = R([vbslq_u32(t45[0], t46[0], x29[0])]);
			}
		}
		x30 = ia87517d7e8824567(l, lid0, splat(u32::MAX), x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x16, x25);
		let t51 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x16);
		let t52: u32;
		if ((x31) != (t51)) {
			t52 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t52 = 0u32;
		}
		x32 = t52;
		let t53: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 12u32, t53);
		let t54: u32;
		if x33 {
			t54 = 1u32;
		} else {
			t54 = 0u32;
		}
		let t55 = splat(t54);
		let t56 = i6bb0a54df7032608(l, lid0, splat(u32::MAX), t55, x9, x10, arg8);
		let t57 = splat(t56);
		let t58 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t57, x9, arg8);
		if ((t58) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			id8bbda7a653c0f6c(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t42;
		x36 = t42;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t42;
			let t59 = splat(4294967295u32);
			x40 = t59;
			x41 = t42;
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				let t60 = iota(x38);
				let t61 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x21, t60);
				x39 = R([t61[0]]);
				x40 = i6a103a4328dcae84(l, lid0, splat(u32::MAX), x16, x39);
				let t62: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t63 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t62 = R(core::array::from_fn(|r| vld1q_u32((t63 as *const u32).add(8 * r))));
				} else {
					let mut t64 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t66 = (4u32 as usize) * 1;
						t64 = ldj_u32(|j| t65.add(j * t66) as *const u8);
					} else {
						let t67: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t64 = ld_u32(x15 as *const u8, t67, 1);
					}
					t62 = t64;
				}
				x41 = t62;
			} else {
				let t68 = iota(x38);
				let t69 = splat(x22);
				let t70: R<1> = R([vcltq_u32(t68[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				if any(&t71) {
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 16];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 16], R<2>>(t74);
					} else {
						t72 = iad27f547e8f12d89(l, lid0, t71, x21, t68);
					}
					let t78: R<1> = R([t72[0]]);
					x39 = R([vbslq_u32(t71[0], t78[0], x39[0])]);
					let t79: R<1>;
					let t80 = bits(&t71);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t81[j]);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						t79 = i6a103a4328dcae84(l, lid0, t71, x16, x39);
					}
					x40 = R([vbslq_u32(t71[0], t79[0], x40[0])]);
					let t85: R<1>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
						let t86 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t85 = R(core::array::from_fn(|r| vld1q_u32((t86 as *const u32).add(8 * r))));
					} else {
						let mut t87 = Z1;
						if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
							let t88 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t89 = (4u32 as usize) * 1;
							t87 = ldj_u32(|j| t88.add(j * t89) as *const u8);
						} else {
							let t90: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t91 = ix_on(t71, t90);
							t87 = ld_u32(x15 as *const u8, t91, 1);
						}
						t85 = t87;
					}
					x41 = R([vbslq_u32(t71[0], t85[0], x41[0])]);
				}
			}
			let t92: R<1> = R([vceqq_u32(x40[0], t59[0])]);
			let t93 = iota(x38);
			let t94 = splat(x22);
			let t95: R<1> = R([vcltq_u32(t93[0], t94[0])]);
			x42 = R([vandq_u32(t95[0], t92[0])]);
			let mut t96 = Z1;
			let t97: R<1> = R([vmvnq_u32(x42[0])]);
			{
				let t98 = splat(1u32);
				t96 = R([vbslq_u32(x42[0], t98[0], t96[0])]);
			}
			{
				t96 = R([vbslq_u32(t97[0], t42[0], t96[0])]);
			}
			let t99 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t96, x9, x10, arg8);
			let t100 = iota(0u32);
			x43_0 = ld_u32((t99.as_ptr() as *const u8) as *const u8, t100, 8);
			x43_4 = ld_u32((t99.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t101 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
			x44_0 = ld_u32((t101.as_ptr() as *const u8) as *const u8, t100, 8);
			x44_4 = ld_u32((t101.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t102 = splat(x30);
			let t103: R<1> = R([vcltq_u32(x36[0], t102[0])]);
			let mut t104 = Z1;
			let t105: R<1> = R([vmvnq_u32(t103[0])]);
			{
				let t106 = splat(x30);
				let t107: R<1> = R([vsubq_u32(t106[0], x36[0])]);
				let t108: R<1> = R([vcltq_u32(t107[0], x43_4[0])]);
				let mut t109 = Z1;
				let t110: R<1> = R([vandq_u32(t103[0], t108[0])]);
				let t111: R<1> = R([vbicq_u32(t103[0], t108[0])]);
				{
					let t112 = splat(x30);
					let t113: R<1> = R([vsubq_u32(t112[0], x36[0])]);
					t109 = R([vbslq_u32(t110[0], t113[0], t109[0])]);
				}
				{
					t109 = R([vbslq_u32(t111[0], x43_4[0], t109[0])]);
				}
				t104 = R([vbslq_u32(t103[0], t109[0], t104[0])]);
			}
			{
				t104 = R([vbslq_u32(t105[0], t42[0], t104[0])]);
			}
			x45 = t104;
			if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
			} else {
				let t114 = iota(x9);
				let t115: R<1> = R([vceqq_u32(t114[0], t42[0])]);
				let t116: R<1> = R([vandq_u32(live[0], t115[0])]);
				{
					x46 = 0u32;
					let mut t117 = t116;
					loop {
						let t118 = splat(x46);
						let t119: R<1> = R([vcltq_u32(t118[0], x45[0])]);
						t117 = R([vandq_u32(t117[0], t119[0])]);
						if !any(&t117) { break; }
						x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t117) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
						if any(&t117) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t120: R<1> = R([vandq_u32(t117[0], live[0])]);
						let t121 = x46;
						x46 = x46.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t122: R<1> = R([vcneq_u32(x40[0], t59[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vmvnq_u32(t122[0])]);
				{
					t123 = R([vbslq_u32(t122[0], x40[0], t123[0])]);
				}
				if any(&t124) {
					let t125 = splat(x30);
					let t126: R<1> = R([vcltq_u32(x48[0], t125[0])]);
					let mut t127 = Z1;
					let t128: R<1> = R([vandq_u32(t124[0], t126[0])]);
					let t129: R<1> = R([vbicq_u32(t124[0], t126[0])]);
					if any(&t128) {
						let t130 = splat(1u32);
						let t131: R<1> = R([vaddq_u32(t130[0], x43_0[0])]);
						let t132 = ix_on(t128, t131);
						let t133 = arg8_x7 as *const u32;
						let mut t134 = Z1;
						let t135 = words1(t132);
						t134 = ldj_u32(|j| t133.add(t135[j] as usize) as *const u8);
						t127 = R([vbslq_u32(t128[0], t134[0], t127[0])]);
					}
					{
						let t136 = splat(x30);
						let t137: R<1> = R([vsubq_u32(x48[0], t136[0])]);
						let t138 = splat(x24);
						let t139: R<1> = R([vmulq_u32(t137[0], t138[0])]);
						let t140 = splat(x34);
						let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
						t127 = R([vbslq_u32(t129[0], t141[0], t127[0])]);
					}
					t123 = R([vbslq_u32(t124[0], t127[0], t123[0])]);
				}
				x49 = t123;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t142 = splat(4u32);
				let t143: R<1> = R([vaddq_u32(x49[0], t142[0])]);
				let t144 = words1(t143);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t144[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t145 = splat(0u16 as u32);
					let t146 = words1(x49);
					stjf_u16(t145, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t146[j] as usize * 1));
					let t147 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t148 = splat(24u32);
				let t149: R<1> = R([vaddq_u32(x49[0], t148[0])]);
				let t150 = splat(8u32);
				let t151 = words1(t149);
				stjf_u32(t150, |j| (x16 as *mut u8).add(t151[j] as usize * 1));
				let t152 = splat(28u32);
				let t153: R<1> = R([vaddq_u32(x49[0], t152[0])]);
				let t154 = words1(t153);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 8u32) { break; }
					let t155: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t156 = i5fdf03a2f2800d07(l, lid0, splat(u32::MAX), x15, x22, x23, t155, x52);
					let t157 = i5fdf03a2f2800d07(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
					let t158: R<1> = R([vsubq_u32(t156[0], t157[0])]);
					let t159 = splat(32u32);
					let t160: R<1> = R([vaddq_u32(x49[0], t159[0])]);
					let t161 = splat(4u32.wrapping_mul(x52));
					let t162: R<1> = R([vaddq_u32(t160[0], t161[0])]);
					let t163 = words1(t162);
					stjf_u32(t158, |j| (x16 as *mut u8).add(t163[j] as usize * 1));
					let t164 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t165 = words1(x49);
				stjf_u32(x39, |j| (x16 as *mut u8).add(t165[j] as usize * 1));
				if any(&x42) {
					ie8f8128b357cb2d3(l, lid0, x42, x16, x49);
				}
			} else {
				let t166 = splat(x22);
				let t167: R<1> = R([vcltq_u32(t93[0], t166[0])]);
				let t168: R<1> = R([vandq_u32(live[0], t167[0])]);
				if any(&t168) {
					x48 = R([vaddq_u32(x36[0], x43_0[0])]);
					let t169: R<1> = R([vcneq_u32(x40[0], t59[0])]);
					let mut t170 = Z1;
					let t171: R<1> = R([vandq_u32(t168[0], t169[0])]);
					let t172: R<1> = R([vbicq_u32(t168[0], t169[0])]);
					{
						t170 = R([vbslq_u32(t171[0], x40[0], t170[0])]);
					}
					if any(&t172) {
						let t173 = splat(x30);
						let t174: R<1> = R([vcltq_u32(x48[0], t173[0])]);
						let mut t175 = Z1;
						let t176: R<1> = R([vandq_u32(t172[0], t174[0])]);
						let t177: R<1> = R([vbicq_u32(t172[0], t174[0])]);
						if any(&t176) {
							let t178 = splat(1u32);
							let t179: R<1> = R([vaddq_u32(t178[0], x43_0[0])]);
							let t180 = ix_on(t176, t179);
							let t181 = arg8_x7 as *const u32;
							let mut t182 = Z1;
							let t183 = words1(t180);
							t182 = ldj_u32(|j| t181.add(t183[j] as usize) as *const u8);
							t175 = R([vbslq_u32(t176[0], t182[0], t175[0])]);
						}
						{
							let t184 = splat(x30);
							let t185: R<1> = R([vsubq_u32(x48[0], t184[0])]);
							let t186 = splat(x24);
							let t187: R<1> = R([vmulq_u32(t185[0], t186[0])]);
							let t188 = splat(x34);
							let t189: R<1> = R([vaddq_u32(t188[0], t187[0])]);
							t175 = R([vbslq_u32(t177[0], t189[0], t175[0])]);
						}
						t170 = R([vbslq_u32(t172[0], t175[0], t170[0])]);
					}
					x49 = t170;
					x50 = R([vaddq_u32(x35[0], x44_0[0])]);
					let t190 = splat(4u32);
					let t191: R<1> = R([vaddq_u32(x49[0], t190[0])]);
					let t192 = words1(t191);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t192[j] as usize * 1));
					x51 = 0u32;
					loop {
						if !(x51 < 4u32) { break; }
						let t193 = splat(0u16 as u32);
						let t194 = words1(x49);
						stj_u16(t168, t193, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t194[j] as usize * 1));
						let t195 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t196 = splat(24u32);
					let t197: R<1> = R([vaddq_u32(x49[0], t196[0])]);
					let t198 = splat(8u32);
					let t199 = words1(t197);
					stj_u32(t168, t198, |j| (x16 as *mut u8).add(t199[j] as usize * 1));
					let t200 = splat(28u32);
					let t201: R<1> = R([vaddq_u32(x49[0], t200[0])]);
					let t202 = words1(t201);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 8u32) { break; }
						let t203: R<1> = R([vaddq_u32(x50[0], x41[0])]);
						let t204: R<1>;
						let t205 = bits(&t168);
						if t205.count_ones() <= 2 {
							let t206 = core::mem::transmute::<R<1>, [u32; 8]>(t203);
							let mut t207 = [0u32; 8];
							let mut t208 = t205;
							while t208 != 0 {
								let j = t208.trailing_zeros() as usize;
								t208 &= t208 - 1;
								let t209 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t206[j], x52);
								t207[j] = t209;
							}
							t204 = core::mem::transmute::<[u32; 8], R<1>>(t207);
						} else {
							t204 = i5fdf03a2f2800d07(l, lid0, t168, x15, x22, x23, t203, x52);
						}
						let t210: R<1>;
						let t211 = bits(&t168);
						if t211.count_ones() <= 2 {
							let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
							let mut t213 = [0u32; 8];
							let mut t214 = t211;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t212[j], x52);
								t213[j] = t215;
							}
							t210 = core::mem::transmute::<[u32; 8], R<1>>(t213);
						} else {
							t210 = i5fdf03a2f2800d07(l, lid0, t168, x15, x22, x23, x50, x52);
						}
						let t216: R<1> = R([vsubq_u32(t204[0], t210[0])]);
						let t217 = splat(32u32);
						let t218: R<1> = R([vaddq_u32(x49[0], t217[0])]);
						let t219 = splat(4u32.wrapping_mul(x52));
						let t220: R<1> = R([vaddq_u32(t218[0], t219[0])]);
						let t221 = words1(t220);
						stj_u32(t168, t216, |j| (x16 as *mut u8).add(t221[j] as usize * 1));
						let t222 = x52;
						x52 = x52.wrapping_add(1u32);
					}
					let t223 = words1(x49);
					stj_u32(t168, x39, |j| (x16 as *mut u8).add(t223[j] as usize * 1));
					let t224: R<1> = R([vandq_u32(t168[0], x42[0])]);
					if any(&t224) {
						ie8f8128b357cb2d3(l, lid0, t224, x16, x49);
					}
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x37 = x37.wrapping_add(x10);
		}
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t225 = iota(x9);
			let t226: R<1> = R([vceqq_u32(t225[0], t42[0])]);
			let t227: R<1> = R([vandq_u32(live[0], t226[0])]);
			{
				if any(&t227) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
				if ((x25) > (x30)) {
					if any(&t227) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t228 = iota(x9);
		let t229 = Z1;
		let t230: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t231: R<1> = R([vandq_u32(live[0], t230[0])]);
		if any(&t231) {
			x18 = 0u32;
			let mut t232 = t231;
			loop {
				let t233: R<1>;
				let t234 = bits(&t232);
				let mut t235 = [0u32; 8];
				let mut t236 = t234;
				while t236 != 0 {
					let j = t236.trailing_zeros() as usize;
					t236 &= t236 - 1;
					let t237 = i2f8ba3661375c634(l, lid0, x17);
					t235[j] = t237;
				}
				t233 = core::mem::transmute::<[u32; 8], R<1>>(t235);
				let t238 = splat(x18);
				let t239: R<1> = R([vcltq_u32(t238[0], t233[0])]);
				t232 = R([vandq_u32(t232[0], t239[0])]);
				if !any(&t232) { break; }
				let mut t240 = Z1;
				let t241: R<2>;
				let t242 = bits(&t232);
				let mut t243 = [0u32; 16];
				let mut t244 = t242;
				while t244 != 0 {
					let j = t244.trailing_zeros() as usize;
					t244 &= t244 - 1;
					let t245 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t246: u64 = t245 as u64;
					t243[j] = t246 as u32;
					t243[8 + j] = (t246 >> 32) as u32;
				}
				t241 = core::mem::transmute::<[u32; 16], R<2>>(t243);
				let t247: R<1> = R([t241[0]]);
				let t248: R<1>;
				let t249 = bits(&t232);
				let t250 = core::mem::transmute::<R<1>, [u32; 8]>(t247);
				let mut t251 = [0u32; 8];
				let mut t252 = t249;
				while t252 != 0 {
					let j = t252.trailing_zeros() as usize;
					t252 &= t252 - 1;
					let t253 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x16, t250[j]);
					t251[j] = t253;
				}
				t248 = core::mem::transmute::<[u32; 8], R<1>>(t251);
				x19 = t248;
				let t254 = splat(4294967295u32);
				let t255: R<1> = R([vceqq_u32(x19[0], t254[0])]);
				let t256: R<1> = R([vandq_u32(t232[0], t255[0])]);
				if any(&t256) {
					t240 = R([vorrq_u32(t240[0], t256[0])]);
				}
				let t257: R<1> = R([vbicq_u32(vandq_u32(t232[0], live[0]), t240[0])]);
				if any(&t257) {
					let t258 = words1(x19);
					stj_u32(t257, t254, |j| (x16 as *mut u8).add(t258[j] as usize * 1));
					let t259 = splat(8u32);
					let t260: R<1> = R([vaddq_u32(x19[0], t259[0])]);
					let t261 = splat((x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t262 = words1(t260);
					stj_u32(t257, t261, |j| (x16 as *mut u8).add(t262[j] as usize * 1));
					let t263 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let t264 = bits(&t257);
					if t264 != 0 { let j = 31 - t264.leading_zeros() as usize; (x16.wrapping_add(376usize) as *mut u64).write_unaligned((t263[j] as usize).wrapping_mul(1) as u64); }
				}
				let t265: R<1> = R([vandq_u32(t232[0], live[0])]);
				let t266 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x20 = 0u32;
		't267: loop {
			if !(x20 < 8u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t268 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, live, x21);
		x23 = i6874341529fc457a(l, lid0, live, x15, x22);
		x24 = 64u32;
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t269 = iota(x27);
			let t270 = splat(x22);
			let t271: R<1> = R([vcltq_u32(t269[0], t270[0])]);
			let t272: R<1> = R([vandq_u32(live[0], t271[0])]);
			let mut t273: R<1> = t271;
			if any(&t272) {
				let t274: R<2>;
				let t275 = bits(&t272);
				if t275.count_ones() <= 2 {
					let mut t276 = [0u32; 16];
					let mut t277 = t275;
					while t277 != 0 {
						let j = t277.trailing_zeros() as usize;
						t277 &= t277 - 1;
						let t278 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t279: u64 = t278 as u64;
						t276[j] = t279 as u32;
						t276[8 + j] = (t279 >> 32) as u32;
					}
					t274 = core::mem::transmute::<[u32; 16], R<2>>(t276);
				} else {
					t274 = iad27f547e8f12d89(l, lid0, t272, x21, t269);
				}
				let t280: R<1> = R([t274[0]]);
				let t281: R<1>;
				let t282 = bits(&t272);
				if t282.count_ones() <= 2 {
					let t283 = core::mem::transmute::<R<1>, [u32; 8]>(t280);
					let mut t284 = [0u32; 8];
					let mut t285 = t282;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t283[j]);
						t284[j] = t286;
					}
					t281 = core::mem::transmute::<[u32; 8], R<1>>(t284);
				} else {
					t281 = i6a103a4328dcae84(l, lid0, t272, x16, t280);
				}
				let t287 = splat(4294967295u32);
				let t288: R<1> = R([vceqq_u32(t281[0], t287[0])]);
				t273 = R([vbslq_u32(t272[0], t288[0], t273[0])]);
			}
			x28 = t273;
			let mut t289 = Z1;
			let t290: R<1> = R([vandq_u32(live[0], x28[0])]);
			let t291: R<1> = R([vbicq_u32(live[0], x28[0])]);
			{
				let t292 = splat(1u32);
				t289 = R([vbslq_u32(t290[0], t292[0], t289[0])]);
			}
			{
				t289 = R([vbslq_u32(t291[0], t229[0], t289[0])]);
			}
			let t293 = i6223205258cc3a4b(l, lid0, live, t289, x9, x10, arg8);
			x25 = x25.wrapping_add(t293);
			x26 = x26.wrapping_add(x10);
		}
		let t294 = splat(x25);
		x25 = ia87517d7e8824567(l, lid0, live, t294, x9, arg8);
		x29 = t229;
		let t295: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t296: R<1> = R([vandq_u32(live[0], t295[0])]);
		{
			let t297: R<1>;
			let t298 = bits(&t296);
			let mut t299 = [0u32; 8];
			let mut t300 = t298;
			while t300 != 0 {
				let j = t300.trailing_zeros() as usize;
				t300 &= t300 - 1;
				let t301 = if4a789fdf7d52a3e(l, lid0, x16, x25);
				t299[j] = t301;
			}
			t297 = core::mem::transmute::<[u32; 8], R<1>>(t299);
			x29 = R([vbslq_u32(t296[0], t297[0], x29[0])]);
		}
		x30 = ia87517d7e8824567(l, lid0, live, x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, live, x16, x25);
		let t302 = icdebbcf750390b4c(l, lid0, live, x16);
		let t303: u32;
		if ((x31) != (t302)) {
			t303 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t303 = 0u32;
		}
		x32 = t303;
		let t304: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = ia847df80af381a4b(l, lid0, live, arg5, 12u32, t304);
		let t305: u32;
		if x33 {
			t305 = 1u32;
		} else {
			t305 = 0u32;
		}
		let t306 = splat(t305);
		let t307 = i6bb0a54df7032608(l, lid0, live, t306, x9, x10, arg8);
		let t308 = splat(t307);
		let t309 = ia87517d7e8824567(l, lid0, live, t308, x9, arg8);
		if ((t309) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			id8bbda7a653c0f6c(l, lid0, live, x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t229;
		x36 = t229;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t229;
			let t310 = splat(4294967295u32);
			x40 = t310;
			x41 = t229;
			let t311 = iota(x38);
			let t312 = splat(x22);
			let t313: R<1> = R([vcltq_u32(t311[0], t312[0])]);
			let t314: R<1> = R([vandq_u32(live[0], t313[0])]);
			if any(&t314) {
				let t315: R<2>;
				let t316 = bits(&t314);
				if t316.count_ones() <= 2 {
					let mut t317 = [0u32; 16];
					let mut t318 = t316;
					while t318 != 0 {
						let j = t318.trailing_zeros() as usize;
						t318 &= t318 - 1;
						let t319 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t320: u64 = t319 as u64;
						t317[j] = t320 as u32;
						t317[8 + j] = (t320 >> 32) as u32;
					}
					t315 = core::mem::transmute::<[u32; 16], R<2>>(t317);
				} else {
					t315 = iad27f547e8f12d89(l, lid0, t314, x21, t311);
				}
				let t321: R<1> = R([t315[0]]);
				x39 = R([vbslq_u32(t314[0], t321[0], x39[0])]);
				let t322: R<1>;
				let t323 = bits(&t314);
				if t323.count_ones() <= 2 {
					let t324 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
					let mut t325 = [0u32; 8];
					let mut t326 = t323;
					while t326 != 0 {
						let j = t326.trailing_zeros() as usize;
						t326 &= t326 - 1;
						let t327 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t324[j]);
						t325[j] = t327;
					}
					t322 = core::mem::transmute::<[u32; 8], R<1>>(t325);
				} else {
					t322 = i6a103a4328dcae84(l, lid0, t314, x16, x39);
				}
				x40 = R([vbslq_u32(t314[0], t322[0], x40[0])]);
				let t328: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
					let t329 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t328 = R(core::array::from_fn(|r| vld1q_u32((t329 as *const u32).add(8 * r))));
				} else {
					let mut t330 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
						let t331 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t332 = (4u32 as usize) * 1;
						t330 = ldj_u32(|j| t331.add(j * t332) as *const u8);
					} else {
						let t333: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t334 = ix_on(t314, t333);
						t330 = ld_u32(x15 as *const u8, t334, 1);
					}
					t328 = t330;
				}
				x41 = R([vbslq_u32(t314[0], t328[0], x41[0])]);
			}
			let t335: R<1> = R([vceqq_u32(x40[0], t310[0])]);
			let t336 = splat(x22);
			let t337: R<1> = R([vcltq_u32(t311[0], t336[0])]);
			x42 = R([vandq_u32(t337[0], t335[0])]);
			let mut t338 = Z1;
			let t339: R<1> = R([vandq_u32(live[0], x42[0])]);
			let t340: R<1> = R([vbicq_u32(live[0], x42[0])]);
			{
				let t341 = splat(1u32);
				t338 = R([vbslq_u32(t339[0], t341[0], t338[0])]);
			}
			{
				t338 = R([vbslq_u32(t340[0], t229[0], t338[0])]);
			}
			let t342 = ib959f363e7329cc2(l, lid0, live, t338, x9, x10, arg8);
			let t343 = iota(0u32);
			let t344 = ix_on(live, t343);
			x43_0 = ld_u32((t342.as_ptr() as *const u8) as *const u8, t344, 8);
			let t345 = ix_on(live, t343);
			x43_4 = ld_u32((t342.as_ptr() as *const u8).wrapping_add(4) as *const u8, t345, 8);
			let t346 = ib959f363e7329cc2(l, lid0, live, x41, x9, x10, arg8);
			let t347 = ix_on(live, t343);
			x44_0 = ld_u32((t346.as_ptr() as *const u8) as *const u8, t347, 8);
			let t348 = ix_on(live, t343);
			x44_4 = ld_u32((t346.as_ptr() as *const u8).wrapping_add(4) as *const u8, t348, 8);
			let t349 = splat(x30);
			let t350: R<1> = R([vcltq_u32(x36[0], t349[0])]);
			let mut t351 = Z1;
			let t352: R<1> = R([vandq_u32(live[0], t350[0])]);
			let t353: R<1> = R([vbicq_u32(live[0], t350[0])]);
			{
				let t354 = splat(x30);
				let t355: R<1> = R([vsubq_u32(t354[0], x36[0])]);
				let t356: R<1> = R([vcltq_u32(t355[0], x43_4[0])]);
				let mut t357 = Z1;
				let t358: R<1> = R([vandq_u32(t352[0], t356[0])]);
				let t359: R<1> = R([vbicq_u32(t352[0], t356[0])]);
				{
					let t360 = splat(x30);
					let t361: R<1> = R([vsubq_u32(t360[0], x36[0])]);
					t357 = R([vbslq_u32(t358[0], t361[0], t357[0])]);
				}
				{
					t357 = R([vbslq_u32(t359[0], x43_4[0], t357[0])]);
				}
				t351 = R([vbslq_u32(t352[0], t357[0], t351[0])]);
			}
			{
				t351 = R([vbslq_u32(t353[0], t229[0], t351[0])]);
			}
			x45 = t351;
			let t362: R<1> = R([vceqq_u32(t228[0], t229[0])]);
			let t363: R<1> = R([vandq_u32(live[0], t362[0])]);
			{
				x46 = 0u32;
				let mut t364 = t363;
				loop {
					let t365 = splat(x46);
					let t366: R<1> = R([vcltq_u32(t365[0], x45[0])]);
					t364 = R([vandq_u32(t364[0], t366[0])]);
					if !any(&t364) { break; }
					x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t364) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
					if any(&t364) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t367: R<1> = R([vandq_u32(t364[0], live[0])]);
					let t368 = x46;
					x46 = x46.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t369 = splat(x22);
			let t370: R<1> = R([vcltq_u32(t311[0], t369[0])]);
			let t371: R<1> = R([vandq_u32(live[0], t370[0])]);
			if any(&t371) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t372: R<1> = R([vcneq_u32(x40[0], t310[0])]);
				let mut t373 = Z1;
				let t374: R<1> = R([vandq_u32(t371[0], t372[0])]);
				let t375: R<1> = R([vbicq_u32(t371[0], t372[0])]);
				{
					t373 = R([vbslq_u32(t374[0], x40[0], t373[0])]);
				}
				if any(&t375) {
					let t376 = splat(x30);
					let t377: R<1> = R([vcltq_u32(x48[0], t376[0])]);
					let mut t378 = Z1;
					let t379: R<1> = R([vandq_u32(t375[0], t377[0])]);
					let t380: R<1> = R([vbicq_u32(t375[0], t377[0])]);
					if any(&t379) {
						let t381 = splat(1u32);
						let t382: R<1> = R([vaddq_u32(t381[0], x43_0[0])]);
						let t383 = ix_on(t379, t382);
						let t384 = arg8_x7 as *const u32;
						let mut t385 = Z1;
						let t386 = words1(t383);
						t385 = ldj_u32(|j| t384.add(t386[j] as usize) as *const u8);
						t378 = R([vbslq_u32(t379[0], t385[0], t378[0])]);
					}
					{
						let t387 = splat(x30);
						let t388: R<1> = R([vsubq_u32(x48[0], t387[0])]);
						let t389 = splat(x24);
						let t390: R<1> = R([vmulq_u32(t388[0], t389[0])]);
						let t391 = splat(x34);
						let t392: R<1> = R([vaddq_u32(t391[0], t390[0])]);
						t378 = R([vbslq_u32(t380[0], t392[0], t378[0])]);
					}
					t373 = R([vbslq_u32(t375[0], t378[0], t373[0])]);
				}
				x49 = t373;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t393 = splat(4u32);
				let t394: R<1> = R([vaddq_u32(x49[0], t393[0])]);
				let t395 = words1(t394);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t395[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t396 = splat(0u16 as u32);
					let t397 = words1(x49);
					stj_u16(t371, t396, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t397[j] as usize * 1));
					let t398 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t399 = splat(24u32);
				let t400: R<1> = R([vaddq_u32(x49[0], t399[0])]);
				let t401 = splat(8u32);
				let t402 = words1(t400);
				stj_u32(t371, t401, |j| (x16 as *mut u8).add(t402[j] as usize * 1));
				let t403 = splat(28u32);
				let t404: R<1> = R([vaddq_u32(x49[0], t403[0])]);
				let t405 = words1(t404);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t405[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 8u32) { break; }
					let t406: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t407: R<1>;
					let t408 = bits(&t371);
					if t408.count_ones() <= 2 {
						let t409 = core::mem::transmute::<R<1>, [u32; 8]>(t406);
						let mut t410 = [0u32; 8];
						let mut t411 = t408;
						while t411 != 0 {
							let j = t411.trailing_zeros() as usize;
							t411 &= t411 - 1;
							let t412 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t409[j], x52);
							t410[j] = t412;
						}
						t407 = core::mem::transmute::<[u32; 8], R<1>>(t410);
					} else {
						t407 = i5fdf03a2f2800d07(l, lid0, t371, x15, x22, x23, t406, x52);
					}
					let t413: R<1>;
					let t414 = bits(&t371);
					if t414.count_ones() <= 2 {
						let t415 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
						let mut t416 = [0u32; 8];
						let mut t417 = t414;
						while t417 != 0 {
							let j = t417.trailing_zeros() as usize;
							t417 &= t417 - 1;
							let t418 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t415[j], x52);
							t416[j] = t418;
						}
						t413 = core::mem::transmute::<[u32; 8], R<1>>(t416);
					} else {
						t413 = i5fdf03a2f2800d07(l, lid0, t371, x15, x22, x23, x50, x52);
					}
					let t419: R<1> = R([vsubq_u32(t407[0], t413[0])]);
					let t420 = splat(32u32);
					let t421: R<1> = R([vaddq_u32(x49[0], t420[0])]);
					let t422 = splat(4u32.wrapping_mul(x52));
					let t423: R<1> = R([vaddq_u32(t421[0], t422[0])]);
					let t424 = words1(t423);
					stj_u32(t371, t419, |j| (x16 as *mut u8).add(t424[j] as usize * 1));
					let t425 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t426 = words1(x49);
				stj_u32(t371, x39, |j| (x16 as *mut u8).add(t426[j] as usize * 1));
				let t427: R<1> = R([vandq_u32(t371[0], x42[0])]);
				if any(&t427) {
					ie8f8128b357cb2d3(l, lid0, t427, x16, x49);
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x37 = x37.wrapping_add(x10);
		}
		let t428: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t429: R<1> = R([vandq_u32(live[0], t428[0])]);
		{
			if any(&t429) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
			if ((x25) > (x30)) {
				if any(&t429) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `wv_own_set_chain`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86dfb1cfb598a9c2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 88);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 88);
	let t7 = Z1;
	let t8 = i5eb6b67aede8ef98(l, lid0, live, t4, t6, t7);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 88);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 88);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 88);
	let t17 = i8b008846a4031683(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t14 + cat_w(t20, Z1);
	let t22 = lda_u32(t21, live);
	x2 = if5c1a8d9aa4812fb(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 88);
	let t25 = ie3f59bb709e17b41(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27: R<1> = R([vcneq_u32(t25[0], t26[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t27[0])]);
	let mut t29: R<1> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t30, 88);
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
		let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 88);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t43, 88);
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
			let t65 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t64, 88);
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
					let t72: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t73 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t70);
			} else {
				t66 = ie2eafda16d6e3230(l, lid0, t63, t65, x0b.wrapping_add(40u64 as usize), x0i, x3);
			}
			t61 = R([vbslq_u32(t63[0], t66[0], t61[0])]);
		}
		x4 = t61;
		let t74: R<1> = R([vcneq_u32(x4[0], t59[0])]);
		let t75: R<1> = R([vandq_u32(live[0], t74[0])]);
		let mut t76: R<1> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t77, 88);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(28u64 as usize) as *const u8, t79, 88);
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

/// `px_hash_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86ffbeee3bdf5b02(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1: R<1> = R([vorrq_u32(x2[0], t0[0])]);
	let t2 = splat(2654435769u32);
	x4 = R([veorq_u32(t2[0], t1[0])]);
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t3: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((x5 & 31) as i32)))]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vcneq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<2>;
			let t10 = bits(&t8);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x5);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t9 = core::mem::transmute::<[u32; 16], R<2>>(t13);
			} else {
				let t17 = splat(x5);
				t9 = ida10d64194e4ab8c(l, lid0, t8, x0, x1, t17);
			}
			let t18: R<1>;
			let t19 = bits(&t8);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
					t22[j] = t24;
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t18 = i6a7b18f3f38f0fb7(l, lid0, t8, x4, t9);
			}
			x4 = R([vbslq_u32(t8[0], t18[0], x4[0])]);
		}
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t26: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x4[0], t26[0])]);
	return res;
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87318ad3e22927be(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8753a0b7122ba302(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 112);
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
		let t16 = i30174e15e87c1303(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 112);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 112);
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

/// `ow_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i876ecb3c03ba5434(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2611923443488327891u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 304);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i3ffa2bb7ab8ecc95(l, lid0, t0, x0b, x0i, x1, t7);
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t5);
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 0u32, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t9 = i9746db4fcee249a6(l, lid0, t0, t5, 0u32, x4, t8);
		}
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t9[r], x4[r])));
		let t18: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t19 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87962c87e222d5c7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 5200];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z1; 5];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i1a47a14b5a70c5b7(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z1;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = id58c46b49e6c4cec(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i9c961fb505c8f61e(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = R([vaddq_u32(x21[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		t21 = R([vandq_u32(t21[0], t24[0])]);
		if !any(&t21) { break; }
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t25 = id58c46b49e6c4cec(l, lid0, t21, x16, x22);
		}
		let t31 = i9c961fb505c8f61e(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32: R<1> = R([vaddq_u32(x21[0], t31[0])]);
		x21 = R([vbslq_u32(t21[0], t32[0], x21[0])]);
		let t33: R<1> = R([vandq_u32(t21[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = i5e3ec8b09dba24e5(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		if any(&t43) {
			let t46: R<2>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = core::mem::transmute::<[u32; 16], R<2>>(t48);
			} else {
				t46 = id58c46b49e6c4cec(l, lid0, t43, x16, x26);
			}
			let t52 = i9c961fb505c8f61e(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = R([vbslq_u32(t43[0], t52[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		x27 = t44;
		let t53 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		if any(&t55) {
			let t56: R<2>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
			} else {
				t56 = id58c46b49e6c4cec(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63: R<1> = R([vaddq_u32(t62[0], x24[0])]);
			let t64: R<1> = R([vaddq_u32(t63[0], x28_0[0])]);
			let t65 = i9c961fb505c8f61e(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `wv_xoutputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i879932c9647300b3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	x5 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4: R<1> = R([vceqq_u32(x5[0], t3[0])]);
	let t5 = splat(2u32);
	let t6: R<1> = R([vceqq_u32(x5[0], t5[0])]);
	let t7: R<1> = R([vorrq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = i77cac933764ff79d(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11: R<1> = R([vceqq_u32(x5[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		if any(&t12) {
			let t13 = if2a494feb83f457b(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t12[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t12[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t3[0], t14[0])]);
			}
			{
				let t17 = Z1;
				t14 = R([vbslq_u32(t16[0], t17[0], t14[0])]);
			}
			x6 = R([vbslq_u32(t12[0], t14[0], x6[0])]);
		}
		let t18: R<1> = R([vbicq_u32(live[0], t11[0])]);
		if any(&t18) {
			let t19 = splat(4u32);
			let t20: R<1> = R([vceqq_u32(x5[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, t0);
				let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 88);
				let t25: R<1>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
					let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = t31;
					}
					t25 = core::mem::transmute::<[u32; 8], R<1>>(t29);
				} else {
					t25 = i4e7f85ed6c92bde8(l, lid0, t21, t24, x2);
				}
				let t32: R<1> = R([vceqq_u32(t25[0], t19[0])]);
				t22 = R([vbslq_u32(t21[0], t32[0], t22[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], t22[0])]);
			if any(&t33) {
				let t34 = id70fc6fdb73af6bc(l, lid0, t33, x0b, x0i, x2, 0u32);
				let t35: R<1> = R([vmvnq_u32(t34[0])]);
				let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
				let mut t37: R<1> = t35;
				if any(&t36) {
					let t38 = id70fc6fdb73af6bc(l, lid0, t36, x0b, x0i, x2, 1u32);
					let t39: R<1> = R([vmvnq_u32(t38[0])]);
					t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
				}
				let mut t40 = Z1;
				let t41: R<1> = R([vandq_u32(t33[0], t37[0])]);
				let t42: R<1> = R([vbicq_u32(t33[0], t37[0])]);
				{
					t40 = R([vbslq_u32(t41[0], t3[0], t40[0])]);
				}
				{
					let t43 = Z1;
					t40 = R([vbslq_u32(t42[0], t43[0], t40[0])]);
				}
				x6 = R([vbslq_u32(t33[0], t40[0], x6[0])]);
			}
			let t44: R<1> = R([vbicq_u32(t18[0], t22[0])]);
			if any(&t44) {
				let t45 = splat(3u32);
				let t46: R<1> = R([vceqq_u32(x5[0], t45[0])]);
				let t47: R<1> = R([vceqq_u32(x5[0], t19[0])]);
				let t48: R<1> = R([vorrq_u32(t46[0], t47[0])]);
				let t49: R<1> = R([vandq_u32(t44[0], t48[0])]);
				if any(&t49) {
					let t50 = splat64(0u64);
					let t51 = Z1;
					let t52 = i77cac933764ff79d(l, lid0, t49, x0b, x0i, x2, 1i32 != 0, t50, t51);
					let t53: R<1> = R([vcgtq_u32(t52[0], t51[0])]);
					let t54 = ix_on(t49, t0);
					let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 88);
					let t56: R<1>;
					let t57 = bits(&t49);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
						let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t60 = [0u32; 8];
						let mut t61 = t57;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
							t60[j] = if t62 { u32::MAX } else { 0 };
						}
						t56 = core::mem::transmute::<[u32; 8], R<1>>(t60);
					} else {
						t56 = i9b718872bf565273(l, lid0, t49, t55, x2);
					}
					let t63: R<1> = R([vshrq_n_u32::<31>(t53[0])]);
					let t64: R<1> = R([vshrq_n_u32::<31>(t56[0])]);
					let t65: R<1> = R([vcneq_u32(t63[0], t64[0])]);
					let mut t66 = Z1;
					let t67: R<1> = R([vandq_u32(t49[0], t65[0])]);
					let t68: R<1> = R([vbicq_u32(t49[0], t65[0])]);
					{
						t66 = R([vbslq_u32(t67[0], t3[0], t66[0])]);
					}
					{
						t66 = R([vbslq_u32(t68[0], t51[0], t66[0])]);
					}
					x6 = R([vbslq_u32(t49[0], t66[0], x6[0])]);
				}
				let t69: R<1> = R([vbicq_u32(t44[0], t48[0])]);
				if any(&t69) {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t70, 88);
					let t72: R<1>;
					let t73 = bits(&t69);
					if t73.count_ones() <= 2 {
						let t74 = core::mem::transmute::<R<2>, [u32; 16]>(t71);
						let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t76 = [0u32; 8];
						let mut t77 = t73;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j]);
							t76[j] = t78;
						}
						t72 = core::mem::transmute::<[u32; 8], R<1>>(t76);
					} else {
						t72 = i1501218a68f73c85(l, lid0, t69, t71, x2);
					}
					let t79: R<1>;
					let t80 = bits(&t69);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], 0u32);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = Z1;
						t79 = i76407ef7fb0397e1(l, lid0, t69, x2, t85);
					}
					let t86 = iad0c2c044dc34e3e(l, lid0, t69, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t69);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t89[j], 1u32);
							t90[j] = t92;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
					} else {
						t87 = i76407ef7fb0397e1(l, lid0, t69, x2, t3);
					}
					let t93 = iad0c2c044dc34e3e(l, lid0, t69, x0b, x0i, t87);
					let t94: R<1>;
					let t95 = bits(&t69);
					if t95.count_ones() <= 2 {
						let t96 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
						let t97 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
						let mut t99 = [0u32; 8];
						let mut t100 = t95;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i8228aa2bb06dde08(l, lid0, splat(u32::MAX), t96[j], ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = if t101 { u32::MAX } else { 0 };
						}
						t94 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						t94 = i567d57b89b0971a2(l, lid0, t69, t72, t86, t93);
					}
					let mut t102 = Z1;
					let t103: R<1> = R([vandq_u32(t69[0], t94[0])]);
					let t104: R<1> = R([vbicq_u32(t69[0], t94[0])]);
					{
						t102 = R([vbslq_u32(t103[0], t3[0], t102[0])]);
					}
					{
						let t105 = Z1;
						t102 = R([vbslq_u32(t104[0], t105[0], t102[0])]);
					}
					x6 = R([vbslq_u32(t69[0], t102[0], x6[0])]);
				}
			}
		}
		let t106: R<1> = R([vceqq_u32(x6[0], t3[0])]);
		let t107 = ne64(x3, splat64(0u64));
		let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t110, 88);
			let t112 = ix_on(t109, t0);
			let t113 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t112, 88);
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(t111);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(t113);
				let t117 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t120 = splat(1i32 as u32);
				let t121 = splat(4294967295u32);
				let t122 = Z1;
				i69f38b0511cbefe1(l, lid0, t109, t111, t113, x3, x4, t120, t121, t122);
			}
		}
		res = R([vbslq_u32(live[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `packed_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87ee83fcd475e0d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iba4b1aab4d86ce52(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			t7 = if9fc53d59e91c29f(l, lid0, t6, x3, x1);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t18 = [0u32; 16];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ic9c37b461257cb30(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, 0u32);
				let t21: u64 = t20 as usize as u64;
				t18[j] = t21 as u32;
				t18[8 + j] = (t21 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t18);
		} else {
			t15 = i3fc027e268e943d9(l, lid0, live, x0, t4);
		}
		let t22: R<2>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t26 = [0u32; 16];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = iba4b1aab4d86ce52(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t26);
		} else {
			t22 = if9fc53d59e91c29f(l, lid0, live, t15, x1);
		}
		x4 = t22;
		let t30 = x3 + splat64(8u64);
		let t31: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
		let t32: R<2>;
		let t33 = bits(&live);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t30);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t36 = [0u32; 16];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as u64 as usize as *const u8, t35[j]);
				let t39: u64 = t38 as u64;
				t36[j] = t39 as u32;
				t36[8 + j] = (t39 >> 32) as u32;
			}
			t32 = core::mem::transmute::<[u32; 16], R<2>>(t36);
		} else {
			t32 = i2cab3e7538638aa3(l, lid0, live, t30, x1);
		}
		x5 = t32;
		let t40 = x3 + splat64(0u64);
		let t41: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
		x6 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t42: R<1> = R([vceqq_u32(x6[0], t4[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		{
			let t44 = x5 + x4;
			res = R(core::array::from_fn(|r| vbslq_u32(t43[0], t44[r], res[r])));
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		if any(&live) {
			let t45 = x3 + splat64(72u64);
			let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
			let t47: R<2>;
			let t48 = bits(&live);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t51 = [0u32; 16];
				let mut t52 = t48;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as u64 as usize as *const u8, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 16], R<2>>(t51);
			} else {
				t47 = i2cab3e7538638aa3(l, lid0, live, t45, x1);
			}
			let t55: R<1> = R([x6[0]]);
			let t56 = shlv64(splat64(1i64 as u64), t55);
			let t57 = t56 - splat64(1i64 as u64);
			let t58 = x4 & t57;
			x7 = t47 + t58;
			let t59: R<1> = R([x6[0]]);
			let t60 = sarv64(x4, t59);
			let t61 = x5 + t60;
			let t62: R<1> = R([x6[0]]);
			let t63 = shlv64(t61, t62);
			let t64 = t63 | x7;
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t64[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_index_for`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i882a268fddb8d7ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `merge_ranges_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88460706b0787623(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i25e5c6ff6b5b54ef(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i25e5c6ff6b5b54ef(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_first_field`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8858b01465edf2a2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_n_u32::<6>(x0[0])]);
	let t1: R<1> = R([vshrq_n_u32::<26>(x0[0])]);
	let t2 = cat_w(t0, t1);
	let (mut t3xl, mut t3xh, mut t3yl, mut t3yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t3xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t3xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t3yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t3yh.as_mut_ptr().add(0), Z);
	for j in 0..8 { let q = (((t3xh[j] as u64) << 32 | t3xl[j] as u64) as u64).checked_div(((t3yh[j] as u64) << 32 | t3yl[j] as u64) as u64).unwrap_or(0) as u64; t3xl[j] = q as u32; t3xh[j] = (q >> 32) as u32; }
	let t4: R<1> = R([vld1q_u32(t3xl.as_ptr().add(0))]);
	let t5: R<1> = R([vld1q_u32(t3xh.as_ptr().add(0))]);
	let t6 = cat_w(t4, t5);
	res = R([t6[0]]);
	return res;
}

/// `ic_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i889334a4d0167dda(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) == (0u32)) {
		t0 = 0u64;
	} else {
		let t1: u64;
		if ((x0) >= (64u32)) {
			t1 = !0u64;
		} else {
			t1 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `fx_wants`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88ad238efce0cfa7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 88);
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
		let t8 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t7, 88);
		let t9 = splat(1u32);
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12: R<1> = R([vmvnq_u32(x2[0])]);
			let t13 = ix_on(t11, t0);
			let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 88);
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
			let t21 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t20, 88);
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

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88e5986025fa4661(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i232915115eac4db6(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = splat(x3);
		return res;
	}
	let t2: R<2>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 16];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = ibda2be0d5585d43e(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[8 + j] = (t7 >> 32) as u32;
	}
	t2 = core::mem::transmute::<[u32; 16], R<2>>(t4);
	x5 = R([t2[0]]);
	let t8 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 80u32);
	let t9 = splat(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8)));
	res = R([vaddq_u32(t9[0], x5[0])]);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88ea015cc7f8dcef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i7695187dc5b9870f(l, lid0, live, x0, x1, x2);
	let t1 = i79569cdd1e46beb2(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}


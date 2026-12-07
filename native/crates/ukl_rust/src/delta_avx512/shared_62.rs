//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_range`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifca2dc2c3cac0248(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: &mut R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x15, mut x16, mut x17] = [Z1; 8];
	let [mut x10, mut x13, mut x14] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i5d01ec740d5a7dd7(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	let t6 = i668cb44a6207ca8f(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, t5);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9 = i13dc443142e610f5(l, lid0, t7, x0, x1b, x1i, x2, x3);
		let t10 = splat(1u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		t8 = R([vbslq_u32(t7[0], t11[0], t8[0])]);
	}
	x8 = t8;
	let t12 = i7629b7156a1d3787(l, lid0, live, x0, x1b, x1i, x2);
	let t13: R<1> = R([vmvnq_u32(t12[0])]);
	let t14: R<1> = R([vorrq_u32(t13[0], x8[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t14[0])]);
	let mut t16: R<1> = t14;
	if any(&t15) {
		let t17 = i242eae7c12f09d44(l, lid0, t15, x0, x1b, x1i, x2, x3, &mut x5);
		let t18: R<1>;
		let t19 = bits(&t15);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = idcf82539536700f9(l, lid0, splat(u32::MAX), t20[j]);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			t18 = i2b891e2335a1efd6(l, lid0, t15, t17);
		}
		let t24 = splat(2u32);
		let t25: R<1> = R([vcgtq_u32(t18[0], t24[0])]);
		t16 = R([vbslq_u32(t15[0], t25[0], t16[0])]);
	}
	let t26: R<1> = R([vandq_u32(live[0], t16[0])]);
	{
		let t27 = splat(4294967295u32);
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		let t28 = ic0b682b7e762626e(l, lid0, live, x0, x1b, x1i, x2, &mut x6, &mut x7);
		let t29 = splat(4294967295u32);
		let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vceqq_u32(x7[0], t29[0])]);
		let t32: R<1> = R([vceqq_u32(x6[0], t29[0])]);
		let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vorrq_u32(t30[0], t33[0])]);
		let t35: R<1> = R([vbicq_u32(live[0], t34[0])]);
		let mut t36: R<1> = t34;
		if any(&t35) {
			let t37 = icc2ef5d57ff5e57b(l, lid0, t35, x0, x1b, x1i, x2);
			t36 = R([vbslq_u32(t35[0], t37[0], t36[0])]);
		}
		let t38: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			res = R([vbslq_u32(t38[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t38[0])]);
		}
		if any(&live) {
			x9 = 0u32;
			let mut t39 = live;
			loop {
				let t40 = ix_on(t39, t0);
				let t41 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t40, 128);
				let t42 = splat(x9);
				let t43: R<1> = R([vcltq_u32(t42[0], t41[0])]);
				t39 = R([vandq_u32(t39[0], t43[0])]);
				if !any(&t39) { break; }
				let mut t44 = Z1;
				let t45 = shr64(x3, (x9 as u64) as u32);
				let t46 = splat(1u32);
				let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
				let t48 = ne64(cat_w(t47, Z1), splat64(0u64));
				let t49: R<1> = R([vbicq_u32(t39[0], t48[0])]);
				let mut t50: R<1> = t48;
				if any(&t49) {
					let t51 = splat(x9);
					let t52 = i52b73b418fb389d9(l, lid0, t49, x0, x1b, x1i, t51);
					let t53 = ix_on(t49, t0);
					let t54 = ld_u64(x1b as *const u8, t53, 128);
					let t55: R<2>;
					let t56 = bits(&t49);
					if t56.count_ones() <= 2 {
						let t57 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
						let mut t58 = [0u32; 32];
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, 26u32);
							let t61: u64 = t60 as u64;
							t58[j] = t61 as u32;
							t58[16 + j] = (t61 >> 32) as u32;
						}
						t55 = core::mem::transmute::<[u32; 32], R<2>>(t58);
					} else {
						t55 = i3101405974d17494(l, lid0, t49, t54, 26u32);
					}
					let t62 = ne64(t52, t55);
					t50 = R([vbslq_u32(t49[0], t62[0], t50[0])]);
				}
				let t63: R<1> = R([vbicq_u32(t39[0], t50[0])]);
				let mut t64: R<1> = t50;
				if any(&t63) {
					let t65 = splat(x9);
					let t66 = ibf7738fa750feed7(l, lid0, t63, x0, x1b, x1i, t65);
					let t67 = splat(2u32);
					let t68: R<1> = R([vcneq_u32(t66[0], t67[0])]);
					t64 = R([vbslq_u32(t63[0], t68[0], t64[0])]);
				}
				let t69: R<1> = R([vandq_u32(t39[0], t64[0])]);
				if any(&t69) {
					t44 = R([vorrq_u32(t44[0], t69[0])]);
				}
				let t70: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t44[0])]);
				if any(&t70) {
					let t71 = splat(x9);
					x10 = i634911e0ca4f6207(l, lid0, t70, x0, x1b, x1i, t71);
					x11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x12 = 2u32;
					loop {
						if !(x12 < 6u32) { break; }
						let t72: R<1> = R([vbicq_u32(t70[0], x11[0])]);
						let mut t73: R<1> = x11;
						if any(&t72) {
							let t74 = ix_on(t72, t0);
							let t75 = ld_u64(x1b as *const u8, t74, 128);
							let t76: R<2>;
							let t77 = bits(&t72);
							if t77.count_ones() <= 2 {
								let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t75);
								let mut t79 = [0u32; 32];
								let mut t80 = t77;
								while t80 != 0 {
									let j = t80.trailing_zeros() as usize;
									t80 &= t80 - 1;
									let t81 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as usize as *const u8, 7u32.wrapping_add(x12));
									let t82: u64 = t81 as u64;
									t79[j] = t82 as u32;
									t79[16 + j] = (t82 >> 32) as u32;
								}
								t76 = core::mem::transmute::<[u32; 32], R<2>>(t79);
							} else {
								t76 = i3101405974d17494(l, lid0, t72, t75, 7u32.wrapping_add(x12));
							}
							let t83 = ne64(t76, splat64(0i64 as u64));
							let t84: R<1> = R([vandq_u32(t72[0], t83[0])]);
							let mut t85: R<1> = t83;
							if any(&t84) {
								let t86 = ix_on(t84, t0);
								let t87 = ld_u64(x1b as *const u8, t86, 128);
								let t88: R<2>;
								let t89 = bits(&t84);
								if t89.count_ones() <= 2 {
									let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t87);
									let mut t91 = [0u32; 32];
									let mut t92 = t89;
									while t92 != 0 {
										let j = t92.trailing_zeros() as usize;
										t92 &= t92 - 1;
										let t93 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t90[16 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, 7u32.wrapping_add(x12));
										let t94: u64 = t93 as u64;
										t91[j] = t94 as u32;
										t91[16 + j] = (t94 >> 32) as u32;
									}
									t88 = core::mem::transmute::<[u32; 32], R<2>>(t91);
								} else {
									t88 = i3101405974d17494(l, lid0, t84, t87, 7u32.wrapping_add(x12));
								}
								let t95 = eq64(t88, x10);
								t85 = R([vbslq_u32(t84[0], t95[0], t85[0])]);
							}
							t73 = R([vbslq_u32(t72[0], t85[0], t73[0])]);
						}
						x11 = t73;
						let t96 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t97: R<1> = R([vmvnq_u32(x11[0])]);
					let t98: R<1> = R([vandq_u32(t70[0], t97[0])]);
					if any(&t98) {
						t44 = R([vorrq_u32(t44[0], t98[0])]);
					}
					let t99: R<1> = R([vbicq_u32(vandq_u32(t70[0], live[0]), t44[0])]);
					if any(&t99) {
						let t100 = splat(x9);
						x15 = i442481a77e567b2f(l, lid0, t99, x0, x1b, x1i, t100, 0u32, &mut x13);
						let t101 = splat(x9);
						x16 = i442481a77e567b2f(l, lid0, t99, x0, x1b, x1i, t101, 1u32, &mut x14);
						let t102: R<1> = R([vceqq_u32(x15[0], t46[0])]);
						let t103: R<1> = R([vandq_u32(t99[0], t102[0])]);
						let mut t104: R<1> = t102;
						if any(&t103) {
							let t105 = id8cc71b71572eed3(l, lid0, t103, x0, x1b, x1i, x16, x14, x3);
							t104 = R([vbslq_u32(t103[0], t105[0], t104[0])]);
						}
						let mut t106 = Z1;
						let t107: R<1> = R([vandq_u32(t99[0], t104[0])]);
						let t108: R<1> = R([vbicq_u32(t99[0], t104[0])]);
						if any(&t107) {
							let t109 = i114a84954177682e(l, lid0, t107, x0, x1b, x1i, x2, x13, x3);
							t106 = R([vbslq_u32(t107[0], t109[0], t106[0])]);
						}
						{
							t106 = R([vbslq_u32(t108[0], t29[0], t106[0])]);
						}
						x17 = t106;
						let t110: R<1> = R([vceqq_u32(x17[0], t29[0])]);
						let t111: R<1> = R([vceqq_u32(x16[0], t46[0])]);
						let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
						let t113: R<1> = R([vandq_u32(t99[0], t112[0])]);
						let mut t114: R<1> = t112;
						if any(&t113) {
							let t115 = id8cc71b71572eed3(l, lid0, t113, x0, x1b, x1i, x15, x13, x3);
							t114 = R([vbslq_u32(t113[0], t115[0], t114[0])]);
						}
						let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
						if any(&t116) {
							let t117 = i114a84954177682e(l, lid0, t116, x0, x1b, x1i, x2, x14, x3);
							x17 = R([vbslq_u32(t116[0], t117[0], x17[0])]);
						}
						let t118: R<1> = R([vcneq_u32(x17[0], t29[0])]);
						let t119: R<1> = R([vandq_u32(t99[0], t118[0])]);
						if any(&t119) {
							(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t119[0], x17[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
							let t120 = splat(x9);
							res = R([vbslq_u32(t119[0], t120[0], res[0])]);
							live = R([vbicq_u32(live[0], t119[0])]);
						}
					}
				}
				let t121: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t122 = x9;
				x9 = x9.wrapping_add(1u32);
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], t29[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcc406ae282bdf4e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i08049516ad3b5730(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `k0_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcde96c37288530d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = i96e62f9ad7b0f2c5(l, lid0, live, x0, x1);
	let mut t0: bool = x2 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 9u32;
	}
	let t1: u32;
	if t0 {
		t1 = x2;
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `wv_wsettle`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd549face8baa26a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<1>, x10: R<1>, x11: R<1>, x12b: *const u8, x12i: u32, x13: u32, x14: u32, x15: u32) -> R<1> {
	let [mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x25] = [Z1; 7];
	let [mut x19, mut x23, mut x24] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x16 = ie64d4a454a9e2c78(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x9, x10, x11, x14, x15);
	let t0 = iota(x12i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x12b.wrapping_add(4u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x12b.wrapping_add(16u64 as usize) as *const u8, t3, 24);
	x17 = i874ccd60ecb666d6(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x9, x10, t2, t4, x14, x15);
	let t5 = ix_on(live, t0);
	x18 = ld_u32(x12b.wrapping_add(4u64 as usize) as *const u8, t5, 24);
	x19 = ia7b7e07fa7574b94(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x9, x10, x18);
	let t6 = ibd061457d81b382a(l, lid0, live, x7, x16);
	let t7 = splat(1u32);
	let t8: R<1> = R([vaddq_u32(x18[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = splat(8u32);
	let t11: R<1> = R([vmulq_u32(t10[0], t9[0])]);
	let t12: R<1> = R([vaddq_u32(t6[0], t11[0])]);
	let t13 = cat_w(lo(x17), Z1);
	let t14 = words1(t12);
	stj_u64(live, t13, |j| (x7 as *mut u8).add(t14[j] as usize * 1));
	let t15 = splat64(x6 as usize as u64);
	let t16 = splat(3u32);
	let t17 = i5eb6b67aede8ef98(l, lid0, live, t15, x9, t16);
	let t18 = splat(1879048190u32);
	let t19 = words1(t17);
	stj_u32(live, t18, |j| (x6 as *mut u8).add(t19[j] as usize * 1));
	let t20 = i2566268ce603d243(l, lid0, live, x7, x17);
	let t21: R<1> = R([vaddq_u32(x18[0], t7[0])]);
	let t22: R<1> = R([vmulq_u32(t10[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t20[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x7 as *const u8, t24, 1);
	let t26 = shr64(t25, 32u64 as u32);
	x20 = R([t26[0]]);
	let t27 = splat(4u32);
	let t28: R<1> = R([vmulq_u32(t27[0], x16[0])]);
	let t29: R<1> = R([vaddq_u32(t28[0], t7[0])]);
	let t30: R<1> = R([vmulq_u32(t27[0], t29[0])]);
	let t31 = splat(384u32);
	let t32: R<1> = R([vaddq_u32(t31[0], t30[0])]);
	let t33 = ix_on(live, t32);
	x21 = ld_u32(x7 as *const u8, t33, 1);
	let t34 = Z1;
	let t35: R<1> = R([vcgtq_u32(x20[0], t34[0])]);
	let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x13 != 5u32 { u32::MAX } else { 0 }), t35[0])]);
	let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
	let mut t38: R<1> = t36;
	if any(&t37) {
		let t39 = ix_on(t37, t0);
		let t40 = ld_u32(x12b as *const u8, t39, 24);
		let t41: R<1>;
		let t42 = bits(&t37);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
			let mut t44 = [0u32; 16];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x7, t43[j]);
				t44[j] = t46;
			}
			t41 = core::mem::transmute::<[u32; 16], R<1>>(t44);
		} else {
			t41 = i2566268ce603d243(l, lid0, t37, x7, x17);
		}
		let t47: R<1> = R([vaddq_u32(x18[0], t16[0])]);
		let t48: R<1> = R([vmulq_u32(t10[0], t47[0])]);
		let t49: R<1> = R([vaddq_u32(t41[0], t48[0])]);
		let t50 = ix_on(t37, t49);
		let t51 = ld_u64(x7 as *const u8, t50, 1);
		let t52: R<1>;
		let t53 = bits(&t37);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t40);
			let t55 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
			let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
			let mut t57 = [0u32; 16];
			let mut t58 = t53;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t54[j], ((t55[16 + j] as u64) << 32 | t55[j] as u64) as i64, ((t56[16 + j] as u64) << 32 | t56[j] as u64) as i64);
				t57[j] = if t59 { u32::MAX } else { 0 };
			}
			t52 = core::mem::transmute::<[u32; 16], R<1>>(t57);
		} else {
			t52 = ibc9696348bf0613f(l, lid0, t37, t40, t51, x19);
		}
		t38 = R([vbslq_u32(t37[0], t52[0], t38[0])]);
	}
	let t60: R<1> = R([vandq_u32(live[0], t38[0])]);
	if any(&t60) {
		let t61: R<1>;
		let t62 = bits(&t60);
		if t62.count_ones() <= 2 {
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
			let mut t64 = [0u32; 16];
			let mut t65 = t62;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t63[j], 2u32);
				t64[j] = t66;
			}
			t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
		} else {
			t61 = i3454b666cfa3062e(l, lid0, t60, x7, x17, 2u32);
		}
		let t67: R<1> = R([t61[0]]);
		let t68 = splat64(x7 as usize as u64) + cat_w(t67, Z1);
		let t69 = cat_w(lo(t68), hi(t68));
		let t70 = id4b06221d51aeabb(l, lid0, t60, t69, x21);
		let t71: R<1> = R([vmulq_u32(t27[0], x16[0])]);
		let t72 = splat(2u32);
		let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
		let t74: R<1> = R([vmulq_u32(t27[0], t73[0])]);
		let t75: R<1> = R([vaddq_u32(t31[0], t74[0])]);
		let t76 = words1(t75);
		stj_u32(t60, t34, |j| (x7 as *mut u8).add(t76[j] as usize * 1));
		let t77: R<1> = R([vmulq_u32(t27[0], x16[0])]);
		let t78: R<1> = R([vaddq_u32(t77[0], t7[0])]);
		let t79: R<1> = R([vmulq_u32(t27[0], t78[0])]);
		let t80: R<1> = R([vaddq_u32(t31[0], t79[0])]);
		let t81 = words1(t80);
		stj_u32(t60, t34, |j| (x7 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t60[0], t82[0], res[0])]);
		live = R([vbicq_u32(live[0], t60[0])]);
	}
	if any(&live) {
		let t83: R<1>;
		let t84 = bits(&live);
		if t84.count_ones() <= 2 {
			let mut t85 = [0u32; 16];
			let mut t86 = t84;
			while t86 != 0 {
				let j = t86.trailing_zeros() as usize;
				t86 &= t86 - 1;
				let t87 = ifdc3e647ce911520(l, lid0, splat(u32::MAX), x13);
				t85[j] = if t87 { u32::MAX } else { 0 };
			}
			t83 = core::mem::transmute::<[u32; 16], R<1>>(t85);
		} else {
			let t88 = ifdc3e647ce911520(l, lid0, live, x13);
			t83 = splat(if t88 { u32::MAX } else { 0 });
		}
		let t89 = splat(if x13 != 5u32 { u32::MAX } else { 0 });
		let t90: R<1> = R([vandq_u32(t83[0], t89[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vandq_u32(live[0], t90[0])]);
		let t93: R<1> = R([vbicq_u32(live[0], t90[0])]);
		if any(&t92) {
			let t94: R<1>;
			let t95 = bits(&t92);
			if t95.count_ones() <= 2 {
				let t96 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
				let mut t97 = [0u32; 16];
				let mut t98 = t95;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x7, t96[j]);
					t97[j] = t99;
				}
				t94 = core::mem::transmute::<[u32; 16], R<1>>(t97);
			} else {
				t94 = i2566268ce603d243(l, lid0, t92, x7, x17);
			}
			let t100 = ix_on(t92, t0);
			let t101 = ld_u32(x12b.wrapping_add(8u64 as usize) as *const u8, t100, 24);
			let t102: R<1>;
			let t103 = bits(&t92);
			if t103.count_ones() <= 2 {
				let t104 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let t105 = core::mem::transmute::<R<1>, [u32; 16]>(t94);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(t101);
				let t107 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
				let t108 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
				let mut t109 = [0u32; 16];
				let mut t110 = t103;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111 = ic7eabcbec12d9eb2(l, lid0, ((t104[16 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8, x7, t105[j], t106[j], t107[j], ((t108[16 + j] as u64) << 32 | t108[j] as u64) as i64);
					t109[j] = vgetq_lane_u32::<0>(t111[0]);
				}
				t102 = core::mem::transmute::<[u32; 16], R<1>>(t109);
			} else {
				t102 = i673b64811a02beb8(l, lid0, t92, x8, x7, t94, t101, x18, x19);
			}
			t91 = R([vbslq_u32(t92[0], t102[0], t91[0])]);
		}
		{
			let t112 = splat(4294967295u32);
			t91 = R([vbslq_u32(t93[0], t112[0], t91[0])]);
		}
		x22 = t91;
		let t113 = splat(4294967295u32);
		let t114: R<1> = R([vcneq_u32(x22[0], t113[0])]);
		let mut t115 = Z2;
		let t116: R<1> = R([vandq_u32(live[0], t114[0])]);
		let t117: R<1> = R([vbicq_u32(live[0], t114[0])]);
		if any(&t116) {
			let t118: R<1> = R([vaddq_u32(x22[0], t10[0])]);
			let t119: R<1>;
			let t120 = bits(&t116);
			if t120.count_ones() <= 2 {
				let t121 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
				let mut t122 = [0u32; 16];
				let mut t123 = t120;
				while t123 != 0 {
					let j = t123.trailing_zeros() as usize;
					t123 &= t123 - 1;
					let t124 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t121[16 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, 0u32);
					t122[j] = t124;
				}
				t119 = core::mem::transmute::<[u32; 16], R<1>>(t122);
			} else {
				t119 = i5f297755dbfa6683(l, lid0, t116, x8, 0u32);
			}
			let t125: R<1> = R([vaddq_u32(t119[0], t7[0])]);
			let t126: R<1> = R([vmulq_u32(t10[0], t125[0])]);
			let t127: R<1> = R([vaddq_u32(t118[0], t126[0])]);
			let t128: R<1> = R([t127[0]]);
			let t129 = x8 + cat_w(t128, Z1);
			let t130 = lda_u32(t129, t116);
			let t131 = cat_w(lo(t130), Z1);
			t115 = R(core::array::from_fn(|r| vbslq_u32(t116[0], t131[r], t115[r])));
		}
		{
			let t132 = splat64(0i64 as u64);
			t115 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t132[r], t115[r])));
		}
		x23 = t115;
		let t133 = sx64(x21);
		x24 = x23 + t133;
		let t134 = lt64s(x24, splat64(0i64 as u64));
		let t135: R<1> = R([vandq_u32(live[0], t134[0])]);
		{
			let t136 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t135[0], t136[0], res[0])]);
			live = R([vbicq_u32(live[0], t135[0])]);
		}
		if any(&live) {
			let t137: R<1> = R([x23[0]]);
			let t138: R<1> = R([vmulq_u32(t27[0], x16[0])]);
			let t139 = splat(2u32);
			let t140: R<1> = R([vaddq_u32(t138[0], t139[0])]);
			let t141: R<1> = R([vmulq_u32(t27[0], t140[0])]);
			let t142: R<1> = R([vaddq_u32(t31[0], t141[0])]);
			let t143 = words1(t142);
			stj_u32(live, t137, |j| (x7 as *mut u8).add(t143[j] as usize * 1));
			let t144: R<1> = R([vcneq_u32(x22[0], t113[0])]);
			let t145 = lt64s(splat64(0i64 as u64), x23);
			let t146: R<1> = R([vandq_u32(t144[0], t145[0])]);
			let t147: R<1> = R([vandq_u32(live[0], t146[0])]);
			{
				let t148: R<1> = R([x24[0]]);
				let t149: R<1> = R([vaddq_u32(x22[0], t10[0])]);
				let t150: R<1>;
				let t151 = bits(&t147);
				if t151.count_ones() <= 2 {
					let t152 = core::mem::transmute::<R<2>, [u32; 32]>(x8);
					let mut t153 = [0u32; 16];
					let mut t154 = t151;
					while t154 != 0 {
						let j = t154.trailing_zeros() as usize;
						t154 &= t154 - 1;
						let t155 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), ((t152[16 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, 0u32);
						t153[j] = t155;
					}
					t150 = core::mem::transmute::<[u32; 16], R<1>>(t153);
				} else {
					t150 = i5f297755dbfa6683(l, lid0, t147, x8, 0u32);
				}
				let t156: R<1> = R([vaddq_u32(t150[0], t7[0])]);
				let t157: R<1> = R([vmulq_u32(t10[0], t156[0])]);
				let t158: R<1> = R([vaddq_u32(t149[0], t157[0])]);
				let t159: R<1> = R([t158[0]]);
				let t160 = x8 + cat_w(t159, Z1);
				sta_u32(t160, t147, t148);
			}
			let t161 = eq64(x23, splat64(0i64 as u64));
			let t162 = lt64s(splat64(0i64 as u64), x24);
			let t163: R<1> = R([vandq_u32(t161[0], t162[0])]);
			let t164: R<1> = R([vandq_u32(live[0], t163[0])]);
			{
				let t165: R<1>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
					let mut t168 = [0u32; 16];
					let mut t169 = t166;
					while t169 != 0 {
						let j = t169.trailing_zeros() as usize;
						t169 &= t169 - 1;
						let t170 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t167[j], 1u32);
						t168[j] = t170;
					}
					t165 = core::mem::transmute::<[u32; 16], R<1>>(t168);
				} else {
					t165 = i3454b666cfa3062e(l, lid0, t164, x7, x17, 1u32);
				}
				let t171: R<1> = R([t165[0]]);
				let t172 = splat64(x7 as usize as u64) + cat_w(t171, Z1);
				let t173 = cat_w(lo(t172), hi(t172));
				let t174 = id4b06221d51aeabb(l, lid0, t164, t173, t7);
				let t175: R<1>;
				let t176 = bits(&t164);
				if t176.count_ones() <= 2 {
					let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
					let mut t178 = [0u32; 16];
					let mut t179 = t176;
					while t179 != 0 {
						let j = t179.trailing_zeros() as usize;
						t179 &= t179 - 1;
						let t180 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t177[j], 3u32);
						t178[j] = t180;
					}
					t175 = core::mem::transmute::<[u32; 16], R<1>>(t178);
				} else {
					t175 = i3454b666cfa3062e(l, lid0, t164, x7, x17, 3u32);
				}
				let t181: R<1> = R([vaddq_u32(x16[0], t7[0])]);
				let t182: R<1> = R([t175[0]]);
				let t183 = splat64(x7 as usize as u64) + cat_w(t182, Z1);
				let t184 = cat_w(lo(t183), hi(t183));
				x25 = i18748cbb1bc0f8a0(l, lid0, t164, t184, t181);
				let t185: R<1>;
				let t186 = bits(&t164);
				if t186.count_ones() <= 2 {
					let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t188 = [0u32; 16];
					let mut t189 = t186;
					while t189 != 0 {
						let j = t189.trailing_zeros() as usize;
						t189 &= t189 - 1;
						let t190 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x7, t187[j]);
						t188[j] = t190;
					}
					t185 = core::mem::transmute::<[u32; 16], R<1>>(t188);
				} else {
					t185 = ibd061457d81b382a(l, lid0, t164, x7, x16);
				}
				let t191: R<1> = R([vaddq_u32(x18[0], t7[0])]);
				let t192: R<1> = R([vaddq_u32(t191[0], t34[0])]);
				let t193: R<1> = R([vmulq_u32(t10[0], t192[0])]);
				let t194: R<1> = R([vaddq_u32(t185[0], t193[0])]);
				let t195 = cat_w(lo(x25), Z1);
				let t196 = words1(t194);
				stj_u64(t164, t195, |j| (x7 as *mut u8).add(t196[j] as usize * 1));
				let t197: R<1>;
				let t198 = bits(&t164);
				if t198.count_ones() <= 2 {
					let t199 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
					let mut t200 = [0u32; 16];
					let mut t201 = t198;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x7, t199[j]);
						t200[j] = t202;
					}
					t197 = core::mem::transmute::<[u32; 16], R<1>>(t200);
				} else {
					t197 = i2566268ce603d243(l, lid0, t164, x7, x17);
				}
				let t203 = splat(5u32);
				let t204: R<1> = R([vaddq_u32(x18[0], t203[0])]);
				let t205: R<1> = R([vmulq_u32(t10[0], t204[0])]);
				let t206: R<1> = R([t197[0]]);
				let t207 = splat64(x7 as usize as u64) + cat_w(t206, Z1);
				let t208 = cat_w(lo(t207), hi(t207));
				let t209: R<1> = R([t205[0]]);
				let t210 = t208 + cat_w(t209, Z1);
				let t211 = id4b06221d51aeabb(l, lid0, t164, t210, t7);
			}
			let t212: R<1> = R([vbicq_u32(live[0], t163[0])]);
			{
				let t213 = lt64s(splat64(0i64 as u64), x23);
				let t214 = eq64(x24, splat64(0i64 as u64));
				let t215: R<1> = R([vandq_u32(t213[0], t214[0])]);
				let t216: R<1> = R([vandq_u32(t212[0], t215[0])]);
				{
					let t217: R<1>;
					let t218 = bits(&t216);
					if t218.count_ones() <= 2 {
						let t219 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
						let mut t220 = [0u32; 16];
						let mut t221 = t218;
						while t221 != 0 {
							let j = t221.trailing_zeros() as usize;
							t221 &= t221 - 1;
							let t222 = i8785c2347cffe6bc(l, lid0, splat(u32::MAX), x7, t219[j], 1u32);
							t220[j] = t222;
						}
						t217 = core::mem::transmute::<[u32; 16], R<1>>(t220);
					} else {
						t217 = i3454b666cfa3062e(l, lid0, t216, x7, x17, 1u32);
					}
					let t223: R<1> = R([t217[0]]);
					let t224 = splat64(x7 as usize as u64) + cat_w(t223, Z1);
					let t225 = cat_w(lo(t224), hi(t224));
					let t226 = id4b06221d51aeabb(l, lid0, t216, t225, t113);
				}
			}
			let t227 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t227[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `drop_parts_drop_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd6cf426dc1fa304(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ic7b9d6ba740827b6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic7b9d6ba740827b6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `wv_keeps`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdc3e647ce911520(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 2u32;
	if !t0 {
		t0 = x0 == 5u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		t1 = x0 == 6u32;
	}
	res = t1;
	return res;
}

/// `wv_xdoc`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd1367f5d042573(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(40usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a7: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i2663fce0b9f50307(l, lid0, live, a0, a1, a2, a3, a4);
	let t1 = ia972730bb9d6a055(l, lid0, live, a1, a2);
	res = i7e0313c538600822(l, lid0, live, a5, t0.as_ptr(), t1, a6, a7, x1);
	return res;
}

/// `atoms_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd4ef724b8c941a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
	let t3 = splat(t0);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd5201f30056a9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = ic395575d6c67cf6b(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1> = R([x3[0]]);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
			let mut t7 = [0u32; 32];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ic395575d6c67cf6b(l, lid0, splat(u32::MAX), x0, x1, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
				t7[16 + j] = vgetq_lane_u32::<0>(t9[1]);
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			let t10 = splat64(x0 as usize as u64);
			let t11 = splat64(x1 as usize as u64);
			t4 = i1e4ab50ce1c36d56(l, lid0, t0, t10, t11, t3);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t4[r], x3[r])));
	}
	res = R([x3[0]]);
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifddab2a79b03268b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i01a92846da842bde(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = ib7e7a7b6872deaeb(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = i6f957aeb28b2d1c9(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_projects`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdddf35f4f4a4756(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = x3;
	x5 = 0u32;
	loop {
		if !(x5 < x2) { break; }
		x4 = x4.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x7 = 0u32;
	't1: loop {
		if !(x7 < x2) { break; }
		x8 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
		x9 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = 0u32;
		't2: loop {
			if !(x10 < x9) { break; }
			't3: {
				x11 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x10))));
				let mut t4: bool = (x0.wrapping_add((x11 as u64) as usize) as *const u32).read_unaligned() == 6u32;
				if t4 {
					let mut t5: bool = x8 == 1u32;
					if !t5 {
						t5 = x8 == 2u32;
					}
					t4 = t5;
				}
				if t4 {
					res = 1i32 != 0;
					return res;
				}
				let mut t6: bool = (x0.wrapping_add((x11 as u64) as usize) as *const u32).read_unaligned() != 1u32;
				if !t6 {
					t6 = x8 == 9u32;
				}
				if t6 {
					break 't3;
				}
				x12 = 0i32 != 0;
				x13 = 0u32;
				loop {
					let mut t7: bool = x13 < x6;
					if t7 {
						t7 = !x12;
					}
					if !t7 { break; }
					x14 = x4.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x13))));
					let mut t8: bool = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned() == 2u32;
					if t8 {
						t8 = (x0.wrapping_add((x14.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() == (x0.wrapping_add((x11.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
					}
					let mut t9: bool = t8;
					if t9 {
						t9 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == (x0.wrapping_add((x11.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					}
					x12 = t9;
					let t10 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				if !(x12) {
					res = 1i32 != 0;
					return res;
				}
			}
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x3 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x9))));
		let t12 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdf990ae77f4e02b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i026e828e67d22b49(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `wv_run_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife0538719efdb224(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z1; 4];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i20942d595ed866d1(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = Z1;
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x3 = t3;
		x4 = i6a9c1aa42c4f4799(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 144);
			let t10: R<2>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
				let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t14 = [0u32; 32];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t17 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[16 + j] = (t18 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
			} else {
				t10 = i60f36124f4439fa2(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 144);
			let t22: R<1> = R([x4[0]]);
			let t23 = t21 + cat_w(t22, Z1);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25: R<1> = R([vcneq_u32(x7[0], t3[0])]);
				t24 = R([vandq_u32(t24[0], t25[0])]);
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27: R<1> = R([vsubq_u32(x7[0], t26[0])]);
				let t28 = i633d70ceeeddc889(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29: R<1> = R([vandq_u32(t24[0], t28[0])]);
				{
					let t30 = x5;
					x5 = R([vsubq_u32(x5[0], t29[0])]);
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 144);
					let t34: R<1> = R([vsubq_u32(x7[0], t26[0])]);
					let t35 = splat(4u32);
					let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
					let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
					let t38: R<1> = R([t37[0]]);
					let t39 = t33 + cat_w(t38, Z1);
					x7 = lda_u32(t39, t31);
				}
			}
			res = R([vbslq_u32(live[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_xprobe`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife06c99d4510e239(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> [[u8; 208]; 16] {
	let mut x11 = [[0u8; 208]; 16];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10] = [Z1; 4];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 208]; 16] = [[0u8; 208]; 16];
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 144);
		let t6: R<1>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(t5);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t6 = i6b371e870e33c626(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14: R<1> = R([vcltq_u32(t13[0], t6[0])]);
		let t15 = splat(2u32);
		let t16: R<1> = R([vcltq_u32(x4[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
		t2 = R([vandq_u32(t2[0], t17[0])]);
		if !any(&t2) { break; }
		let mut t18 = Z1;
		let t19 = ix_on(t2, t3);
		let t20 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 144);
		let t21: R<1>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie84852a50376faf2(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], x9);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			let t28 = splat(x9);
			t21 = i7c5854f00846a4b7(l, lid0, t2, t20, x2, t28);
		}
		x10 = t21;
		let t29 = splat(4294967295u32);
		let t30: R<1> = R([vceqq_u32(x10[0], t29[0])]);
		let t31: R<1> = R([vbicq_u32(t2[0], t30[0])]);
		let mut t32: R<1> = t30;
		if any(&t31) {
			let t33: R<1>;
			let t34 = bits(&t31);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t36 = [0u32; 16];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i72d6b5eb232a9d4f(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t35[j], x9);
					t36[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				let t39 = splat(x9);
				t33 = i7d10cabd64bf9f34(l, lid0, t31, x0b, x0i, x1, t39);
			}
			let t40: R<1> = R([vmvnq_u32(t33[0])]);
			t32 = R([vbslq_u32(t31[0], t40[0], t32[0])]);
		}
		let t41: R<1> = R([vandq_u32(t2[0], t32[0])]);
		if any(&t41) {
			t18 = R([vorrq_u32(t18[0], t41[0])]);
		}
		let t42: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t18[0])]);
		if any(&t42) {
			let t43: R<1> = R([vceqq_u32(x4[0], t0[0])]);
			let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
			if any(&t44) {
				x5 = R([vbslq_u32(t44[0], x10[0], x5[0])]);
				let t45 = splat(x9);
				let t46 = ib0f7f0bf488ce7c2(l, lid0, t44, x0b, x0i, x1, t45);
				x7 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], x7[r])));
			}
			let t47: R<1> = R([vbicq_u32(t42[0], t43[0])]);
			if any(&t47) {
				x6 = R([vbslq_u32(t47[0], x10[0], x6[0])]);
				let t48 = splat(x9);
				let t49 = ib0f7f0bf488ce7c2(l, lid0, t47, x0b, x0i, x1, t48);
				x8 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t49[r], x8[r])));
			}
			let t50 = x4;
			x4 = R([vsubq_u32(x4[0], t42[0])]);
		}
		let t51: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t52 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t53 = iota(x0i);
	let t54 = ix_on(live, t53);
	let t55 = ld_u64(x0b as *const u8, t54, 144);
	let t56 = i808dbb2f1da53745(l, lid0, live, t55, x3);
	let t57 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t58 = iota(0u32);
	let t59 = words1(t58);
	stj_u32(live, x4, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t59[j] as usize * 208));
	let t60: R<1> = R([x6[0]]);
	let t61 = shl64(cat_w(t60, Z1), 4u64 as u32);
	let t62: R<1> = R([x5[0]]);
	let t63 = cat_w(t62, Z1) | t61;
	let t64 = words1(t58);
	stj_u64(live, t63, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t64[j] as usize * 208));
	let t65 = words1(t58);
	stj_u64(live, x7, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t65[j] as usize * 208));
	let t66 = words1(t58);
	stj_u64(live, x8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t66[j] as usize * 208));
	for j in 0..16 { { res[j] = (((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `cache_open_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife0dacc3a81615c8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ie8b9bdb68e9147d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8b9bdb68e9147d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife2bf14dc6f25c97(l: &Launch, lid0: u32, k: R<1>, mut x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	x0 = (x0 ^ x1).wrapping_mul(11400714819323198485u64);
	res = x0 ^ x0.wrapping_shr(29u64 as u32);
	return res;
}

/// `layer_serves`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife2e909c0022efcc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t4, 80);
	x3 = R([vcleq_u32(x2[0], t5[0])]);
	x4 = 0u32;
	let mut t6 = live;
	loop {
		let t7 = bits(&t6);
		if t7.count_ones() <= 2 {
			let mut t8 = t7;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut x1_j: u64 = (t9[16 + j] as u64) << 32 | t9[j] as u64;
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: bool = t11[j] != 0;
				let mut x4_j: u32 = x4;
				loop {
					let mut t12: bool = x4_j < x2_j;
					if t12 {
						t12 = x3_j;
					}
					if !t12 { break; }
					x3_j = ((((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)) as usize as u64) as u64).wrapping_add(24u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1_j.wrapping_shr((4u32.wrapping_mul(x4_j) as u64) as u32) as u32) & 15u32);
					let t13 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t14 = words1(x3);
				t14[j] = if x3_j { u32::MAX } else { 0 };
				x3 = regs1(t14);
			}
			break;
		}
		let t15 = splat(x4);
		let t16: R<1> = R([vcltq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vandq_u32(t16[0], x3[0])]);
		t6 = R([vandq_u32(t6[0], t17[0])]);
		if !any(&t6) { break; }
		let t18 = ix_on(t6, t3);
		let t19 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
		let t20 = t19 + splat64(x4 as u64);
		let t21 = lda_u8(t20, t6);
		let t22 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
		let t23: R<1> = R([t22[0]]);
		let t24 = splat(15u32);
		let t25: R<1> = R([vandq_u32(t23[0], t24[0])]);
		let t26: R<1> = R([vceqq_u32(t21[0], t25[0])]);
		x3 = R([vbslq_u32(t6[0], t26[0], x3[0])]);
		let t27: R<1> = R([vandq_u32(t6[0], live[0])]);
		let t28 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t29: R<1> = R([vandq_u32(live[0], x3[0])]);
	{
		let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t29[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], t29[0])]);
	}
	if any(&live) {
		let t31 = splat(1u32);
		let t32: R<1> = R([vceqq_u32(x2[0], t31[0])]);
		let t33 = ix_on(live, t3);
		let t34 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t33, 80);
		let t35 = ne64(t34, splat64(0u64));
		let t36: R<1> = R([vandq_u32(t32[0], t35[0])]);
		let t37 = ix_on(live, t3);
		let t38 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t37, 80);
		let t39 = splat(2u32);
		let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t36[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		let mut t43: R<1> = t41;
		if any(&t42) {
			let t44 = ix_on(t42, t3);
			let t45 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 80);
			let t46: R<1> = R([x1[0]]);
			let t47 = splat(15u32);
			let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
			let t49: R<2>;
			let t50 = bits(&t42);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
				let mut t53 = [0u32; 32];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j]);
					let t56: u64 = t55 as usize as u64;
					t53[j] = t56 as u32;
					t53[16 + j] = (t56 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 32], R<2>>(t53);
			} else {
				t49 = i227c51ba3514b5aa(l, lid0, t42, t45, t48);
			}
			let t57 = ne64(t49, splat64(0u64));
			t43 = R([vbslq_u32(t42[0], t57[0], t43[0])]);
		}
		let t58: R<1> = R([vandq_u32(live[0], t43[0])]);
		{
			let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t58[0], t59[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			x5 = 0u32;
			let t60: R<1>;
			let t61 = bits(&live);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 16];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t62[j] = t64;
				}
				t60 = core::mem::transmute::<[u32; 16], R<1>>(t62);
			} else {
				t60 = i1d154bedb7f4de09(l, lid0, live, x0b, x0i);
			}
			x6 = t60;
			let mut t65 = live;
			loop {
				let t66 = splat(x5);
				let t67: R<1> = R([vcltq_u32(t66[0], x6[0])]);
				t65 = R([vandq_u32(t65[0], t67[0])]);
				if !any(&t65) { break; }
				let t68: R<2>;
				let t69 = bits(&t65);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 32];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
						let t73: u64 = t72 as usize as u64;
						t70[j] = t73 as u32;
						t70[16 + j] = (t73 >> 32) as u32;
					}
					t68 = core::mem::transmute::<[u32; 32], R<2>>(t70);
				} else {
					t68 = i8c672693af5a6bcf(l, lid0, t65, x0b, x0i, x5);
				}
				x7 = t68;
				let t74 = addrs_w(x7, t65);
				let t75 = x7 + splat64(0u64);
				let t76: [usize; 16] = core::array::from_fn(|j| t74[j].wrapping_add(0u64 as u64 as usize));
				x8 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
				let t77 = x7 + splat64(4u64);
				let t78: [usize; 16] = core::array::from_fn(|j| t74[j].wrapping_add(4u64 as u64 as usize));
				x9 = ldj_u32(|j| (t78[j] as *const u8) as *const u8);
				let t79: R<1> = R([vceqq_u32(x9[0], t39[0])]);
				let t80 = splat(3u32);
				let t81: R<1> = R([vceqq_u32(x9[0], t80[0])]);
				let t82: R<1> = R([vorrq_u32(t79[0], t81[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t65[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t65[0], t82[0])]);
				{
					let t86: R<1> = R([vcgeq_u32(x8[0], x2[0])]);
					let t87: R<1> = R([vshrq_n_u32::<31>(t86[0])]);
					t83 = R([vbslq_u32(t84[0], t87[0], t83[0])]);
				}
				{
					let t88: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t89: R<1> = R([vceqq_u32(x8[0], x2[0])]);
					let t90: R<1> = R([vandq_u32(t88[0], t89[0])]);
					let t91: R<1> = R([vshrq_n_u32::<31>(t90[0])]);
					t83 = R([vbslq_u32(t85[0], t91[0], t83[0])]);
				}
				x10 = R([vtstq_u32(t83[0], t83[0])]);
				x11 = 0u32;
				let mut t92 = t65;
				loop {
					let t93 = splat(x11);
					let t94: R<1> = R([vcltq_u32(t93[0], x2[0])]);
					let t95: R<1> = R([vandq_u32(t94[0], x10[0])]);
					t92 = R([vandq_u32(t92[0], t95[0])]);
					if !any(&t92) { break; }
					let t96: R<1>;
					let t97 = bits(&t92);
					if t97.count_ones() <= 2 {
						let t98 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
						let mut t99 = [0u32; 16];
						let mut t100 = t97;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t98[16 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8, x11);
							t99[j] = t101;
						}
						t96 = core::mem::transmute::<[u32; 16], R<1>>(t99);
					} else {
						let t102 = splat(x11);
						t96 = i71630803d8011a34(l, lid0, t92, x7, t102);
					}
					let t103 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
					let t104: R<1> = R([t103[0]]);
					let t105 = splat(15u32);
					let t106: R<1> = R([vandq_u32(t104[0], t105[0])]);
					let t107: R<1> = R([vceqq_u32(t96[0], t106[0])]);
					x10 = R([vbslq_u32(t92[0], t107[0], x10[0])]);
					let t108: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t109 = x11;
					x11 = x11.wrapping_add(1u32);
				}
				let t110: R<1> = R([vandq_u32(t65[0], x10[0])]);
				{
					let t111 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t110[0], t111[0], res[0])]);
					live = R([vbicq_u32(live[0], t110[0])]);
				}
				let t112: R<1> = R([vandq_u32(t65[0], live[0])]);
				let t113 = x5;
				x5 = x5.wrapping_add(1u32);
				t65 = R([vandq_u32(t65[0], live[0])]);
			}
			if any(&live) {
				let t114 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t114[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `rr_view`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife3eae1a980f51a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
	x4 = (x0.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
	x5 = (x0.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
	x6 = ((x3 | x4.wrapping_shl(4u32 as u32)) | x5.wrapping_shl(8u32 as u32)) | ((x0.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		x6 = x6 | ((x0.wrapping_add((32u32.wrapping_add(x7) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x7)) as u32);
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0d692dfd4793cfb8(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		(x2.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t1 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t2 = i0d692dfd4793cfb8(l, lid0, live, x0, 24u64);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(16u32);
	(x2.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
	let t3 = i0d692dfd4793cfb8(l, lid0, live, x0, 44u64);
	(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3));
	(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4));
	(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4).wrapping_add(x5));
	let t4 = i0d692dfd4793cfb8(l, lid0, live, x0, 40u64);
	(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t5 = i0d692dfd4793cfb8(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		(x2.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t5);
		let t6 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	(x2.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(255u32);
	(x2.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(14641u32);
	let t7 = i0d692dfd4793cfb8(l, lid0, live, x0, 16u64);
	(x2.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t7);
	let t8 = i0d692dfd4793cfb8(l, lid0, live, x0, 80u64);
	(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t8);
	let t9 = i0d692dfd4793cfb8(l, lid0, live, x0, 12u64);
	(x2.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t9.wrapping_add(1u32));
	let t10: u32;
	if ((x1) > (((x8) as u64))) {
		t10 = x8.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
	} else {
		t10 = 0u32;
	}
	(x2.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t10);
}

/// `replace_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife56772a4ee966b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_sym_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife9b783b450f7bf6(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i1cabb754ab9abeab(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `consolidate_enc_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea3ba90162081d4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `merge_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea4f497b5a074dc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(8usize), 1u32);
	}
}

/// `merge_enckeys_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifebe7a64f0c3b3d7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = id47e4bae4f3c2c62(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i8940d52c41446947(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `consolidate_places_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifef4c22690b11ebe(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t12 = i224b40db9777a11f(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `merge_places_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeff08c4727b5bf9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i87929c38e73e6f4c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i87929c38e73e6f4c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff1080a8c3cf3c10(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		t0 = i93ebbfe5044e7562(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
	} else {
		t0 = i7e5ffe48d8d65498(l, lid0, live, a3, a4, x1, x2);
	}
	res = t0;
	return res;
}

/// `ch_reads_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff1fc6988d50357f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3101405974d17494(l, lid0, live, x0, 26u32);
	let t1 = eq64(x1, t0);
	let t2: R<1> = R([vbicq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t7 = [0u32; 32];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, 27u32);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			t4 = i3101405974d17494(l, lid0, t2, x0, 27u32);
		}
		let t11 = eq64(x1, t4);
		t3 = R([vbslq_u32(t2[0], t11[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `merge_passes_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff28c07ef302c81e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ia4a1ab86f8177c7b(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `sk_label_slot`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff4c754c44077276(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t1: R<1> = R([t0[0]]);
	let t2 = splat(x2);
	x3 = R([vandq_u32(t1[0], t2[0])]);
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut x1_j: i64 = ((t6[16 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words1(x3);
				t9[j] = x3_j as u32;
				x3 = regs1(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = ix_on(t3, x3);
		let t14 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t13, 16);
		let t15 = ne64(t14, x1);
		let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
		t3 = R([vandq_u32(t3[0], t16[0])]);
		if !any(&t3) { break; }
		let t17 = splat(1u32);
		let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
		let t19 = splat(x2);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		x3 = R([vbslq_u32(t3[0], t20[0], x3[0])]);
	}
	res = x3;
	return res;
}

/// `stat_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff5b739eb61316d8(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 24u32.wrapping_mul(x0.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32));
	return res;
}

/// `merge_ranges_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff71cd70d00991e6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `ukl_mask64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8cac079a8055fb(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd6f69c934f0972(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words1(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7: R<1> = R([vcltq_u32(x0[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t10 = splat(192u32);
			let t11: R<1> = R([vorrq_u32(t10[0], t9[0])]);
			let t12 = splat(63u32);
			let t13: R<1> = R([vandq_u32(x0[0], t12[0])]);
			let t14: R<1> = R([vorrq_u32(t0[0], t13[0])]);
			let t15: R<1> = R([vshlq_u32(t14[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t16: R<1> = R([vorrq_u32(t11[0], t15[0])]);
			let t17 = iota(x1i);
			let t18 = words1(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = R([vbslq_u32(t8[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21: R<1> = R([vcltq_u32(x0[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t24 = splat(224u32);
				let t25: R<1> = R([vorrq_u32(t24[0], t23[0])]);
				let t26: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t27 = splat(63u32);
				let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t25[0], t30[0])]);
				let t32: R<1> = R([vandq_u32(x0[0], t27[0])]);
				let t33: R<1> = R([vorrq_u32(t0[0], t32[0])]);
				let t34: R<1> = R([vshlq_u32(t33[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t35: R<1> = R([vorrq_u32(t31[0], t34[0])]);
				let t36 = iota(x1i);
				let t37 = words1(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = R([vbslq_u32(t22[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t40 = splat(240u32);
				let t41: R<1> = R([vorrq_u32(t40[0], t39[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t43 = splat(63u32);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
				let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t47: R<1> = R([vorrq_u32(t41[0], t46[0])]);
				let t48: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t49: R<1> = R([vandq_u32(t48[0], t43[0])]);
				let t50: R<1> = R([vorrq_u32(t0[0], t49[0])]);
				let t51: R<1> = R([vshlq_u32(t50[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t52: R<1> = R([vorrq_u32(t47[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(x0[0], t43[0])]);
				let t54: R<1> = R([vorrq_u32(t0[0], t53[0])]);
				let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t56: R<1> = R([vorrq_u32(t52[0], t55[0])]);
				let t57 = iota(x1i);
				let t58 = words1(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = R([vbslq_u32(live[0], t59[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffeaefa50c7facfd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>) -> [[u8; 176]; 16] {
	let mut x7 = [[0u8; 176]; 16];
	let mut live = k;
	let mut res: [[u8; 176]; 16] = [[0u8; 176]; 16];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 176));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 176));
	let t5 = words1(t1);
	stj_u64(live, x5, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 176));
	let t6 = words1(t1);
	stj_u64(live, x6, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t6[j] as usize * 176));
	let t7 = splat64(0u64);
	let t8 = words1(t1);
	stj_u64(live, t7, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t8[j] as usize * 176));
	let t9 = ix_on(live, t1);
	let t10 = ld_u64((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t9, 176);
	i06d4d84b60a3cb68(l, lid0, live, t10, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32);
	for j in 0..16 { { res[j] = (((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `runs_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffd04008e69d207(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], x2[0], t3[0])]);
	}
	res = t3;
	return res;
}


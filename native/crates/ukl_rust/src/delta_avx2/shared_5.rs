//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i136bf9fbf1000693(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iccf92246b536d40a(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), x0.wrapping_add(16usize) as *mut u8, 80); }
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(164usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		let mut t2: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 0u32;
		if t2 {
			t2 = (x0.wrapping_add(184usize) as *const u32).read_unaligned() == 4294967295u32;
		}
		t1 = t2;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t3 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
		let t4: u64;
		if ((t3) < (16u32)) {
			let t5 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
			t4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t5)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		x3 = t4;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(152usize) as *mut u32).write_unaligned(3u32);
		let t6 = i76770aa9d4fe605b(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t6);
		let t7 = ibbf8b7bab701af3c(l, lid0, live, x0, 0u32);
		let t8 = i87318ad3e22927be(l, lid0, live, t7, x4);
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t8) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let mut t9: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() != 0u32;
	if t9 {
		let t10 = i97abe7a30354f859(l, lid0, live, x0, x1);
		t9 = !t10;
	}
	if t9 {
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned());
		return;
	}
	let t11 = i4469b57e99ad3ab1(l, lid0, live, x0, t0.as_ptr());
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t13 = Z1;
		x5 = t13;
		let mut t14 = live;
		loop {
			let t15 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t16: R<1> = R([vcltq_u32(x5[0], t15[0])]);
			let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
				let t20: R<1> = R([vcltq_u32(x5[0], t19[0])]);
				t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
			}
			let t21: R<1> = R([vandq_u32(t14[0], t18[0])]);
			let mut t22: R<1> = t18;
			if any(&t21) {
				let t23 = ix_on(t21, x5);
				let t24 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t23, 1);
				let t25: R<1>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t28 = [0u32; 8];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t27[j]);
						t28[j] = t30;
					}
					t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
				} else {
					let t31 = splat64(x0 as usize as u64);
					t25 = i046cb95311d890c8(l, lid0, t21, t31, x5);
				}
				let t32: R<1> = R([vceqq_u32(t24[0], t25[0])]);
				t22 = R([vbslq_u32(t21[0], t32[0], t22[0])]);
			}
			t14 = R([vandq_u32(t14[0], t22[0])]);
			if !any(&t14) { break; }
			let t33 = x5;
			x5 = R([vsubq_u32(x5[0], t14[0])]);
		}
		x6 = 0u32;
		let mut t34 = live;
		loop {
			let mut t35 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
			if (((x6) < (2u32))) {
				let t36 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
				t35 = R([vcltq_u32(x5[0], t36[0])]);
			}
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let mut t37 = Z1;
			let mut t38: bool = x6 == 1u32;
			if t38 {
				t38 = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t39: bool = t38;
			if t39 {
				t39 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
			}
			let mut t40: bool = t39;
			if t40 {
				t40 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
			}
			if t40 {
				let t41: R<1>;
				let t42 = bits(&t34);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 8];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, 0u32);
						t43[j] = t45;
					}
					t41 = core::mem::transmute::<[u32; 8], R<1>>(t43);
				} else {
					let t46 = ia5c16cbc3ac1a6ed(l, lid0, t34, x0, 0u32);
					t41 = splat(t46);
				}
				let t47: R<2>;
				let t48 = bits(&t34);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t41);
					let mut t50 = [0u32; 16];
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t49[j]);
						let t53: u64 = t52 as usize as u64;
						t50[j] = t53 as u32;
						t50[8 + j] = (t53 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t50);
				} else {
					let t54 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
					t47 = i041a820f3f3153ad(l, lid0, t34, t54, t41);
				}
				x7 = t47;
				let t55 = addrs_w(x7, t34);
				let t56 = ne64(x7, splat64(0u64));
				let t57: R<1> = R([vandq_u32(t34[0], t56[0])]);
				if any(&t57) {
					let t58: R<2>;
					let t59 = bits(&t57);
					if t59.count_ones() <= 2 {
						let mut t60 = [0u32; 16];
						let mut t61 = t59;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, 0u32);
							let t63: u64 = t62 as u64;
							t60[j] = t63 as u32;
							t60[8 + j] = (t63 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 16], R<2>>(t60);
					} else {
						let t64 = ibbf8b7bab701af3c(l, lid0, t57, x0, 0u32);
						t58 = splat64(t64 as u64);
					}
					let t65 = i76916c19f6a6947e(l, lid0, t57, x7, t58);
					let t66 = iota(0u32);
					let t67 = ix_on(t57, t66);
					let t68 = ld_u32((t65.as_ptr() as *const u8) as *const u8, t67, 8);
					x8_0 = R([vbslq_u32(t57[0], t68[0], x8_0[0])]);
					let t69 = ix_on(t57, t66);
					let t70 = ld_u32((t65.as_ptr() as *const u8).wrapping_add(4) as *const u8, t69, 8);
					x8_4 = R([vbslq_u32(t57[0], t70[0], x8_4[0])]);
					if any(&t57) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(5u32); }
					let t71 = x7 + splat64(136u64);
					let t72: [usize; 8] = core::array::from_fn(|j| t55[j].wrapping_add(136u64 as u64 as usize));
					let t73 = t71 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
					let t74: u64 = 1i64 as u64;
					let t75 = splat(t74 as u32);
					let t76 = splat((t74 >> 32) as u32);
					let (mut t77xl, mut t77xh, mut t77yl, mut t77yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t77xl.as_mut_ptr().add(0), t73[0]); vst1q_u32(t77xh.as_mut_ptr().add(0), t73[1]); vst1q_u32(t77yl.as_mut_ptr().add(0), t75[0]); vst1q_u32(t77yh.as_mut_ptr().add(0), t76[0]);
					for j in 0..8 { let q = (((t77xh[j] as u64) << 32 | t77xl[j] as u64) as i64).checked_div(((t77yh[j] as u64) << 32 | t77yl[j] as u64) as i64).unwrap_or(0) as u64; t77xl[j] = q as u32; t77xh[j] = (q >> 32) as u32; }
					let t78: R<1> = R([vld1q_u32(t77xl.as_ptr().add(0))]);
					let t79: R<1> = R([vld1q_u32(t77xh.as_ptr().add(0))]);
					let t80 = cat_w(t78, t79);
					let t81: R<1> = R([t80[0]]);
					let t82 = bits(&t57);
					if t82 != 0 {
					    let j = 31 - t82.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t81)[j]);
					}
					let t83 = bits(&t57);
					if t83 != 0 {
					    let j = 31 - t83.leading_zeros() as usize;
					    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8_0)[j]);
					}
					let t84 = bits(&t57);
					if t84 != 0 {
					    let j = 31 - t84.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8_4)[j]);
					}
					live = R([vbicq_u32(live[0], t57[0])]);
				}
			}
			let t85: R<1> = R([vbicq_u32(vandq_u32(t34[0], live[0]), t37[0])]);
			if any(&t85) {
				x9 = 0u32;
				let t86: R<1>;
				let t87 = bits(&t85);
				if t87.count_ones() <= 2 {
					let mut t88 = [0u32; 8];
					let mut t89 = t87;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t0.as_ptr());
						t88[j] = t90;
					}
					t86 = core::mem::transmute::<[u32; 8], R<1>>(t88);
				} else {
					let t91 = id58af15ebada9a13(l, lid0, t85, t0.as_ptr());
					t86 = splat(t91);
				}
				x10 = t86;
				let mut t92 = t85;
				loop {
					let t93 = splat(x9);
					let t94: R<1> = R([vcltq_u32(t93[0], x10[0])]);
					t92 = R([vandq_u32(t92[0], t94[0])]);
					if !any(&t92) { break; }
					let mut t95 = Z1;
					let t96: R<2>;
					let t97 = bits(&t92);
					if t97.count_ones() <= 2 {
						let mut t98 = [0u32; 16];
						let mut t99 = t97;
						while t99 != 0 {
							let j = t99.trailing_zeros() as usize;
							t99 &= t99 - 1;
							let t100 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
							let t101: u64 = t100 as usize as u64;
							t98[j] = t101 as u32;
							t98[8 + j] = (t101 >> 32) as u32;
						}
						t96 = core::mem::transmute::<[u32; 16], R<2>>(t98);
					} else {
						let t102 = i2c591d154bbbacce(l, lid0, t92, t0.as_ptr(), x9);
						t96 = splat64(t102 as usize as u64);
					}
					x11 = t96;
					let t103 = addrs_w(x11, t92);
					let t104 = x11 + splat64(0u64);
					let t105: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add(0u64 as u64 as usize));
					x12 = ldj_u32(|j| (t105[j] as *const u8) as *const u8);
					let t106 = x11 + splat64(4u64);
					let t107: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add(4u64 as u64 as usize));
					x13 = ldj_u32(|j| (t107[j] as *const u8) as *const u8);
					let t108: R<1>;
					if ((x6) == (0u32)) {
						let t109 = splat(2u32);
						let t110: R<1> = R([vceqq_u32(x13[0], t109[0])]);
						let t111: R<1> = R([vandq_u32(t92[0], t110[0])]);
						let mut t112: R<1> = t110;
						if any(&t111) {
							let t113 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
							let t114: R<1> = R([vcgeq_u32(x12[0], t113[0])]);
							t112 = R([vbslq_u32(t111[0], t114[0], t112[0])]);
						}
						t108 = R([vshrq_n_u32::<31>(t112[0])]);
					} else {
						let t115: R<1> = R([vceqq_u32(x13[0], t13[0])]);
						let t116: R<1> = R([vandq_u32(t92[0], t115[0])]);
						let mut t117: R<1> = t115;
						if any(&t116) {
							let t118 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
							let t119: R<1> = R([vceqq_u32(x12[0], t118[0])]);
							t117 = R([vbslq_u32(t116[0], t119[0], t117[0])]);
						}
						t108 = R([vshrq_n_u32::<31>(t117[0])]);
					}
					x14 = R([vtstq_u32(t108[0], t108[0])]);
					x15 = 0u32;
					let mut t120 = t92;
					loop {
						let t121: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(136usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[0])]);
						t120 = R([vandq_u32(t120[0], t121[0])]);
						if !any(&t120) { break; }
						let t122: R<1>;
						let t123 = bits(&t120);
						if t123.count_ones() <= 2 {
							let t124 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t125 = [0u32; 8];
							let mut t126 = t123;
							while t126 != 0 {
								let j = t126.trailing_zeros() as usize;
								t126 &= t126 - 1;
								let t127 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, x15);
								t125[j] = t127;
							}
							t122 = core::mem::transmute::<[u32; 8], R<1>>(t125);
						} else {
							let t128 = splat(x15);
							t122 = i71630803d8011a34(l, lid0, t120, x11, t128);
						}
						let t129: R<1>;
						let t130 = bits(&t120);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 8];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x15);
								t131[j] = t133;
							}
							t129 = core::mem::transmute::<[u32; 8], R<1>>(t131);
						} else {
							let t134 = ia5c16cbc3ac1a6ed(l, lid0, t120, x0, x15);
							t129 = splat(t134);
						}
						let t135: R<1> = R([vceqq_u32(t122[0], t129[0])]);
						x14 = R([vbslq_u32(t120[0], t135[0], x14[0])]);
						let t136: R<1> = R([vandq_u32(t120[0], live[0])]);
						let t137 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t138: R<1> = R([vmvnq_u32(x14[0])]);
					let t139: R<1> = R([vandq_u32(t92[0], t138[0])]);
					if any(&t139) {
						t95 = R([vorrq_u32(t95[0], t139[0])]);
					}
					let t140: R<1> = R([vbicq_u32(vandq_u32(t92[0], live[0]), t95[0])]);
					if any(&t140) {
						if ((x6) == (0u32)) {
							if any(&t140) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
							let t141 = splat64(x0 as usize as u64);
							idc1b34ac8222b51c(l, lid0, t140, t141, x11);
							live = R([vbicq_u32(live[0], t140[0])]);
						}
						let t142: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t95[0])]);
						if any(&t142) {
							x16 = splat64(2611923443488327891u64);
							x17 = 0u32;
							loop {
								if !(x17 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
								let t143: R<2>;
								let t144 = bits(&t142);
								if t144.count_ones() <= 2 {
									let mut t145 = [0u32; 16];
									let mut t146 = t144;
									while t146 != 0 {
										let j = t146.trailing_zeros() as usize;
										t146 &= t146 - 1;
										let t147 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, x17);
										let t148: u64 = t147 as u64;
										t145[j] = t148 as u32;
										t145[8 + j] = (t148 >> 32) as u32;
									}
									t143 = core::mem::transmute::<[u32; 16], R<2>>(t145);
								} else {
									let t149 = ibbf8b7bab701af3c(l, lid0, t142, x0, x17);
									t143 = splat64(t149 as u64);
								}
								let t150: R<2>;
								let t151 = bits(&t142);
								if t151.count_ones() <= 2 {
									let t152 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
									let t153 = core::mem::transmute::<R<2>, [u32; 16]>(t143);
									let mut t154 = [0u32; 16];
									let mut t155 = t151;
									while t155 != 0 {
										let j = t155.trailing_zeros() as usize;
										t155 &= t155 - 1;
										let t156 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t152[8 + j] as u64) << 32 | t152[j] as u64, (t153[8 + j] as u64) << 32 | t153[j] as u64);
										let t157: u64 = t156;
										t154[j] = t157 as u32;
										t154[8 + j] = (t157 >> 32) as u32;
									}
									t150 = core::mem::transmute::<[u32; 16], R<2>>(t154);
								} else {
									let t158 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
									t150 = i9746db4fcee249a6(l, lid0, t142, t158, 0u32, x16, t143);
								}
								x16 = t150;
								let t159 = x17;
								x17 = x17.wrapping_add(1u32);
							}
							let t160: R<2>;
							let t161 = bits(&t142);
							if t161.count_ones() <= 2 {
								let t162 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let mut t163 = [0u32; 16];
								let mut t164 = t161;
								while t164 != 0 {
									let j = t164.trailing_zeros() as usize;
									t164 &= t164 - 1;
									let t165 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t162[8 + j] as u64) << 32 | t162[j] as u64);
									let t166: u64 = t165;
									t163[j] = t166 as u32;
									t163[8 + j] = (t166 >> 32) as u32;
								}
								t160 = core::mem::transmute::<[u32; 16], R<2>>(t163);
							} else {
								let t167 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t160 = ic27d7adb93d375ca(l, lid0, t142, t167, 0u32, x9, x16);
							}
							x18 = t160;
							if any(&t142) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(1u32); }
							if any(&t142) { (x0.wrapping_add(156usize) as *mut u32).write_unaligned(x9); }
							let t168 = shr64(x18, 32u64 as u32);
							let t169: R<1> = R([t168[0]]);
							let t170 = bits(&t142);
							if t170 != 0 {
							    let j = 31 - t170.leading_zeros() as usize;
							    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t169)[j]);
							}
							let t171: R<1> = R([x18[0]]);
							let t172 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
							let t173: R<1> = R([vaddq_u32(t172[0], t171[0])]);
							let t174 = bits(&t142);
							if t174 != 0 {
							    let j = 31 - t174.leading_zeros() as usize;
							    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t173)[j]);
							}
							live = R([vbicq_u32(live[0], t142[0])]);
						}
					}
					let t175: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t176 = x9;
					x9 = x9.wrapping_add(1u32);
					t92 = R([vandq_u32(t92[0], live[0])]);
				}
			}
			let t177: R<1> = R([vandq_u32(t34[0], live[0])]);
			let t178 = x6;
			x6 = x6.wrapping_add(1u32);
			t34 = R([vandq_u32(t34[0], live[0])]);
		}
		if any(&live) {
			let t179: R<1> = R([vceqq_u32(x5[0], t13[0])]);
			let t180: R<1> = R([vandq_u32(live[0], t179[0])]);
			{
				live = R([vbicq_u32(live[0], t180[0])]);
			}
			if any(&live) {
				x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
				x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
				let mut t181 = live;
				loop {
					let t182: R<1> = R([vcltq_u32(x19[0], x20[0])]);
					t181 = R([vandq_u32(t181[0], t182[0])]);
					if !any(&t181) { break; }
					let t183: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					x21 = R([vshlq_u32(t183[0], vdupq_n_s32(-1))]);
					let t184 = splat64(x0 as usize as u64);
					let t185 = idfc4a587615c9eb8(l, lid0, t181, t184, t0.as_ptr(), x21, x5);
					let t186 = splat(0i32 as u32);
					let t187: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t185[0]), vreinterpretq_s32_u32(t186[0]))]);
					let t188: R<1> = R([vandq_u32(t181[0], t187[0])]);
					{
						let t189 = splat(1u32);
						let t190: R<1> = R([vaddq_u32(x21[0], t189[0])]);
						x19 = R([vbslq_u32(t188[0], t190[0], x19[0])]);
					}
					let t191: R<1> = R([vbicq_u32(t181[0], t187[0])]);
					{
						x20 = R([vbslq_u32(t191[0], x21[0], x20[0])]);
					}
				}
				(x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32);
				let t192 = bits(&live);
				if t192 != 0 {
				    let j = 31 - t192.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x5)[j]);
				}
				let t193 = bits(&live);
				if t193 != 0 {
				    let j = 31 - t193.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x19)[j]);
				}
			}
		}
	}
}

/// `wv_crows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13a2fef9f00fbee4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(2u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	x2 = cat_w(lo(t8), Z1);
	let t9: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t10 = splat(1u32);
	let t11: R<1> = R([vaddq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vmulq_u32(t0[0], t11[0])]);
	let t13: R<1> = R([vaddq_u32(t5[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = sx64(t15);
	x3 = x2 + t16;
	let t17 = eq64(x2, x3);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	{
		let t19 = Z1;
		res = R([vbslq_u32(t18[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t20 = lt64s(splat64(0i64 as u64), x2);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(live[0], t20[0])]);
		let t23: R<1> = R([vbicq_u32(live[0], t20[0])]);
		{
			t21 = R([vbslq_u32(t22[0], t10[0], t21[0])]);
		}
		{
			let t24 = Z1;
			t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
		}
		let t25 = lt64s(splat64(0i64 as u64), x3);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
		{
			t26 = R([vbslq_u32(t27[0], t10[0], t26[0])]);
		}
		{
			let t29 = Z1;
			t26 = R([vbslq_u32(t28[0], t29[0], t26[0])]);
		}
		let t30: R<1> = R([vaddq_u32(t21[0], t26[0])]);
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_estimate`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13b420b068968acb(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32, x2: u64) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if ((x2) == (0u64)) {
		res = 0u64;
		return res;
	}
	x3 = 256u64;
	if ((x0) == (0u64)) {
		x4 = x2;
	} else {
		let mut t0: bool = x1 > 0u32;
		if t0 {
			t0 = 2u64.wrapping_mul(51756994932945512u64) <= 5u64.wrapping_mul(x3).wrapping_mul(x0);
		}
		if t0 {
			let t1 = i5cdd584c9bcaa26f(l, lid0, live, x3);
			x5 = (t1 as u64).wrapping_shl(30u64 as u32);
			let t2 = ie602c99a527ef66b(l, lid0, live, x1 as u64);
			x4 = x5.wrapping_sub(t2).wrapping_mul(11629080u64).wrapping_add(1u64.wrapping_shl(45u64 as u32)).wrapping_shr(46u64 as u32);
		} else {
			x4 = 51756994932945512u64.wrapping_add(x0.checked_div(2u64).unwrap_or(0)).checked_div(x0).unwrap_or(0);
		}
	}
	let t3: u64;
	if ((x4) < (1u64)) {
		t3 = 1u64;
	} else {
		let t4: u64;
		if ((x4) > (x2)) {
			t4 = x2;
		} else {
			t4 = x4;
		}
		t3 = t4;
	}
	res = t3;
	return res;
}

/// `ukl_stc_u32`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i141271410434e329(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = splat(3u32);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([x2i[0]]);
		let t10 = splat64(x2b as usize as u64) + cat_w(t9, Z1);
		let t11: R<1> = R([t10[0]]);
		let t12: R<2> = R([t8[0], t8[0]]);
		let t13 = x1 & t12;
		let t14 = splat64(x0 as usize as u64) + t13;
		sta_u32(t14, t8, t11);
	}
	let t15: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t16 = bits(&t15);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x2i);
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t17[8 + j] as u64) << 32 | t17[j] as u64, (x2b as *const u8).wrapping_add((t18[j] as usize).wrapping_mul(1)) as usize as u64, 32u32);
			}
		} else {
			let t20: R<1> = R([x2i[0]]);
			let t21 = splat64(x2b as usize as u64) + cat_w(t20, Z1);
			let t22 = cat_w(lo(t21), hi(t21));
			idc328a181d061374(l, lid0, t15, x0, x1, t22, 32u32);
		}
	}
}

/// `sk_varint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1420ba1b9add0390(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if x2 < 64u32 { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		x3 = ic6e841ff9eba1675(l, lid0, t1, x0b, x0i);
		let t3 = splat(127u32);
		let t4: R<1> = R([vandq_u32(x3[0], t3[0])]);
		let t5: R<1> = R([t4[0]]);
		let t6 = shl64(cat_w(t5, Z1), (x2 as u64) as u32);
		x1 = x1 | t6;
		let t7 = splat(128u32);
		let t8: R<1> = R([vandq_u32(x3[0], t7[0])]);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t1[0], t10[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t11[0], x1[r], res[r])));
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t12: R<1> = R([vandq_u32(t1[0], live[0])]);
		x2 = x2.wrapping_add(7u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t14 = iota(x0i);
		let t15 = words1(t14);
		stj_u8(live, t13, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t15[j] as usize * 24));
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_free_count`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1423e850b4f1c39f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = (x0.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
	loop {
		let mut t0: bool = x3 != 0u32;
		if t0 {
			t0 = x2 < x1;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 9u32;
		}
		if !t1 { break; }
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
		x3 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = x2;
	return res;
}

/// `consolidate_xpasses_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1443a30dd86c1a7b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie2f9603e21f5946c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie2f9603e21f5946c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14626ca94410e76c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = i4dd560d257a0a1c8(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `delta_runs_slots`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i146fdf561b41165f(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `delta_group_scan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14e38df6703a19c8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = Z1;
	x6 = t0;
	x7 = 0u32;
	loop {
		if !(x7 < x2) { break; }
		x8 = x3.wrapping_add(x7);
		let t1 = iota(x8);
		let t2 = splat(x2);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let t6: R<1>;
			if (4u32) == 4u32 && ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(8 * r))));
			} else {
				let mut t8 = Z1;
				if ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t12 = ix_on(t3, t11);
					t8 = ld_u32(x0 as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x9 = t4;
		let t13 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t14 = iota(0u32);
		x10_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x10_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x2) as u64)) {
		} else if ((x8) as u64 + 7) < ((x2) as u64) {
			let t15: R<1> = R([vaddq_u32(x6[0], x10_0[0])]);
			let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t17 = words1(t16);
			stjf_u32(t15, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		} else {
			let t18 = splat(x2);
			let t19: R<1> = R([vcltq_u32(t1[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t21: R<1> = R([vaddq_u32(x6[0], x10_0[0])]);
				let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
				let t23 = words1(t22);
				stj_u32(t20, t21, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
			}
		}
		x6 = R([vaddq_u32(x6[0], x10_4[0])]);
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `sk_rank_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14f3a14b315b983d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	let t0 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	let t1 = i29557fe04999b2a7(l, lid0, live, x3);
	let t2 = if322c36acae7367f(l, lid0, live, t0, t1);
	let t3 = ix_on(live, t2);
	let t4 = x0.wrapping_add(51536usize) as *const u32;
	let mut t5 = Z1;
	let t6 = words1(t3);
	t5 = ldj_u32(|j| t4.add(t6[j] as usize) as *const u8);
	let t7 = splat(x2 as u32);
	let t8: R<1> = R([vaddq_u32(t5[0], t7[0])]);
	let t9 = words1(t2);
	stj_u32(live, t8, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t9[j] as usize) as *mut u8);
}

/// `st_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1501218a68f73c85(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(255u32);
	res = R([vandq_u32(t4[0], t5[0])]);
	return res;
}

/// `ukl_tg_barrier_device`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1524a186ede64168(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `po_search`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1529a551ae37d338(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x29: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x20, mut x22, mut x24, mut x25, mut x27, mut x28, mut x33, mut x34, mut x35, mut x36, mut x37, mut x39, mut x40, mut x41, mut x42] = [Z1; 21];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x30, mut x31, mut x32, mut x38] = [Z2; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x6 = t0;
	x7 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t3, 64);
		let t5 = splat(x7);
		let t6: R<1> = R([vcltq_u32(t5[0], t4[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let mut t7 = Z1;
		let t8 = shr64(x2, (x7 as u64) as u32);
		let t9 = splat(1u32);
		let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
		let t11 = ne64(cat_w(t10, Z1), splat64(0u64));
		let t12: R<1> = R([vbicq_u32(t1[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = splat(x7);
			let t15 = i793cd9baa85daf21(l, lid0, t12, x0, x1b, x1i, t14);
			let t16: R<1> = R([vmvnq_u32(t15[0])]);
			t13 = R([vbslq_u32(t12[0], t16[0], t13[0])]);
		}
		let t17: R<1> = R([vandq_u32(t1[0], t13[0])]);
		if any(&t17) {
			t7 = R([vorrq_u32(t7[0], t17[0])]);
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t7[0])]);
		if any(&t18) {
			let t19 = splat(12u32);
			let t20: R<1> = R([vceqq_u32(x6[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
			{
				let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t18[0], live[0]), t7[0])]);
			if any(&t23) {
				let t24 = splat(114688u32);
				let t25: R<1> = R([vaddq_u32(x4[0], t24[0])]);
				let t26: R<1> = R([vaddq_u32(t25[0], x6[0])]);
				let t27 = splat((x7 as u8) as u32);
				let t28 = words1(t26);
				stj_u8(t23, t27, |j| (x3 as *mut u8).add(t28[j] as usize * 1));
				let t29 = x6;
				x6 = R([vsubq_u32(x6[0], t23[0])]);
			}
		}
		let t30: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t31 = x7;
		x7 = x7.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t32 = splat(2u32);
		let t33: R<1> = R([vcltq_u32(x6[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t34[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t36 = splat(1u32);
			x8 = R([vshlq_u32(t36[0], vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31))))]);
			x9 = 0u32;
			let mut t37 = live;
			loop {
				let t38 = splat(x9);
				let t39: R<1> = R([vcltq_u32(t38[0], x8[0])]);
				t37 = R([vandq_u32(t37[0], t39[0])]);
				if !any(&t37) { break; }
				let t40 = splat(24u32.wrapping_mul(x9));
				let t41: R<1> = R([vaddq_u32(x4[0], t40[0])]);
				let t42 = splat64(18446744073709551615u64);
				let t43 = words1(t41);
				stj_u64(t37, t42, |j| (x3 as *mut u8).add(t43[j] as usize * 1));
				let t44: R<1> = R([vandq_u32(t37[0], live[0])]);
				let t45 = x9;
				x9 = x9.wrapping_add(1u32);
			}
			x10 = x2;
			let t46 = splat64(0u64);
			x11 = t46;
			x12 = splat64(65536u64);
			let t47 = ia868d4574c2a7be0(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
			let t48: R<1> = R([vmvnq_u32(t47[0])]);
			let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
			{
				let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t49[0], t50[0], res[0])]);
				live = R([vbicq_u32(live[0], t49[0])]);
			}
			if any(&live) {
				let t51: R<1>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
					let mut t56 = [0u32; 8];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[8 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t56);
				} else {
					t51 = i3f46e71fc505f031(l, lid0, live, x3, x4, x6, x10);
				}
				x13 = t51;
				let t59 = splat(24u32);
				let t60: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t61: R<1> = R([vaddq_u32(x4[0], t60[0])]);
				let t62 = words1(t61);
				stj_u64(live, x11, |j| (x3 as *mut u8).add(t62[j] as usize * 1));
				let t63: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = splat(8u32);
				let t66: R<1> = R([vaddq_u32(t64[0], t65[0])]);
				let t67 = words1(t66);
				stj_u64(live, x12, |j| (x3 as *mut u8).add(t67[j] as usize * 1));
				let t68: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t69: R<1> = R([vaddq_u32(x4[0], t68[0])]);
				let t70 = splat(16u32);
				let t71: R<1> = R([vaddq_u32(t69[0], t70[0])]);
				let t72 = words1(t71);
				stj_u64(live, x10, |j| (x3 as *mut u8).add(t72[j] as usize * 1));
				let t73 = splat(98304u32);
				let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
				let t75 = splat(4u32);
				let t76: R<1> = R([vmulq_u32(t75[0], x13[0])]);
				let t77: R<1> = R([vaddq_u32(t74[0], t76[0])]);
				let t78 = splat(4294967295u32);
				let t79 = words1(t77);
				stj_u32(live, t78, |j| (x3 as *mut u8).add(t79[j] as usize * 1));
				x14 = R([vbslq_u32(live[0], x13[0], x14[0])]);
				let mut t80 = live;
				loop {
					let t81: R<1> = R([vcltq_u32(x14[0], x8[0])]);
					t80 = R([vandq_u32(t80[0], t81[0])]);
					if !any(&t80) { break; }
					let mut t82 = Z1;
					let t83: R<1> = R([vmulq_u32(t59[0], x14[0])]);
					x15 = R([vaddq_u32(x4[0], t83[0])]);
					let t84 = ix_on(t80, x15);
					x16 = ld_u64(x3 as *const u8, t84, 1);
					let t85 = eq64(x16, splat64(18446744073709551615u64));
					let t86: R<1> = R([vandq_u32(t80[0], t85[0])]);
					if any(&t86) {
						t82 = R([vorrq_u32(t82[0], t86[0])]);
					}
					let t87: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t82[0])]);
					if any(&t87) {
						let t88: R<1> = R([vaddq_u32(x15[0], t65[0])]);
						let t89 = ix_on(t87, t88);
						x17 = ld_u64(x3 as *const u8, t89, 1);
						let t90: R<1> = R([vaddq_u32(x15[0], t70[0])]);
						let t91 = ix_on(t87, t90);
						x18 = ld_u64(x3 as *const u8, t91, 1);
						x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x21 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x21);
							let t94: R<1> = R([vcltq_u32(t93[0], x6[0])]);
							t92 = R([vandq_u32(t92[0], t94[0])]);
							if !any(&t92) { break; }
							let t95 = splat(114688u32);
							let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
							let t97 = splat(x21);
							let t98: R<1> = R([vaddq_u32(t96[0], t97[0])]);
							let t99 = ix_on(t92, t98);
							x22 = ld_u8(x3 as *const u8, t99, 1);
							let t100: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x21 & 31) as i32)))]);
							let t101: R<1> = R([vandq_u32(t100[0], t36[0])]);
							let t102: R<1> = R([vceqq_u32(t101[0], t0[0])]);
							let t103: R<1> = R([x22[0]]);
							let t104 = shrv64(x18, t103);
							let t105: R<1> = R([vandq_u32(t104[0], t36[0])]);
							let t106 = eq64(cat_w(t105, Z1), splat64(0u64));
							let t107: R<1> = R([vandq_u32(t102[0], t106[0])]);
							let t108: R<1> = R([vandq_u32(t92[0], t107[0])]);
							let mut t109: R<1> = t107;
							if any(&t108) {
								let t110 = i324ec7b4cea8cd88(l, lid0, t108, x0, x1b, x1i, x22, x18);
								t109 = R([vbslq_u32(t108[0], t110[0], t109[0])]);
							}
							let t111: R<1> = R([vandq_u32(t92[0], t109[0])]);
							{
								let t112 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x19 = R([vbslq_u32(t111[0], t112[0], x19[0])]);
							}
							let t113: R<1> = R([vandq_u32(t92[0], live[0])]);
							let t114 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t115 = t87;
						loop {
							let t116 = splat(x23);
							let t117: R<1> = R([vcltq_u32(t116[0], x6[0])]);
							t115 = R([vandq_u32(t115[0], t117[0])]);
							if !any(&t115) { break; }
							let mut t118 = Z1;
							let t119 = splat(114688u32);
							let t120: R<1> = R([vaddq_u32(x4[0], t119[0])]);
							let t121 = splat(x23);
							let t122: R<1> = R([vaddq_u32(t120[0], t121[0])]);
							let t123 = ix_on(t115, t122);
							x24 = ld_u8(x3 as *const u8, t123, 1);
							let t124: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))]);
							let t125: R<1> = R([vandq_u32(t124[0], t36[0])]);
							let t126: R<1> = R([vcneq_u32(t125[0], t0[0])]);
							let t127: R<1> = R([x24[0]]);
							let t128 = shrv64(x18, t127);
							let t129: R<1> = R([vandq_u32(t128[0], t36[0])]);
							let t130 = ne64(cat_w(t129, Z1), splat64(0u64));
							let t131: R<1> = R([vorrq_u32(t126[0], t130[0])]);
							let t132: R<1> = R([vandq_u32(t115[0], t131[0])]);
							if any(&t132) {
								t118 = R([vorrq_u32(t118[0], t132[0])]);
							}
							let t133: R<1> = R([vbicq_u32(vandq_u32(t115[0], live[0]), t118[0])]);
							if any(&t133) {
								let t134: R<1> = R([vandq_u32(t133[0], x19[0])]);
								let mut t135: R<1> = x19;
								if any(&t134) {
									let t136 = i324ec7b4cea8cd88(l, lid0, t134, x0, x1b, x1i, x24, x18);
									let t137: R<1> = R([vmvnq_u32(t136[0])]);
									t135 = R([vbslq_u32(t134[0], t137[0], t135[0])]);
								}
								let t138: R<1> = R([vandq_u32(t133[0], t135[0])]);
								if any(&t138) {
									t118 = R([vorrq_u32(t118[0], t138[0])]);
								}
								let t139: R<1> = R([vbicq_u32(vandq_u32(t133[0], live[0]), t118[0])]);
								if any(&t139) {
									let t140 = i124278419dc106d8(l, lid0, t139, x0, x1b, x1i, x24, x18, &mut x25);
									let t141: R<1> = R([vcneq_u32(t140[0], t0[0])]);
									let t142: R<1> = R([vandq_u32(t139[0], t141[0])]);
									{
										let t143 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x20 = R([vbslq_u32(t142[0], t143[0], x20[0])]);
									}
								}
							}
							let t144: R<1> = R([vandq_u32(t115[0], live[0])]);
							let t145 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						x26 = 0u32;
						let mut t146 = t87;
						loop {
							let t147 = splat(x26);
							let t148: R<1> = R([vcltq_u32(t147[0], x6[0])]);
							t146 = R([vandq_u32(t146[0], t148[0])]);
							if !any(&t146) { break; }
							let mut t149 = Z1;
							let t150 = splat(114688u32);
							let t151: R<1> = R([vaddq_u32(x4[0], t150[0])]);
							let t152 = splat(x26);
							let t153: R<1> = R([vaddq_u32(t151[0], t152[0])]);
							let t154 = ix_on(t146, t153);
							x27 = ld_u8(x3 as *const u8, t154, 1);
							let t155: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x26 & 31) as i32)))]);
							let t156: R<1> = R([vandq_u32(t155[0], t36[0])]);
							let t157: R<1> = R([vcneq_u32(t156[0], t0[0])]);
							let t158: R<1> = R([x27[0]]);
							let t159 = shrv64(x18, t158);
							let t160: R<1> = R([vandq_u32(t159[0], t36[0])]);
							let t161 = ne64(cat_w(t160, Z1), splat64(0u64));
							let t162: R<1> = R([vorrq_u32(t157[0], t161[0])]);
							let t163: R<1> = R([vandq_u32(t146[0], t162[0])]);
							if any(&t163) {
								t149 = R([vorrq_u32(t149[0], t163[0])]);
							}
							let t164: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t149[0])]);
							if any(&t164) {
								let t165: R<1> = R([vandq_u32(t164[0], x19[0])]);
								let mut t166: R<1> = x19;
								if any(&t165) {
									let t167 = i324ec7b4cea8cd88(l, lid0, t165, x0, x1b, x1i, x27, x18);
									let t168: R<1> = R([vmvnq_u32(t167[0])]);
									t166 = R([vbslq_u32(t165[0], t168[0], t166[0])]);
								}
								let t169: R<1> = R([vandq_u32(t164[0], t166[0])]);
								if any(&t169) {
									t149 = R([vorrq_u32(t149[0], t169[0])]);
								}
								let t170: R<1> = R([vbicq_u32(vandq_u32(t164[0], live[0]), t149[0])]);
								if any(&t170) {
									let t171: R<1> = R([vandq_u32(t170[0], x20[0])]);
									let mut t172: R<1> = x20;
									if any(&t171) {
										let t173 = i124278419dc106d8(l, lid0, t171, x0, x1b, x1i, x27, x18, &mut x28);
										let t174: R<1> = R([vceqq_u32(t173[0], t0[0])]);
										t172 = R([vbslq_u32(t171[0], t174[0], t172[0])]);
									}
									let t175: R<1> = R([vandq_u32(t170[0], t172[0])]);
									if any(&t175) {
										t149 = R([vorrq_u32(t149[0], t175[0])]);
									}
									let t176: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t149[0])]);
									if any(&t176) {
										let t177 = i5fa9a7bd3d4bc566(l, lid0, t176, x0, x1b, x1i, x27, x18);
										let t178 = iota(0u32);
										let t179 = ix_on(t176, t178);
										let t180 = ld_u32((t177.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t179, 48);
										let t181: R<1> = R([vceqq_u32(t180[0], t0[0])]);
										let t182: R<1> = R([vandq_u32(t176[0], t181[0])]);
										{
											let t183 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = R([vbslq_u32(t182[0], t183[0], res[0])]);
											live = R([vbicq_u32(live[0], t182[0])]);
										}
										let t184: R<1> = R([vbicq_u32(vandq_u32(t176[0], live[0]), t149[0])]);
										if any(&t184) {
											let t185: R<2>;
											let t186 = bits(&t184);
											if t186.count_ones() <= 2 {
												let t187 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
												let t188 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
												let mut t189 = [0u32; 16];
												let mut t190 = t186;
												while t190 != 0 {
													let j = t190.trailing_zeros() as usize;
													t190 &= t190 - 1;
													let t191: *const u8 = ((t177.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t192 = if970ca69a8884664(l, lid0, splat(u32::MAX), t191, (t187[8 + j] as u64) << 32 | t187[j] as u64, (t188[8 + j] as u64) << 32 | t188[j] as u64);
													let t193: u64 = t192;
													t189[j] = t193 as u32;
													t189[8 + j] = (t193 >> 32) as u32;
												}
												t185 = core::mem::transmute::<[u32; 16], R<2>>(t189);
											} else {
												t185 = i85081aa5721dca26(l, lid0, t184, t177.as_ptr() as *const u8, 0u32, x16, x17);
											}
											x30 = t185;
											let t194 = ix_on(t184, t178);
											let t195 = ld_u64((t177.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t194, 48);
											let t196: R<2>;
											let t197 = bits(&t184);
											if t197.count_ones() <= 2 {
												let t198 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
												let t199 = core::mem::transmute::<R<2>, [u32; 16]>(t195);
												let mut t200 = [0u32; 16];
												let mut t201 = t197;
												while t201 != 0 {
													let j = t201.trailing_zeros() as usize;
													t201 &= t201 - 1;
													let t202 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t198[8 + j] as u64) << 32 | t198[j] as u64, (t199[8 + j] as u64) << 32 | t199[j] as u64);
													let t203: u64 = t202;
													t200[j] = t203 as u32;
													t200[8 + j] = (t203 >> 32) as u32;
												}
												t196 = core::mem::transmute::<[u32; 16], R<2>>(t200);
											} else {
												t196 = i20b42e3bc53d17de(l, lid0, t184, x17, t195);
											}
											x31 = t196;
											let t204: R<1> = R([x27[0]]);
											let t205 = shlv64(splat64(1u64), t204);
											x32 = x18 | t205;
											let t206 = ia868d4574c2a7be0(l, lid0, t184, x0, x1b, x1i, &mut x32, &mut x30, &mut x31);
											let t207: R<1> = R([vmvnq_u32(t206[0])]);
											let t208: R<1> = R([vandq_u32(t184[0], t207[0])]);
											{
												let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												res = R([vbslq_u32(t208[0], t209[0], res[0])]);
												live = R([vbicq_u32(live[0], t208[0])]);
											}
											let t210: R<1> = R([vbicq_u32(vandq_u32(t184[0], live[0]), t149[0])]);
											if any(&t210) {
												let t211: R<1>;
												let t212 = bits(&t210);
												if t212.count_ones() <= 2 {
													let t213 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t214 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let t215 = core::mem::transmute::<R<2>, [u32; 16]>(x32);
													let mut t216 = [0u32; 8];
													let mut t217 = t212;
													while t217 != 0 {
														let j = t217.trailing_zeros() as usize;
														t217 &= t217 - 1;
														let t218 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t213[j], t214[j], (t215[8 + j] as u64) << 32 | t215[j] as u64);
														t216[j] = t218;
													}
													t211 = core::mem::transmute::<[u32; 8], R<1>>(t216);
												} else {
													t211 = i3f46e71fc505f031(l, lid0, t210, x3, x4, x6, x32);
												}
												x33 = t211;
												let t219: R<1> = R([vmulq_u32(t59[0], x33[0])]);
												x34 = R([vaddq_u32(x4[0], t219[0])]);
												let t220 = ix_on(t210, x34);
												let t221 = ld_u64(x3 as *const u8, t220, 1);
												let t222 = lt64(x30, t221);
												let t223: R<1> = R([vandq_u32(t210[0], t222[0])]);
												{
													let t224 = words1(x34);
													stj_u64(t223, x30, |j| (x3 as *mut u8).add(t224[j] as usize * 1));
													let t225: R<1> = R([vaddq_u32(x34[0], t65[0])]);
													let t226 = words1(t225);
													stj_u64(t223, x31, |j| (x3 as *mut u8).add(t226[j] as usize * 1));
													let t227: R<1> = R([vaddq_u32(x34[0], t70[0])]);
													let t228 = words1(t227);
													stj_u64(t223, x32, |j| (x3 as *mut u8).add(t228[j] as usize * 1));
													let t229 = splat(x26.wrapping_shl(16u32 as u32));
													let t230: R<1> = R([vorrq_u32(x14[0], t229[0])]);
													let t231: R<1> = R([vaddq_u32(x4[0], t73[0])]);
													let t232: R<1> = R([vmulq_u32(t75[0], x33[0])]);
													let t233: R<1> = R([vaddq_u32(t231[0], t232[0])]);
													let t234 = words1(t233);
													stj_u32(t223, t230, |j| (x3 as *mut u8).add(t234[j] as usize * 1));
												}
											}
										}
									}
								}
							}
							let t235: R<1> = R([vandq_u32(t146[0], live[0])]);
							let t236 = x26;
							x26 = x26.wrapping_add(1u32);
							t146 = R([vandq_u32(t146[0], live[0])]);
						}
					}
					let t237: R<1> = R([vandq_u32(t80[0], live[0])]);
					let t238 = x14;
					x14 = R([vsubq_u32(x14[0], t237[0])]);
					t80 = R([vandq_u32(t80[0], live[0])]);
				}
				if any(&live) {
					x35 = R([vsubq_u32(x8[0], t36[0])]);
					let t239: R<1> = R([vmulq_u32(t59[0], x35[0])]);
					let t240: R<1> = R([vaddq_u32(x4[0], t239[0])]);
					let t241 = ix_on(live, t240);
					let t242 = ld_u64(x3 as *const u8, t241, 1);
					let t243 = eq64(t242, splat64(18446744073709551615u64));
					let t244: R<1> = R([vandq_u32(live[0], t243[0])]);
					{
						let t245 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t244[0], t245[0], res[0])]);
						live = R([vbicq_u32(live[0], t244[0])]);
					}
					if any(&live) {
						x36 = R([vbslq_u32(live[0], t0[0], x36[0])]);
						x37 = R([vbslq_u32(live[0], x35[0], x37[0])]);
						let mut t246 = live;
						loop {
							let t247 = bits(&t246);
							if t247.count_ones() <= 2 {
								let mut t248 = t247;
								while t248 != 0 {
									let j = t248.trailing_zeros() as usize;
									t248 &= t248 - 1;
									let t249 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let mut x4_j: u32 = t249[j];
									let t250 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
									let mut x36_j: u32 = t250[j];
									let t251 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
									let mut x37_j: u32 = t251[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t252 = x36_j;
										x36_j = x36_j.wrapping_add(1u32);
										x37_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t253 = words1(x36);
									t253[j] = x36_j as u32;
									x36 = regs1(t253);
									let mut t254 = words1(x37);
									t254[j] = x37_j as u32;
									x37 = regs1(t254);
								}
								break;
							}
							let t255: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t256: R<1> = R([vmulq_u32(t75[0], x37[0])]);
							let t257: R<1> = R([vaddq_u32(t255[0], t256[0])]);
							let t258 = ix_on(t246, t257);
							let t259 = ld_u32(x3 as *const u8, t258, 1);
							let t260: R<1> = R([vcneq_u32(t259[0], t78[0])]);
							t246 = R([vandq_u32(t246[0], t260[0])]);
							if !any(&t246) { break; }
							let t261 = x36;
							x36 = R([vsubq_u32(x36[0], t246[0])]);
							let t262: R<1> = R([vandq_u32(t246[0], live[0])]);
							if any(&t262) {
								let t263: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t264: R<1> = R([vmulq_u32(t75[0], x37[0])]);
								let t265: R<1> = R([vaddq_u32(t263[0], t264[0])]);
								let t266 = ix_on(t262, t265);
								let t267 = ld_u32(x3 as *const u8, t266, 1);
								let t268 = splat(65535u32);
								x37 = R([vandq_u32(t267[0], t268[0])]);
							}
						}
						x38 = R(core::array::from_fn(|r| vbslq_u32(live[0], t46[r], x38[r])));
						x39 = R([vbslq_u32(live[0], x36[0], x39[0])]);
						x40 = R([vbslq_u32(live[0], x35[0], x40[0])]);
						let mut t269 = live;
						loop {
							let t270: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t271: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t272: R<1> = R([vaddq_u32(t270[0], t271[0])]);
							let t273 = ix_on(t269, t272);
							let t274 = ld_u32(x3 as *const u8, t273, 1);
							let t275: R<1> = R([vcneq_u32(t274[0], t78[0])]);
							t269 = R([vandq_u32(t269[0], t275[0])]);
							if !any(&t269) { break; }
							let t276 = splat(114688u32);
							let t277: R<1> = R([vaddq_u32(x4[0], t276[0])]);
							let t278: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t279: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t280: R<1> = R([vaddq_u32(t278[0], t279[0])]);
							let t281 = ix_on(t269, t280);
							let t282 = ld_u32(x3 as *const u8, t281, 1);
							let t283: R<1> = R([vshlq_u32(t282[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
							let t284: R<1> = R([vaddq_u32(t277[0], t283[0])]);
							let t285 = ix_on(t269, t284);
							x41 = ld_u8(x3 as *const u8, t285, 1);
							let t286: R<1> = R([vsubq_u32(x39[0], t36[0])]);
							let t287 = x39;
							x39 = t286;
							let t288: R<1> = R([vandq_u32(x41[0], vdupq_n_u32(255))]);
							let t289 = iota(x1i);
							let t290 = ix_on(t269, t289);
							let t291 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t290, 64);
							let t292: R<1> = R([vaddq_u32(t291[0], t59[0])]);
							let t293: R<1> = R([vaddq_u32(t292[0], x39[0])]);
							let t294 = words1(t293);
							stj_u8(t269, t288, |j| (x5 as *mut u8).add(t294[j] as usize * 1));
							let t295: R<1> = R([x41[0]]);
							let t296 = shlv64(splat64(1u64), t295);
							let t297 = x38 | t296;
							x38 = R(core::array::from_fn(|r| vbslq_u32(t269[0], t297[r], x38[r])));
							let t298: R<1> = R([vandq_u32(t269[0], live[0])]);
							if any(&t298) {
								let t299: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t300: R<1> = R([vmulq_u32(t75[0], x40[0])]);
								let t301: R<1> = R([vaddq_u32(t299[0], t300[0])]);
								let t302 = ix_on(t298, t301);
								let t303 = ld_u32(x3 as *const u8, t302, 1);
								let t304 = splat(65535u32);
								x40 = R([vandq_u32(t303[0], t304[0])]);
							}
						}
						x42 = R([vbslq_u32(live[0], x36[0], x42[0])]);
						x43 = 0u32;
						loop {
							if !(x43 < 64u32) { break; }
							let t305 = shr64(x38, (x43 as u64) as u32);
							let t306: R<1> = R([vandq_u32(t305[0], t36[0])]);
							let t307 = eq64(cat_w(t306, Z1), splat64(0u64));
							let t308: R<1> = R([vandq_u32(live[0], t307[0])]);
							if any(&t308) {
								let t309 = iota(x1i);
								let t310 = ix_on(t308, t309);
								let t311 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t310, 64);
								let t312: R<1> = R([vaddq_u32(t311[0], t59[0])]);
								let t313: R<1> = R([vaddq_u32(t312[0], x42[0])]);
								let t314 = splat((x43 as u8) as u32);
								let t315 = words1(t313);
								stj_u8(t308, t314, |j| (x5 as *mut u8).add(t315[j] as usize * 1));
								let t316 = x42;
								x42 = R([vsubq_u32(x42[0], t308[0])]);
							}
							let t317 = x43;
							x43 = x43.wrapping_add(1u32);
						}
						let t318 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(live[0], t318[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i152da2964a08f4dd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [0u8; 200];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0i32 as usize;
	let t1 = i06651a31d4a5aa75(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 200); }
	x5 = ie2d5c66669933e80(l, lid0, live, x4.as_mut_ptr() as *const u8);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i828c124575596902(l, lid0, t6, x0, x1, x5, t8);
			let t10 = x7 as usize;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i828c124575596902(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i828c124575596902(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i828c124575596902(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = ie2d5c66669933e80(l, lid0, t27, x4.as_mut_ptr() as *const u8);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1552f3d31119892a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i7788762037d8e0b1(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `delta_sort_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15b47feaab53df79(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(64u32);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
}

/// `wv_px_chain`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15fcd1a59d87bbe6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = if0fc942ef121545b(l, lid0, live, x0, 520u32, x1);
	} else {
		t0 = if0fc942ef121545b(l, lid0, live, x0, 528u32, x1.wrapping_sub(x2));
	}
	res = t0;
	return res;
}

/// `wv_room_value`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i161679ae21517bdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(384u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u64(t5, live);
	return res;
}

/// `wv_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i163593fe71dde785(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if ((x1) == (2u32)) {
		res = i12baef0a07bfcedf(l, lid0, live, x0, x2, x3);
		return res;
	}
	if ((x1) == (3u32)) {
		let t0 = i3c46e1469933f40d(l, lid0, live, x0);
		let t1: u32;
		if (((x3).wrapping_add(1u32)) < (t0)) {
			t1 = x3.wrapping_add(1u32);
		} else {
			t1 = 4294967295u32;
		}
		res = splat(t1);
		return res;
	}
	res = splat(4294967295u32);
	return res;
}

/// `merge_encsum_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16a52fa8c509d404(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i30d3db8d9022ddec(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i30d3db8d9022ddec(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `square_map_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i173eaf989860e8a8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i05c4c0f8f1915e02(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i05c4c0f8f1915e02(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_wide`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `runs_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1795bd3a2d78c4bf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	ifdd0dc4f49de63e6(l, lid0, live, x0, x1, x2);
}

/// `ic_run_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17b04bd68410dd2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) >= ((x0.wrapping_add(16usize) as *const u32).read_unaligned())) {
		t0 = ic222c997abfacc75(l, lid0, live, x0);
	} else {
		let t1 = ibe3b12774145c74b(l, lid0, live, x0);
		let t2 = i889334a4d0167dda(l, lid0, live, x2);
		let t3 = i8c3f977d400ef2df(l, lid0, live, t1, (x1 as u64).wrapping_mul(x2 as u64), t2);
		t0 = t3 as u32;
	}
	res = t0;
	return res;
}

/// `wv_list`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18020c1d9e92c5db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `ukl_atomic_or`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180af0dfdd45ddc3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(8 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(8 * r), x1[r]); }
	for j in 0..8 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((x0b as *mut u8).add(t1[j] as usize * 1) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180ca8d5ab5706b0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<1>) -> R<1> {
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
		let t6 = i53f67c9294f978b8(l, lid0, t0, x1b, x1i, x2, t5);
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t9[8 + j] as u64) << 32 | t9[j] as u64, (t10[8 + j] as u64) << 32 | t10[j] as u64);
				let t14: u64 = t13;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			let t15 = splat64(0u64);
			t7 = i9746db4fcee249a6(l, lid0, t0, t15, 0u32, x3, t6);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x3[r])));
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t18 = splat64(0u64);
	let t19 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t18, 0u32, x3, t19);
	x5 = i7c3f3de696de4968(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t20: R<1> = R([x3[0]]);
	let t21 = splat(x6);
	x7 = R([vandq_u32(t20[0], t21[0])]);
	let mut t22 = live;
	loop {
		let t23 = splat(if true { u32::MAX } else { 0 });
		t22 = R([vandq_u32(t22[0], t23[0])]);
		if !any(&t22) { break; }
		let t24: R<1>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t26[j] as usize).wrapping_mul(4)));
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
		} else {
			let t30: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
			let t31: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
			let t32 = cat_w(t30, t31);
			let t33 = splat64(x5 as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			t24 = i37864869d0862691(l, lid0, t22, t34);
		}
		x8 = t24;
		let t35 = Z1;
		let t36: R<1> = R([vceqq_u32(x8[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(t22[0], t36[0])]);
		{
			let t38 = splat(0i32 as u32);
			res = R([vbslq_u32(t37[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t37[0])]);
		}
		let t39: R<1> = R([vandq_u32(t22[0], live[0])]);
		if any(&t39) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t40 = t39;
			loop {
				let t41 = ix_on(t40, x1i);
				let t42 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t41, 80);
				let t43 = splat(x10);
				let t44: R<1> = R([vcltq_u32(t43[0], t42[0])]);
				let t45: R<1> = R([vandq_u32(t44[0], x9[0])]);
				t40 = R([vandq_u32(t40[0], t45[0])]);
				if !any(&t40) { break; }
				let t46 = splat(1u32);
				let t47: R<1> = R([vsubq_u32(x8[0], t46[0])]);
				let t48: R<2>;
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
					let mut t51 = [0u32; 16];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a0, t50[j], x10);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					let t55 = splat64(a0 as usize as u64);
					let t56 = splat(x10);
					t48 = ida10d64194e4ab8c(l, lid0, t40, t55, t47, t56);
				}
				let t57 = splat(x10);
				let t58 = i53f67c9294f978b8(l, lid0, t40, x1b, x1i, x2, t57);
				let t59 = eq64(t48, t58);
				x9 = R([vbslq_u32(t40[0], t59[0], x9[0])]);
				let t60: R<1> = R([vandq_u32(t40[0], live[0])]);
				let t61 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t62: R<1> = R([vandq_u32(t39[0], x9[0])]);
			if any(&t62) {
				let t63: R<1>;
				let t64 = bits(&t62);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t66 = [0u32; 8];
					let mut t67 = t64;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), a0, t65[j]);
						t66[j] = t68 as u32;
					}
					t63 = core::mem::transmute::<[u32; 8], R<1>>(t66);
				} else {
					let t69 = splat64(a0 as usize as u64);
					t63 = icf1759c879d72208(l, lid0, t62, t69, x7);
				}
				res = R([vbslq_u32(t62[0], t63[0], res[0])]);
				live = R([vbicq_u32(live[0], t62[0])]);
			}
		}
		let t70: R<1> = R([vandq_u32(t22[0], live[0])]);
		let t71 = splat(1u32);
		let t72: R<1> = R([vaddq_u32(x7[0], t71[0])]);
		let t73 = splat(x6);
		x7 = R([vandq_u32(t72[0], t73[0])]);
		t22 = R([vandq_u32(t22[0], live[0])]);
	}
	res
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i181ba078c8f3faeb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i061bd83fd2f3be87(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i061bd83fd2f3be87(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_encsum_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18abce3cfdd2851d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3a552e4c8260414d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3a552e4c8260414d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18aeeecc77a5de85(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5fd46182117becb4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5fd46182117becb4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `replace_rows_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18b31b0c3312cd5e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13: *const u8 = t12.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			iab393d33c61eec29(l, lid0, live, t11, t13);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18bd3816eefd2f18(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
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
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `wv_add64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18dd5391171cd949(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) {
	let mut x3 = Z1;
	let mut live = k;
	let t0 = x0 + splat64(x1 as u64);
	x3 = i71bb1b75f391f696(l, lid0, live, t0, x2);
	let t1: R<1> = R([vaddq_u32(x3[0], x2[0])]);
	let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = x0 + splat64(x1 as u64);
		let t5 = t4 + splat64(4u64);
		let t6 = splat(1u32);
		let t7 = i71bb1b75f391f696(l, lid0, t3, t5, t6);
	}
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i190e9ae4ce8c7bf1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, x2);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = id5fca817e27ac488(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = i021962cfc8765814(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = id54357cdfcf8d192(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ibda2be0d5585d43e(l, lid0, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t9 = i8912502233fac193(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	{
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x7[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `chains_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i192ff2c97e23b13c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i49b9bc60d0ff60ed(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i49b9bc60d0ff60ed(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1949ce74b563d1ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `by_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19643f5bde274112(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i4e99dd696fd2ddd3(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i4e99dd696fd2ddd3(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			let t8 = lt64s(x4, x5);
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}


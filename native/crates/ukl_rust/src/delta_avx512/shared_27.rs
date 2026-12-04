//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ff0ac6b050930fb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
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
	let t11 = idbf4412268f56609(l, lid0, live, x0, t0.as_ptr());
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
			let t17 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
			let t18: R<1> = R([vcltq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(t16[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(t14[0], t19[0])]);
			let mut t21: R<1> = t19;
			if any(&t20) {
				let t22 = ix_on(t20, x5);
				let t23 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t22, 1);
				let t24: R<1>;
				let t25 = bits(&t20);
				if t25.count_ones() <= 2 {
					let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t27 = [0u32; 16];
					let mut t28 = t25;
					while t28 != 0 {
						let j = t28.trailing_zeros() as usize;
						t28 &= t28 - 1;
						let t29 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t26[j]);
						t27[j] = t29;
					}
					t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
				} else {
					let t30 = splat64(x0 as usize as u64);
					t24 = i046cb95311d890c8(l, lid0, t20, t30, x5);
				}
				let t31: R<1> = R([vceqq_u32(t23[0], t24[0])]);
				t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
			}
			t14 = R([vandq_u32(t14[0], t21[0])]);
			if !any(&t14) { break; }
			let t32 = x5;
			x5 = R([vsubq_u32(x5[0], t14[0])]);
		}
		x6 = 0u32;
		let mut t33 = live;
		loop {
			let mut t34 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
			if (((x6) < (2u32))) {
				let t35 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
				t34 = R([vcltq_u32(x5[0], t35[0])]);
			}
			t33 = R([vandq_u32(t33[0], t34[0])]);
			if !any(&t33) { break; }
			let mut t36 = Z1;
			let mut t37: bool = x6 == 1u32;
			if t37 {
				t37 = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t38: bool = t37;
			if t38 {
				t38 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
			}
			let mut t39: bool = t38;
			if t39 {
				t39 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
			}
			if t39 {
				let t40: R<1>;
				let t41 = bits(&t33);
				if t41.count_ones() <= 2 {
					let mut t42 = [0u32; 16];
					let mut t43 = t41;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, 0u32);
						t42[j] = t44;
					}
					t40 = core::mem::transmute::<[u32; 16], R<1>>(t42);
				} else {
					let t45 = ia5c16cbc3ac1a6ed(l, lid0, t33, x0, 0u32);
					t40 = splat(t45);
				}
				let t46: R<2>;
				let t47 = bits(&t33);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t40);
					let mut t49 = [0u32; 32];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t48[j]);
						let t52: u64 = t51 as usize as u64;
						t49[j] = t52 as u32;
						t49[16 + j] = (t52 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 32], R<2>>(t49);
				} else {
					let t53 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
					t46 = i227c51ba3514b5aa(l, lid0, t33, t53, t40);
				}
				x7 = t46;
				let t54 = addrs_w(x7, t33);
				let t55 = ne64(x7, splat64(0u64));
				let t56: R<1> = R([vandq_u32(t33[0], t55[0])]);
				if any(&t56) {
					let t57: R<2>;
					let t58 = bits(&t56);
					if t58.count_ones() <= 2 {
						let mut t59 = [0u32; 32];
						let mut t60 = t58;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, 0u32);
							let t62: u64 = t61 as u64;
							t59[j] = t62 as u32;
							t59[16 + j] = (t62 >> 32) as u32;
						}
						t57 = core::mem::transmute::<[u32; 32], R<2>>(t59);
					} else {
						let t63 = ibbf8b7bab701af3c(l, lid0, t56, x0, 0u32);
						t57 = splat64(t63 as u64);
					}
					let t64 = icba029c2629288b7(l, lid0, t56, x7, t57);
					let t65 = iota(0u32);
					let t66 = ix_on(t56, t65);
					let t67 = ld_u32((t64.as_ptr() as *const u8) as *const u8, t66, 8);
					x8_0 = R([vbslq_u32(t56[0], t67[0], x8_0[0])]);
					let t68 = ix_on(t56, t65);
					let t69 = ld_u32((t64.as_ptr() as *const u8).wrapping_add(4) as *const u8, t68, 8);
					x8_4 = R([vbslq_u32(t56[0], t69[0], x8_4[0])]);
					if any(&t56) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(5u32); }
					let t70 = x7 + splat64(136u64);
					let t71: [usize; 16] = core::array::from_fn(|j| t54[j].wrapping_add(136u64 as u64 as usize));
					let t72 = t70 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
					let t73: u64 = 1i64 as u64;
					let t74 = splat(t73 as u32);
					let t75 = splat((t73 >> 32) as u32);
					let (mut t76xl, mut t76xh, mut t76yl, mut t76yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
					vst1q_u32(t76xl.as_mut_ptr().add(0), t72[0]); vst1q_u32(t76xh.as_mut_ptr().add(0), t72[1]); vst1q_u32(t76yl.as_mut_ptr().add(0), t74[0]); vst1q_u32(t76yh.as_mut_ptr().add(0), t75[0]);
					for j in 0..16 { let q = (((t76xh[j] as u64) << 32 | t76xl[j] as u64) as i64).checked_div(((t76yh[j] as u64) << 32 | t76yl[j] as u64) as i64).unwrap_or(0) as u64; t76xl[j] = q as u32; t76xh[j] = (q >> 32) as u32; }
					let t77: R<1> = R([vld1q_u32(t76xl.as_ptr().add(0))]);
					let t78: R<1> = R([vld1q_u32(t76xh.as_ptr().add(0))]);
					let t79 = cat_w(t77, t78);
					let t80: R<1> = R([t79[0]]);
					let t81 = bits(&t56);
					if t81 != 0 {
					    let j = 31 - t81.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t80)[j]);
					}
					let t82 = bits(&t56);
					if t82 != 0 {
					    let j = 31 - t82.leading_zeros() as usize;
					    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x8_0)[j]);
					}
					let t83 = bits(&t56);
					if t83 != 0 {
					    let j = 31 - t83.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x8_4)[j]);
					}
					live = R([vbicq_u32(live[0], t56[0])]);
				}
			}
			let t84: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t36[0])]);
			if any(&t84) {
				x9 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t84);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 16];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t0.as_ptr());
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t87);
				} else {
					let t90 = id58af15ebada9a13(l, lid0, t84, t0.as_ptr());
					t85 = splat(t90);
				}
				x10 = t85;
				let mut t91 = t84;
				loop {
					let t92 = splat(x9);
					let t93: R<1> = R([vcltq_u32(t92[0], x10[0])]);
					t91 = R([vandq_u32(t91[0], t93[0])]);
					if !any(&t91) { break; }
					let mut t94 = Z1;
					let t95: R<2>;
					let t96 = bits(&t91);
					if t96.count_ones() <= 2 {
						let mut t97 = [0u32; 32];
						let mut t98 = t96;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
							let t100: u64 = t99 as usize as u64;
							t97[j] = t100 as u32;
							t97[16 + j] = (t100 >> 32) as u32;
						}
						t95 = core::mem::transmute::<[u32; 32], R<2>>(t97);
					} else {
						let t101 = i2c591d154bbbacce(l, lid0, t91, t0.as_ptr(), x9);
						t95 = splat64(t101 as usize as u64);
					}
					x11 = t95;
					let t102 = addrs_w(x11, t91);
					let t103 = x11 + splat64(0u64);
					let t104: [usize; 16] = core::array::from_fn(|j| t102[j].wrapping_add(0u64 as u64 as usize));
					x12 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
					let t105 = x11 + splat64(4u64);
					let t106: [usize; 16] = core::array::from_fn(|j| t102[j].wrapping_add(4u64 as u64 as usize));
					x13 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
					let t107: R<1>;
					if ((x6) == (0u32)) {
						let t108 = splat(2u32);
						let t109: R<1> = R([vceqq_u32(x13[0], t108[0])]);
						let t110 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t111: R<1> = R([vcgeq_u32(x12[0], t110[0])]);
						let t112: R<1> = R([vandq_u32(t109[0], t111[0])]);
						t107 = R([vshrq_n_u32::<31>(t112[0])]);
					} else {
						let t113: R<1> = R([vceqq_u32(x13[0], t13[0])]);
						let t114 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t115: R<1> = R([vceqq_u32(x12[0], t114[0])]);
						let t116: R<1> = R([vandq_u32(t113[0], t115[0])]);
						t107 = R([vshrq_n_u32::<31>(t116[0])]);
					}
					x14 = R([vtstq_u32(t107[0], t107[0])]);
					x15 = 0u32;
					let mut t117 = t91;
					loop {
						let t118: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(136usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[0])]);
						t117 = R([vandq_u32(t117[0], t118[0])]);
						if !any(&t117) { break; }
						let t119: R<1>;
						let t120 = bits(&t117);
						if t120.count_ones() <= 2 {
							let t121 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
							let mut t122 = [0u32; 16];
							let mut t123 = t120;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t121[16 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, x15);
								t122[j] = t124;
							}
							t119 = core::mem::transmute::<[u32; 16], R<1>>(t122);
						} else {
							let t125 = splat(x15);
							t119 = i71630803d8011a34(l, lid0, t117, x11, t125);
						}
						let t126: R<1>;
						let t127 = bits(&t117);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 16];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x15);
								t128[j] = t130;
							}
							t126 = core::mem::transmute::<[u32; 16], R<1>>(t128);
						} else {
							let t131 = ia5c16cbc3ac1a6ed(l, lid0, t117, x0, x15);
							t126 = splat(t131);
						}
						let t132: R<1> = R([vceqq_u32(t119[0], t126[0])]);
						x14 = R([vbslq_u32(t117[0], t132[0], x14[0])]);
						let t133: R<1> = R([vandq_u32(t117[0], live[0])]);
						let t134 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t135: R<1> = R([vmvnq_u32(x14[0])]);
					let t136: R<1> = R([vandq_u32(t91[0], t135[0])]);
					if any(&t136) {
						t94 = R([vorrq_u32(t94[0], t136[0])]);
					}
					let t137: R<1> = R([vbicq_u32(vandq_u32(t91[0], live[0]), t94[0])]);
					if any(&t137) {
						if ((x6) == (0u32)) {
							if any(&t137) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
							let t138 = splat64(x0 as usize as u64);
							iefbd6f1376c69a03(l, lid0, t137, t138, x11);
							live = R([vbicq_u32(live[0], t137[0])]);
						}
						let t139: R<1> = R([vbicq_u32(vandq_u32(t137[0], live[0]), t94[0])]);
						if any(&t139) {
							x16 = splat64(2611923443488327891u64);
							x17 = 0u32;
							loop {
								if !(x17 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
								let t140: R<2>;
								let t141 = bits(&t139);
								if t141.count_ones() <= 2 {
									let mut t142 = [0u32; 32];
									let mut t143 = t141;
									while t143 != 0 {
										let j = t143.trailing_zeros() as usize;
										t143 &= t143 - 1;
										let t144 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, x17);
										let t145: u64 = t144 as u64;
										t142[j] = t145 as u32;
										t142[16 + j] = (t145 >> 32) as u32;
									}
									t140 = core::mem::transmute::<[u32; 32], R<2>>(t142);
								} else {
									let t146 = ibbf8b7bab701af3c(l, lid0, t139, x0, x17);
									t140 = splat64(t146 as u64);
								}
								let t147: R<2>;
								let t148 = bits(&t139);
								if t148.count_ones() <= 2 {
									let t149 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
									let t150 = core::mem::transmute::<R<2>, [u32; 32]>(t140);
									let mut t151 = [0u32; 32];
									let mut t152 = t148;
									while t152 != 0 {
										let j = t152.trailing_zeros() as usize;
										t152 &= t152 - 1;
										let t153 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t149[16 + j] as u64) << 32 | t149[j] as u64, (t150[16 + j] as u64) << 32 | t150[j] as u64);
										let t154: u64 = t153;
										t151[j] = t154 as u32;
										t151[16 + j] = (t154 >> 32) as u32;
									}
									t147 = core::mem::transmute::<[u32; 32], R<2>>(t151);
								} else {
									let t155 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
									t147 = i9746db4fcee249a6(l, lid0, t139, t155, 0u32, x16, t140);
								}
								x16 = t147;
								let t156 = x17;
								x17 = x17.wrapping_add(1u32);
							}
							let t157: R<2>;
							let t158 = bits(&t139);
							if t158.count_ones() <= 2 {
								let t159 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let mut t160 = [0u32; 32];
								let mut t161 = t158;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t159[16 + j] as u64) << 32 | t159[j] as u64);
									let t163: u64 = t162;
									t160[j] = t163 as u32;
									t160[16 + j] = (t163 >> 32) as u32;
								}
								t157 = core::mem::transmute::<[u32; 32], R<2>>(t160);
							} else {
								let t164 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t157 = ic27d7adb93d375ca(l, lid0, t139, t164, 0u32, x9, x16);
							}
							x18 = t157;
							if any(&t139) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(1u32); }
							if any(&t139) { (x0.wrapping_add(156usize) as *mut u32).write_unaligned(x9); }
							let t165 = shr64(x18, 32u64 as u32);
							let t166: R<1> = R([t165[0]]);
							let t167 = bits(&t139);
							if t167 != 0 {
							    let j = 31 - t167.leading_zeros() as usize;
							    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t166)[j]);
							}
							let t168: R<1> = R([x18[0]]);
							let t169 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
							let t170: R<1> = R([vaddq_u32(t169[0], t168[0])]);
							let t171 = bits(&t139);
							if t171 != 0 {
							    let j = 31 - t171.leading_zeros() as usize;
							    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t170)[j]);
							}
							live = R([vbicq_u32(live[0], t139[0])]);
						}
					}
					let t172: R<1> = R([vandq_u32(t91[0], live[0])]);
					let t173 = x9;
					x9 = x9.wrapping_add(1u32);
					t91 = R([vandq_u32(t91[0], live[0])]);
				}
			}
			let t174: R<1> = R([vandq_u32(t33[0], live[0])]);
			let t175 = x6;
			x6 = x6.wrapping_add(1u32);
			t33 = R([vandq_u32(t33[0], live[0])]);
		}
		if any(&live) {
			let t176: R<1> = R([vceqq_u32(x5[0], t13[0])]);
			let t177: R<1> = R([vandq_u32(live[0], t176[0])]);
			{
				live = R([vbicq_u32(live[0], t177[0])]);
			}
			if any(&live) {
				x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
				x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
				let mut t178 = live;
				loop {
					let t179: R<1> = R([vcltq_u32(x19[0], x20[0])]);
					t178 = R([vandq_u32(t178[0], t179[0])]);
					if !any(&t178) { break; }
					let t180: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					x21 = R([vshlq_u32(t180[0], vdupq_n_s32(-1))]);
					let t181 = splat64(x0 as usize as u64);
					let t182 = i72b07e6ed00a2552(l, lid0, t178, t181, t0.as_ptr(), x21, x5);
					let t183 = splat(0i32 as u32);
					let t184: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t182[0]), vreinterpretq_s32_u32(t183[0]))]);
					let t185: R<1> = R([vandq_u32(t178[0], t184[0])]);
					{
						let t186 = splat(1u32);
						let t187: R<1> = R([vaddq_u32(x21[0], t186[0])]);
						x19 = R([vbslq_u32(t185[0], t187[0], x19[0])]);
					}
					let t188: R<1> = R([vbicq_u32(t178[0], t184[0])]);
					{
						x20 = R([vbslq_u32(t188[0], x21[0], x20[0])]);
					}
				}
				(x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32);
				let t189 = bits(&live);
				if t189 != 0 {
				    let j = 31 - t189.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x5)[j]);
				}
				let t190 = bits(&live);
				if t190 != 0 {
				    let j = 31 - t190.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x19)[j]);
				}
			}
		}
	}
}

/// `wv_xbound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i900f18da6f30a6e3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 88);
	x3 = i4e7f85ed6c92bde8(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(x2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = Z1;
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13: R<1> = R([vceqq_u32(x3[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 88);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t21 = [0u32; 16];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t24 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				t17 = ie2eafda16d6e3230(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25: R<1> = R([vcneq_u32(x4[0], t8[0])]);
			let t26: R<1> = R([vandq_u32(t14[0], t25[0])]);
			if any(&t26) {
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t30 = [0u32; 16];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
				} else {
					t27 = i9f7bdbe58f46332b(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t40 = if8f43676eb316925(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = i0c267048319444d5(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41: R<1> = R([vcltq_u32(x5[0], x6[0])]);
				let mut t42 = Z1;
				let t43: R<1> = R([vandq_u32(t26[0], t41[0])]);
				let t44: R<1> = R([vbicq_u32(t26[0], t41[0])]);
				{
					let t45: R<1> = R([vsubq_u32(x6[0], x5[0])]);
					t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
				}
				{
					let t46 = Z1;
					t42 = R([vbslq_u32(t44[0], t46[0], t42[0])]);
				}
				res = R([vbslq_u32(t26[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
			let t47: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t47) {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 16];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t53 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t48 = i8e38b58981893d2e(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54: R<1> = R([vmvnq_u32(t48[0])]);
				let t55: R<1> = R([vandq_u32(t47[0], t54[0])]);
				{
					let t56 = Z1;
					res = R([vbslq_u32(t55[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(live[0], t13[0])]);
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 88);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 88);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 88);
			let t64: R<1>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t63);
				let mut t68 = [0u32; 16];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
				let mut t79 = [0u32; 16];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 16], R<1>>(t79);
			} else {
				t74 = i23753609bf7f5270(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 88);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t88 = [0u32; 16];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t91 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
			} else {
				t84 = i633422854b9495ab(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = i4996d63ed7f02f92(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
			}
			{
				let t97 = Z1;
				t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
			}
			x9 = t93;
			let t98: R<1> = R([vceqq_u32(x7[0], t8[0])]);
			let t99: R<1> = R([vandq_u32(t57[0], t98[0])]);
			{
				res = R([vbslq_u32(t99[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t99[0])]);
			}
			let t100: R<1> = R([vandq_u32(t57[0], live[0])]);
			if any(&t100) {
				let t101 = splat(4u32);
				let t102: R<1> = R([vceqq_u32(x3[0], t101[0])]);
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 88);
					let t107: R<1>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t111 = [0u32; 16];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[16 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 16], R<1>>(t111);
					} else {
						t107 = i5fc9e3d704c246fd(l, lid0, t103, t106, x2, 2u32);
					}
					let t114: R<1> = R([vceqq_u32(t107[0], t8[0])]);
					t104 = R([vbslq_u32(t103[0], t114[0], t104[0])]);
				}
				let t115: R<1> = R([vandq_u32(t100[0], t104[0])]);
				{
					let t116 = Z1;
					res = R([vbslq_u32(t115[0], t116[0], res[0])]);
					live = R([vbicq_u32(live[0], t115[0])]);
				}
				let t117: R<1> = R([vandq_u32(t100[0], live[0])]);
				if any(&t117) {
					let t118 = i154a7fcf988cb78a(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = bits(&t117);
					if t119.count_ones() <= 2 {
						let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t122 = t119;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i8e574a2edd9c500c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t123, t120[j], t121[j]);
						}
					} else {
						let t124 = iota(0u32);
						let t125: R<1> = R([vmulq_u32(t124[0], vdupq_n_u32(200))]);
						let t126: R<1> = R([vmulhiq_u32(t124[0], vdupq_n_u32(200))]);
						let t127 = cat_w(lo(t125), lo(t126));
						let t128 = splat64((t118.as_ptr() as *const u8) as usize as u64) + t127;
						let t129 = cat_w(lo(t128), hi(t128));
						id8a37b01425f85c3(l, lid0, t117, x0b, x0i, t129, x2, x8);
					}
					let t130 = ifeccffef122ed72e(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t131: R<1> = R([vaddq_u32(t130[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t131[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t132 = ix_on(live, t0);
			let t133 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t132, 88);
			let t134: R<1>;
			let t135 = bits(&live);
			if t135.count_ones() <= 2 {
				let t136 = core::mem::transmute::<R<2>, [u32; 32]>(t133);
				let t137 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t138 = [0u32; 16];
				let mut t139 = t135;
				while t139 != 0 {
					let j = t139.trailing_zeros() as usize;
					t139 &= t139 - 1;
					let t140 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t136[16 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
					t138[j] = t140;
				}
				t134 = core::mem::transmute::<[u32; 16], R<1>>(t138);
			} else {
				t134 = i5fc9e3d704c246fd(l, lid0, live, t133, x2, 2u32);
			}
			x11 = t134;
			let t141 = ix_on(live, t0);
			let t142 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t141, 88);
			let t143: R<1>;
			let t144 = bits(&live);
			if t144.count_ones() <= 2 {
				let t145 = core::mem::transmute::<R<2>, [u32; 32]>(t142);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t147 = [0u32; 16];
				let mut t148 = t144;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t145[16 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], 3u32);
					t147[j] = t149;
				}
				t143 = core::mem::transmute::<[u32; 16], R<1>>(t147);
			} else {
				t143 = i5fc9e3d704c246fd(l, lid0, live, t142, x2, 3u32);
			}
			x12 = t143;
			let t150 = ix_on(live, t0);
			let t151 = ld_u64(x0b as *const u8, t150, 88);
			let t152: R<1>;
			let t153 = bits(&live);
			if t153.count_ones() <= 2 {
				let t154 = core::mem::transmute::<R<2>, [u32; 32]>(t151);
				let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t156 = [0u32; 16];
				let mut t157 = t153;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t154[16 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, t155[j]);
					t156[j] = vgetq_lane_u32::<0>(t158[0]);
				}
				t152 = core::mem::transmute::<[u32; 16], R<1>>(t156);
			} else {
				t152 = i1076c85d08a18ff8(l, lid0, live, t151, x11);
			}
			x13 = t152;
			let t159 = ix_on(live, t0);
			let t160 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t159, 88);
			let t161: R<1>;
			let t162 = bits(&live);
			if t162.count_ones() <= 2 {
				let t163 = core::mem::transmute::<R<2>, [u32; 32]>(t160);
				let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t165 = [0u32; 16];
				let mut t166 = t162;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t163[16 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j]);
					t165[j] = if t167 { u32::MAX } else { 0 };
				}
				t161 = core::mem::transmute::<[u32; 16], R<1>>(t165);
			} else {
				t161 = i9b718872bf565273(l, lid0, live, t160, x1);
			}
			let mut t168 = Z1;
			let t169: R<1> = R([vandq_u32(live[0], t161[0])]);
			let t170: R<1> = R([vbicq_u32(live[0], t161[0])]);
			{
				let t171 = splat((-1i32) as u32);
				t168 = R([vbslq_u32(t169[0], t171[0], t168[0])]);
			}
			{
				let t172 = splat(1i32 as u32);
				t168 = R([vbslq_u32(t170[0], t172[0], t168[0])]);
			}
			x14 = t168;
			let t173: R<1>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 16];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i01089102cb6f5ae7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
					t175[j] = vgetq_lane_u32::<0>(t177[0]);
				}
				t173 = core::mem::transmute::<[u32; 16], R<1>>(t175);
			} else {
				t173 = ib4d838bf73f2190d(l, lid0, live, x0b, x0i);
			}
			x15 = t173;
			let t178: R<1>;
			let t179 = bits(&live);
			if t179.count_ones() <= 2 {
				let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
				let t181 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t182 = [0u32; 16];
				let mut t183 = t179;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t185 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t184, t180[j] as i32, t181[j] != 0);
					t182[j] = if t185 { u32::MAX } else { 0 };
				}
				t178 = core::mem::transmute::<[u32; 16], R<1>>(t182);
			} else {
				t178 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t178;
			let t186: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t187: R<1>;
			let t188 = bits(&live);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<1>, [u32; 16]>(t186);
				let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t191 = [0u32; 16];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t194 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t193, t189[j] as i32, t190[j] != 0);
					t191[j] = if t194 { u32::MAX } else { 0 };
				}
				t187 = core::mem::transmute::<[u32; 16], R<1>>(t191);
			} else {
				t187 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t186, x15);
			}
			x17 = t187;
			let t195: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t196: R<1> = R([vandq_u32(live[0], t195[0])]);
			if any(&t196) {
				let t197: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t198: R<1> = R([vmvnq_u32(x17[0])]);
				let t199: R<1> = R([vorrq_u32(t197[0], t198[0])]);
				let t200: R<1> = R([vandq_u32(t196[0], t199[0])]);
				{
					let t201 = Z1;
					res = R([vbslq_u32(t200[0], t201[0], res[0])]);
					live = R([vbicq_u32(live[0], t200[0])]);
				}
				let t202: R<1> = R([vandq_u32(t196[0], live[0])]);
				if any(&t202) {
					let t203 = ix_on(t202, t0);
					let t204 = ld_u64(x0b as *const u8, t203, 88);
					let t205 = i0533ed96cd310afb(l, lid0, t202, t204, x11);
					let t206 = ifeccffef122ed72e(l, lid0, t202, t205.as_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t202[0], t206[0], res[0])]);
					live = R([vbicq_u32(live[0], t202[0])]);
				}
			}
			if any(&live) {
				let mut t207 = Z1;
				let t208: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t209: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t208) {
					let t210 = ix_on(t208, t0);
					let t211 = ld_u64(x0b as *const u8, t210, 88);
					let t212: R<1>;
					let t213 = bits(&t208);
					if t213.count_ones() <= 2 {
						let t214 = core::mem::transmute::<R<2>, [u32; 32]>(t211);
						let t215 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t216 = [0u32; 16];
						let mut t217 = t213;
						while t217 != 0 {
							let j = t217.trailing_zeros() as usize;
							t217 &= t217 - 1;
							let t218 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t214[16 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, t215[j]);
							t216[j] = vgetq_lane_u32::<0>(t218[0]);
						}
						t212 = core::mem::transmute::<[u32; 16], R<1>>(t216);
					} else {
						t212 = i1076c85d08a18ff8(l, lid0, t208, t211, x12);
					}
					let t219: R<1> = R([vsubq_u32(t212[0], x13[0])]);
					t207 = R([vbslq_u32(t208[0], t219[0], t207[0])]);
				}
				{
					let t220 = Z1;
					t207 = R([vbslq_u32(t209[0], t220[0], t207[0])]);
				}
				x19 = t207;
				let t221: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t222: R<1> = R([vmvnq_u32(x17[0])]);
				let t223: R<1> = R([vorrq_u32(t221[0], t222[0])]);
				let t224: R<1> = R([vandq_u32(live[0], t223[0])]);
				{
					res = R([vbslq_u32(t224[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t224[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t225 = live;
					loop {
						let t226: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t227: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
						t225 = R([vandq_u32(t225[0], t228[0])]);
						if !any(&t225) { break; }
						let t229 = ix_on(t225, t0);
						let t230 = ld_u64(x0b as *const u8, t229, 88);
						let t231 = i134db8613b1ab0de(l, lid0, t225, t230, x20);
						let t232 = iota(0u32);
						let t233 = ix_on(t225, t232);
						let t234 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t233, 80);
						x20 = R([vbslq_u32(t225[0], t234[0], x20[0])]);
					}
					let t235: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t236: R<1> = R([vandq_u32(live[0], t235[0])]);
					{
						let t237: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t236[0], t237[0], res[0])]);
						live = R([vbicq_u32(live[0], t236[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t238 = live;
						loop {
							let t239: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t238 = R([vandq_u32(t238[0], t239[0])]);
							if !any(&t238) { break; }
							let t240 = ix_on(t238, t0);
							let t241 = ld_u64(x0b as *const u8, t240, 88);
							let t242 = i134db8613b1ab0de(l, lid0, t238, t241, x20);
							let t243: R<1>;
							let t244 = bits(&t238);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 16];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247: *const u8 = ((t242.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t248 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t247);
									t245[j] = t248;
								}
								t243 = core::mem::transmute::<[u32; 16], R<1>>(t245);
							} else {
								t243 = i042de1e4b481dca5(l, lid0, t238, t242.as_ptr() as *const u8, 0u32);
							}
							let t249: R<1> = R([vaddq_u32(x19[0], t243[0])]);
							x19 = R([vbslq_u32(t238[0], t249[0], x19[0])]);
							let t250 = iota(0u32);
							let t251 = ix_on(t238, t250);
							x20 = ld_u32((t242.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 80);
							let t252: R<1> = R([vandq_u32(t238[0], live[0])]);
						}
						res = R([vbslq_u32(live[0], x19[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90696a57ba59257a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i64eda2be7e4e2e2d(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = id7cf5ced22079a49(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i6a907a1fd05b018b(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i3875a2bc9f07d6cd(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `stats_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90881fc96c8a172c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 120]; 16] {
	let mut x2 = [[0u8; 120]; 16];
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res: [[u8; 120]; 16] = [[0u8; 120]; 16];
	if !any(&live) { return res; }
	x3 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let t0 = ie3ca8e513f38f25e(l, lid0, live, x0b, x0i, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 80); } }
	let t2 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	let t7 = splat(t6);
	let t8 = words1(t4);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = i5f24ed675e925d7d(l, lid0, live, x1);
	let t10 = splat(t9);
	let t11 = words1(t4);
	stj_u32(live, t10, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t4);
	stj_u32(live, x3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 120));
	let t13 = splat(6u32);
	let t14 = words1(t4);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 120));
	let t15 = splat(2u32);
	let t16 = words1(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u8).add(t16[j] as usize * 120));
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t17: R<1>;
		if ((x4) == (0u32)) {
			t17 = ie664a4a234e76455(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32);
		} else {
			let t18 = ix_on(live, t4);
			let t19 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 120);
			let t20 = splat64(x1 as usize as u64);
			t17 = i3f17f166ad8bc938(l, lid0, live, t20, t19);
		}
		let t21 = splat(1024u32);
		let t22: R<1> = R([vaddq_u32(t17[0], t21[0])]);
		let t23 = splat(1u32);
		let t24: R<1> = R([vsubq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vshlq_u32(t24[0], vdupq_n_s32(-10))]);
		let t26 = words1(t4);
		stj_u32(live, t25, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t26[j] as usize * 120));
		let t27 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	for j in 0..16 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `ic_run_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9093d58b20966ed4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(12u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(16u64);
	let t2 = lda_u32(t1, live);
	let t3: R<1> = R([vcgeq_u32(x1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic222c997abfacc75(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i2e9b44fd035b876b(l, lid0, t5, x0);
		}
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t13: R<2>;
		let t14 = bits(&t6);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t16 = [0u32; 32];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8);
				let t19: u64 = t18 as usize as u64;
				t16[j] = t19 as u32;
				t16[16 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t16);
		} else {
			t13 = ibb3056cac68f2731(l, lid0, t6, x0);
		}
		let t20: R<1> = R([x1[0]]);
		let t21: R<1> = R([x2[0]]);
		let t22 = cat_w(t20, Z1) * cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t26 = [0u32; 32];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t25[j]);
				let t29: u64 = t28;
				t26[j] = t29 as u32;
				t26[16 + j] = (t29 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 32], R<2>>(t26);
		} else {
			t23 = i5ea57dfc800e1234(l, lid0, t6, x2);
		}
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t22);
			let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
			let mut t35 = [0u32; 32];
			let mut t36 = t31;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, (t33[16 + j] as u64) << 32 | t33[j] as u64, (t34[16 + j] as u64) << 32 | t34[j] as u64);
				let t38: u64 = t37;
				t35[j] = t38 as u32;
				t35[16 + j] = (t38 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t35);
		} else {
			t30 = i800022d4b7c7e079(l, lid0, t6, t13, t22, t23);
		}
		let t39: R<1> = R([t30[0]]);
		t4 = R([vbslq_u32(t6[0], t39[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `r64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90a502af94061c4f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(63u32) & (!63u32);
	return res;
}

/// `xctx`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90ca076c0962a76e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [[u8; 120]; 16] {
	let mut x3 = [[0u8; 120]; 16];
	let mut live = k;
	let mut res: [[u8; 120]; 16] = [[0u8; 120]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 104);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t4[j] as usize * 120));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t6[j] as usize * 120));
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t7, 104);
	let t9 = words1(t3);
	stj_u32(live, t8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x1b.wrapping_add(220u64 as usize) as *const u8, t11, 312);
	let t13 = words1(t3);
	stj_u32(live, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t13[j] as usize * 120));
	let t14 = ix_on(live, t10);
	let t15 = ld_u32(x1b.wrapping_add(228u64 as usize) as *const u8, t14, 312);
	let t16 = splat(1u32);
	let t17: R<1> = R([vsubq_u32(t15[0], t16[0])]);
	let t18 = words1(t3);
	stj_u32(live, t17, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t18[j] as usize * 120));
	let t19 = ix_on(live, t10);
	let t20 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t19, 312);
	let t21 = words1(t3);
	stj_u32(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t21[j] as usize * 120));
	let t22 = ix_on(live, t10);
	let t23 = ld_u32(x1b as *const u8, t22, 312);
	let t24 = words1(t3);
	stj_u32(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t24[j] as usize * 120));
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(216u64 as usize) as *const u8, t25, 312);
	let t27 = splat(112u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = splat64(x2 as usize as u64);
	let t30 = i9b1c3f4b861184ea(l, lid0, live, t29, t28, 8u32);
	let t31 = words1(t3);
	stj_u32(live, t30, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t31[j] as usize * 120));
	let t32 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t32[j] != 0 { core::ptr::copy((x1b.wrapping_add(232u64 as usize) as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(312)), ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 80); } }
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `sk_vlen`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90dca857219f549d(l: &Launch, lid0: u32, k: R<1>, mut x0: R<2>) -> R<1> {
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut x0_j: u64 = (t3[16 + j] as u64) << 32 | t3[j] as u64;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words2(x0);
				t6[j] = x0_j as u32;
				t6[16 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs2(t6);
				let mut t7 = words1(x1);
				t7[j] = x1_j as u32;
				x1 = regs1(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `wv_present`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90e91d9baa9eedc1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) -> R<1> {
	let mut x11: [R<2>; 16] = [Z2; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = R([vsubq_u32(t0[0], t1[0])]);
	x9 = i4d161fe0eda8cb85(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = i100cc1eab74b242c(l, lid0, live, x2b, x2i);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t4, 88);
	let t6: R<1> = R([t5[0]]);
	let t7 = lt64s(cat_w(t6, Z1), x9);
	let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t11 = i100cc1eab74b242c(l, lid0, live, x2b, x2i);
		}
		let t16 = ix_on(live, t3);
		let t17 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t16, 88);
		let t18: R<1> = R([t17[0]]);
		let t19 = eq64(x9, cat_w(t18, Z1));
		x10 = R([vandq_u32(t11[0], t19[0])]);
		x12 = 0u32;
		let mut t20 = live;
		loop {
			let t21 = splat(x12);
			let t22: R<1> = R([vcltq_u32(t21[0], x8[0])]);
			t20 = R([vandq_u32(t20[0], t22[0])]);
			if !any(&t20) { break; }
			let t23 = splat(x12);
			let t24 = i4d161fe0eda8cb85(l, lid0, t20, x0, x1, x3, x5, x6, t23);
			let t25 = (x12 as u64).wrapping_mul(8u64) as usize / 8;
			x11[t25] = R(core::array::from_fn(|r| vbslq_u32(t20[0], t24[r], x11[t25][r])));
			let t26: R<1> = R([vandq_u32(t20[0], live[0])]);
			let t27 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = i03317785fcf6650f(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x13[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t30[0], t31[0], res[0])]);
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t32 = splat(2147483648u32);
			let t33: R<1> = R([vandq_u32(x13[0], t32[0])]);
			let t34: R<1> = R([vcneq_u32(t33[0], t28[0])]);
			let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
			{
				let t36: R<1> = R([vmvnq_u32(x10[0])]);
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			if any(&live) {
				let t37 = splat(268435455u32);
				let t38: R<1> = R([vandq_u32(x13[0], t37[0])]);
				x14 = R([vsubq_u32(t38[0], t1[0])]);
				let t39: R<1> = R([vandq_u32(live[0], x7[0])]);
				let mut t40: R<1> = x7;
				if any(&t39) {
					let t41: R<1>;
					let t42 = bits(&t39);
					if t42.count_ones() <= 2 {
						let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t44 = [0u32; 16];
						let mut t45 = t42;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i652e6620f433241a(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t43[j]);
							t44[j] = t46;
						}
						t41 = core::mem::transmute::<[u32; 16], R<1>>(t44);
					} else {
						t41 = i9f7bdbe58f46332b(l, lid0, t39, x2b, x2i, x4);
					}
					let t47: R<1> = R([vcgeq_u32(x14[0], t41[0])]);
					t40 = R([vbslq_u32(t39[0], t47[0], t40[0])]);
				}
				let t48: R<1> = R([vandq_u32(live[0], t40[0])]);
				let mut t49: R<1> = t40;
				if any(&t48) {
					let t50: R<1>;
					let t51 = bits(&t48);
					if t51.count_ones() <= 2 {
						let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t53 = [0u32; 16];
						let mut t54 = t51;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t52[j]);
							t53[j] = t55;
						}
						t50 = core::mem::transmute::<[u32; 16], R<1>>(t53);
					} else {
						t50 = i96b5d874534095ab(l, lid0, t48, x2b, x2i, x4);
					}
					let t56: R<1> = R([vcltq_u32(x14[0], t50[0])]);
					t49 = R([vbslq_u32(t48[0], t56[0], t49[0])]);
				}
				let t57: R<1> = R([vandq_u32(live[0], t49[0])]);
				let mut t58: R<1> = t49;
				if any(&t57) {
					let t59: R<1>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let mut t61 = [0u32; 16];
						let mut t62 = t60;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i7f5df7cfa7757c6e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t61[j] = if t63 { u32::MAX } else { 0 };
						}
						t59 = core::mem::transmute::<[u32; 16], R<1>>(t61);
					} else {
						t59 = iadb7f030fcd238ef(l, lid0, t57, x2b, x2i);
					}
					let t64: R<1> = R([vbicq_u32(t57[0], t59[0])]);
					let mut t65: R<1> = t59;
					if any(&t64) {
						let t66: R<2>;
						let t67 = bits(&t64);
						if t67.count_ones() <= 2 {
							let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t70 = [0u32; 32];
							let mut t71 = t67;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t68[16 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t69[j]);
								let t73: u64 = t72 as usize as u64;
								t70[j] = t73 as u32;
								t70[16 + j] = (t73 >> 32) as u32;
							}
							t66 = core::mem::transmute::<[u32; 32], R<2>>(t70);
						} else {
							t66 = i38b11d8700c3f011(l, lid0, t64, x0, x2b, x2i, x4);
						}
						let t74: R<1>;
						let t75 = bits(&t64);
						if t75.count_ones() <= 2 {
							let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
							let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
							let mut t78 = [0u32; 16];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
								t78[j] = t80 as u32;
							}
							t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
						} else {
							t74 = i1c16358baa90b734(l, lid0, t64, t66, x14);
						}
						let t81 = splat(0i32 as u32);
						let t82: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t74[0]), vreinterpretq_s32_u32(t81[0]))]);
						t65 = R([vbslq_u32(t64[0], t82[0], t65[0])]);
					}
					t58 = R([vbslq_u32(t57[0], t65[0], t58[0])]);
				}
				res = R([vbslq_u32(live[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9140375daa475756(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i87df564d8dcf9441(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `chains_finish_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91473323a135a928(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae4bda76f6d9fe42(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae4bda76f6d9fe42(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_char`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i917c19a67cad7346(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(55296u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2 = splat(57344u32);
	let t3: R<1> = R([vcgeq_u32(x0[0], t2[0])]);
	let t4 = splat(1114111u32);
	let t5: R<1> = R([vcleq_u32(x0[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
	res = R([vorrq_u32(t1[0], t6[0])]);
	return res;
}

/// `wave_semi_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9197e03e8628eb75(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z1; 2];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if080c8f993050596(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 3u32);
		let t12 = splat(4294967295u32);
		let t13: R<1> = R([vceqq_u32(x13[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i556270d6317fc0ac(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i72c0e73c6dbf6f42(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 3u32);
			let t22 = splat(805306368u32);
			let t23: R<1> = R([vorrq_u32(t22[0], x15[0])]);
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i5eb6b67aede8ef98(l, lid0, live, t24, t0, t25);
			let t27 = words1(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `delta_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i919ded468555fc39(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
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
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t7 = [0u32; 32];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			t3 = ic267aa2fe6fa075e(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<1>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			t12 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t18: R<1> = R([vmvnq_u32(t12[0])]);
		let t19: R<1> = R([vandq_u32(t18[0], t0[0])]);
		if any(&t19) {
			let t20: R<1>;
			let t21 = bits(&t0);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				t20 = i26a900c89fcabc81(l, lid0, t0, x4);
			}
			let t26: R<1> = R([vaddq_u32(x2[0], t20[0])]);
			res = R([vbslq_u32(t0[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t0[0])]);
		}
		let t27: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t27) {
			let t28: R<1>;
			let t29 = bits(&t0);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t31 = [0u32; 16];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
			} else {
				t28 = ifffd04008e69d207(l, lid0, t0, x4);
			}
			let t34: R<1> = R([vaddq_u32(x2[0], t28[0])]);
			x2 = R([vbslq_u32(t0[0], t34[0], x2[0])]);
			let t35: R<1>;
			let t36 = bits(&t0);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t38 = [0u32; 16];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				t35 = i096028717b329210(l, lid0, t0, x4);
			}
			x3 = t35;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		return res;
	}
	res
}

/// `sk_estimate`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91a8523afa020d85(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<2> {
	let mut x3: u64 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = eq64(x2, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t1[0], t2[r], res[r])));
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		x3 = 256u64;
		let t3 = eq64(x0, splat64(0u64));
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			x4 = R(core::array::from_fn(|r| vbslq_u32(t4[0], x2[r], x4[r])));
		}
		let t5: R<1> = R([vbicq_u32(live[0], t3[0])]);
		{
			let t6 = Z1;
			let t7: R<1> = R([vcgtq_u32(x1[0], t6[0])]);
			let t8 = splat64(5u64.wrapping_mul(x3)) * x0;
			let t9 = ge64(t8, splat64(2u64.wrapping_mul(51756994932945512u64)));
			let t10: R<1> = R([vandq_u32(t7[0], t9[0])]);
			let t11: R<1> = R([vandq_u32(t5[0], t10[0])]);
			{
				let t12: R<1>;
				let t13 = bits(&t11);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 16];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16 = i5cdd584c9bcaa26f(l, lid0, splat(u32::MAX), x3);
						t14[j] = t16;
					}
					t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
				} else {
					let t17 = i5cdd584c9bcaa26f(l, lid0, t11, x3);
					t12 = splat(t17);
				}
				let t18: R<1> = R([t12[0]]);
				x5 = shl64(cat_w(t18, Z1), 30u64 as u32);
				let t19: R<2>;
				let t20 = bits(&t11);
				if t20.count_ones() <= 2 {
					let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t22 = [0u32; 32];
					let mut t23 = t20;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = ie602c99a527ef66b(l, lid0, splat(u32::MAX), (t21[j] as usize).wrapping_mul(1) as u64);
						let t25: u64 = t24;
						t22[j] = t25 as u32;
						t22[16 + j] = (t25 >> 32) as u32;
					}
					t19 = core::mem::transmute::<[u32; 32], R<2>>(t22);
				} else {
					t19 = i873b1ba40a39209f(l, lid0, t11, core::ptr::null::<u8>(), x1);
				}
				let t26 = x5 - t19;
				let t27 = t26 * splat64(11629080u64);
				let t28 = t27 + splat64(1u64.wrapping_shl(45u64 as u32));
				let t29 = shr64(t28, 46u64 as u32);
				x4 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t29[r], x4[r])));
			}
			let t30: R<1> = R([vbicq_u32(t5[0], t10[0])]);
			{
				let t31 = splat(2u32);
				let (mut t32xl, mut t32xh, mut t32yl, mut t32yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t32xl.as_mut_ptr().add(0), x0[0]); vst1q_u32(t32xh.as_mut_ptr().add(0), x0[1]); vst1q_u32(t32yl.as_mut_ptr().add(0), t31[0]); vst1q_u32(t32yh.as_mut_ptr().add(0), Z);
				for j in 0..16 { let q = (((t32xh[j] as u64) << 32 | t32xl[j] as u64) as u64).checked_div(((t32yh[j] as u64) << 32 | t32yl[j] as u64) as u64).unwrap_or(0) as u64; t32xl[j] = q as u32; t32xh[j] = (q >> 32) as u32; }
				let t33: R<1> = R([vld1q_u32(t32xl.as_ptr().add(0))]);
				let t34: R<1> = R([vld1q_u32(t32xh.as_ptr().add(0))]);
				let t35 = cat_w(t33, t34);
				let t36 = splat64(51756994932945512u64) + t35;
				let (mut t37xl, mut t37xh, mut t37yl, mut t37yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t37xl.as_mut_ptr().add(0), t36[0]); vst1q_u32(t37xh.as_mut_ptr().add(0), t36[1]); vst1q_u32(t37yl.as_mut_ptr().add(0), x0[0]); vst1q_u32(t37yh.as_mut_ptr().add(0), x0[1]);
				for j in 0..16 { let q = (((t37xh[j] as u64) << 32 | t37xl[j] as u64) as u64).checked_div(((t37yh[j] as u64) << 32 | t37yl[j] as u64) as u64).unwrap_or(0) as u64; t37xl[j] = q as u32; t37xh[j] = (q >> 32) as u32; }
				let t38: R<1> = R([vld1q_u32(t37xl.as_ptr().add(0))]);
				let t39: R<1> = R([vld1q_u32(t37xh.as_ptr().add(0))]);
				let t40 = cat_w(t38, t39);
				x4 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t40[r], x4[r])));
			}
		}
		let t41 = lt64(x4, splat64(1u64));
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], t41[0])]);
		{
			let t45 = splat64(1u64);
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			let t46 = lt64(x2, x4);
			let mut t47 = Z2;
			let t48: R<1> = R([vandq_u32(t44[0], t46[0])]);
			let t49: R<1> = R([vbicq_u32(t44[0], t46[0])]);
			{
				t47 = R(core::array::from_fn(|r| vbslq_u32(t48[0], x2[r], t47[r])));
			}
			{
				t47 = R(core::array::from_fn(|r| vbslq_u32(t49[0], x4[r], t47[r])));
			}
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t47[r], t42[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_scan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9200ec78b43360e8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = splat(u32::MAX);
	x4 = icba082ff76a8185c(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(28usize) as *const u32).read_unaligned(), (x0.wrapping_add(12usize) as *const u32).read_unaligned(), x1, x2, arg8);
	x5 = icba082ff76a8185c(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(32usize) as *const u32).read_unaligned(), (x0.wrapping_add(12usize) as *const u32).read_unaligned(), x1, x2, arg8);
	if (((x1) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(x1);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			let t4 = bits(&live);
			if t4 != 0 {
			    let j = 31 - t4.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul((x0.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4)[j]);
			}
			let t5 = bits(&live);
			if t5 != 0 {
			    let j = 31 - t5.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(32usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul((x0.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x5)[j]);
			}
			let t6 = bits(&live);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(0usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4)[j]);
			}
			let t7 = bits(&live);
			if t7 != 0 {
			    let j = 31 - t7.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(4usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x5)[j]);
			}
			let t8 = splat(4u32);
			let t9: R<1> = R([vmulq_u32(t8[0], x4[0])]);
			let t10 = splat((x0.wrapping_add(48usize) as *const u32).read_unaligned());
			let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
			let t12 = words1(t11);
			stj_u32(live, x5, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t12[j] as usize * 1));
		}
	}
}

/// `enc_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9245b2e305742275(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, arg5: *const u8) -> R<1> {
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
		x8 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 16u32, 4u32);
		x9 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 24u32.wrapping_mul(x5), 4u32);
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
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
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
				let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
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
				x12 = i13aaad50c5777d28(l, lid0, t21, arg5, 1u32, 64u32.wrapping_mul(x7), 8u32);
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
						let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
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
						let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t38);
						let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t42 = t39;
						while t42 != 0 {
							let j = t42.trailing_zeros() as usize;
							t42 &= t42 - 1;
							i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t40[j], t41[j], x6, 8u32);
						}
					} else {
						let t43 = splat(x6);
						ie9bd61efa50485c8(l, lid0, t26, x1, t38, x12, t43, 8u32);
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
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t49[j], t50[j], x4, 4u32);
					}
				} else {
					let t52 = splat(x4);
					ie9bd61efa50485c8(l, lid0, live, x1, t47, x9, t52, 4u32);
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
		x15 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 112u32, 8u32);
		x16 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 136u32.wrapping_mul(x5), 8u32);
		x17 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 200u32.wrapping_mul(x14), 8u32);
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
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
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
				let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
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
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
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
					let mut t89 = [0u32; 16];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), a0, x20);
						t89[j] = t91;
					}
					t87 = core::mem::transmute::<[u32; 16], R<1>>(t89);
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
				let t105 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let mut t107 = t104;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t105[j], t106[j], x4, 8u32);
				}
			} else {
				let t108 = splat(x4);
				ie9bd61efa50485c8(l, lid0, live, x1, t103, x16, t108, 8u32);
			}
			let t109 = splat(40u32);
			let t110: R<1> = R([vaddq_u32(x15[0], t109[0])]);
			let t111 = bits(&live);
			if t111.count_ones() <= 2 {
				let t112 = core::mem::transmute::<R<1>, [u32; 16]>(t110);
				let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
				let mut t114 = t111;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t112[j], t113[j], x13, 8u32);
				}
			} else {
				let t115 = splat(x13);
				ie9bd61efa50485c8(l, lid0, live, x1, t110, x17, t115, 8u32);
			}
			res = R([vbslq_u32(live[0], x15[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `house_word`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9289edb44abadcb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(40u32.wrapping_mul(x1)).wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `wv_present`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92aee73d68384ee3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) -> R<1> {
	let mut x11: [R<2>; 16] = [Z2; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = R([vsubq_u32(t0[0], t1[0])]);
	x9 = ic6e3d9144be532e0(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = i100cc1eab74b242c(l, lid0, live, x2b, x2i);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t4, 88);
	let t6: R<1> = R([t5[0]]);
	let t7 = lt64s(cat_w(t6, Z1), x9);
	let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t11 = i100cc1eab74b242c(l, lid0, live, x2b, x2i);
		}
		let t16 = ix_on(live, t3);
		let t17 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t16, 88);
		let t18: R<1> = R([t17[0]]);
		let t19 = eq64(x9, cat_w(t18, Z1));
		x10 = R([vandq_u32(t11[0], t19[0])]);
		x12 = 0u32;
		let mut t20 = live;
		loop {
			let t21 = splat(x12);
			let t22: R<1> = R([vcltq_u32(t21[0], x8[0])]);
			t20 = R([vandq_u32(t20[0], t22[0])]);
			if !any(&t20) { break; }
			let t23 = splat(x12);
			let t24 = ic6e3d9144be532e0(l, lid0, t20, x0, x1, x3, x5, x6, t23);
			let t25 = (x12 as u64).wrapping_mul(8u64) as usize / 8;
			x11[t25] = R(core::array::from_fn(|r| vbslq_u32(t20[0], t24[r], x11[t25][r])));
			let t26: R<1> = R([vandq_u32(t20[0], live[0])]);
			let t27 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = ic03744874fdc2261(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x13[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t30[0], t31[0], res[0])]);
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t32 = splat(2147483648u32);
			let t33: R<1> = R([vandq_u32(x13[0], t32[0])]);
			let t34: R<1> = R([vcneq_u32(t33[0], t28[0])]);
			let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
			{
				let t36: R<1> = R([vmvnq_u32(x10[0])]);
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			if any(&live) {
				let t37 = splat(268435455u32);
				let t38: R<1> = R([vandq_u32(x13[0], t37[0])]);
				x14 = R([vsubq_u32(t38[0], t1[0])]);
				let t39: R<1> = R([vandq_u32(live[0], x7[0])]);
				let mut t40: R<1> = x7;
				if any(&t39) {
					let t41: R<1>;
					let t42 = bits(&t39);
					if t42.count_ones() <= 2 {
						let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t44 = [0u32; 16];
						let mut t45 = t42;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i652e6620f433241a(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t43[j]);
							t44[j] = t46;
						}
						t41 = core::mem::transmute::<[u32; 16], R<1>>(t44);
					} else {
						t41 = i9f7bdbe58f46332b(l, lid0, t39, x2b, x2i, x4);
					}
					let t47: R<1> = R([vcgeq_u32(x14[0], t41[0])]);
					t40 = R([vbslq_u32(t39[0], t47[0], t40[0])]);
				}
				let t48: R<1> = R([vandq_u32(live[0], t40[0])]);
				let mut t49: R<1> = t40;
				if any(&t48) {
					let t50: R<1>;
					let t51 = bits(&t48);
					if t51.count_ones() <= 2 {
						let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let mut t53 = [0u32; 16];
						let mut t54 = t51;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t52[j]);
							t53[j] = t55;
						}
						t50 = core::mem::transmute::<[u32; 16], R<1>>(t53);
					} else {
						t50 = i96b5d874534095ab(l, lid0, t48, x2b, x2i, x4);
					}
					let t56: R<1> = R([vcltq_u32(x14[0], t50[0])]);
					t49 = R([vbslq_u32(t48[0], t56[0], t49[0])]);
				}
				let t57: R<1> = R([vandq_u32(live[0], t49[0])]);
				let mut t58: R<1> = t49;
				if any(&t57) {
					let t59: R<1>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let mut t61 = [0u32; 16];
						let mut t62 = t60;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i7f5df7cfa7757c6e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t61[j] = if t63 { u32::MAX } else { 0 };
						}
						t59 = core::mem::transmute::<[u32; 16], R<1>>(t61);
					} else {
						t59 = iadb7f030fcd238ef(l, lid0, t57, x2b, x2i);
					}
					let t64: R<1> = R([vbicq_u32(t57[0], t59[0])]);
					let mut t65: R<1> = t59;
					if any(&t64) {
						let t66: R<2>;
						let t67 = bits(&t64);
						if t67.count_ones() <= 2 {
							let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t70 = [0u32; 32];
							let mut t71 = t67;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t68[16 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t69[j]);
								let t73: u64 = t72 as usize as u64;
								t70[j] = t73 as u32;
								t70[16 + j] = (t73 >> 32) as u32;
							}
							t66 = core::mem::transmute::<[u32; 32], R<2>>(t70);
						} else {
							t66 = i38b11d8700c3f011(l, lid0, t64, x0, x2b, x2i, x4);
						}
						let t74: R<1>;
						let t75 = bits(&t64);
						if t75.count_ones() <= 2 {
							let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
							let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
							let mut t78 = [0u32; 16];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
								t78[j] = t80 as u32;
							}
							t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
						} else {
							t74 = i1c16358baa90b734(l, lid0, t64, t66, x14);
						}
						let t81 = splat(0i32 as u32);
						let t82: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t74[0]), vreinterpretq_s32_u32(t81[0]))]);
						t65 = R([vbslq_u32(t64[0], t82[0], t65[0])]);
					}
					t58 = R([vbslq_u32(t57[0], t65[0], t58[0])]);
				}
				res = R([vbslq_u32(live[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92b5538626bfea90(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1 as *const u32).read_unaligned();
	let mut t0: bool = x2 < a0;
	if t0 {
		t0 = ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as i32) == 123i32;
	}
	if t0 {
		x3 = x2.wrapping_add(1u32);
		x4 = x3;
		loop {
			let mut t1: bool = x4 < a0;
			if t1 {
				t1 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
			}
			if !t1 { break; }
			let t2 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t3: u32;
		if ((x4) < (a0)) {
			t3 = x4.wrapping_add(1u32);
		} else {
			t3 = x4;
		}
		x5 = t3;
	} else {
		x3 = x2;
		let t4 = i9ff7f83863c5fd9d(l, lid0, live, a1, x2, a0, 4u32);
		x5 = t4;
		x4 = t4;
		if ((x4) == (4294967295u32)) {
			res = 4294967295u32;
			return res;
		}
	}
	x6 = ie82998d9b2da8f8a(l, lid0, live, a1, x3, x4);
	(x1 as *mut u32).write_unaligned(x5);
	if ((x6) == (4294967295u32)) {
		res = 4294967295u32;
		return res;
	}
	let mut t5: bool = x6 >= 55296u32;
	if t5 {
		t5 = x6 < 56320u32;
	}
	let mut t6: bool = t5;
	if t6 {
		t6 = x5.wrapping_add(1u32) < a0;
	}
	let mut t7: bool = t6;
	if t7 {
		t7 = ((a1.wrapping_add((x5 as u64) as usize) as *const u8).read_unaligned() as i32) == 92i32;
	}
	let mut t8: bool = t7;
	if t8 {
		t8 = ((a1.wrapping_add((x5.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as i32) == 117i32;
	}
	if t8 {
		x7 = i9ff7f83863c5fd9d(l, lid0, live, a1, x5.wrapping_add(2u32), a0, 4u32);
		let t9: u32;
		if ((x7) == (4294967295u32)) {
			t9 = 4294967295u32;
		} else {
			t9 = ie82998d9b2da8f8a(l, lid0, live, a1, x5.wrapping_add(2u32), x7);
		}
		x8 = t9;
		let mut t10: bool = x8 >= 56320u32;
		if t10 {
			t10 = x8 < 57344u32;
		}
		if t10 {
			(x1 as *mut u32).write_unaligned(x7);
			res = 65536u32.wrapping_add(x6.wrapping_sub(55296u32).wrapping_shl(10u32 as u32)).wrapping_add(x8.wrapping_sub(56320u32));
			return res;
		}
	}
	let t11 = i79dee5d0bcb56b80(l, lid0, live, x6);
	let t12: u32;
	if t11 {
		t12 = x6;
	} else {
		t12 = 4294967295u32;
	}
	res = t12;
	return res;
}

/// `sk_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9363c03d1e9f576e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x4, mut x5, mut x11, mut x12] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64;
	if ((x2) < ((x0 as *const u64).read_unaligned())) {
		t0 = x2;
	} else {
		t0 = (x0 as *const u64).read_unaligned();
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x4 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	x5 = ie4bbd2ef4cb219d2(l, lid0, live, x3);
	i399d9dc57ea65b75(l, lid0, live, x0, x3, (x2 as i64).wrapping_neg());
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_sub(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		if3cde0a637646725(l, lid0, live, x0, x1, x2);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			i10a583c461c60f83(l, lid0, live, x0, x1, x2);
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t1 = if4ff76c662f2ffb5(l, lid0, live, x0, x1, x2 as i64);
				let t2 = ne64(t1, splat64(0i64 as u64));
				let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
				{
					live = R([vbicq_u32(live[0], t3[0])]);
				}
				if any(&live) {
					x6 = 0u32;
					loop {
						if !(x6 < 256u32) { break; }
						(x0.wrapping_add(80usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(0u8);
						let t4 = x6;
						x6 = x6.wrapping_add(1u32);
					}
					x7 = 0u32;
					't5: loop {
						if !((x7 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
						't6: {
							if (((x0.wrapping_add(1360usize).wrapping_add((((x7) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
								break 't6;
							}
							let t7: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
							x8 = i39a4a961c3a90a2e(l, lid0, live, t7);
							x9 = i3baf8410a39a5cfd(l, lid0, live, x8);
							x10 = i1b82f67f19904546(l, lid0, live, x8);
							if ((x10) > ((((x0.wrapping_add(80usize).wrapping_add(((x9) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
								(x0.wrapping_add(80usize).wrapping_add((x9 as u64) as usize) as *mut u8).write_unaligned(x10 as u8);
							}
						}
						let t8 = x7;
						x7 = x7.wrapping_add(1u32);
					}
				}
			} else {
				x11 = if322c36acae7367f(l, lid0, live, x4, x5);
				let t9 = ix_on(live, x11);
				let t10 = x0.wrapping_add(51536usize) as *const u32;
				let mut t11 = Z1;
				let t12 = words1(t9);
				t11 = ldj_u32(|j| t10.add(t12[j] as usize) as *const u8);
				let t13 = splat(x2 as u32);
				let t14: R<1> = R([vcgtq_u32(t11[0], t13[0])]);
				let mut t15 = Z1;
				let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
				let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
				if any(&t16) {
					let t18 = ix_on(t16, x11);
					let t19 = x0.wrapping_add(51536usize) as *const u32;
					let mut t20 = Z1;
					let t21 = words1(t18);
					t20 = ldj_u32(|j| t19.add(t21[j] as usize) as *const u8);
					let t22 = splat(x2 as u32);
					let t23: R<1> = R([vsubq_u32(t20[0], t22[0])]);
					t15 = R([vbslq_u32(t16[0], t23[0], t15[0])]);
				}
				{
					let t24 = Z1;
					t15 = R([vbslq_u32(t17[0], t24[0], t15[0])]);
				}
				let t25 = words1(x11);
				stj_u32(live, t15, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t25[j] as usize) as *mut u8);
				let t26 = splat(32u32);
				let t27: R<1> = R([vcltq_u32(x5[0], t26[0])]);
				let mut t28 = Z1;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				{
					t28 = R([vbslq_u32(t29[0], x5[0], t28[0])]);
				}
				{
					t28 = R([vbslq_u32(t30[0], t26[0], t28[0])]);
				}
				x12 = t28;
				let t31 = ix_on(live, x11);
				let t32 = x0.wrapping_add(51536usize) as *const u32;
				let mut t33 = Z1;
				let t34 = words1(t31);
				t33 = ldj_u32(|j| t32.add(t34[j] as usize) as *const u8);
				let t35 = Z1;
				let t36: R<1> = R([vceqq_u32(t33[0], t35[0])]);
				let t37 = ix_on(live, x4);
				let t38 = ld_u8(x0.wrapping_add(80usize) as *const u8, t37, 1);
				let t39: R<1> = R([vcgeq_u32(x12[0], t38[0])]);
				let t40: R<1> = R([vandq_u32(t36[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					let t42 = i4fcc8480e509d425(l, lid0, t41, x0, x4);
					let t43 = words1(x4);
					stj_u8(t41, t42, |j| (x0.wrapping_add(80usize) as *mut u8).add(t43[j] as usize * 1));
				}
			}
		}
	}
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93ebbfe5044e7562(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i4f183bad7316eb74(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = if23720b491c3b6c1(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = if5bd2c2d1f477fb0(l, lid0, t4, t6, t7, x3, t8);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t3[r])));
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i4ff44ea4aa15ba8e(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `merge_encruns_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i943fad2b84313349(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5b8e940c3e463458(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5b8e940c3e463458(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_seal_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i945306a10887187f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94de0586fcc07480(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}


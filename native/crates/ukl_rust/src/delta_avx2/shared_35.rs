//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5c719599854b93e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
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
	(x0.wrapping_add(140usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(156usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		t1 = (x0.wrapping_add(132usize) as *const u32).read_unaligned() == 0u32;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		let t2 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
		let t3: u64;
		if ((t2) < (16u32)) {
			let t4 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
			t3 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t4)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t3 = 0u64;
		}
		x3 = t3;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(148usize) as *mut u32).write_unaligned(3u32);
		let t5 = i76770aa9d4fe605b(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t5);
		let t6 = ic9d296e850b525cf(l, lid0, live, x0, 0u32);
		let t7 = i87318ad3e22927be(l, lid0, live, t6, x4);
		(x0.wrapping_add(156usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t7) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let t8 = ifdb46eb232545f15(l, lid0, live, x0, x1);
	if !(t8) {
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(156usize) as *const u32).read_unaligned());
		return;
	}
	let t9 = Z1;
	x5 = t9;
	let mut t10 = live;
	loop {
		let t11 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
		let t12: R<1> = R([vcltq_u32(x5[0], t11[0])]);
		let t13 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
		let t14: R<1> = R([vcltq_u32(x5[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t12[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(t10[0], t15[0])]);
		let mut t17: R<1> = t15;
		if any(&t16) {
			let t18 = ix_on(t16, x5);
			let t19 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t18, 1);
			let t20: R<1>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t22[j]);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				let t26 = splat64(x0 as usize as u64);
				t20 = i046cb95311d890c8(l, lid0, t16, t26, x5);
			}
			let t27: R<1> = R([vceqq_u32(t19[0], t20[0])]);
			t17 = R([vbslq_u32(t16[0], t27[0], t17[0])]);
		}
		t10 = R([vandq_u32(t10[0], t17[0])]);
		if !any(&t10) { break; }
		let t28 = x5;
		x5 = R([vsubq_u32(x5[0], t10[0])]);
	}
	x6 = 0u32;
	let mut t29 = live;
	loop {
		let mut t30 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
		if (((x6) < (2u32))) {
			let t31 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
			t30 = R([vcltq_u32(x5[0], t31[0])]);
		}
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t32 = Z1;
		let mut t33: bool = x6 == 1u32;
		if t33 {
			t33 = (x0.wrapping_add(132usize) as *const u32).read_unaligned() == 1u32;
		}
		let mut t34: bool = t33;
		if t34 {
			t34 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
		}
		let mut t35: bool = t34;
		if t35 {
			t35 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
		}
		if t35 {
			let t36: R<1>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, 0u32);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41 = ia5c16cbc3ac1a6ed(l, lid0, t29, x0, 0u32);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&t29);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
				let mut t45 = [0u32; 16];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t44[j]);
					let t48: u64 = t47 as usize as u64;
					t45[j] = t48 as u32;
					t45[8 + j] = (t48 >> 32) as u32;
				}
				t42 = core::mem::transmute::<[u32; 16], R<2>>(t45);
			} else {
				let t49 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
				t42 = i041a820f3f3153ad(l, lid0, t29, t49, t36);
			}
			x7 = t42;
			let t50 = addrs_w(x7, t29);
			let t51 = ne64(x7, splat64(0u64));
			let t52: R<1> = R([vandq_u32(t29[0], t51[0])]);
			if any(&t52) {
				let t53: R<2>;
				let t54 = bits(&t52);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), x0, 0u32);
						let t58: u64 = t57 as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = core::mem::transmute::<[u32; 16], R<2>>(t55);
				} else {
					let t59 = ic9d296e850b525cf(l, lid0, t52, x0, 0u32);
					t53 = splat64(t59 as u64);
				}
				let t60 = i76916c19f6a6947e(l, lid0, t52, x7, t53);
				let t61 = iota(0u32);
				let t62 = ix_on(t52, t61);
				let t63 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t62, 8);
				x8_0 = R([vbslq_u32(t52[0], t63[0], x8_0[0])]);
				let t64 = ix_on(t52, t61);
				let t65 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t64, 8);
				x8_4 = R([vbslq_u32(t52[0], t65[0], x8_4[0])]);
				if any(&t52) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(5u32); }
				let t66 = x7 + splat64(136u64);
				let t67: [usize; 8] = core::array::from_fn(|j| t50[j].wrapping_add(136u64 as u64 as usize));
				let t68 = t66 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
				let t69: u64 = 1i64 as u64;
				let t70 = splat(t69 as u32);
				let t71 = splat((t69 >> 32) as u32);
				let (mut t72xl, mut t72xh, mut t72yl, mut t72yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t72xl.as_mut_ptr().add(0), t68[0]); vst1q_u32(t72xh.as_mut_ptr().add(0), t68[1]); vst1q_u32(t72yl.as_mut_ptr().add(0), t70[0]); vst1q_u32(t72yh.as_mut_ptr().add(0), t71[0]);
				for j in 0..8 { let q = (((t72xh[j] as u64) << 32 | t72xl[j] as u64) as i64).checked_div(((t72yh[j] as u64) << 32 | t72yl[j] as u64) as i64).unwrap_or(0) as u64; t72xl[j] = q as u32; t72xh[j] = (q >> 32) as u32; }
				let t73: R<1> = R([vld1q_u32(t72xl.as_ptr().add(0))]);
				let t74: R<1> = R([vld1q_u32(t72xh.as_ptr().add(0))]);
				let t75 = cat_w(t73, t74);
				let t76: R<1> = R([t75[0]]);
				let t77 = bits(&t52);
				if t77 != 0 {
				    let j = 31 - t77.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t76)[j]);
				}
				let t78 = bits(&t52);
				if t78 != 0 {
				    let j = 31 - t78.leading_zeros() as usize;
				    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8_0)[j]);
				}
				let t79 = bits(&t52);
				if t79 != 0 {
				    let j = 31 - t79.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8_4)[j]);
				}
				live = R([vbicq_u32(live[0], t52[0])]);
			}
		}
		let t80: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t32[0])]);
		if any(&t80) {
			x9 = 0u32;
			let t81: R<1>;
			let t82 = bits(&t80);
			if t82.count_ones() <= 2 {
				let mut t83 = [0u32; 8];
				let mut t84 = t82;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t0.as_ptr());
					t83[j] = t85;
				}
				t81 = core::mem::transmute::<[u32; 8], R<1>>(t83);
			} else {
				let t86 = id58af15ebada9a13(l, lid0, t80, t0.as_ptr());
				t81 = splat(t86);
			}
			x10 = t81;
			let mut t87 = t80;
			loop {
				let t88 = splat(x9);
				let t89: R<1> = R([vcltq_u32(t88[0], x10[0])]);
				t87 = R([vandq_u32(t87[0], t89[0])]);
				if !any(&t87) { break; }
				let mut t90 = Z1;
				let t91: R<2>;
				let t92 = bits(&t87);
				if t92.count_ones() <= 2 {
					let mut t93 = [0u32; 16];
					let mut t94 = t92;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
						let t96: u64 = t95 as usize as u64;
						t93[j] = t96 as u32;
						t93[8 + j] = (t96 >> 32) as u32;
					}
					t91 = core::mem::transmute::<[u32; 16], R<2>>(t93);
				} else {
					let t97 = i2c591d154bbbacce(l, lid0, t87, t0.as_ptr(), x9);
					t91 = splat64(t97 as usize as u64);
				}
				x11 = t91;
				let t98 = addrs_w(x11, t87);
				let t99 = x11 + splat64(0u64);
				let t100: [usize; 8] = core::array::from_fn(|j| t98[j].wrapping_add(0u64 as u64 as usize));
				x12 = ldj_u32(|j| (t100[j] as *const u8) as *const u8);
				let t101 = x11 + splat64(4u64);
				let t102: [usize; 8] = core::array::from_fn(|j| t98[j].wrapping_add(4u64 as u64 as usize));
				x13 = ldj_u32(|j| (t102[j] as *const u8) as *const u8);
				let t103: R<1>;
				if ((x6) == (0u32)) {
					let t104 = splat(2u32);
					let t105: R<1> = R([vceqq_u32(x13[0], t104[0])]);
					let t106 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
					let t107: R<1> = R([vcgeq_u32(x12[0], t106[0])]);
					let t108: R<1> = R([vandq_u32(t105[0], t107[0])]);
					t103 = R([vshrq_n_u32::<31>(t108[0])]);
				} else {
					let t109: R<1> = R([vceqq_u32(x13[0], t9[0])]);
					let t110 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
					let t111: R<1> = R([vceqq_u32(x12[0], t110[0])]);
					let t112: R<1> = R([vandq_u32(t109[0], t111[0])]);
					t103 = R([vshrq_n_u32::<31>(t112[0])]);
				}
				x14 = R([vtstq_u32(t103[0], t103[0])]);
				x15 = 0u32;
				let mut t113 = t87;
				loop {
					let t114: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(132usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[0])]);
					t113 = R([vandq_u32(t113[0], t114[0])]);
					if !any(&t113) { break; }
					let t115: R<1>;
					let t116 = bits(&t113);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let mut t118 = [0u32; 8];
						let mut t119 = t116;
						while t119 != 0 {
							let j = t119.trailing_zeros() as usize;
							t119 &= t119 - 1;
							let t120 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, x15);
							t118[j] = t120;
						}
						t115 = core::mem::transmute::<[u32; 8], R<1>>(t118);
					} else {
						t115 = i9004e70e911332b5(l, lid0, t113, x11, x15);
					}
					let t121: R<1>;
					let t122 = bits(&t113);
					if t122.count_ones() <= 2 {
						let mut t123 = [0u32; 8];
						let mut t124 = t122;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x15);
							t123[j] = t125;
						}
						t121 = core::mem::transmute::<[u32; 8], R<1>>(t123);
					} else {
						let t126 = ia5c16cbc3ac1a6ed(l, lid0, t113, x0, x15);
						t121 = splat(t126);
					}
					let t127: R<1> = R([vceqq_u32(t115[0], t121[0])]);
					x14 = R([vbslq_u32(t113[0], t127[0], x14[0])]);
					let t128: R<1> = R([vandq_u32(t113[0], live[0])]);
					let t129 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t130: R<1> = R([vmvnq_u32(x14[0])]);
				let t131: R<1> = R([vandq_u32(t87[0], t130[0])]);
				if any(&t131) {
					t90 = R([vorrq_u32(t90[0], t131[0])]);
				}
				let t132: R<1> = R([vbicq_u32(vandq_u32(t87[0], live[0]), t90[0])]);
				if any(&t132) {
					if ((x6) == (0u32)) {
						if any(&t132) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(4u32); }
						let t133 = splat64(x0 as usize as u64);
						i9d7706b14bce48e2(l, lid0, t132, t133, x11);
						live = R([vbicq_u32(live[0], t132[0])]);
					}
					let t134: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t90[0])]);
					if any(&t134) {
						x16 = splat64(2611923443488327891u64);
						x17 = 0u32;
						loop {
							if !(x17 < (x0.wrapping_add(132usize) as *const u32).read_unaligned()) { break; }
							let t135: R<2>;
							let t136 = bits(&t134);
							if t136.count_ones() <= 2 {
								let mut t137 = [0u32; 16];
								let mut t138 = t136;
								while t138 != 0 {
									let j = t138.trailing_zeros() as usize;
									t138 &= t138 - 1;
									let t139 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), x0, x17);
									let t140: u64 = t139 as u64;
									t137[j] = t140 as u32;
									t137[8 + j] = (t140 >> 32) as u32;
								}
								t135 = core::mem::transmute::<[u32; 16], R<2>>(t137);
							} else {
								let t141 = ic9d296e850b525cf(l, lid0, t134, x0, x17);
								t135 = splat64(t141 as u64);
							}
							let t142: R<2>;
							let t143 = bits(&t134);
							if t143.count_ones() <= 2 {
								let t144 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let t145 = core::mem::transmute::<R<2>, [u32; 16]>(t135);
								let mut t146 = [0u32; 16];
								let mut t147 = t143;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t144[8 + j] as u64) << 32 | t144[j] as u64, (t145[8 + j] as u64) << 32 | t145[j] as u64);
									let t149: u64 = t148;
									t146[j] = t149 as u32;
									t146[8 + j] = (t149 >> 32) as u32;
								}
								t142 = core::mem::transmute::<[u32; 16], R<2>>(t146);
							} else {
								let t150 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t142 = i9746db4fcee249a6(l, lid0, t134, t150, 0u32, x16, t135);
							}
							x16 = t142;
							let t151 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						let t152: R<2>;
						let t153 = bits(&t134);
						if t153.count_ones() <= 2 {
							let t154 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
							let mut t155 = [0u32; 16];
							let mut t156 = t153;
							while t156 != 0 {
								let j = t156.trailing_zeros() as usize;
								t156 &= t156 - 1;
								let t157 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t154[8 + j] as u64) << 32 | t154[j] as u64);
								let t158: u64 = t157;
								t155[j] = t158 as u32;
								t155[8 + j] = (t158 >> 32) as u32;
							}
							t152 = core::mem::transmute::<[u32; 16], R<2>>(t155);
						} else {
							let t159 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
							t152 = ic27d7adb93d375ca(l, lid0, t134, t159, 0u32, x9, x16);
						}
						x18 = t152;
						if any(&t134) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(1u32); }
						if any(&t134) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(x9); }
						let t160 = shr64(x18, 32u64 as u32);
						let t161: R<1> = R([t160[0]]);
						let t162 = bits(&t134);
						if t162 != 0 {
						    let j = 31 - t162.leading_zeros() as usize;
						    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t161)[j]);
						}
						let t163: R<1> = R([x18[0]]);
						let t164 = splat((x0.wrapping_add(156usize) as *const u32).read_unaligned());
						let t165: R<1> = R([vaddq_u32(t164[0], t163[0])]);
						let t166 = bits(&t134);
						if t166 != 0 {
						    let j = 31 - t166.leading_zeros() as usize;
						    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t165)[j]);
						}
						live = R([vbicq_u32(live[0], t134[0])]);
					}
				}
				let t167: R<1> = R([vandq_u32(t87[0], live[0])]);
				let t168 = x9;
				x9 = x9.wrapping_add(1u32);
				t87 = R([vandq_u32(t87[0], live[0])]);
			}
		}
		let t169: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t170 = x6;
		x6 = x6.wrapping_add(1u32);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		let t171: R<1> = R([vceqq_u32(x5[0], t9[0])]);
		let t172: R<1> = R([vandq_u32(live[0], t171[0])]);
		{
			live = R([vbicq_u32(live[0], t172[0])]);
		}
		if any(&live) {
			x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
			x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
			let mut t173 = live;
			loop {
				let t174: R<1> = R([vcltq_u32(x19[0], x20[0])]);
				t173 = R([vandq_u32(t173[0], t174[0])]);
				if !any(&t173) { break; }
				let t175: R<1> = R([vaddq_u32(x19[0], x20[0])]);
				x21 = R([vshlq_u32(t175[0], vdupq_n_s32(-1))]);
				let t176 = splat64(x0 as usize as u64);
				let t177 = i5647c10caed8aa4f(l, lid0, t173, t176, t0.as_ptr(), x21, x5);
				let t178 = splat(0i32 as u32);
				let t179: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t177[0]), vreinterpretq_s32_u32(t178[0]))]);
				let t180: R<1> = R([vandq_u32(t173[0], t179[0])]);
				{
					let t181 = splat(1u32);
					let t182: R<1> = R([vaddq_u32(x21[0], t181[0])]);
					x19 = R([vbslq_u32(t180[0], t182[0], x19[0])]);
				}
				let t183: R<1> = R([vbicq_u32(t173[0], t179[0])]);
				{
					x20 = R([vbslq_u32(t183[0], x21[0], x20[0])]);
				}
			}
			(x0.wrapping_add(148usize) as *mut u32).write_unaligned(0u32);
			let t184 = bits(&live);
			if t184 != 0 {
			    let j = 31 - t184.leading_zeros() as usize;
			    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x5)[j]);
			}
			let t185 = bits(&live);
			if t185 != 0 {
			    let j = 31 - t185.leading_zeros() as usize;
			    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x19)[j]);
			}
		}
	}
}

/// `k0_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5da7aa68a294e57(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = id7ff4ee21ded30b0(l, lid0, live, t5, x1);
	res = cat_w(lo(t6), Z1);
	return res;
}

/// `st_adds`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5dbd219deeb38f0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_vput`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `merge_ranges_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic639068007bb9a5d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib593f34075ff0641(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i19ec44f86206fddd(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = splat(8u32);
		let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vcltq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ia66e7d43388637c2(l, lid0, t24, t11.as_ptr() as *const u8, 0u32, x13);
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = t26;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t29: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112));
					if06b8ef10f4b7d90(l, lid0, x13, t28, t29, x10.wrapping_add(j as u32));
				}
			} else {
				i8628cea1664101a3(l, lid0, t24, x13, t19.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t30 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t13);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 216);
		let t33 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t34 = ix_on(live, t13);
		let t35 = ld_u32((t33.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t34, 216);
		let t36: R<1> = R([vaddq_u32(t32[0], t35[0])]);
		let t37 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t38: R<1> = R([vmulq_u32(t36[0], t37[0])]);
		let t39: R<1> = R([vcltq_u32(t0[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		if any(&t40) {
			let t41 = id7d19b2a821f1be8(l, lid0, t40, t11.as_ptr() as *const u8, 0u32, x13);
			let t42 = ix_on(t40, t13);
			let t43 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on(t40, t13);
			let t45 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t44, 104);
			let t46 = ix_on(t40, t13);
			let t47 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t46, 104);
			let t48: R<1>;
			let t49 = bits(&t40);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
				let mut t53 = [0u32; 8];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, 32u32, t51[j], t52[j]);
					t53[j] = t55;
				}
				t48 = core::mem::transmute::<[u32; 8], R<1>>(t53);
			} else {
				t48 = i869658fcd4733343(l, lid0, t40, t43, 32u32, t45, t47);
			}
			if84dc0c5cf27d1e0(l, lid0, t40, x13, t19.as_ptr() as *const u8, 0u32, t41.as_ptr() as *const u8, 0u32, t48, x10);
		}
	}
}

/// `rr_lang_names`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic639b04a99bb38ef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `seq_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6469ea64ed99794(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> [[u8; 32]; 8] {
	let mut x3_16: u32 = 0;
	let mut x3_28: u32 = 0;
	let [mut x3_0, mut x3_4, mut x3_8, mut x3_12, mut x3_20, mut x3_24] = [Z1; 6];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(3u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(4u32);
		t2 = R([vbslq_u32(t4[0], t6[0], t2[0])]);
	}
	x3_0 = t2;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t7 = iota(x0i);
	let t8 = ix_on(live, t7);
	let t9 = ld_u64(x0b as *const u8, t8, 184);
	let t10 = ix_on(live, t7);
	let t11 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t10, 184);
	let t12: R<1> = R([vaddq_u32(t11[0], x1[0])]);
	let t13 = i4b515f2edafd1adb(l, lid0, live, x0b, x0i, t12, t0, t0);
	let t14 = splat(56u32);
	let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([t15[0]]);
	let t17 = t9 + cat_w(t16, Z1);
	let t18 = lda_u32(t17, live);
	x3_20 = R([vaddq_u32(t18[0], x2[0])]);
	x3_24 = i6b142eaf1d8bd264(l, lid0, live, x0b, x0i, x1, x2, t0);
	x3_28 = 64u32;
	let mut t19 = [[0u8; 32]; 8];
	let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x3_0);
	let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x3_4);
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x3_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x3_12);
	let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x3_20);
	let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x3_24);
	for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28); }
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `ic_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6522407b9f492f1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1: R<1> = R([x0[0]]);
	let t2: R<1> = R([t0[0]]);
	x2 = cat_w(t1, Z1) * cat_w(t2, Z1);
	let t3 = sar64(x1, 32i64 as u32);
	let t4: R<1> = R([x0[0]]);
	x3 = cat_w(t4, Z1) * t3;
	let t5 = shl64(x3, 16u64 as u32);
	let t6 = shr64(x2, 16u64 as u32);
	res = t5 + t6;
	return res;
}

/// `phase_pscan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic652fa61e81613c7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11_0, mut x11_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	x6 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x0);
	let t0 = Z1;
	x7 = t0;
	x8 = 0u32;
	loop {
		if !(x8 < x6) { break; }
		x9 = x2.wrapping_add(x8);
		let t1 = iota(x9);
		let t2 = splat(x6);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let t6: R<1>;
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(8 * r))));
			} else {
				let mut t8 = Z1;
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t12 = ix_on(t3, t11);
					t8 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x10 = t4;
		let t13 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t14 = iota(0u32);
		x11_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x11_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 7) < ((x6) as u64) {
			let t15: R<1> = R([vcneq_u32(x10[0], t0[0])]);
			{
				let t16: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
				let t17 = splat(4u32);
				let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
				let t19 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
				let t20: R<1> = R([vaddq_u32(t19[0], t18[0])]);
				let t21 = words1(t20);
				stj_u32(t15, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t21[j] as usize * 1));
			}
			let t22: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
			let t23: R<1> = R([vaddq_u32(t22[0], x10[0])]);
			let t24 = splat(1u32);
			let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t27 = words1(t26);
			stjf_u32(t25, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
		} else {
			let t28 = splat(x6);
			let t29: R<1> = R([vcltq_u32(t1[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
			{
				let t31: R<1> = R([vcneq_u32(x10[0], t0[0])]);
				let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
				{
					let t33: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
					let t34 = splat(4u32);
					let t35: R<1> = R([vmulq_u32(t34[0], t33[0])]);
					let t36 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
					let t37: R<1> = R([vaddq_u32(t36[0], t35[0])]);
					let t38 = words1(t37);
					stj_u32(t32, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
				}
				let t39: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
				let t40: R<1> = R([vaddq_u32(t39[0], x10[0])]);
				let t41 = splat(1u32);
				let t42: R<1> = R([vsubq_u32(t40[0], t41[0])]);
				let t43: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
				let t44 = words1(t43);
				stj_u32(t30, t42, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t44[j] as usize * 1));
			}
		}
		x7 = R([vaddq_u32(x7[0], x11_4[0])]);
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t45 = iota(x2);
		let t46: R<1> = R([vcneq_u32(t45[0], t0[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		{
			live = R([vbicq_u32(live[0], t47[0])]);
		}
		if any(&live) {
			let t48 = splat(4u32);
			let t49: R<1> = R([vmulq_u32(t48[0], x7[0])]);
			let t50 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
			let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
			let t52 = splat(x6);
			let t53 = words1(t51);
			stj_u32(live, t52, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t53[j] as usize * 1));
			let t54 = bits(&live);
			if t54 != 0 {
			    let j = 31 - t54.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x7)[j]);
			}
			let t55: R<1>;
			let t56 = bits(&live);
			let mut t57 = [0u32; 8];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = ib8f6ffb1bfcd4b89(l, lid0, splat(u32::MAX), x1);
				t57[j] = t59;
			}
			t55 = core::mem::transmute::<[u32; 8], R<1>>(t57);
			let t60 = ic121fe5739a21196(l, lid0, live, x1, arg5, 1u32, t55, x7);
		}
	}
}

/// `refs_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic655205f4cd1e91a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `k0_term`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic68e8ee68693f4b4(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = ie25ff1a8c290d453(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ie8a881b8ff706423(l, lid0, t2, &mut (*x0), x2);
		let t4 = cat_w(lo(x2), Z1);
		let t5 = splat64(0i64 as u64);
		if3f1a9374d8e26e1(l, lid0, t2, x1b, x1i, 3u32, (*x0)[21], t4, t3, 0i64, t5, t5);
	}
	let t6: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t6) {
		let t7 = splat(46u32);
		let t8: R<1> = R([vceqq_u32(x4[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		if any(&t9) {
			let t10 = idc180c11ec9ead05(l, lid0, t9, &mut (*x0), x2);
			let t11 = Z1;
			let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t9[0], t12[0])]);
			if any(&t13) {
				let mut t14 = t13;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t14[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					res = R([vbslq_u32(t14[0], t11[0], res[0])]);
					live = R([vbicq_u32(live[0], t14[0])]);
					t14 = R([vandq_u32(t14[0], live[0])]);
					if any(&t14) {
						let t15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t14 = R([vandq_u32(t14[0], t15[0])]);
					}
					if !any(&t14) { break; }
				}
			}
			let t16: R<1> = R([vandq_u32(t9[0], live[0])]);
			if any(&t16) {
				let t17 = idc180c11ec9ead05(l, lid0, t16, &mut (*x0), x2);
				let t18 = cat_w(lo(x2), Z1);
				let t19 = cat_w(lo(t17), Z1);
				let t20 = splat64(0i64 as u64);
				if3f1a9374d8e26e1(l, lid0, t16, x1b, x1i, 4u32, (*x0)[21], t18, t19, 0i64, t20, t20);
			}
		}
		let t21: R<1> = R([vbicq_u32(t6[0], t8[0])]);
		if any(&t21) {
			let t22 = splat(44u32);
			let t23: R<1> = R([vceqq_u32(x4[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
			if any(&t24) {
				let t25 = idc587d40ce488aea(l, lid0, t24, &mut (*x0), x2, &mut x5);
				let t26: R<1> = R([vmvnq_u32(t25[0])]);
				let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
				if any(&t27) {
					let mut t28 = t27;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t28[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t29 = splat(1u32);
						res = R([vbslq_u32(t28[0], t29[0], res[0])]);
						live = R([vbicq_u32(live[0], t28[0])]);
						t28 = R([vandq_u32(t28[0], live[0])]);
						if any(&t28) {
							let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t28 = R([vandq_u32(t28[0], t30[0])]);
						}
						if !any(&t28) { break; }
					}
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = cat_w(lo(x2), Z1);
					let t33 = splat64(0i64 as u64);
					if3f1a9374d8e26e1(l, lid0, t31, x1b, x1i, 5u32, (*x0)[21], t32, x5, 0i64, t33, t33);
				}
			}
			let t34: R<1> = R([vbicq_u32(t21[0], t23[0])]);
			if any(&t34) {
				let t35 = splat(43u32);
				let t36: R<1> = R([vceqq_u32(x4[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				if any(&t37) {
					let t38 = cat_w(lo(x2), Z1);
					let t39 = splat64(0i64 as u64);
					if3f1a9374d8e26e1(l, lid0, t37, x1b, x1i, 6u32, (*x0)[21], t38, t39, 0i64, t39, t39);
				}
				let t40: R<1> = R([vbicq_u32(t34[0], t36[0])]);
				if any(&t40) {
					let mut t41 = t40;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t41[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t42 = splat(2u32);
						res = R([vbslq_u32(t41[0], t42[0], res[0])]);
						live = R([vbicq_u32(live[0], t41[0])]);
						t41 = R([vandq_u32(t41[0], live[0])]);
						if any(&t41) {
							let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t41 = R([vandq_u32(t41[0], t43[0])]);
						}
						if !any(&t41) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t44 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t44[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_end_field`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6997628f4ae36ea(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_n_u32::<6>(x0[0])]);
	let t1: R<1> = R([vshrq_n_u32::<26>(x0[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64((63u64 as usize as *const u8) as usize as u64) + t2;
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t3[1]); vst1q_u32(t4yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<1> = R([vld1q_u32(t4xl.as_ptr().add(0))]);
	let t6: R<1> = R([vld1q_u32(t4xh.as_ptr().add(0))]);
	let t7 = cat_w(t5, t6);
	x3 = t7 + splat64(1u64);
	let t8: R<1> = R([x2[0]]);
	let t9 = lt64(x3, cat_w(t8, Z1));
	let mut t10 = Z1;
	let t11: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t12: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t13: R<1> = R([x3[0]]);
		t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
	}
	{
		t10 = R([vbslq_u32(t12[0], x2[0], t10[0])]);
	}
	res = t10;
	return res;
}

/// `ukl_atomic_load`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a60a85d1b7b2a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0 as *const u32).read_unaligned();
	return res;
}

/// `consolidate_encplan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6ae99122f3b81e1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8ce1e6db72af87c0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8ce1e6db72af87c0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6bc7d065885aa24(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 184] {
	let mut x2 = [0u8; 184];
	let mut live = k;
	let mut res: [u8; 184] = [0u8; 184];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 184]).read_unaligned();
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c85442021b11c9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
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
		let t14 = idc7d0578fbe271c7(l, lid0, t13, x2, &mut x6, &mut x7);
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
			let t32: R<1> = R([vandq_u32(t31[0], t19[0])]);
			if any(&t32) {
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t19[0], t33[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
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
		return res;
	}
	res
}

/// `wv_xbound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic711d17f4b3a8f6d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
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
	x2 = id5731f759ce68c43(l, lid0, live, t2, t5);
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
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t24 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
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
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
				} else {
					t27 = i9f7bdbe58f46332b(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t40 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t34 = i96b5d874534095ab(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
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
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t53 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t50);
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
				let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t79);
			} else {
				t74 = i5b54aea518ae52a9(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 88);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t91 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i43f6c8d4c7fa56ef(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = idd55a18eb8e9c032(l, lid0, t94, x0b, x0i, x1, x8);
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
						let t109 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t111);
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
					let t118 = i38d8658a55506545(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = i6f0a706f700b1f04(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t120: R<1> = R([vaddq_u32(t119[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t120[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t121 = ix_on(live, t0);
			let t122 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t121, 88);
			let t123: R<1>;
			let t124 = bits(&live);
			if t124.count_ones() <= 2 {
				let t125 = core::mem::transmute::<R<2>, [u32; 16]>(t122);
				let t126 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t127 = [0u32; 8];
				let mut t128 = t124;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t125[8 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8, t126[j], 2u32);
					t127[j] = t129;
				}
				t123 = core::mem::transmute::<[u32; 8], R<1>>(t127);
			} else {
				t123 = i5fc9e3d704c246fd(l, lid0, live, t122, x2, 2u32);
			}
			x11 = t123;
			let t130 = ix_on(live, t0);
			let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 88);
			let t132: R<1>;
			let t133 = bits(&live);
			if t133.count_ones() <= 2 {
				let t134 = core::mem::transmute::<R<2>, [u32; 16]>(t131);
				let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t136 = [0u32; 8];
				let mut t137 = t133;
				while t137 != 0 {
					let j = t137.trailing_zeros() as usize;
					t137 &= t137 - 1;
					let t138 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t134[8 + j] as u64) << 32 | t134[j] as u64) as usize as *const u8, t135[j], 3u32);
					t136[j] = t138;
				}
				t132 = core::mem::transmute::<[u32; 8], R<1>>(t136);
			} else {
				t132 = i5fc9e3d704c246fd(l, lid0, live, t131, x2, 3u32);
			}
			x12 = t132;
			let t139 = ix_on(live, t0);
			let t140 = ld_u64(x0b as *const u8, t139, 88);
			let t141: R<1>;
			let t142 = bits(&live);
			if t142.count_ones() <= 2 {
				let t143 = core::mem::transmute::<R<2>, [u32; 16]>(t140);
				let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t145 = [0u32; 8];
				let mut t146 = t142;
				while t146 != 0 {
					let j = t146.trailing_zeros() as usize;
					t146 &= t146 - 1;
					let t147 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
					t145[j] = vgetq_lane_u32::<0>(t147[0]);
				}
				t141 = core::mem::transmute::<[u32; 8], R<1>>(t145);
			} else {
				t141 = ia931b8b27c609d86(l, lid0, live, t140, x11);
			}
			x13 = t141;
			let t148 = ix_on(live, t0);
			let t149 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t148, 88);
			let t150: R<1>;
			let t151 = bits(&live);
			if t151.count_ones() <= 2 {
				let t152 = core::mem::transmute::<R<2>, [u32; 16]>(t149);
				let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t154 = [0u32; 8];
				let mut t155 = t151;
				while t155 != 0 {
					let j = t155.trailing_zeros() as usize;
					t155 &= t155 - 1;
					let t156 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, t153[j]);
					t154[j] = if t156 { u32::MAX } else { 0 };
				}
				t150 = core::mem::transmute::<[u32; 8], R<1>>(t154);
			} else {
				t150 = i9b718872bf565273(l, lid0, live, t149, x1);
			}
			let mut t157 = Z1;
			let t158: R<1> = R([vandq_u32(live[0], t150[0])]);
			let t159: R<1> = R([vbicq_u32(live[0], t150[0])]);
			{
				let t160 = splat((-1i32) as u32);
				t157 = R([vbslq_u32(t158[0], t160[0], t157[0])]);
			}
			{
				let t161 = splat(1i32 as u32);
				t157 = R([vbslq_u32(t159[0], t161[0], t157[0])]);
			}
			x14 = t157;
			let t162: R<1>;
			let t163 = bits(&live);
			if t163.count_ones() <= 2 {
				let mut t164 = [0u32; 8];
				let mut t165 = t163;
				while t165 != 0 {
					let j = t165.trailing_zeros() as usize;
					t165 &= t165 - 1;
					let t166 = i2f3ce20c262c4bff(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
					t164[j] = vgetq_lane_u32::<0>(t166[0]);
				}
				t162 = core::mem::transmute::<[u32; 8], R<1>>(t164);
			} else {
				t162 = i86dfb1cfb598a9c2(l, lid0, live, x0b, x0i);
			}
			x15 = t162;
			let t167: R<1>;
			let t168 = bits(&live);
			if t168.count_ones() <= 2 {
				let t169 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t171 = [0u32; 8];
				let mut t172 = t168;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t174 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t173, t169[j] as i32, t170[j] != 0);
					t171[j] = if t174 { u32::MAX } else { 0 };
				}
				t167 = core::mem::transmute::<[u32; 8], R<1>>(t171);
			} else {
				t167 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t167;
			let t175: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t176: R<1>;
			let t177 = bits(&live);
			if t177.count_ones() <= 2 {
				let t178 = core::mem::transmute::<R<1>, [u32; 8]>(t175);
				let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t180 = [0u32; 8];
				let mut t181 = t177;
				while t181 != 0 {
					let j = t181.trailing_zeros() as usize;
					t181 &= t181 - 1;
					let t182: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t183 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t182, t178[j] as i32, t179[j] != 0);
					t180[j] = if t183 { u32::MAX } else { 0 };
				}
				t176 = core::mem::transmute::<[u32; 8], R<1>>(t180);
			} else {
				t176 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t175, x15);
			}
			x17 = t176;
			let t184: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t185: R<1> = R([vandq_u32(live[0], t184[0])]);
			if any(&t185) {
				let t186: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t187: R<1> = R([vmvnq_u32(x17[0])]);
				let t188: R<1> = R([vorrq_u32(t186[0], t187[0])]);
				let t189: R<1> = R([vandq_u32(t185[0], t188[0])]);
				{
					let t190 = Z1;
					res = R([vbslq_u32(t189[0], t190[0], res[0])]);
					live = R([vbicq_u32(live[0], t189[0])]);
				}
				let t191: R<1> = R([vandq_u32(t185[0], live[0])]);
				if any(&t191) {
					let t192 = ix_on(t191, t0);
					let t193 = ld_u64(x0b as *const u8, t192, 88);
					let t194 = ib2b2d3ebf762a722(l, lid0, t191, t193, x11);
					let t195 = i6f0a706f700b1f04(l, lid0, t191, t194.as_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t191[0], t195[0], res[0])]);
					live = R([vbicq_u32(live[0], t191[0])]);
				}
			}
			if any(&live) {
				let mut t196 = Z1;
				let t197: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t198: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t197) {
					let t199 = ix_on(t197, t0);
					let t200 = ld_u64(x0b as *const u8, t199, 88);
					let t201: R<1>;
					let t202 = bits(&t197);
					if t202.count_ones() <= 2 {
						let t203 = core::mem::transmute::<R<2>, [u32; 16]>(t200);
						let t204 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t205 = [0u32; 8];
						let mut t206 = t202;
						while t206 != 0 {
							let j = t206.trailing_zeros() as usize;
							t206 &= t206 - 1;
							let t207 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t203[8 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8, t204[j]);
							t205[j] = vgetq_lane_u32::<0>(t207[0]);
						}
						t201 = core::mem::transmute::<[u32; 8], R<1>>(t205);
					} else {
						t201 = ia931b8b27c609d86(l, lid0, t197, t200, x12);
					}
					let t208: R<1> = R([vsubq_u32(t201[0], x13[0])]);
					t196 = R([vbslq_u32(t197[0], t208[0], t196[0])]);
				}
				{
					let t209 = Z1;
					t196 = R([vbslq_u32(t198[0], t209[0], t196[0])]);
				}
				x19 = t196;
				let t210: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t211: R<1> = R([vmvnq_u32(x17[0])]);
				let t212: R<1> = R([vorrq_u32(t210[0], t211[0])]);
				let t213: R<1> = R([vandq_u32(live[0], t212[0])]);
				{
					res = R([vbslq_u32(t213[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t213[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t214 = live;
					loop {
						let t215: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t216: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t217: R<1> = R([vandq_u32(t215[0], t216[0])]);
						t214 = R([vandq_u32(t214[0], t217[0])]);
						if !any(&t214) { break; }
						let t218 = ix_on(t214, t0);
						let t219 = ld_u64(x0b as *const u8, t218, 88);
						let t220 = i8606449c724b172b(l, lid0, t214, t219, x20);
						let t221 = iota(0u32);
						let t222 = ix_on(t214, t221);
						let t223 = ld_u32((t220.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t222, 80);
						x20 = R([vbslq_u32(t214[0], t223[0], x20[0])]);
					}
					let t224: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t225: R<1> = R([vandq_u32(live[0], t224[0])]);
					{
						let t226: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t225[0], t226[0], res[0])]);
						live = R([vbicq_u32(live[0], t225[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t227 = live;
						loop {
							let t228: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t227 = R([vandq_u32(t227[0], t228[0])]);
							if !any(&t227) { break; }
							let t229 = ix_on(t227, t0);
							let t230 = ld_u64(x0b as *const u8, t229, 88);
							let t231 = i8606449c724b172b(l, lid0, t227, t230, x20);
							let t232: R<1>;
							let t233 = bits(&t227);
							if t233.count_ones() <= 2 {
								let mut t234 = [0u32; 8];
								let mut t235 = t233;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236: *const u8 = ((t231.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t237 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t236);
									t234[j] = t237;
								}
								t232 = core::mem::transmute::<[u32; 8], R<1>>(t234);
							} else {
								t232 = i54e2521cc0e44927(l, lid0, t227, t231.as_ptr() as *const u8, 0u32);
							}
							let t238: R<1> = R([vaddq_u32(x19[0], t232[0])]);
							x19 = R([vbslq_u32(t227[0], t238[0], x19[0])]);
							let t239 = iota(0u32);
							let t240 = ix_on(t227, t239);
							x20 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t240, 80);
							let t241: R<1> = R([vandq_u32(t227[0], live[0])]);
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

/// `xctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic71b905d35ba6aeb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [[u8; 112]; 8] {
	let mut x3 = [[0u8; 112]; 8];
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 104);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t4[j] as usize * 112));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t6[j] as usize * 112));
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t7, 104);
	let t9 = words1(t3);
	stj_u32(live, t8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t9[j] as usize * 112));
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x1b.wrapping_add(220u64 as usize) as *const u8, t11, 304);
	let t13 = words1(t3);
	stj_u32(live, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t13[j] as usize * 112));
	let t14 = ix_on(live, t10);
	let t15 = ld_u32(x1b.wrapping_add(228u64 as usize) as *const u8, t14, 304);
	let t16 = splat(1u32);
	let t17: R<1> = R([vsubq_u32(t15[0], t16[0])]);
	let t18 = words1(t3);
	stj_u32(live, t17, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t18[j] as usize * 112));
	let t19 = ix_on(live, t10);
	let t20 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t19, 304);
	let t21 = words1(t3);
	stj_u32(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t21[j] as usize * 112));
	let t22 = ix_on(live, t10);
	let t23 = ld_u32(x1b as *const u8, t22, 304);
	let t24 = words1(t3);
	stj_u32(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t24[j] as usize * 112));
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(216u64 as usize) as *const u8, t25, 304);
	let t27 = splat(112u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = splat64(x2 as usize as u64);
	let t30 = i9b1c3f4b861184ea(l, lid0, live, t29, t28, 8u32);
	let t31 = words1(t3);
	stj_u32(live, t30, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t31[j] as usize * 112));
	let t32 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t32[j] != 0 { core::ptr::copy((x1b.wrapping_add(232u64 as usize) as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(304)), ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 72); } }
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `parts_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `ch_view_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77ae4622f2e0427(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `src_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7957dd0db293cb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z1; 4];
	let mut x4_0 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i831f1dd950df02ec(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = ie513e820767d760f(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x4_0 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t4, 80);
	let t5 = addrs_w(x4_0, live);
	let t6 = ix_on(live, t3);
	x4_44 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
	let t7 = ix_on(live, t3);
	let t8 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(64) as *const u8, t7, 80);
	x4_64 = R([vtstq_u32(t8[0], t8[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], x3[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x3[0])]);
	{
		let t12 = splat((-1i32) as u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	if any(&t11) {
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(t11[0], x4_64[0])]);
		let t15: R<1> = R([vbicq_u32(t11[0], x4_64[0])]);
		if any(&t14) {
			let t16: R<1> = R([vsubq_u32(x2[0], x4_44[0])]);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
					t21[j] = t23 as u32;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t17 = i1c16358baa90b734(l, lid0, t14, x4_0, t16);
			}
			t13 = R([vbslq_u32(t14[0], t17[0], t13[0])]);
		}
		{
			let t24 = splat(1i32 as u32);
			t13 = R([vbslq_u32(t15[0], t24[0], t13[0])]);
		}
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `rel_continue_far`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a97ec65ebd02c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(x4);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = splat(x2);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words1(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17: R<1> = R([vorrq_u32(t15[0], t16[0])]);
	let t18 = words1(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `drop_parts_drop_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b9d6ba740827b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_stats_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c327144948ab2e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i56dd51b4131eaad8(l, lid0, live, t0.as_ptr(), x8);
		t4 = i98854e79d964f87d(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wave_seed_seed_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c3505ac0219cb7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z1; 4];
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i50f14941f585e4f8(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z1;
		x16 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 8];
			let mut t14y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(8 * r), t13[r]); }
			for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
			x17 = i18020c1d9e92c5db(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 8];
			let mut t17y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t17x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(8 * r), t16[r]); }
			for j in 0..8 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i18020c1d9e92c5db(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = iaa542842cbbedec1(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 8];
					let mut t21y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(8 * r), t20[r]); }
					for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 528u32, t22);
					let t23: R<1>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 8];
						let mut t26y = [0u32; 8];
						for r in 0..1 { vst1q_u32(t26x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(8 * r), t25[r]); }
						for j in 0..8 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<1> = R([vld1q_u32(t26x.as_ptr().add(0))]);
						let t28 = splat(4u32);
						let t29: R<1> = R([vmulq_u32(t28[0], t27[0])]);
						let t30 = splat(384u32);
						let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 8];
						let mut t34y = [0u32; 8];
						for r in 0..1 { vst1q_u32(t34x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(8 * r), t33[r]); }
						for j in 0..8 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36: R<1> = R([vmulq_u32(t35[0], x18[0])]);
					let t37 = splat(1u32);
					let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
					let t39 = splat(4u32);
					let t40: R<1> = R([vmulq_u32(t39[0], t38[0])]);
					let t41 = splat(448u32);
					let t42: R<1> = R([vaddq_u32(t41[0], t40[0])]);
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45: R<1> = R([vaddq_u32(x16[0], t44[0])]);
			let t46 = words1(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48: R<1> = R([vaddq_u32(x16[0], t12[0])]);
		let t49 = words1(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51: R<1> = R([vaddq_u32(x16[0], t50[0])]);
		let t52 = words1(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54: R<1> = R([vaddq_u32(x16[0], t53[0])]);
		let t55 = splat(1u32);
		let t56 = words1(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58: R<1> = R([vaddq_u32(x16[0], t57[0])]);
			let t59 = words1(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `probe_cmp_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic819e417fc938f07(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 + splat64(16u64);
	let t1 = idc55d78fa496ca83(l, lid0, live, x0, x1);
	res = i5c44b52a63abc7a4(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic848a1b9e59e9e96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8cb599f3538252b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = i180ca8d5ab5706b0(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = ic9c97a18f7cd0212(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9547b89660574b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i7695187dc5b9870f(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `fx_inputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic95fc8ed205069ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 <= 1u32;
	if !t0 {
		t0 = a1 == 2u32;
	}
	res = t0;
	return res;
}

/// `wv_settled`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9750fd86458a92d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i096e30986a79374c(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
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
		t2 = t3 as i32;
	} else {
		let mut t4: bool = x4 == 3u32;
		if t4 {
			t4 = x6 == 0u32;
		}
		let mut t5: bool = t4;
		if t5 {
			t5 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t5 as i32;
	}
	x7 = t2 != 0;
	let t6: u32;
	if x7 {
		t6 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t6 = 4294967295u32;
	}
	res = t6;
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `chains_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b74180b9f57e88(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic2d0a0315839dc95(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic2d0a0315839dc95(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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


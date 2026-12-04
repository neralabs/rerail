//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
pub(super) unsafe fn i8366292887aa9c72(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i73e42819266dde6d(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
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
		let t3 = i4d6c91b83dbac2f6(l, lid0, live, x0, 0u32);
		let t4: u64;
		if ((t3) < (16u32)) {
			let t5 = i4d6c91b83dbac2f6(l, lid0, live, x0, 0u32);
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
		let t6 = ie86df168e04c778f(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t6);
		let t7 = ic0ae91276da04f33(l, lid0, live, x0, 0u32);
		let t8 = i0564154e4e0dd4d3(l, lid0, live, t7, x4);
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t8) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let mut t9: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() != 0u32;
	if t9 {
		let t10 = ica391756c013cc73(l, lid0, live, x0, x1);
		t9 = !t10;
	}
	if t9 {
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned());
		return;
	}
	let t11 = i8389d2c68215f982(l, lid0, live, x0, t0.as_ptr());
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t13 = Z2;
		x5 = t13;
		let mut t14 = live;
		loop {
			let t15 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t16 = clt_r(x5, t15);
			let t17 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
			let t18 = clt_r(x5, t17);
			let t19 = t16 & t18;
			let t20 = t14 & t19;
			let mut t21: R<2> = t19;
			if any(&t20) {
				let t22 = ix_on(t20, x5);
				let t23 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t22, 1);
				let t24: R<2>;
				let t25 = bits(&t20);
				if t25.count_ones() <= 2 {
					let t26 = words2(x5);
					let mut t27 = [0u32; 8];
					let mut t28 = t25;
					while t28 != 0 {
						let j = t28.trailing_zeros() as usize;
						t28 &= t28 - 1;
						let t29 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, t26[j]);
						t27[j] = t29;
					}
					t24 = regs2(t27);
				} else {
					let t30 = splat64(x0 as usize as u64);
					t24 = icf0024cbfeca44f8(l, lid0, t20, t30, x5);
				}
				let t31 = ceq_r(t23, t24);
				t21 = bsl_r(t20, t31, t21);
			}
			t14 = t14 & t21;
			if !any(&t14) { break; }
			let t32 = x5;
			x5 = x5 - t14;
		}
		x6 = 0u32;
		let mut t33 = live;
		loop {
			let mut t34 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
			if (((x6) < (2u32))) {
				let t35 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
				t34 = clt_r(x5, t35);
			}
			t33 = t33 & t34;
			if !any(&t33) { break; }
			let mut t36 = Z2;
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
				let t40: R<2>;
				let t41 = bits(&t33);
				if t41.count_ones() <= 2 {
					let mut t42 = [0u32; 8];
					let mut t43 = t41;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, 0u32);
						t42[j] = t44;
					}
					t40 = regs2(t42);
				} else {
					let t45 = i4d6c91b83dbac2f6(l, lid0, t33, x0, 0u32);
					t40 = splat(t45);
				}
				let t46: R<4>;
				let t47 = bits(&t33);
				if t47.count_ones() <= 2 {
					let t48 = words2(t40);
					let mut t49 = [0u32; 16];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = i628b15295eef7236(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t48[j]);
						let t52: u64 = t51 as usize as u64;
						t49[j] = t52 as u32;
						t49[8 + j] = (t52 >> 32) as u32;
					}
					t46 = regs4(t49);
				} else {
					let t53 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
					t46 = i36d67f34075042e9(l, lid0, t33, t53, t40);
				}
				x7 = t46;
				let t54 = addrs_w(x7, t33);
				let t55 = ne64(x7, splat64(0u64));
				let t56 = t33 & t55;
				if any(&t56) {
					let t57: R<4>;
					let t58 = bits(&t56);
					if t58.count_ones() <= 2 {
						let mut t59 = [0u32; 16];
						let mut t60 = t58;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), x0, 0u32);
							let t62: u64 = t61 as u64;
							t59[j] = t62 as u32;
							t59[8 + j] = (t62 >> 32) as u32;
						}
						t57 = regs4(t59);
					} else {
						let t63 = ic0ae91276da04f33(l, lid0, t56, x0, 0u32);
						t57 = splat64(t63 as u64);
					}
					let t64 = i581794477f5ef7a3(l, lid0, t56, x7, t57);
					let t65 = iota(0u32);
					let t66 = ix_on(t56, t65);
					let t67 = ld_u32((t64.as_ptr() as *const u8) as *const u8, t66, 8);
					x8_0 = bsl_r(t56, t67, x8_0);
					let t68 = ix_on(t56, t65);
					let t69 = ld_u32((t64.as_ptr() as *const u8).wrapping_add(4) as *const u8, t68, 8);
					x8_4 = bsl_r(t56, t69, x8_4);
					if any(&t56) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(5u32); }
					let t70 = x7 + splat64(136u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t54[j].wrapping_add(136u64 as u64 as usize));
					let t72 = t70 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
					let t73: u64 = 1i64 as u64;
					let t74 = splat(t73 as u32);
					let t75 = splat((t73 >> 32) as u32);
					let (mut t76xl, mut t76xh, mut t76yl, mut t76yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t76xl.as_mut_ptr().add(0), t72[0]); vst1q_u32(t76xh.as_mut_ptr().add(0), t72[2]); vst1q_u32(t76yl.as_mut_ptr().add(0), t74[0]); vst1q_u32(t76yh.as_mut_ptr().add(0), t75[0]);
					vst1q_u32(t76xl.as_mut_ptr().add(4), t72[1]); vst1q_u32(t76xh.as_mut_ptr().add(4), t72[3]); vst1q_u32(t76yl.as_mut_ptr().add(4), t74[1]); vst1q_u32(t76yh.as_mut_ptr().add(4), t75[1]);
					for j in 0..8 { let q = (((t76xh[j] as u64) << 32 | t76xl[j] as u64) as i64).checked_div(((t76yh[j] as u64) << 32 | t76yl[j] as u64) as i64).unwrap_or(0) as u64; t76xl[j] = q as u32; t76xh[j] = (q >> 32) as u32; }
					let t77: R<2> = R([vld1q_u32(t76xl.as_ptr().add(0)), vld1q_u32(t76xl.as_ptr().add(4))]);
					let t78: R<2> = R([vld1q_u32(t76xh.as_ptr().add(0)), vld1q_u32(t76xh.as_ptr().add(4))]);
					let t79 = cat_w(t77, t78);
					let t80: R<2> = lo(t79);
					let t81 = bits(&t56);
					if t81 != 0 {
					    let j = 31 - t81.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(words2(t80)[j]);
					}
					let t82 = bits(&t56);
					if t82 != 0 {
					    let j = 31 - t82.leading_zeros() as usize;
					    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(x8_0)[j]);
					}
					let t83 = bits(&t56);
					if t83 != 0 {
					    let j = 31 - t83.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(x8_4)[j]);
					}
					live = live & !t56;
				}
			}
			let t84: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t36[r])));
			if any(&t84) {
				x9 = 0u32;
				let t85: R<2>;
				let t86 = bits(&t84);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t0.as_ptr());
						t87[j] = t89;
					}
					t85 = regs2(t87);
				} else {
					let t90 = i8eb4362199b4fe16(l, lid0, t84, t0.as_ptr());
					t85 = splat(t90);
				}
				x10 = t85;
				let mut t91 = t84;
				loop {
					let t92 = splat(x9);
					let t93 = clt_r(t92, x10);
					t91 = t91 & t93;
					if !any(&t91) { break; }
					let mut t94 = Z2;
					let t95: R<4>;
					let t96 = bits(&t91);
					if t96.count_ones() <= 2 {
						let mut t97 = [0u32; 16];
						let mut t98 = t96;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
							let t100: u64 = t99 as usize as u64;
							t97[j] = t100 as u32;
							t97[8 + j] = (t100 >> 32) as u32;
						}
						t95 = regs4(t97);
					} else {
						let t101 = ic74a0ba20f882411(l, lid0, t91, t0.as_ptr(), x9);
						t95 = splat64(t101 as usize as u64);
					}
					x11 = t95;
					let t102 = addrs_w(x11, t91);
					let t103 = x11 + splat64(0u64);
					let t104: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(0u64 as u64 as usize));
					x12 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
					let t105 = x11 + splat64(4u64);
					let t106: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(4u64 as u64 as usize));
					x13 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
					let t107: R<2>;
					if ((x6) == (0u32)) {
						let t108 = splat(2u32);
						let t109 = ceq_r(x13, t108);
						let t110 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t111 = cge_r(x12, t110);
						let t112 = t109 & t111;
						t107 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t112[r])));
					} else {
						let t113 = ceq_r(x13, t13);
						let t114 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t115 = ceq_r(x12, t114);
						let t116 = t113 & t115;
						t107 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t116[r])));
					}
					x14 = tst_r(t107, t107);
					x15 = 0u32;
					let mut t117 = t91;
					loop {
						let t118: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(136usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[r])));
						t117 = t117 & t118;
						if !any(&t117) { break; }
						let t119: R<2>;
						let t120 = bits(&t117);
						if t120.count_ones() <= 2 {
							let t121 = words4(x11);
							let mut t122 = [0u32; 8];
							let mut t123 = t120;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, x15);
								t122[j] = t124;
							}
							t119 = regs2(t122);
						} else {
							let t125 = splat(x15);
							t119 = ifb0d6a70d95b3f3a(l, lid0, t117, x11, t125);
						}
						let t126: R<2>;
						let t127 = bits(&t117);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 8];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, x15);
								t128[j] = t130;
							}
							t126 = regs2(t128);
						} else {
							let t131 = i4d6c91b83dbac2f6(l, lid0, t117, x0, x15);
							t126 = splat(t131);
						}
						let t132 = ceq_r(t119, t126);
						x14 = bsl_r(t117, t132, x14);
						let t133 = t117 & live;
						let t134 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t135 = !x14;
					let t136 = t91 & t135;
					if any(&t136) {
						t94 = t94 | t136;
					}
					let t137: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t91[r], live[r]), t94[r])));
					if any(&t137) {
						if ((x6) == (0u32)) {
							if any(&t137) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
							let t138 = splat64(x0 as usize as u64);
							i861a343857d6449d(l, lid0, t137, t138, x11);
							live = live & !t137;
						}
						let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t137[r], live[r]), t94[r])));
						if any(&t139) {
							x16 = splat64(2611923443488327891u64);
							x17 = 0u32;
							loop {
								if !(x17 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
								let t140: R<4>;
								let t141 = bits(&t139);
								if t141.count_ones() <= 2 {
									let mut t142 = [0u32; 16];
									let mut t143 = t141;
									while t143 != 0 {
										let j = t143.trailing_zeros() as usize;
										t143 &= t143 - 1;
										let t144 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), x0, x17);
										let t145: u64 = t144 as u64;
										t142[j] = t145 as u32;
										t142[8 + j] = (t145 >> 32) as u32;
									}
									t140 = regs4(t142);
								} else {
									let t146 = ic0ae91276da04f33(l, lid0, t139, x0, x17);
									t140 = splat64(t146 as u64);
								}
								let t147: R<4>;
								let t148 = bits(&t139);
								if t148.count_ones() <= 2 {
									let t149 = words4(x16);
									let t150 = words4(t140);
									let mut t151 = [0u32; 16];
									let mut t152 = t148;
									while t152 != 0 {
										let j = t152.trailing_zeros() as usize;
										t152 &= t152 - 1;
										let t153 = i643aab572f1ef094(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t149[8 + j] as u64) << 32 | t149[j] as u64, (t150[8 + j] as u64) << 32 | t150[j] as u64);
										let t154: u64 = t153;
										t151[j] = t154 as u32;
										t151[8 + j] = (t154 >> 32) as u32;
									}
									t147 = regs4(t151);
								} else {
									let t155 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
									t147 = icc0936314fd6ce59(l, lid0, t139, t155, 0u32, x16, t140);
								}
								x16 = t147;
								let t156 = x17;
								x17 = x17.wrapping_add(1u32);
							}
							let t157: R<4>;
							let t158 = bits(&t139);
							if t158.count_ones() <= 2 {
								let t159 = words4(x16);
								let mut t160 = [0u32; 16];
								let mut t161 = t158;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i3e811829acc2f529(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t159[8 + j] as u64) << 32 | t159[j] as u64);
									let t163: u64 = t162;
									t160[j] = t163 as u32;
									t160[8 + j] = (t163 >> 32) as u32;
								}
								t157 = regs4(t160);
							} else {
								let t164 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t157 = i121ee0d20bc50bf1(l, lid0, t139, t164, 0u32, x9, x16);
							}
							x18 = t157;
							if any(&t139) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(1u32); }
							if any(&t139) { (x0.wrapping_add(156usize) as *mut u32).write_unaligned(x9); }
							let t165 = shr64(x18, 32u64 as u32);
							let t166: R<2> = lo(t165);
							let t167 = bits(&t139);
							if t167 != 0 {
							    let j = 31 - t167.leading_zeros() as usize;
							    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(t166)[j]);
							}
							let t168: R<2> = lo(x18);
							let t169 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
							let t170 = t169 + t168;
							let t171 = bits(&t139);
							if t171 != 0 {
							    let j = 31 - t171.leading_zeros() as usize;
							    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(t170)[j]);
							}
							live = live & !t139;
						}
					}
					let t172 = t91 & live;
					let t173 = x9;
					x9 = x9.wrapping_add(1u32);
					t91 = t91 & live;
				}
			}
			let t174 = t33 & live;
			let t175 = x6;
			x6 = x6.wrapping_add(1u32);
			t33 = t33 & live;
		}
		if any(&live) {
			let t176 = ceq_r(x5, t13);
			let t177 = live & t176;
			{
				live = live & !t177;
			}
			if any(&live) {
				x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
				x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
				let mut t178 = live;
				loop {
					let t179 = clt_r(x19, x20);
					t178 = t178 & t179;
					if !any(&t178) { break; }
					let t180 = x19 + x20;
					x21 = R(core::array::from_fn(|r| vshlq_u32(t180[r], vdupq_n_s32(-1))));
					let t181 = splat64(x0 as usize as u64);
					let t182 = i0bf7bf38402a93be(l, lid0, t178, t181, t0.as_ptr(), x21, x5);
					let t183 = splat(0i32 as u32);
					let t184: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t182[r]), vreinterpretq_s32_u32(t183[r]))));
					let t185 = t178 & t184;
					{
						let t186 = splat(1u32);
						let t187 = x21 + t186;
						x19 = bsl_r(t185, t187, x19);
					}
					let t188 = t178 & !t184;
					{
						x20 = bsl_r(t188, x21, x20);
					}
				}
				(x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32);
				let t189 = bits(&live);
				if t189 != 0 {
				    let j = 31 - t189.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(words2(x5)[j]);
				}
				let t190 = bits(&live);
				if t190 != 0 {
				    let j = 31 - t190.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(x19)[j]);
				}
			}
		}
	}
}

/// `probe_open_below`.
pub(super) unsafe fn i8389d2c68215f982(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> R<2> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(48usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x1 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: *const u8 = core::ptr::null();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 14];
	let mut x13 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(184usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
	x3 = Z2;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(x3, t1);
		let t3 = splat(a0);
		let t4 = clt_r(x3, t3);
		let t5 = t2 & t4;
		let t6 = t0 & t5;
		let mut t7: R<2> = t5;
		if any(&t6) {
			let t8 = ix_on(t6, x3);
			let t9 = ld_u8(a1 as *const u8, t8, 1);
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = words2(x3);
				let mut t13 = [0u32; 8];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, t12[j]);
					t13[j] = t15;
				}
				t10 = regs2(t13);
			} else {
				let t16 = splat64(x0 as usize as u64);
				t10 = icf0024cbfeca44f8(l, lid0, t6, t16, x3);
			}
			let t17 = ceq_r(t9, t10);
			t7 = bsl_r(t6, t17, t7);
		}
		t0 = t0 & t7;
		if !any(&t0) { break; }
		let t18 = x3;
		x3 = x3 - t0;
	}
	let t19 = splat(x2);
	let t20 = ceq_r(x3, t19);
	let t21 = splat(if x2 < a0 { u32::MAX } else { 0 });
	let t22 = t20 & t21;
	let t23 = splat(if ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as u32) == (x0.wrapping_add(184usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
	let t24 = t22 & t23;
	let t25 = live & t24;
	if any(&t25) {
		x4 = splat(a2);
		let t26 = splat(a3);
		x5 = t26;
		let mut t27 = t25;
		loop {
			let t28 = clt_r(x4, x5);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x4 + x5;
			x6 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			let t30 = splat64(x0 as usize as u64);
			let t31 = splat(x2);
			let t32 = i0bf7bf38402a93be(l, lid0, t27, t30, x1, x6, t31);
			let t33 = splat(0i32 as u32);
			let t34: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t32[r]), vreinterpretq_s32_u32(t33[r]))));
			let t35 = t27 & t34;
			{
				let t36 = splat(1u32);
				let t37 = x6 + t36;
				x4 = bsl_r(t35, t37, x4);
			}
			let t38 = t27 & !t34;
			{
				x5 = bsl_r(t38, x6, x5);
			}
		}
		x7 = x4;
		x5 = t26;
		let mut t39 = t25;
		loop {
			let t40 = clt_r(x4, x5);
			t39 = t39 & t40;
			if !any(&t39) { break; }
			let t41 = x4 + x5;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t41[r], vdupq_n_s32(-1))));
			let t42 = splat64(x0 as usize as u64);
			let t43 = splat(x2);
			let t44 = i0bf7bf38402a93be(l, lid0, t39, t42, x1, x8, t43);
			let t45 = splat(0i32 as u32);
			let t46: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t44[r]), vreinterpretq_s32_u32(t45[r]))));
			let t47 = t39 & t46;
			{
				let t48 = splat(1u32);
				let t49 = x8 + t48;
				x4 = bsl_r(t47, t49, x4);
			}
			let t50 = t39 & !t46;
			{
				x5 = bsl_r(t50, x8, x5);
			}
		}
		x9 = x4;
		x4 = x7;
		x5 = x9;
		let mut t51 = t25;
		loop {
			let t52 = clt_r(x4, x5);
			t51 = t51 & t52;
			if !any(&t51) { break; }
			let t53 = x4 + x5;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t53[r], vdupq_n_s32(-1))));
			let t54 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t55 = iafd14c18336caf38(l, lid0, t51, x1, x10, t54);
			let t56 = lt64s(t55, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
			let t57 = t51 & t56;
			{
				let t58 = splat(1u32);
				let t59 = x10 + t58;
				x4 = bsl_r(t57, t59, x4);
			}
			let t60 = t51 & !t56;
			{
				x5 = bsl_r(t60, x10, x5);
			}
		}
		if any(&t25) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32); }
		if any(&t25) { (x0.wrapping_add(168usize) as *mut u32).write_unaligned(x2); }
		let t61 = bits(&t25);
		if t61 != 0 {
		    let j = 31 - t61.leading_zeros() as usize;
		    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(x7)[j]);
		}
		let t62 = bits(&t25);
		if t62 != 0 {
		    let j = 31 - t62.leading_zeros() as usize;
		    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(x4)[j]);
		}
		let t63 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t25, t63, res);
		live = live & !t25;
	}
	if any(&live) {
		x11 = 0u32;
		let t64: R<2>;
		let t65 = bits(&live);
		if t65.count_ones() <= 2 {
			let mut t66 = [0u32; 8];
			let mut t67 = t65;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				let t68 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), x1);
				t66[j] = t68;
			}
			t64 = regs2(t66);
		} else {
			let t69 = i8eb4362199b4fe16(l, lid0, live, x1);
			t64 = splat(t69);
		}
		x12 = t64;
		let mut t70 = live;
		loop {
			let t71 = splat(x11);
			let t72 = clt_r(t71, x12);
			t70 = t70 & t72;
			if !any(&t70) { break; }
			let mut t73 = Z2;
			let t74: R<4>;
			let t75 = bits(&t70);
			if t75.count_ones() <= 2 {
				let mut t76 = [0u32; 16];
				let mut t77 = t75;
				while t77 != 0 {
					let j = t77.trailing_zeros() as usize;
					t77 &= t77 - 1;
					let t78 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), x1, x11);
					let t79: u64 = t78 as usize as u64;
					t76[j] = t79 as u32;
					t76[8 + j] = (t79 >> 32) as u32;
				}
				t74 = regs4(t76);
			} else {
				let t80 = ic74a0ba20f882411(l, lid0, t70, x1, x11);
				t74 = splat64(t80 as usize as u64);
			}
			x13 = t74;
			let t81 = addrs_w(x13, t70);
			let t82 = x13 + splat64(4u64);
			let t83: [usize; 8] = core::array::from_fn(|j| t81[j].wrapping_add(4u64 as u64 as usize));
			let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
			let t85 = splat(2u32);
			let t86 = ceq_r(t84, t85);
			let t87 = x13 + splat64(0u64);
			let t88: [usize; 8] = core::array::from_fn(|j| t81[j].wrapping_add(0u64 as u64 as usize));
			let t89 = ldj_u32(|j| (t88[j] as *const u8) as *const u8);
			let t90 = splat(x2);
			let t91 = cgt_r(t89, t90);
			let t92 = t86 & t91;
			let t93 = t70 & t92;
			let mut t94: R<2> = t92;
			if any(&t93) {
				let t95: R<2>;
				let t96 = bits(&t93);
				if t96.count_ones() <= 2 {
					let t97 = words4(x13);
					let mut t98 = [0u32; 8];
					let mut t99 = t96;
					while t99 != 0 {
						let j = t99.trailing_zeros() as usize;
						t99 &= t99 - 1;
						let t100 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, x2);
						t98[j] = t100;
					}
					t95 = regs2(t98);
				} else {
					let t101 = splat(x2);
					t95 = ifb0d6a70d95b3f3a(l, lid0, t93, x13, t101);
				}
				let t102 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
				let t103 = ceq_r(t95, t102);
				t94 = bsl_r(t93, t103, t94);
			}
			x14 = t94;
			x15 = 0u32;
			let mut t104 = t70;
			loop {
				let t105: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < x2 { u32::MAX } else { 0 }), x14[r])));
				t104 = t104 & t105;
				if !any(&t104) { break; }
				let t106: R<2>;
				let t107 = bits(&t104);
				if t107.count_ones() <= 2 {
					let t108 = words4(x13);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, x15);
						t109[j] = t111;
					}
					t106 = regs2(t109);
				} else {
					let t112 = splat(x15);
					t106 = ifb0d6a70d95b3f3a(l, lid0, t104, x13, t112);
				}
				let t113: R<2>;
				let t114 = bits(&t104);
				if t114.count_ones() <= 2 {
					let mut t115 = [0u32; 8];
					let mut t116 = t114;
					while t116 != 0 {
						let j = t116.trailing_zeros() as usize;
						t116 &= t116 - 1;
						let t117 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, x15);
						t115[j] = t117;
					}
					t113 = regs2(t115);
				} else {
					let t118 = i4d6c91b83dbac2f6(l, lid0, t104, x0, x15);
					t113 = splat(t118);
				}
				let t119 = ceq_r(t106, t113);
				x14 = bsl_r(t104, t119, x14);
				let t120 = t104 & live;
				let t121 = x15;
				x15 = x15.wrapping_add(1u32);
			}
			let t122 = !x14;
			let t123 = t70 & t122;
			if any(&t123) {
				t73 = t73 | t123;
			}
			let t124: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t73[r])));
			if any(&t124) {
				if any(&t124) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
				if ((x2) != (0u32)) {
					let t125 = splat64(x0 as usize as u64);
					i861a343857d6449d(l, lid0, t124, t125, x13);
				} else {
					x16 = a4;
					let t126 = x13 - splat64((x16 as usize as i64) as u64);
					let t127: u64 = 1i64 as u64;
					let t128 = splat(t127 as u32);
					let t129 = splat((t127 >> 32) as u32);
					let (mut t130xl, mut t130xh, mut t130yl, mut t130yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t130xl.as_mut_ptr().add(0), t126[0]); vst1q_u32(t130xh.as_mut_ptr().add(0), t126[2]); vst1q_u32(t130yl.as_mut_ptr().add(0), t128[0]); vst1q_u32(t130yh.as_mut_ptr().add(0), t129[0]);
					vst1q_u32(t130xl.as_mut_ptr().add(4), t126[1]); vst1q_u32(t130xh.as_mut_ptr().add(4), t126[3]); vst1q_u32(t130yl.as_mut_ptr().add(4), t128[1]); vst1q_u32(t130yh.as_mut_ptr().add(4), t129[1]);
					for j in 0..8 { let q = (((t130xh[j] as u64) << 32 | t130xl[j] as u64) as i64).checked_div(((t130yh[j] as u64) << 32 | t130yl[j] as u64) as i64).unwrap_or(0) as u64; t130xl[j] = q as u32; t130xh[j] = (q >> 32) as u32; }
					let t131: R<2> = R([vld1q_u32(t130xl.as_ptr().add(0)), vld1q_u32(t130xl.as_ptr().add(4))]);
					let t132: R<2> = R([vld1q_u32(t130xh.as_ptr().add(0)), vld1q_u32(t130xh.as_ptr().add(4))]);
					let t133 = cat_w(t131, t132);
					x17 = lo(t133);
					let t134 = splat(40u32);
					let t135 = x17 + t134;
					let t136: R<2>;
					let t137 = bits(&t124);
					if t137.count_ones() <= 2 {
						let t138 = words2(t135);
						let mut t139 = [0u32; 8];
						let mut t140 = t137;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x16, t138[j], 4u32);
							t139[j] = t141;
						}
						t136 = regs2(t139);
					} else {
						let t142 = splat64(x16 as usize as u64);
						t136 = i1c43e472eaa43ec5(l, lid0, t124, t142, t135, 4u32);
					}
					let t143 = bits(&t124);
					if t143 != 0 {
					    let j = 31 - t143.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(words2(t136)[j]);
					}
					if any(&t124) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32); }
					let t144 = x17 + t134;
					let t145: R<2>;
					let t146 = bits(&t124);
					if t146.count_ones() <= 2 {
						let t147 = words2(t144);
						let mut t148 = [0u32; 8];
						let mut t149 = t146;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = i73dce52077d13813(l, lid0, splat(u32::MAX), x16, t147[j]);
							t148[j] = t150;
						}
						t145 = regs2(t148);
					} else {
						let t151 = splat64(x16 as usize as u64);
						t145 = ie9d32d32f2cbad6b(l, lid0, t124, t151, t144);
					}
					let t152 = bits(&t124);
					if t152 != 0 {
					    let j = 31 - t152.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(t145)[j]);
					}
				}
				x18 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
				x19 = splat((x0.wrapping_add(164usize) as *const u32).read_unaligned());
				let mut t153 = t124;
				loop {
					let t154 = clt_r(x18, x19);
					t153 = t153 & t154;
					if !any(&t153) { break; }
					let t155 = x18 + x19;
					x20 = R(core::array::from_fn(|r| vshlq_u32(t155[r], vdupq_n_s32(-1))));
					let t156: R<2>;
					let t157 = bits(&t153);
					if t157.count_ones() <= 2 {
						let t158 = words2(x20);
						let mut t159 = [0u32; 8];
						let mut t160 = t157;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), x0, t158[j]);
							t159[j] = t161;
						}
						t156 = regs2(t159);
					} else {
						let t162 = splat64(x0 as usize as u64);
						t156 = if3e458982472362b(l, lid0, t153, t162, x20);
					}
					let t163 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t164 = iafd14c18336caf38(l, lid0, t153, x1, t156, t163);
					let t165 = lt64s(t164, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
					let t166 = t153 & t165;
					{
						let t167 = splat(1u32);
						let t168 = x20 + t167;
						x18 = bsl_r(t166, t168, x18);
					}
					let t169 = t153 & !t165;
					{
						x19 = bsl_r(t169, x20, x19);
					}
				}
				let t170 = bits(&t124);
				if t170 != 0 {
				    let j = 31 - t170.leading_zeros() as usize;
				    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(x18)[j]);
				}
				let t171 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t124, t171, res);
				live = live & !t124;
			}
			let t172 = t70 & live;
			let t173 = x11;
			x11 = x11.wrapping_add(1u32);
			t70 = t70 & live;
		}
		if any(&live) {
			let t174 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t174, res);
			live = live & !live;
		}
	}
	res
}

/// `probe_of`.
pub(super) unsafe fn i83a36e73de56c0f6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 200]; 8] {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i861fa077bfc2d100(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `ch_lower`.
pub(super) unsafe fn i83a51c17903672d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: u32, x4: R<2>, x5b: *const u8, x5i: u32, x6: bool) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x17: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x54: u32 = 0;
	let mut x63: u32 = 0;
	let mut x74: u32 = 0;
	let mut x82: u32 = 0;
	let [mut x10, mut x13, mut x14, mut x15, mut x16, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x42, mut x44, mut x49, mut x50, mut x51, mut x52, mut x53, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x67, mut x68, mut x69, mut x71, mut x72, mut x73, mut x75, mut x77, mut x78, mut x79, mut x80, mut x81, mut x83, mut x85, mut x86, mut x87, mut x88] = [Z2; 53];
	let [mut x7, mut x8, mut x9, mut x11, mut x12, mut x18, mut x19, mut x26, mut x30, mut x40, mut x43, mut x45, mut x46, mut x47, mut x48, mut x56, mut x70, mut x76, mut x84] = [Z4; 19];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iec62c99b447070c7(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = Z2;
		x7 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x8 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x9 = ib22974c45b223b2c(l, lid0, live, t5, t6, x2, t9);
		x10 = i80082ea18b38e496(l, lid0, live, x0, x1, x7, x8);
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = regs4(t12);
		} else {
			let t16 = i2d811dd0d40d6ed8(l, lid0, live, x1, 23u32);
			t10 = splat64(t16 as u64);
		}
		x11 = t10;
		let t17: R<4>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 22u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, live, x1, 22u32);
			t17 = splat64(t23 as u64);
		}
		x12 = t17;
		x13 = t1;
		x14 = t1;
		x15 = t7;
		x16 = t7;
		x17 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x18 = t24;
		x19 = t24;
		x20 = ic5e006752864de91(l, lid0, live, x0, x7, x8, 1i32 != 0, t24, t24);
		let mut t25 = live;
		loop {
			let t26 = cne_r(x20, t1);
			t25 = t25 & t26;
			if !any(&t25) { break; }
			x18 = i13051206617fb895(l, lid0, t25, x0, x20);
			x19 = i01879d3765351561(l, lid0, t25, x0, x20);
			x17 = 0i32 != 0;
			let t27 = splat(a2);
			let t28 = splat(4u32);
			let t29 = ib22974c45b223b2c(l, lid0, t25, t5, t27, x20, t28);
			let t30 = ne64(t29, x11);
			let t31 = t25 & t30;
			{
				let t32 = x16;
				x16 = x16 - t31;
				let t33 = splat(x3);
				let t34 = ceq_r(x16, t33);
				let t35: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t34[r])));
				let t36 = t31 & t35;
				{
					x13 = bsl_r(t36, x20, x13);
					x14 = bsl_r(t36, x15, x14);
				}
			}
			let t37 = x15;
			x15 = x15 - t25;
			let t38 = t25 & live;
			x20 = ic5e006752864de91(l, lid0, t38, x0, x7, x8, x17, x18, x19);
		}
		let t39 = !x10;
		let t40 = x16 + t8;
		let t41 = splat(x3);
		let t42 = ceq_r(t41, t40);
		x21 = t39 & t42;
		let t43 = splat64(((-1i32) as i64) as u64);
		let t44 = splat64(((-1i32) as i64) as u64);
		x22 = i0c81ca542bd82f83(l, lid0, live, x0, x7, x8, t43, t44);
		let t45: R<2> = lo(x7);
		let t46 = x4 + t7;
		let t47 = words2(t46);
		stj_u32(live, t45, |j| (x1 as *mut u8).add(t47[j] as usize * 1));
		let t48: R<2> = lo(x8);
		let t49 = splat(4u32);
		let t50 = x4 + t49;
		let t51 = words2(t50);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t51[j] as usize * 1));
		let t52: R<2> = lo(x9);
		let t53 = splat(8u32);
		let t54 = x4 + t53;
		let t55 = words2(t54);
		stj_u32(live, t52, |j| (x1 as *mut u8).add(t55[j] as usize * 1));
		let t56 = i56da840f40612e81(l, lid0, live, x0, x7);
		let t57 = splat(12u32);
		let t58 = x4 + t57;
		let t59 = words2(t58);
		stj_u32(live, t56, |j| (x1 as *mut u8).add(t59[j] as usize * 1));
		let t60 = splat(16u32);
		let t61 = x4 + t60;
		let t62 = words2(t61);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let mut t63 = Z2;
		let t64 = live & x10;
		let t65 = live & !x10;
		{
			t63 = bsl_r(t64, t7, t63);
		}
		{
			let mut t66 = Z2;
			let t67 = t65 & x21;
			let t68 = t65 & !x21;
			{
				t66 = bsl_r(t67, t9, t66);
			}
			{
				t66 = bsl_r(t68, t8, t66);
			}
			t63 = bsl_r(t65, t66, t63);
		}
		let t69 = splat(20u32);
		let t70 = x4 + t69;
		let t71 = words2(t70);
		stj_u32(live, t63, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
		let mut t72 = Z2;
		let t73 = live & x21;
		let t74 = live & !x21;
		{
			t72 = bsl_r(t73, t8, t72);
		}
		{
			t72 = bsl_r(t74, t7, t72);
		}
		let t75 = x15 + t72;
		let t76 = splat(24u32);
		let t77 = x4 + t76;
		let t78 = words2(t77);
		stj_u32(live, t75, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let t79 = splat(28u32);
		let t80 = x4 + t79;
		let t81 = words2(t80);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(32u32);
		let t83 = x4 + t82;
		let t84 = words2(t83);
		stj_u32(live, x22, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(36u32);
		let t86 = x4 + t85;
		let t87 = words2(t86);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(40u32);
		let t89 = x4 + t88;
		let t90 = splat(x3);
		let t91 = words2(t89);
		stj_u32(live, t90, |j| (x1 as *mut u8).add(t91[j] as usize * 1));
		let t92 = splat(44u32);
		let t93 = x4 + t92;
		let t94 = words2(t93);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		x23 = t57;
		x24 = t7;
		x25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x26 = splat64(0u64);
		let t95 = live & x21;
		if any(&t95) {
			let t96 = t49 * x23;
			let t97 = x4 + t96;
			let t98 = splat(7u32);
			let t99 = words2(t97);
			stj_u32(t95, t98, |j| (x1 as *mut u8).add(t99[j] as usize * 1));
			let t100: R<2> = lo(x9);
			let t101 = x23 + t8;
			let t102 = t49 * t101;
			let t103 = x4 + t102;
			let t104 = words2(t103);
			stj_u32(t95, t100, |j| (x1 as *mut u8).add(t104[j] as usize * 1));
			let t105 = x23 + t9;
			let t106 = t49 * t105;
			let t107 = x4 + t106;
			let t108 = words2(t107);
			stj_u32(t95, x22, |j| (x1 as *mut u8).add(t108[j] as usize * 1));
			let t109 = splat(3u32);
			let t110 = x23 + t109;
			let t111 = t49 * t110;
			let t112 = x4 + t111;
			let t113 = splat(511u32);
			let t114 = words2(t112);
			stj_u32(t95, t113, |j| (x1 as *mut u8).add(t114[j] as usize * 1));
			let t115 = x23 + t49;
			let t116 = t49 * t115;
			let t117 = x4 + t116;
			let t118 = words2(t117);
			stj_u32(t95, t1, |j| (x1 as *mut u8).add(t118[j] as usize * 1));
			let t119 = splat(5u32);
			let t120 = x23 + t119;
			let t121 = t49 * t120;
			let t122 = x4 + t121;
			let t123 = words2(t122);
			stj_u32(t95, t1, |j| (x1 as *mut u8).add(t123[j] as usize * 1));
			let t124 = splat(6u32);
			let t125 = x23 + t124;
			let t126 = t49 * t125;
			let t127 = x4 + t126;
			let t128 = words2(t127);
			stj_u32(t95, t7, |j| (x1 as *mut u8).add(t128[j] as usize * 1));
			x27 = t7;
			x28 = 0u32;
			let mut t129 = t95;
			loop {
				let t130 = splat(x28);
				let t131 = clt_r(t130, x22);
				t129 = t129 & t131;
				if !any(&t129) { break; }
				let t132 = splat64(((-1i32) as i64) as u64);
				let t133 = splat64(((-1i32) as i64) as u64);
				let t134 = splat(x28);
				x29 = i56ad833411b3f4b2(l, lid0, t129, x0, x7, x8, t132, t133, t134);
				let t135 = ceq_r(x29, t1);
				let t136 = t129 & t135;
				{
					res = bsl_r(t136, t53, res);
					live = live & !t136;
				}
				let t137 = t129 & live;
				if any(&t137) {
					let t138 = cat_w(lo(x29), Z2);
					x31 = iff197201f43448af(l, lid0, t137, x0, x7, t138, &mut x30);
					x32 = t7;
					let t139 = x23 + t53;
					let t140 = splat(4u32.wrapping_mul(x28));
					x33 = t139 + t140;
					let t141 = t49 * x33;
					let t142 = x4 + t141;
					let t143 = words2(t142);
					stj_u32(t137, t7, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
					let t144 = ceq_r(x31, t8);
					let t145 = t137 & t144;
					if any(&t145) {
						let t146: R<2>;
						let t147 = bits(&t145);
						if t147.count_ones() <= 2 {
							let t148 = words2(x4);
							let t149 = words2(x33);
							let t150 = words4(x30);
							let mut t151 = [0u32; 8];
							let mut t152 = t147;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t148[j], t149[j], ((t150[8 + j] as u64) << 32 | t150[j] as u64) as i64);
								t151[j] = t153;
							}
							t146 = regs2(t151);
						} else {
							t146 = i54bcb1da4862f156(l, lid0, t145, x1, x4, x33, x30);
						}
						x34 = t146;
						let t154 = cne_r(x34, t1);
						let t155 = t145 & t154;
						if any(&t155) {
							x31 = bsl_r(t155, t109, x31);
							let t156 = x34 + t8;
							let t157 = t49 * t156;
							let t158 = x4 + t157;
							let t159 = ix_on(t155, t158);
							let t160 = ld_u32(x1 as *const u8, t159, 1);
							x32 = bsl_r(t155, t160, x32);
						}
						let t161 = t145 & !t154;
						{
							let t162: R<2>;
							let t163 = bits(&t161);
							if t163.count_ones() <= 2 {
								let mut t164 = [0u32; 8];
								let mut t165 = t163;
								while t165 != 0 {
									let j = t165.trailing_zeros() as usize;
									t165 &= t165 - 1;
									let t166 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t164[j] = t166;
								}
								t162 = regs2(t164);
							} else {
								let t167 = i1810c14a5cd977f1(l, lid0, t161, 0u32, 254u32, x28);
								t162 = splat(t167);
							}
							x32 = bsl_r(t161, t162, x32);
						}
					}
					let t168 = t137 & !t144;
					if any(&t168) {
						let t169 = ceq_r(x31, t124);
						let t170 = t168 & t169;
						{
							res = bsl_r(t170, t124, res);
							live = live & !t170;
						}
						let t171 = t168 & !t169;
						if any(&t171) {
							let t172 = ceq_r(x31, t7);
							let t173 = t171 & t172;
							{
								res = bsl_r(t173, t53, res);
								live = live & !t173;
							}
						}
					}
					let t174 = t137 & live;
					if any(&t174) {
						let t175 = ceq_r(x31, t49);
						let t176 = ceq_r(x31, t119);
						let t177 = t175 | t176;
						let t178 = t174 & t177;
						{
							let t179 = splat(1u32.wrapping_shl(x28 as u32));
							let t180 = x27 | t179;
							x27 = bsl_r(t178, t180, x27);
						}
						let t181 = t49 * x33;
						let t182 = x4 + t181;
						let t183 = words2(t182);
						stj_u32(t174, x31, |j| (x1 as *mut u8).add(t183[j] as usize * 1));
						let t184 = x33 + t8;
						let t185 = t49 * t184;
						let t186 = x4 + t185;
						let t187 = words2(t186);
						stj_u32(t174, x32, |j| (x1 as *mut u8).add(t187[j] as usize * 1));
						let t188: R<2> = lo(x30);
						let t189 = x33 + t9;
						let t190 = t49 * t189;
						let t191 = x4 + t190;
						let t192 = words2(t191);
						stj_u32(t174, t188, |j| (x1 as *mut u8).add(t192[j] as usize * 1));
						let t193 = shr64(x30, 32u64 as u32);
						let t194: R<2> = lo(t193);
						let t195 = x33 + t109;
						let t196 = t49 * t195;
						let t197 = x4 + t196;
						let t198 = words2(t197);
						stj_u32(t174, t194, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
					}
				}
				let t199 = t129 & live;
				let t200 = x28;
				x28 = x28.wrapping_add(1u32);
				t129 = t129 & live;
			}
			let t201 = t95 & live;
			if any(&t201) {
				let t202 = x23 + t98;
				let t203 = t49 * t202;
				let t204 = x4 + t203;
				let t205 = words2(t204);
				stj_u32(t201, x27, |j| (x1 as *mut u8).add(t205[j] as usize * 1));
				let t206 = t49 * x22;
				let t207 = t53 + t206;
				let t208 = x23 + t207;
				x23 = bsl_r(t201, t208, x23);
				x24 = bsl_r(t201, t8, x24);
				let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x25 = bsl_r(t201, t209, x25);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t210 = live;
			loop {
				let t211 = splat(x35);
				let t212 = clt_r(t211, x15);
				t210 = t210 & t212;
				if !any(&t210) { break; }
				x36 = t1;
				let t213 = cne_r(x13, t1);
				let t214: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t213[r])));
				let t215 = t210 & t214;
				{
					x36 = bsl_r(t215, x14, x36);
				}
				let t216 = t210 & !t214;
				if any(&t216) {
					let t217 = cne_r(x13, t1);
					let t218: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x35 > 0u32 { u32::MAX } else { 0 }), t217[r])));
					x37 = t218 | x21;
					x38 = 0u32;
					let mut t219 = t216;
					loop {
						let t220 = splat(x38);
						let t221 = clt_r(t220, x15);
						let t222 = ceq_r(x36, t1);
						let t223 = t221 & t222;
						let t224 = t223 & x37;
						t219 = t219 & t224;
						if !any(&t219) { break; }
						let t225 = shr64(x26, (x38 as u64) as u32);
						let t226 = lo(t225) & t8;
						let t227 = eq64(cat_w(t226, Z2), splat64(0u64));
						let t228 = t219 & t227;
						let mut t229: R<2> = t227;
						if any(&t228) {
							let t230 = splat(x38);
							let t231 = i872f4f810860ad31(l, lid0, t228, x0, x7, x8, t230);
							let t232 = i9cc48d84269b1364(l, lid0, t228, x0, x1, x4, x23, x7, x8, t231, x10, x21, x9);
							t229 = bsl_r(t228, t232, t229);
						}
						let t233 = t219 & t229;
						{
							let t234 = splat(x38);
							x36 = bsl_r(t233, t234, x36);
						}
						let t235 = t219 & live;
						let t236 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					x39 = 0u32;
					let mut t237 = t216;
					loop {
						let t238 = bits(&t237);
						if t238.count_ones() <= 2 {
							let mut t239 = t238;
							while t239 != 0 {
								let j = t239.trailing_zeros() as usize;
								t239 &= t239 - 1;
								let t240 = words2(x15);
								let mut x15_j: u32 = t240[j];
								let t241 = words4(x26);
								let mut x26_j: u64 = (t241[8 + j] as u64) << 32 | t241[j] as u64;
								let t242 = words2(x36);
								let mut x36_j: u32 = t242[j];
								let mut x39_j: u32 = x39;
								loop {
									let mut t243: bool = x39_j < x15_j;
									if t243 {
										t243 = x36_j == 4294967295u32;
									}
									if !t243 { break; }
									if (((((x26_j).wrapping_shr((((x39_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x36_j = x39_j;
									}
									let t244 = x39_j;
									x39_j = x39_j.wrapping_add(1u32);
								}
								let mut t245 = words2(x36);
								t245[j] = x36_j as u32;
								x36 = regs2(t245);
							}
							break;
						}
						let t246 = splat(x39);
						let t247 = clt_r(t246, x15);
						let t248 = ceq_r(x36, t1);
						let t249 = t247 & t248;
						t237 = t237 & t249;
						if !any(&t237) { break; }
						let t250 = shr64(x26, (x39 as u64) as u32);
						let t251 = lo(t250) & t8;
						let t252 = eq64(cat_w(t251, Z2), splat64(0u64));
						let t253 = t237 & t252;
						{
							let t254 = splat(x39);
							x36 = bsl_r(t253, t254, x36);
						}
						let t255 = t237 & live;
						let t256 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					let t257 = cne_r(x36, t1);
					let t258 = splat(if x6 { u32::MAX } else { 0 });
					let t259 = t257 & t258;
					let t260 = t216 & t259;
					if any(&t260) {
						let t261 = i872f4f810860ad31(l, lid0, t260, x0, x7, x8, x36);
						let t262 = splat(a2);
						x40 = ib22974c45b223b2c(l, lid0, t260, t5, t262, t261, t49);
						let t263 = ne64(x40, x11);
						let t264 = ne64(x40, x12);
						let t265 = t263 & t264;
						let t266 = t260 & t265;
						if any(&t266) {
							x36 = bsl_r(t266, t1, x36);
							x41 = 0u32;
							let mut t267 = t266;
							loop {
								let t268 = ceq_r(x36, t1);
								let t269: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x41 < 64u32 { u32::MAX } else { 0 }), t268[r])));
								t267 = t267 & t269;
								if !any(&t267) { break; }
								let t270 = iota(x5i);
								let t271 = ix_on(t267, t270);
								x42 = ld_u8(x5b.wrapping_add((x41 as u64) as usize) as *const u8, t271, 64);
								let t272 = clt_r(x42, x15);
								let mut t273 = Z4;
								let t274 = t267 & t272;
								let t275 = t267 & !t272;
								if any(&t274) {
									let t276 = i872f4f810860ad31(l, lid0, t274, x0, x7, x8, x42);
									let t277 = ib22974c45b223b2c(l, lid0, t274, t5, t262, t276, t49);
									t273 = bsl_w(t274, t277, t273);
								}
								{
									t273 = bsl_w(t275, x11, t273);
								}
								x43 = t273;
								let t278 = clt_r(x42, x15);
								let t279: R<2> = lo(x42);
								let t280 = shrv64(x26, t279);
								let t281 = lo(t280) & t8;
								let t282 = eq64(cat_w(t281, Z2), splat64(0u64));
								let t283 = t278 & t282;
								let t284 = ne64(x43, x11);
								let t285 = t283 & t284;
								let t286 = ne64(x43, x12);
								let t287 = t285 & t286;
								let t288 = t267 & t287;
								{
									x36 = bsl_r(t288, x42, x36);
								}
								let t289 = t267 & live;
								let t290 = x41;
								x41 = x41.wrapping_add(1u32);
							}
						}
					}
				}
				let t291: R<2> = lo(x36);
				let t292 = shlv64(splat64(1u64), t291);
				x26 = x26 | t292;
				x44 = i872f4f810860ad31(l, lid0, t210, x0, x7, x8, x36);
				x45 = i13051206617fb895(l, lid0, t210, x0, x44);
				x46 = i01879d3765351561(l, lid0, t210, x0, x44);
				let t293 = splat(a2);
				x47 = ib22974c45b223b2c(l, lid0, t210, t5, t293, x44, t49);
				let t294 = splat(5u32);
				x48 = ib22974c45b223b2c(l, lid0, t210, t5, t293, x44, t294);
				x49 = i0c81ca542bd82f83(l, lid0, t210, x0, x7, x8, x45, x46);
				let t295 = cne_r(x13, t1);
				x50 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t295[r])));
				let t296 = ceq_r(x13, t1);
				let t297 = eq64(x47, x11);
				let t298 = t296 | t297;
				let mut t299 = Z2;
				let t300 = t210 & t298;
				let t301 = t210 & !t298;
				{
					t299 = bsl_r(t300, t7, t299);
				}
				{
					let mut t302 = Z2;
					let t303 = t301 & x50;
					let t304 = t301 & !x50;
					{
						t302 = bsl_r(t303, t9, t302);
					}
					{
						let t305 = clt_r(x36, x14);
						let mut t306 = Z2;
						let t307 = t304 & t305;
						let t308 = t304 & !t305;
						{
							t306 = bsl_r(t307, t49, t306);
						}
						{
							let t309 = splat(3u32);
							t306 = bsl_r(t308, t309, t306);
						}
						t302 = bsl_r(t304, t306, t302);
					}
					t299 = bsl_r(t301, t302, t299);
				}
				x51 = t299;
				x52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x54 = 0u32;
				let mut t310 = t210;
				loop {
					let t311 = splat(x54);
					let t312 = clt_r(t311, x49);
					t310 = t310 & t312;
					if !any(&t310) { break; }
					let t313 = splat(x54);
					x55 = i56ad833411b3f4b2(l, lid0, t310, x0, x7, x8, x45, x46, t313);
					let t314 = ceq_r(x55, t1);
					let t315 = t310 & t314;
					{
						res = bsl_r(t315, t53, res);
						live = live & !t315;
					}
					let t316 = t310 & live;
					if any(&t316) {
						let t317 = cat_w(lo(x55), Z2);
						x57 = iff197201f43448af(l, lid0, t316, x0, x7, t317, &mut x56);
						let t318 = ceq_r(x57, t7);
						let t319 = t316 & t318;
						{
							res = bsl_r(t319, t53, res);
							live = live & !t319;
						}
						let t320 = t316 & live;
						if any(&t320) {
							let t321 = ceq_r(x57, t8);
							let t322 = t320 & t321;
							let mut t323: R<2> = t321;
							if any(&t322) {
								let t324: R<2>;
								let t325 = bits(&t322);
								if t325.count_ones() <= 2 {
									let t326 = words2(x4);
									let t327 = words2(x23);
									let t328 = words4(x56);
									let mut t329 = [0u32; 8];
									let mut t330 = t325;
									while t330 != 0 {
										let j = t330.trailing_zeros() as usize;
										t330 &= t330 - 1;
										let t331 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t326[j], t327[j], ((t328[8 + j] as u64) << 32 | t328[j] as u64) as i64);
										t329[j] = t331;
									}
									t324 = regs2(t329);
								} else {
									t324 = i54bcb1da4862f156(l, lid0, t322, x1, x4, x23, x56);
								}
								let t332 = ceq_r(t324, t1);
								t323 = bsl_r(t322, t332, t323);
							}
							let t333 = t320 & t323;
							{
								let t334 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x52 = bsl_r(t333, t334, x52);
							}
							let t335 = splat(6u32);
							let t336 = ceq_r(x57, t335);
							let t337 = t320 & t336;
							{
								let t338 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x53 = bsl_r(t337, t338, x53);
							}
						}
					}
					let t339 = t310 & live;
					let t340 = x54;
					x54 = x54.wrapping_add(1u32);
					t310 = t310 & live;
				}
				let t341 = t210 & live;
				if any(&t341) {
					let t342 = eq64(x47, x11);
					let mut t343 = Z2;
					let t344 = t341 & t342;
					let t345 = t341 & !t342;
					{
						t343 = bsl_r(t344, t1, t343);
					}
					if any(&t345) {
						let t346: R<2>;
						let t347 = bits(&t345);
						if t347.count_ones() <= 2 {
							let t348 = words4(x48);
							let t349 = words2(x49);
							let mut t350 = [0u32; 8];
							let mut t351 = t347;
							while t351 != 0 {
								let j = t351.trailing_zeros() as usize;
								t351 &= t351 - 1;
								let t352 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t348[8 + j] as u64) << 32 | t348[j] as u64) as i64, t349[j]);
								t350[j] = t352;
							}
							t346 = regs2(t350);
						} else {
							t346 = ia7d0f0f6849ad5f8(l, lid0, t345, x1, x48, x49);
						}
						t343 = bsl_r(t345, t346, t343);
					}
					x58 = t343;
					x61 = t7;
					let t353 = eq64(x47, x11);
					let t354 = t341 & t353;
					if any(&t354) {
						x62 = t1;
						x63 = 0u32;
						let mut t355 = t354;
						loop {
							let t356 = ceq_r(x62, t1);
							let t357: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x63 < 6u32 { u32::MAX } else { 0 }), t356[r])));
							t355 = t355 & t357;
							if !any(&t355) { break; }
							let t358: R<4>;
							let t359 = bits(&t355);
							if t359.count_ones() <= 2 {
								let mut t360 = [0u32; 16];
								let mut t361 = t359;
								while t361 != 0 {
									let j = t361.trailing_zeros() as usize;
									t361 &= t361 - 1;
									let t362 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x63));
									let t363: u64 = t362 as u64;
									t360[j] = t363 as u32;
									t360[8 + j] = (t363 >> 32) as u32;
								}
								t358 = regs4(t360);
							} else {
								let t364 = i2d811dd0d40d6ed8(l, lid0, t355, x1, 7u32.wrapping_add(x63));
								t358 = splat64(t364 as u64);
							}
							let t365 = ne64(t358, splat64(0i64 as u64));
							let t366 = t355 & t365;
							let mut t367: R<2> = t365;
							if any(&t366) {
								let t368: R<4>;
								let t369 = bits(&t366);
								if t369.count_ones() <= 2 {
									let mut t370 = [0u32; 16];
									let mut t371 = t369;
									while t371 != 0 {
										let j = t371.trailing_zeros() as usize;
										t371 &= t371 - 1;
										let t372 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x63));
										let t373: u64 = t372 as u64;
										t370[j] = t373 as u32;
										t370[8 + j] = (t373 >> 32) as u32;
									}
									t368 = regs4(t370);
								} else {
									let t374 = i2d811dd0d40d6ed8(l, lid0, t366, x1, 7u32.wrapping_add(x63));
									t368 = splat64(t374 as u64);
								}
								let t375 = eq64(t368, x48);
								t367 = bsl_r(t366, t375, t367);
							}
							let t376 = t355 & t367;
							{
								let t377 = splat(x63);
								x62 = bsl_r(t376, t377, x62);
							}
							let t378 = t355 & live;
							let t379 = x63;
							x63 = x63.wrapping_add(1u32);
						}
						let t380 = ceq_r(x62, t1);
						let t381 = t354 & t380;
						{
							let t382 = splat(7u32);
							res = bsl_r(t381, t382, res);
							live = live & !t381;
						}
						let t383 = t354 & live;
						if any(&t383) {
							let t384 = x52 | x53;
							let t385 = t383 & t384;
							{
								res = bsl_r(t385, t294, res);
								live = live & !t385;
							}
							let t386 = t383 & live;
							if any(&t386) {
								x59 = bsl_r(t386, t294, x59);
								x60 = bsl_r(t386, x62, x60);
							}
						}
					}
					let t387 = t341 & !t353;
					if any(&t387) {
						let t388 = eq64(x47, x12);
						let t389 = t387 & t388;
						if any(&t389) {
							let t390 = !x50;
							let t391 = t390 & x52;
							let t392 = t389 & t391;
							{
								res = bsl_r(t392, t49, res);
								live = live & !t392;
							}
							let t393 = t389 & live;
							if any(&t393) {
								let mut t394 = Z2;
								let t395 = t393 & x50;
								let t396 = t393 & !x50;
								{
									t394 = bsl_r(t395, t8, t394);
								}
								{
									t394 = bsl_r(t396, t49, t394);
								}
								x59 = bsl_r(t393, t394, x59);
								let t397 = ceq_r(x58, t1);
								let mut t398 = Z2;
								let t399 = t393 & t397;
								let t400 = t393 & !t397;
								{
									let t401 = splat(255u32);
									t398 = bsl_r(t399, t401, t398);
								}
								{
									t398 = bsl_r(t400, x58, t398);
								}
								x60 = bsl_r(t393, t398, x60);
								x61 = bsl_r(t393, t8, x61);
							}
						}
						let t402 = t387 & !t388;
						if any(&t402) {
							let t403 = !x10;
							let t404 = x53 & t403;
							let t405 = !x21;
							let t406 = t404 & t405;
							let t407 = x52 | t406;
							let t408 = t402 & !t407;
							let mut t409: R<2> = t407;
							if any(&t408) {
								let t410 = !x10;
								let t411 = t408 & t410;
								let mut t412: R<2> = t410;
								if any(&t411) {
									let t413 = eq64(x48, x9);
									let t414 = t411 & !t413;
									let mut t415: R<2> = t413;
									if any(&t414) {
										let t416 = i716b424fdf467c2e(l, lid0, t414, x0, x48);
										t415 = bsl_r(t414, t416, t415);
									}
									t412 = bsl_r(t411, t415, t412);
								}
								t409 = bsl_r(t408, t412, t409);
							}
							x64 = t409;
							let t417 = x64 & x25;
							let t418 = x50 | t417;
							let mut t419 = Z2;
							let t420 = t402 & t418;
							let t421 = t402 & !t418;
							{
								t419 = bsl_r(t420, t8, t419);
							}
							{
								let mut t422 = Z2;
								let t423 = t421 & x64;
								let t424 = t421 & !x64;
								{
									t422 = bsl_r(t423, t9, t422);
								}
								{
									let t425 = splat(3u32);
									t422 = bsl_r(t424, t425, t422);
								}
								t419 = bsl_r(t421, t422, t419);
							}
							x59 = bsl_r(t402, t419, x59);
							let t426 = ceq_r(x58, t1);
							let mut t427 = Z2;
							let t428 = t402 & t426;
							let t429 = t402 & !t426;
							{
								let t430 = splat(255u32);
								t427 = bsl_r(t428, t430, t427);
							}
							{
								t427 = bsl_r(t429, x58, t427);
							}
							x60 = bsl_r(t402, t427, x60);
						}
					}
					let t431 = t341 & live;
					if any(&t431) {
						x65 = t1;
						x66 = splat(255u32);
						let t432 = ceq_r(x59, t8);
						let t433 = ceq_r(x59, t9);
						let t434 = t432 | t433;
						let t435 = t431 & t434;
						if any(&t435) {
							let t436 = ceq_r(x58, t1);
							let mut t437 = Z2;
							let t438 = t435 & t436;
							let t439 = t435 & !t436;
							{
								t437 = bsl_r(t438, t1, t437);
							}
							if any(&t439) {
								let t440: R<2>;
								let t441 = bits(&t439);
								if t441.count_ones() <= 2 {
									let t442 = words2(x58);
									let mut t443 = [0u32; 8];
									let mut t444 = t441;
									while t444 != 0 {
										let j = t444.trailing_zeros() as usize;
										t444 &= t444 - 1;
										let t445 = icf4397005e52595b(l, lid0, splat(u32::MAX), t442[j]);
										t443[j] = t445;
									}
									t440 = regs2(t443);
								} else {
									t440 = i85d1fdb37ae7eb81(l, lid0, t439, x58);
								}
								t437 = bsl_r(t439, t440, t437);
							}
							x67 = t437;
							x68 = t1;
							let t446 = cne_r(x67, t1);
							let t447 = t435 & t446;
							if any(&t447) {
								x69 = i56ad833411b3f4b2(l, lid0, t447, x0, x7, x8, x45, x46, x67);
								let t448 = cne_r(x69, t1);
								let t449 = t447 & t448;
								let mut t450: R<2> = t448;
								if any(&t449) {
									let t451 = cat_w(lo(x69), Z2);
									let t452 = iff197201f43448af(l, lid0, t449, x0, x7, t451, &mut x70);
									let t453 = ceq_r(t452, t8);
									t450 = bsl_r(t449, t453, t450);
								}
								let t454 = t447 & t450;
								if any(&t454) {
									let t455: R<2>;
									let t456 = bits(&t454);
									if t456.count_ones() <= 2 {
										let t457 = words2(x4);
										let t458 = words2(x23);
										let t459 = words4(x70);
										let mut t460 = [0u32; 8];
										let mut t461 = t456;
										while t461 != 0 {
											let j = t461.trailing_zeros() as usize;
											t461 &= t461 - 1;
											let t462 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t457[j], t458[j], ((t459[8 + j] as u64) << 32 | t459[j] as u64) as i64);
											t460[j] = t462;
										}
										t455 = regs2(t460);
									} else {
										t455 = i54bcb1da4862f156(l, lid0, t454, x1, x4, x23, x70);
									}
									x71 = t455;
									let t463 = cne_r(x71, t1);
									let t464 = t454 & t463;
									if any(&t464) {
										let t465 = x71 + t8;
										let t466 = t49 * t465;
										let t467 = x4 + t466;
										let t468 = ix_on(t464, t467);
										x72 = ld_u32(x1 as *const u8, t468, 1);
										let t469: R<2>;
										let t470 = bits(&t464);
										if t470.count_ones() <= 2 {
											let t471 = words2(x72);
											let mut t472 = [0u32; 8];
											let mut t473 = t470;
											while t473 != 0 {
												let j = t473.trailing_zeros() as usize;
												t473 &= t473 - 1;
												let t474 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t471[j]);
												t472[j] = t474;
											}
											t469 = regs2(t472);
										} else {
											t469 = i08a8dcbf66ebc119(l, lid0, t464, x72);
										}
										let t475 = splat(6u32);
										let t476 = clt_r(t469, t475);
										let t477 = t464 & t476;
										let mut t478: R<2> = t476;
										if any(&t477) {
											let t479: R<2>;
											let t480 = bits(&t477);
											if t480.count_ones() <= 2 {
												let t481 = words2(x72);
												let mut t482 = [0u32; 8];
												let mut t483 = t480;
												while t483 != 0 {
													let j = t483.trailing_zeros() as usize;
													t483 &= t483 - 1;
													let t484 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t481[j]);
													t482[j] = t484;
												}
												t479 = regs2(t482);
											} else {
												t479 = i573ef13bf854d876(l, lid0, t477, x72);
											}
											let t485: R<2>;
											let t486 = bits(&t477);
											if t486.count_ones() <= 2 {
												let t487 = words2(x72);
												let mut t488 = [0u32; 8];
												let mut t489 = t486;
												while t489 != 0 {
													let j = t489.trailing_zeros() as usize;
													t489 &= t489 - 1;
													let t490 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t487[j]);
													t488[j] = t490;
												}
												t485 = regs2(t488);
											} else {
												t485 = i08a8dcbf66ebc119(l, lid0, t477, x72);
											}
											let t491: R<2>;
											let t492 = bits(&t477);
											if t492.count_ones() <= 2 {
												let t493 = words2(t485);
												let mut t494 = [0u32; 8];
												let mut t495 = t492;
												while t495 != 0 {
													let j = t495.trailing_zeros() as usize;
													t495 &= t495 - 1;
													let t496 = icf4397005e52595b(l, lid0, splat(u32::MAX), t493[j]);
													t494[j] = t496;
												}
												t491 = regs2(t494);
											} else {
												t491 = i85d1fdb37ae7eb81(l, lid0, t477, t485);
											}
											let t497 = ceq_r(t479, t491);
											t478 = bsl_r(t477, t497, t478);
										}
										let t498 = t464 & t478;
										{
											x68 = bsl_r(t498, x72, x68);
										}
									}
								}
							}
							let t499 = cne_r(x68, t1);
							let t500 = t435 & t499;
							{
								let t501: R<2>;
								let t502 = bits(&t500);
								if t502.count_ones() <= 2 {
									let t503 = words2(x68);
									let mut t504 = [0u32; 8];
									let mut t505 = t502;
									while t505 != 0 {
										let j = t505.trailing_zeros() as usize;
										t505 &= t505 - 1;
										let t506 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t503[j]);
										t504[j] = t506;
									}
									t501 = regs2(t504);
								} else {
									t501 = ia483ae27748a776f(l, lid0, t500, x68);
								}
								x66 = bsl_r(t500, t501, x66);
							}
							let t507 = t435 & !t499;
							{
								let t508 = splat(6u32);
								let t509 = ceq_r(x58, t508);
								let t510 = x10 & t509;
								let t511 = !t510;
								let t512 = t511 | x50;
								let t513 = t507 & t512;
								{
									x65 = bsl_r(t513, x24, x65);
									x66 = bsl_r(t513, x24, x66);
									let t514 = x24;
									x24 = x24 - t513;
								}
							}
						}
						let t515 = t49 * x23;
						let t516 = x4 + t515;
						let t517 = words2(t516);
						stj_u32(t431, x59, |j| (x1 as *mut u8).add(t517[j] as usize * 1));
						let t518: R<2> = lo(x48);
						let t519 = x23 + t8;
						let t520 = t49 * t519;
						let t521 = x4 + t520;
						let t522 = words2(t521);
						stj_u32(t431, t518, |j| (x1 as *mut u8).add(t522[j] as usize * 1));
						let t523 = x23 + t9;
						let t524 = t49 * t523;
						let t525 = x4 + t524;
						let t526 = words2(t525);
						stj_u32(t431, x49, |j| (x1 as *mut u8).add(t526[j] as usize * 1));
						let t527: R<2> = R(core::array::from_fn(|r| vshlq_u32(x51[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t528 = x60 | t527;
						let t529: R<2> = R(core::array::from_fn(|r| vshlq_u32(x61[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t530 = t528 | t529;
						let t531 = splat(3u32);
						let t532 = x23 + t531;
						let t533 = t49 * t532;
						let t534 = x4 + t533;
						let t535 = words2(t534);
						stj_u32(t431, t530, |j| (x1 as *mut u8).add(t535[j] as usize * 1));
						let t536: R<2> = lo(x45);
						let t537 = x23 + t49;
						let t538 = t49 * t537;
						let t539 = x4 + t538;
						let t540 = words2(t539);
						stj_u32(t431, t536, |j| (x1 as *mut u8).add(t540[j] as usize * 1));
						let t541: R<2> = lo(x46);
						let t542 = x23 + t294;
						let t543 = t49 * t542;
						let t544 = x4 + t543;
						let t545 = words2(t544);
						stj_u32(t431, t541, |j| (x1 as *mut u8).add(t545[j] as usize * 1));
						let t546 = splat(6u32);
						let t547 = x23 + t546;
						let t548 = t49 * t547;
						let t549 = x4 + t548;
						let t550 = words2(t549);
						stj_u32(t431, x65, |j| (x1 as *mut u8).add(t550[j] as usize * 1));
						x73 = t7;
						x74 = 0u32;
						let mut t551 = t431;
						loop {
							let t552 = splat(x74);
							let t553 = clt_r(t552, x49);
							t551 = t551 & t553;
							if !any(&t551) { break; }
							let t554 = splat(x74);
							x75 = i56ad833411b3f4b2(l, lid0, t551, x0, x7, x8, x45, x46, t554);
							let t555 = cat_w(lo(x75), Z2);
							x77 = iff197201f43448af(l, lid0, t551, x0, x7, t555, &mut x76);
							x78 = t7;
							let t556 = x23 + t53;
							let t557 = splat(4u32.wrapping_mul(x74));
							x79 = t556 + t557;
							let t558 = t49 * x79;
							let t559 = x4 + t558;
							let t560 = words2(t559);
							stj_u32(t551, t7, |j| (x1 as *mut u8).add(t560[j] as usize * 1));
							let t561 = ceq_r(x77, t8);
							let t562 = t551 & t561;
							if any(&t562) {
								let t563: R<2>;
								let t564 = bits(&t562);
								if t564.count_ones() <= 2 {
									let t565 = words2(x4);
									let t566 = words2(x79);
									let t567 = words4(x76);
									let mut t568 = [0u32; 8];
									let mut t569 = t564;
									while t569 != 0 {
										let j = t569.trailing_zeros() as usize;
										t569 &= t569 - 1;
										let t570 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t565[j], t566[j], ((t567[8 + j] as u64) << 32 | t567[j] as u64) as i64);
										t568[j] = t570;
									}
									t563 = regs2(t568);
								} else {
									t563 = i54bcb1da4862f156(l, lid0, t562, x1, x4, x79, x76);
								}
								x80 = t563;
								let t571 = cne_r(x80, t1);
								let t572 = cge_r(x80, x23);
								let t573 = t571 & t572;
								let t574 = t562 & t573;
								if any(&t574) {
									x77 = bsl_r(t574, t531, x77);
									let t575 = x80 + t8;
									let t576 = t49 * t575;
									let t577 = x4 + t576;
									let t578 = ix_on(t574, t577);
									let t579 = ld_u32(x1 as *const u8, t578, 1);
									x78 = bsl_r(t574, t579, x78);
								}
								let t580 = t562 & !t573;
								if any(&t580) {
									let t581 = cne_r(x80, t1);
									let t582 = t580 & t581;
									if any(&t582) {
										x77 = bsl_r(t582, t9, x77);
										let t583 = x80 + t8;
										let t584 = t49 * t583;
										let t585 = x4 + t584;
										let t586 = ix_on(t582, t585);
										let t587 = ld_u32(x1 as *const u8, t586, 1);
										x78 = bsl_r(t582, t587, x78);
									}
									let t588 = t580 & !t581;
									{
										let t589 = cne_r(x58, t1);
										let t590 = x10 & t589;
										let t591 = splat(if x74 == 0u32 { u32::MAX } else { 0 });
										let t592 = t590 & t591;
										let t593 = t588 & t592;
										{
											let t594: R<2>;
											let t595 = bits(&t593);
											if t595.count_ones() <= 2 {
												let mut t596 = [0u32; 8];
												let mut t597 = t595;
												while t597 != 0 {
													let j = t597.trailing_zeros() as usize;
													t597 &= t597 - 1;
													let t598 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t596[j] = t598;
												}
												t594 = regs2(t596);
											} else {
												let t599 = i1810c14a5cd977f1(l, lid0, t593, 255u32, 255u32, 0u32);
												t594 = splat(t599);
											}
											x78 = bsl_r(t593, t594, x78);
										}
										let t600 = t588 & !t592;
										{
											let t601 = ceq_r(x58, t1);
											let mut t602 = Z2;
											let t603 = t600 & t601;
											let t604 = t600 & !t601;
											{
												let t605 = splat(254u32);
												t602 = bsl_r(t603, t605, t602);
											}
											{
												t602 = bsl_r(t604, x58, t602);
											}
											let t606: R<2>;
											let t607 = bits(&t600);
											if t607.count_ones() <= 2 {
												let t608 = words2(x66);
												let t609 = words2(t602);
												let mut t610 = [0u32; 8];
												let mut t611 = t607;
												while t611 != 0 {
													let j = t611.trailing_zeros() as usize;
													t611 &= t611 - 1;
													let t612 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t608[j], t609[j], x74);
													t610[j] = t612;
												}
												t606 = regs2(t610);
											} else {
												t606 = ice59b9c68fba87dd(l, lid0, t600, x66, t602, x74);
											}
											x78 = bsl_r(t600, t606, x78);
										}
									}
								}
							}
							let t613 = ceq_r(x77, t9);
							let t614 = ceq_r(x77, t49);
							let t615 = t613 | t614;
							let t616 = ceq_r(x77, t294);
							let t617 = t615 | t616;
							let t618 = t551 & t617;
							{
								let t619 = splat(1u32.wrapping_shl(x74 as u32));
								let t620 = x73 | t619;
								x73 = bsl_r(t618, t620, x73);
							}
							let t621 = t49 * x79;
							let t622 = x4 + t621;
							let t623 = words2(t622);
							stj_u32(t551, x77, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
							let t624 = x79 + t8;
							let t625 = t49 * t624;
							let t626 = x4 + t625;
							let t627 = words2(t626);
							stj_u32(t551, x78, |j| (x1 as *mut u8).add(t627[j] as usize * 1));
							let t628: R<2> = lo(x76);
							let t629 = x79 + t9;
							let t630 = t49 * t629;
							let t631 = x4 + t630;
							let t632 = words2(t631);
							stj_u32(t551, t628, |j| (x1 as *mut u8).add(t632[j] as usize * 1));
							let t633 = shr64(x76, 32u64 as u32);
							let t634: R<2> = lo(t633);
							let t635 = x79 + t531;
							let t636 = t49 * t635;
							let t637 = x4 + t636;
							let t638 = words2(t637);
							stj_u32(t551, t634, |j| (x1 as *mut u8).add(t638[j] as usize * 1));
							let t639 = t551 & live;
							let t640 = x74;
							x74 = x74.wrapping_add(1u32);
						}
						let t641 = splat(7u32);
						let t642 = x23 + t641;
						let t643 = t49 * t642;
						let t644 = x4 + t643;
						let t645 = words2(t644);
						stj_u32(t431, x73, |j| (x1 as *mut u8).add(t645[j] as usize * 1));
						let t646 = t49 * x49;
						let t647 = t53 + t646;
						let t648 = x23 + t647;
						x23 = bsl_r(t431, t648, x23);
						let t649 = ne64(x47, x11);
						let t650 = t431 & t649;
						{
							let t651 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x25 = bsl_r(t650, t651, x25);
						}
					}
				}
				let t652 = t210 & live;
				let t653 = x35;
				x35 = x35.wrapping_add(1u32);
				t210 = t210 & live;
			}
			if any(&live) {
				let t654 = live & x21;
				if any(&t654) {
					let t655 = t49 * x23;
					let t656 = x4 + t655;
					let t657 = words2(t656);
					stj_u32(t654, t53, |j| (x1 as *mut u8).add(t657[j] as usize * 1));
					let t658: R<2> = lo(x9);
					let t659 = x23 + t8;
					let t660 = t49 * t659;
					let t661 = x4 + t660;
					let t662 = words2(t661);
					stj_u32(t654, t658, |j| (x1 as *mut u8).add(t662[j] as usize * 1));
					let t663 = x23 + t9;
					let t664 = t49 * t663;
					let t665 = x4 + t664;
					let t666 = words2(t665);
					stj_u32(t654, t7, |j| (x1 as *mut u8).add(t666[j] as usize * 1));
					let t667 = splat(3u32);
					let t668 = x23 + t667;
					let t669 = t49 * t668;
					let t670 = x4 + t669;
					let t671 = splat(255u32);
					let t672 = words2(t670);
					stj_u32(t654, t671, |j| (x1 as *mut u8).add(t672[j] as usize * 1));
					let t673 = x23 + t49;
					let t674 = t49 * t673;
					let t675 = x4 + t674;
					let t676 = words2(t675);
					stj_u32(t654, t1, |j| (x1 as *mut u8).add(t676[j] as usize * 1));
					let t677 = splat(5u32);
					let t678 = x23 + t677;
					let t679 = t49 * t678;
					let t680 = x4 + t679;
					let t681 = words2(t680);
					stj_u32(t654, t1, |j| (x1 as *mut u8).add(t681[j] as usize * 1));
					let t682 = splat(6u32);
					let t683 = x23 + t682;
					let t684 = t49 * t683;
					let t685 = x4 + t684;
					let t686 = words2(t685);
					stj_u32(t654, t1, |j| (x1 as *mut u8).add(t686[j] as usize * 1));
					let t687 = splat(7u32);
					let t688 = x23 + t687;
					let t689 = t49 * t688;
					let t690 = x4 + t689;
					let t691 = words2(t690);
					stj_u32(t654, t7, |j| (x1 as *mut u8).add(t691[j] as usize * 1));
					let t692 = x4 + t79;
					let t693 = words2(t692);
					stj_u32(t654, x24, |j| (x1 as *mut u8).add(t693[j] as usize * 1));
					res = bsl_r(t654, t7, res);
					live = live & !t654;
				}
				if any(&live) {
					let t694 = t49 * x23;
					let t695 = x4 + t694;
					let t696 = splat(6u32);
					let t697 = words2(t695);
					stj_u32(live, t696, |j| (x1 as *mut u8).add(t697[j] as usize * 1));
					let t698: R<2> = lo(x9);
					let t699 = x23 + t8;
					let t700 = t49 * t699;
					let t701 = x4 + t700;
					let t702 = words2(t701);
					stj_u32(live, t698, |j| (x1 as *mut u8).add(t702[j] as usize * 1));
					let t703 = x23 + t9;
					let t704 = t49 * t703;
					let t705 = x4 + t704;
					let t706 = words2(t705);
					stj_u32(live, x22, |j| (x1 as *mut u8).add(t706[j] as usize * 1));
					let t707 = splat(3u32);
					let t708 = x23 + t707;
					let t709 = t49 * t708;
					let t710 = x4 + t709;
					let t711 = splat(255u32);
					let t712 = words2(t710);
					stj_u32(live, t711, |j| (x1 as *mut u8).add(t712[j] as usize * 1));
					let t713 = x23 + t49;
					let t714 = t49 * t713;
					let t715 = x4 + t714;
					let t716 = words2(t715);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t716[j] as usize * 1));
					let t717 = splat(5u32);
					let t718 = x23 + t717;
					let t719 = t49 * t718;
					let t720 = x4 + t719;
					let t721 = words2(t720);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
					let t722 = x23 + t696;
					let t723 = t49 * t722;
					let t724 = x4 + t723;
					let t725 = words2(t724);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t725[j] as usize * 1));
					x81 = t7;
					x82 = 0u32;
					let mut t726 = live;
					loop {
						let t727 = splat(x82);
						let t728 = clt_r(t727, x22);
						t726 = t726 & t728;
						if !any(&t726) { break; }
						let t729 = splat64(((-1i32) as i64) as u64);
						let t730 = splat64(((-1i32) as i64) as u64);
						let t731 = splat(x82);
						x83 = i56ad833411b3f4b2(l, lid0, t726, x0, x7, x8, t729, t730, t731);
						let t732 = ceq_r(x83, t1);
						let t733 = t726 & t732;
						{
							res = bsl_r(t733, t53, res);
							live = live & !t733;
						}
						let t734 = t726 & live;
						if any(&t734) {
							let t735 = cat_w(lo(x83), Z2);
							x85 = iff197201f43448af(l, lid0, t734, x0, x7, t735, &mut x84);
							x86 = t7;
							let t736 = x23 + t53;
							let t737 = splat(4u32.wrapping_mul(x82));
							x87 = t736 + t737;
							let t738 = ceq_r(x85, t8);
							let t739 = t734 & t738;
							if any(&t739) {
								let t740: R<2>;
								let t741 = bits(&t739);
								if t741.count_ones() <= 2 {
									let t742 = words2(x4);
									let t743 = words2(x23);
									let t744 = words4(x84);
									let mut t745 = [0u32; 8];
									let mut t746 = t741;
									while t746 != 0 {
										let j = t746.trailing_zeros() as usize;
										t746 &= t746 - 1;
										let t747 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t742[j], t743[j], ((t744[8 + j] as u64) << 32 | t744[j] as u64) as i64);
										t745[j] = t747;
									}
									t740 = regs2(t745);
								} else {
									t740 = i54bcb1da4862f156(l, lid0, t739, x1, x4, x23, x84);
								}
								x88 = t740;
								let t748 = ceq_r(x88, t1);
								let t749 = t739 & t748;
								{
									res = bsl_r(t749, t696, res);
									live = live & !t749;
								}
								let t750 = t739 & live;
								if any(&t750) {
									x85 = bsl_r(t750, t9, x85);
									let t751 = x88 + t8;
									let t752 = t49 * t751;
									let t753 = x4 + t752;
									let t754 = ix_on(t750, t753);
									let t755 = ld_u32(x1 as *const u8, t754, 1);
									x86 = bsl_r(t750, t755, x86);
								}
							}
							let t756 = t734 & !t738;
							if any(&t756) {
								let t757 = ceq_r(x85, t696);
								let t758 = t756 & t757;
								{
									res = bsl_r(t758, t696, res);
									live = live & !t758;
								}
								let t759 = t756 & !t757;
								if any(&t759) {
									let t760 = ceq_r(x85, t7);
									let t761 = t759 & t760;
									{
										res = bsl_r(t761, t53, res);
										live = live & !t761;
									}
								}
							}
							let t762 = t734 & live;
							if any(&t762) {
								let t763 = splat(1u32.wrapping_shl(x82 as u32));
								let t764 = x81 | t763;
								x81 = bsl_r(t762, t764, x81);
								let t765 = t49 * x87;
								let t766 = x4 + t765;
								let t767 = words2(t766);
								stj_u32(t762, x85, |j| (x1 as *mut u8).add(t767[j] as usize * 1));
								let t768 = x87 + t8;
								let t769 = t49 * t768;
								let t770 = x4 + t769;
								let t771 = words2(t770);
								stj_u32(t762, x86, |j| (x1 as *mut u8).add(t771[j] as usize * 1));
								let t772: R<2> = lo(x84);
								let t773 = x87 + t9;
								let t774 = t49 * t773;
								let t775 = x4 + t774;
								let t776 = words2(t775);
								stj_u32(t762, t772, |j| (x1 as *mut u8).add(t776[j] as usize * 1));
								let t777 = shr64(x84, 32u64 as u32);
								let t778: R<2> = lo(t777);
								let t779 = x87 + t707;
								let t780 = t49 * t779;
								let t781 = x4 + t780;
								let t782 = words2(t781);
								stj_u32(t762, t778, |j| (x1 as *mut u8).add(t782[j] as usize * 1));
							}
						}
						let t783 = t726 & live;
						let t784 = x82;
						x82 = x82.wrapping_add(1u32);
						t726 = t726 & live;
					}
					if any(&live) {
						let t785 = splat(7u32);
						let t786 = x23 + t785;
						let t787 = t49 * t786;
						let t788 = x4 + t787;
						let t789 = words2(t788);
						stj_u32(live, x81, |j| (x1 as *mut u8).add(t789[j] as usize * 1));
						let t790 = x4 + t79;
						let t791 = words2(t790);
						stj_u32(live, x24, |j| (x1 as *mut u8).add(t791[j] as usize * 1));
						res = bsl_r(live, t7, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_start`.
pub(super) unsafe fn i83c91bf0d058a1d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i840139ea1bf638e4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t5, 200);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t9, 200);
			let t11 = Z2;
			let t12 = cne_r(t10, t11);
			let t13 = t8 & t12;
			t3 = t3 & t13;
			if !any(&t3) { break; }
			let mut t14 = Z2;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t15, 200);
			let t17 = splat(1u32);
			x1 = t16 - t17;
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 200);
			x2 = t19 + x1;
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 200);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 200);
			let t24 = splat(4u32);
			let t25 = t24 * x1;
			let t26: R<2> = lo(t25);
			let t27 = t23 + cat_w(t26, Z2);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words2(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t30[j] as usize * 200));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t31, 200);
			let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(200))));
			let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(200))));
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = i8b0385c426083316(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40 = cne_r(t38, t39);
			let t41 = t3 & !t40;
			let mut t42: R<2> = t40;
			if any(&t41) {
				let t43: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(200))));
				let t44: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(200))));
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				let t48 = ib2141d2c6c0cdd56(l, lid0, t41, t47, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t42 = bsl_r(t41, t48, t42);
			}
			let t49 = t3 & t42;
			if any(&t49) {
				t14 = t14 | t49;
			}
			let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t50) {
				let t51 = ix_on(t50, t4);
				let t52 = ld_u64(x0b as *const u8, t51, 200);
				let t53 = ix_on(t50, t4);
				let t54 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t53, 200);
				let t55 = ix_on(t50, t4);
				let t56 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t55, 200);
				let t57 = i1d7a477b6f46dbd2(l, lid0, t50, t52, t54, t56, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t58 = t50 & t57;
				if any(&t58) {
					let t59 = ix_on(t58, t4);
					let t60 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t59, 200);
					i2d4adda9c378ce6a(l, lid0, t58, t60, 1u32);
					res = bsl_r(t58, x2, res);
					live = live & !t58;
				}
				let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t14[r])));
				if any(&t61) {
					let t62 = ix_on(t61, t4);
					let t63 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t62, 200);
					i8e87dac208265c16(l, lid0, t61, t63, 1u32);
				}
			}
			t3 = t3 & live;
		}
		let t64: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t64) {
			let mut t65 = t64;
			loop {
				let t66 = iota(x0i);
				let t67 = ix_on(t65, t66);
				let t68 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t67, 200);
				let t69 = ix_on(t65, t66);
				let t70 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t69, 200);
				let t71 = clt_r(t68, t70);
				t65 = t65 & t71;
				if !any(&t65) { break; }
				let mut t72 = Z2;
				let t73 = ix_on(t65, t66);
				let t74 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t73, 200);
				let t75 = splat(1u32);
				let t76 = ceq_r(t74, t75);
				let mut t77 = Z2;
				let t78 = t65 & t76;
				let t79 = t65 & !t76;
				if any(&t78) {
					let t80 = ix_on(t78, t66);
					let t81 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t80, 200);
					let t82 = ix_on(t78, t66);
					let t83 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t82, 200);
					let t84 = ix_on(t78, t66);
					let t85 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t84, 200);
					let t86: R<2>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = words4(t81);
						let t89 = words2(t83);
						let t90 = words2(t85);
						let mut t91 = [0u32; 8];
						let mut t92 = t87;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, 0u32, t89[j], t90[j]);
							t91[j] = t93;
						}
						t86 = regs2(t91);
					} else {
						t86 = i45359ba2581b44fa(l, lid0, t78, t81, 0u32, t83, t85);
					}
					t77 = bsl_r(t78, t86, t77);
				}
				if any(&t79) {
					let t94 = ix_on(t79, t66);
					let t95 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t94, 200);
					let t96 = splat(4u32);
					let t97 = ceq_r(t95, t96);
					let mut t98 = Z2;
					let t99 = t79 & t97;
					let t100 = t79 & !t97;
					if any(&t99) {
						let t101 = ix_on(t99, t66);
						let t102 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t101, 200);
						let t103: R<2>;
						let t104 = bits(&t99);
						if t104.count_ones() <= 2 {
							let t105 = words2(t102);
							let mut t106 = [0u32; 8];
							let mut t107 = t104;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t105[j]);
								t106[j] = t108;
							}
							t103 = regs2(t106);
						} else {
							let t109: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(200))));
							let t110: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(200))));
							let t111 = cat_w(lo(t109), lo(t110));
							let t112 = splat64(x0b as usize as u64) + t111;
							let t113 = cat_w(lo(t112), hi(t112));
							t103 = if3e458982472362b(l, lid0, t99, t113, t102);
						}
						t98 = bsl_r(t99, t103, t98);
					}
					if any(&t100) {
						let t114 = ix_on(t100, t66);
						let t115 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t114, 200);
						let t116 = splat(5u32);
						let t117 = ceq_r(t115, t116);
						let mut t118 = Z2;
						let t119 = t100 & t117;
						let t120 = t100 & !t117;
						if any(&t119) {
							let t121 = ix_on(t119, t66);
							let t122 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t121, 200);
							let t123 = ix_on(t119, t66);
							let t124 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t123, 200);
							let t125 = ix_on(t119, t66);
							let t126 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t125, 200);
							let t127: R<2> = lo(t126);
							let t128 = t124 + cat_w(t127, Z2);
							let t129 = ix_on(t119, t66);
							let t130 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t129, 200);
							let t131: R<4>;
							let t132 = bits(&t119);
							if t132.count_ones() <= 2 {
								let t133 = words4(t128);
								let t134 = words2(t130);
								let mut t135 = [0u32; 16];
								let mut t136 = t132;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as u64 as usize as *const u8, t134[j]);
									let t138: u64 = t137 as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t131 = regs4(t135);
							} else {
								t131 = i9429ea1a8ac414d9(l, lid0, t119, t128, t130);
							}
							let t139: R<2> = lo(t131);
							let t140 = t122 + t139;
							t118 = bsl_r(t119, t140, t118);
						}
						if any(&t120) {
							let t141 = ix_on(t120, t66);
							let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 200);
							t118 = bsl_r(t120, t142, t118);
						}
						t98 = bsl_r(t100, t118, t98);
					}
					t77 = bsl_r(t79, t98, t77);
				}
				x3 = t77;
				let t143 = ix_on(t65, t66);
				let t144 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t143, 200);
				let t145 = t144;
				let t146 = t144 + t75;
				let t147 = words2(t66);
				stj_u32(t65, t146, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t147[j] as usize * 200));
				let t148 = ix_on(t65, t66);
				let t149 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t148, 200);
				let t150 = clt_r(x3, t149);
				let t151 = ix_on(t65, t66);
				let t152 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t151, 200);
				let t153 = cge_r(x3, t152);
				let t154 = t150 | t153;
				let t155 = t65 & t154;
				if any(&t155) {
					t72 = t72 | t155;
				}
				let t156: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t65[r], live[r]), t72[r])));
				if any(&t156) {
					let t157 = ix_on(t156, t66);
					let t158 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t157, 200);
					let t159 = Z2;
					let t160 = ceq_r(t158, t159);
					let t161 = t156 & t160;
					let mut t162: R<2> = t160;
					if any(&t161) {
						let t163 = ix_on(t161, t66);
						let t164 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t163, 200);
						let t165: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(200))));
						let t166: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(200))));
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = i8b0385c426083316(l, lid0, t161, t169, x0b.wrapping_add(16u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172 = cne_r(t170, t171);
						t162 = bsl_r(t161, t172, t162);
					}
					let t173 = t156 & t162;
					if any(&t173) {
						let t174 = ix_on(t173, t66);
						let t175 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t174, 200);
						let t176 = words2(t66);
						stj_u32(t173, t175, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t176[j] as usize * 200));
						t72 = t72 | t173;
					}
					let t177: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t156[r], live[r]), t72[r])));
					if any(&t177) {
						let t178 = ix_on(t177, t66);
						let t179 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t178, 200);
						let t180: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(200))));
						let t181: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(200))));
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						let t185 = i8b0385c426083316(l, lid0, t177, t184, x0b.wrapping_add(16u64 as usize), x0i, x3, t179);
						let t186 = splat(0i32 as u32);
						let t187 = cne_r(t185, t186);
						let t188 = t177 & !t187;
						let mut t189: R<2> = t187;
						if any(&t188) {
							let t190: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(200))));
							let t191: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(200))));
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64(x0b as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							let t195 = ib2141d2c6c0cdd56(l, lid0, t188, t194, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t189 = bsl_r(t188, t195, t189);
						}
						let t196 = t177 & t189;
						if any(&t196) {
							let t197 = ix_on(t196, t66);
							let t198 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t197, 200);
							i2d4adda9c378ce6a(l, lid0, t196, t198, 1u32);
							t72 = t72 | t196;
						}
						let t199: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t177[r], live[r]), t72[r])));
						if any(&t199) {
							let t200 = ix_on(t199, t66);
							let t201 = ld_u64(x0b as *const u8, t200, 200);
							let t202 = ix_on(t199, t66);
							let t203 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t202, 200);
							let t204 = ix_on(t199, t66);
							let t205 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t204, 200);
							let t206 = i1d7a477b6f46dbd2(l, lid0, t199, t201, t203, t205, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t207 = t199 & t206;
							if any(&t207) {
								let t208 = ix_on(t207, t66);
								let t209 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t208, 200);
								i2d4adda9c378ce6a(l, lid0, t207, t209, 1u32);
								res = bsl_r(t207, x3, res);
								live = live & !t207;
							}
							let t210: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t199[r], live[r]), t72[r])));
							if any(&t210) {
								let t211 = ix_on(t210, t66);
								let t212 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t211, 200);
								i8e87dac208265c16(l, lid0, t210, t212, 1u32);
							}
						}
					}
				}
				t65 = t65 & live;
			}
			let t213: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t64[r], live[r]), t2[r])));
			if any(&t213) {
				let t214 = iota(x0i);
				let t215 = ix_on(t213, t214);
				let t216 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t215, 200);
				let t217 = splat(4294967295u32);
				let t218 = ceq_r(t216, t217);
				let t219 = t213 & t218;
				{
					res = bsl_r(t219, t217, res);
					live = live & !t219;
				}
				let t220: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t213[r], live[r]), t2[r])));
				if any(&t220) {
					let t221 = ix_on(t220, t214);
					let t222 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t221, 200);
					ibc704ffcf5542468(l, lid0, t220, x0b, x0i, t222);
				}
			}
		}
		let t223 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `clif_f16_number`.
pub(super) unsafe fn i84342b91e35797ad(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ia506212ae8d56a3e(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = x3 - x4;
		let t9 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `own_get`.
pub(super) unsafe fn i843ae6d3a7f54909(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 184);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 184);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 184);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = ib65330f6f2948d5c(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 184);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 184);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `enc_first_field`.
#[inline]
pub(super) unsafe fn i84708bc6268f454b(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 as u64).wrapping_mul(64u64).checked_div(x1 as u64).unwrap_or(0) as u32;
	return res;
}

/// `own_of`.
pub(super) unsafe fn i84a6dbccb467aa3f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 72] {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 72];
	let mut live = k;
	let mut res: [u8; 72] = [0u8; 72];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i8011cc25480912c7(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 40); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 72]).read_unaligned();
	return res;
}

/// `cand_id`.
pub(super) unsafe fn i84d4ffa892b756ee(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, mut x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat(a2);
		let t4 = t3 + x2;
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = x2 - t5;
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = t6 & t8;
			if !any(&t6) { break; }
			let t9 = i73e42819266dde6d(l, lid0, t6, arg0, x3);
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = regs2(t12);
			} else {
				let t15 = i81b359a77dc94dac(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16 = clt_r(x2, x5);
			let t17 = t6 & t16;
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = if63430f1313e714d(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20 = clt_r(x6, t19);
				let mut t21 = Z2;
				let t22 = t17 & t20;
				let t23 = t17 & !t20;
				{
					t21 = bsl_r(t22, x6, t21);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = bsl_r(t23, t24, t21);
				}
				res = bsl_r(t17, t21, res);
				live = live & !t17;
			}
			let t25 = t6 & live;
			if any(&t25) {
				x2 = x2 - x5;
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26 = t6 & live;
			t6 = t6 & live;
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = bsl_r(live, t27, res);
			live = live & !live;
		}
	}
	res
}

/// `text_it`.
pub(super) unsafe fn i84e508317d5a7390(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn i85189773dee835a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2 = t1 * x1;
	let t3 = splat(t0);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i851c09288cf0ff52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
	loop {
		let t4 = clt_r(x4, x5);
		let t5 = t4 & live;
		if !any(&t5) { break; }
		let t6 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-1))));
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12 = clt_r(t11, x1);
		let t13 = t12 & live;
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = x6 + t14;
		} else {
			x5 = x6;
		}
	}
	let t15 = clt_r(x4, x2);
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
	let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t15 & t21;
	let mut t23 = Z4;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = bsl_w(t24, t29, t23);
	}
	{
		let t30 = splat64(0u64);
		t23 = bsl_w(t25, t30, t23);
	}
	res = t23;
	return res;
}

/// `probe_of`.
pub(super) unsafe fn i851e628b688fdd07(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 200]; 8] {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = ic31f852578a2f7b8(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `phase_segments`.
pub(super) unsafe fn i8537b6efffc18ed5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	x3 = ic7aab19cdb1ec431(l, lid0, live, t2, 12u32, t4, t6);
	let t7 = iota(x2);
	let t8 = Z2;
	let t9 = cgt_r(t7, t8);
	let t10 = live & t9;
	let mut t11: R<2> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_sub(1u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t15 = x3 + t14;
		let t16: R<2> = lo(t15);
		let t17 = t13 + cat_w(t16, Z2);
		let t18 = lda_u32(t17, t10);
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t22 = x3 + t21;
		let t23: R<2> = lo(t22);
		let t24 = t20 + cat_w(t23, Z2);
		let t25 = lda_u32(t24, t10);
		let t26 = ia893995ad5e9f059(l, lid0, t10, x0b, x0i, t18, t25);
		let t27 = splat(0i32 as u32);
		let t28 = ceq_r(t26, t27);
		t11 = bsl_r(t10, t28, t11);
	}
	let t29 = live & t11;
	if any(&t29) {
		let t30 = ix_on(t29, t0);
		let t31 = ld_u64(x1b as *const u8, t30, 64);
		let t32 = ix_on(t29, t0);
		let t33 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t32, 64);
		let t34: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t35 = t33 + t34;
		let t36: R<2> = lo(t35);
		let t37 = t31 + cat_w(t36, Z2);
		let t38 = splat(0i32 as u32);
		sta_u32(t37, t29, t38);
		live = live & !t29;
	}
	if any(&live) {
		let t39 = splat(0i32 as u32);
		x4 = t39;
		x5 = x2;
		let mut t40 = live;
		loop {
			let t41 = iota(x0i);
			let t42 = ix_on(t40, t41);
			let t43 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t42, 40);
			let t44 = iota(x5);
			let t45 = clt_r(t44, t43);
			let t46 = t40 & t45;
			let mut t47: R<2> = t45;
			if any(&t46) {
				let t48 = ceq_r(t44, t7);
				let t49 = t46 & !t48;
				let mut t50: R<2> = t48;
				if any(&t49) {
					let t51 = ix_on(t49, t0);
					let t52 = ld_u64(x1b as *const u8, t51, 64);
					let t53: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t54 = x3 + t53;
					let t55: R<2> = lo(t54);
					let t56 = t52 + cat_w(t55, Z2);
					let t57 = lda_u32(t56, t49);
					let t58 = ix_on(t49, t0);
					let t59 = ld_u64(x1b as *const u8, t58, 64);
					let t60: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t61 = x3 + t60;
					let t62: R<2> = lo(t61);
					let t63 = t59 + cat_w(t62, Z2);
					let t64 = lda_u32(t63, t49);
					let t65 = ia893995ad5e9f059(l, lid0, t49, x0b, x0i, t57, t64);
					let t66 = ceq_r(t65, t39);
					t50 = bsl_r(t49, t66, t50);
				}
				t47 = bsl_r(t46, t50, t47);
			}
			t40 = t40 & t47;
			if !any(&t40) { break; }
			let t67 = ix_on(t40, t0);
			let t68 = ld_u64(x1b as *const u8, t67, 64);
			let t69: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t70 = x3 + t69;
			let t71: R<2> = lo(t70);
			let t72 = t68 + cat_w(t71, Z2);
			let t73 = lda_u32(t72, t40);
			let t74: R<2>;
			let t75 = bits(&t40);
			if t75.count_ones() <= 2 {
				let t76 = words2(t73);
				let mut t77 = [0u32; 8];
				let mut t78 = t75;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = i62c9fa80473e30d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t76[j]);
					t77[j] = vgetq_lane_u32::<0>(t79[0]);
				}
				t74 = regs2(t77);
			} else {
				t74 = ief14ea44ae8deec8(l, lid0, t40, x0b, x0i, t73);
			}
			let t80 = x4 + t74;
			x4 = bsl_r(t40, t80, x4);
			let t81 = t40 & live;
			x5 = x5.wrapping_add(1u32);
		}
		let t82 = splat((-1i32) as u32);
		let t83: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t82[r]))));
		let t84 = splat(1i32 as u32);
		let t85: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t84[r]))));
		let t86 = t83 | t85;
		let t87 = live & t86;
		if any(&t87) {
			i146bee5e3689b34e(l, lid0, t87, x1b, x1i, 1u32);
		}
		let t88 = splat((-1i32) as u32);
		let t89: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t88[r]))));
		let mut t90 = Z2;
		let t91 = live & t89;
		let t92 = live & !t89;
		{
			let t93 = splat((-1i32) as u32);
			t90 = bsl_r(t91, t93, t90);
		}
		{
			let t94: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t84[r]))));
			let mut t95 = Z2;
			let t96 = t92 & t94;
			let t97 = t92 & !t94;
			{
				t95 = bsl_r(t96, t84, t95);
			}
			{
				t95 = bsl_r(t97, x4, t95);
			}
			t90 = bsl_r(t92, t95, t90);
		}
		let t98 = ix_on(live, t0);
		let t99 = ld_u64(x1b as *const u8, t98, 64);
		let t100 = ix_on(live, t0);
		let t101 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t100, 64);
		let t102: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t103 = t101 + t102;
		let t104: R<2> = lo(t103);
		let t105 = t99 + cat_w(t104, Z2);
		sta_u32(t105, live, t90);
	}
}


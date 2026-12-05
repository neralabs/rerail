//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `delta_start`.
pub(super) unsafe fn i04ab54e9d4a11110(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words2(x3);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = if229e26828adcf7e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t3 = regs4(t6);
		} else {
			t3 = i722fb90b65ee32d6(l, lid0, t0, x0b, x0i, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<2>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = words4(x4);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = regs2(t14);
		} else {
			t11 = idf1bf0d3e4699a50(l, lid0, t0, x4);
		}
		let t17 = !t11;
		let t18 = t0 & t17;
		if any(&t18) {
			let t19: R<2>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = words4(x4);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = regs2(t22);
			} else {
				t19 = i80d312a2d43f62e0(l, lid0, t18, x4);
			}
			let t25 = x2 + t19;
			res = bsl_r(t18, t25, res);
			live = live & !t18;
		}
		let t26 = t0 & live;
		if any(&t26) {
			let t27: R<2>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let t29 = words4(x4);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				t27 = ibac6f3f262721009(l, lid0, t26, x4);
			}
			let t33 = x2 + t27;
			x2 = bsl_r(t26, t33, x2);
			let t34: R<2>;
			let t35 = bits(&t26);
			if t35.count_ones() <= 2 {
				let t36 = words4(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				t34 = i6f108149736d4ed5(l, lid0, t26, x4);
			}
			x3 = t34;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `src_item`.
pub(super) unsafe fn i04d179a1f67d071d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [u8; 80] {
    let a0: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(196usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = i3ac54fd00e500502(l, lid0, live, x0, a0);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = ieecd9ab7ae8a9fe1(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3 = clt_r(x1, t2);
		let t4 = splat(if x5.wrapping_add(1u32) == a1 { u32::MAX } else { 0 });
		let t5 = t3 | t4;
		let t6 = t5 & live;
		if any(&t6) {
			let t7 = splat(x6);
			let t8 = cge_r(x1, t7);
			(*x3) = t8;
			let mut t9 = Z2;
			let t10 = live & (*x3);
			let t11 = live & !(*x3);
			if any(&t10) {
				let t12: R<2>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 8];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = regs2(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = i155e2e3d3c310fd2(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20 = t12 + x1;
				let t21 = splat(x6);
				let t22 = t20 - t21;
				let t23: R<4>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = words2(t22);
					let mut t26 = [0u32; 16];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = i437f47d9818a894f(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						let t30: u64 = t29 as u64;
						t26[j] = t30 as u32;
						t26[8 + j] = (t30 >> 32) as u32;
					}
					t23 = regs4(t26);
				} else {
					let t31: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t32 = splat64(t31 as usize as u64);
					let t33 = splat(1u32);
					t23 = i70f3ea17705bc53e(l, lid0, t10, t32, t22, t33);
				}
				let t34: R<2> = lo(t23);
				t9 = bsl_r(t10, t34, t9);
			}
			{
				let t35 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t36 = t35 + x1;
				t9 = bsl_r(t11, t36, t9);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t37 = splat(x6.wrapping_add(x7));
		x1 = x1 - t37;
		let t38 = i3ac54fd00e500502(l, lid0, live, x0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t38.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t39 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `wv_run_walk`.
pub(super) unsafe fn i051ac368436600e5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: bool, x4: R<4>, x5: R<2>, mut x6: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x11, mut x13, mut x14, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 10];
	let [mut x8, mut x9] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(208u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = t2 + splat64(360u64);
	x7 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x7, t4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x6, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x8 = ld_u64(x0b.wrapping_add(208u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 256);
		let t8 = addrs_w(x8, live);
		let t9: R<4>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t15 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t14, t11[j]);
				let t16: u64 = t15 as usize as u64;
				t12[j] = t16 as u32;
				t12[8 + j] = (t16 >> 32) as u32;
			}
			t9 = regs4(t12);
		} else {
			t9 = i81cebc37b9e827ea(l, lid0, live, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x2);
		}
		x9 = t9;
		let t17 = addrs_w(x9, live);
		let t18 = ix_on(live, t0);
		let t19 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t18, 256);
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t19);
			let t23 = words2(x1);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t20 = regs2(t24);
		} else {
			t20 = ife986f66a3317ca9(l, lid0, live, t19, x1);
		}
		x10 = t20;
		let t27 = splat(4294967295u32);
		x11 = t27;
		x12 = 0u32;
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words2(x7);
			let mut t31 = [0u32; 8];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t30[j]);
				t31[j] = t33;
			}
			t28 = regs2(t31);
		} else {
			t28 = i74cc5bcae0ac2465(l, lid0, live, x7);
		}
		let t34: R<2> = lo(t28);
		let t35 = x8 + cat_w(t34, Z2);
		x13 = lda_u32(t35, live);
		let mut t36 = live;
		loop {
			let t37 = splat(x12);
			let t38 = clt_r(t37, x13);
			let t39 = ceq_r(x11, t27);
			let t40 = t38 & t39;
			t36 = t36 & t40;
			if !any(&t36) { break; }
			let t41: R<2>;
			let t42 = bits(&t36);
			if t42.count_ones() <= 2 {
				let t43 = words4(x8);
				let t44 = words2(x7);
				let mut t45 = [0u32; 8];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], x12, 0u32);
					t45[j] = t47;
				}
				t41 = regs2(t45);
			} else {
				let t48 = splat(x12);
				t41 = i67c4fd54a45ab1bb(l, lid0, t36, x8, x7, t48, 0u32);
			}
			let t49 = ceq_r(t41, x2);
			let t50 = t36 & t49;
			let mut t51: R<2> = t49;
			if any(&t50) {
				let t52: R<2>;
				let t53 = bits(&t50);
				if t53.count_ones() <= 2 {
					let t54 = words4(x8);
					let t55 = words2(x7);
					let mut t56 = [0u32; 8];
					let mut t57 = t53;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x12, 1u32);
						t56[j] = t58;
					}
					t52 = regs2(t56);
				} else {
					let t59 = splat(x12);
					t52 = i67c4fd54a45ab1bb(l, lid0, t50, x8, x7, t59, 1u32);
				}
				let t60 = ceq_r(t52, x10);
				t51 = bsl_r(t50, t60, t51);
			}
			let t61 = t36 & t51;
			{
				let t62 = splat(x12);
				x11 = bsl_r(t61, t62, x11);
			}
			let t63 = t36 & live;
			let t64 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t65 = ceq_r(x11, t27);
		let t66 = live & t65;
		{
			res = bsl_r(t66, x6, res);
			live = live & !t66;
		}
		if any(&live) {
			let t67: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t68 = x2 | t67;
			let t69 = splat(2654435769u32);
			x14 = t69 ^ t68;
			x15 = 0u32;
			let mut t70 = live;
			loop {
				let t71 = ix_on(t70, t0);
				let t72 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t71, 256);
				let t73: R<2>;
				let t74 = bits(&t70);
				if t74.count_ones() <= 2 {
					let t75 = words4(t72);
					let t76 = words2(x1);
					let mut t77 = [0u32; 8];
					let mut t78 = t74;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j]);
						t77[j] = t79;
					}
					t73 = regs2(t77);
				} else {
					t73 = icbe997ebadc373c4(l, lid0, t70, t72, x1);
				}
				let t80 = splat(x15);
				let t81 = clt_r(t80, t73);
				t70 = t70 & t81;
				if !any(&t70) { break; }
				let t82: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((x15 & 31) as i32)))));
				let t83 = splat(1u32);
				let t84 = t82 & t83;
				let t85 = cne_r(t84, t4);
				let t86 = t70 & t85;
				if any(&t86) {
					let t87: R<2>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = words2(x1);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], x15);
							t90[j] = t92;
						}
						t87 = regs2(t90);
					} else {
						let t93 = splat(x15);
						t87 = ia1359a0fdae0f49b(l, lid0, t86, x1, t93);
					}
					let t94 = ie52f37ce569ac964(l, lid0, t86, x0b, x0i, t87);
					let t95: R<2>;
					let t96 = bits(&t86);
					if t96.count_ones() <= 2 {
						let t97 = words2(x14);
						let t98 = words4(t94);
						let mut t99 = [0u32; 8];
						let mut t100 = t96;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t97[j], ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = t101;
						}
						t95 = regs2(t99);
					} else {
						t95 = i025fb9e8d7c8f80d(l, lid0, t86, x14, t94);
					}
					x14 = bsl_r(t86, t95, x14);
				}
				let t102 = t70 & live;
				let t103 = x15;
				x15 = x15.wrapping_add(1u32);
			}
			let t104: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x14 = x14 ^ t104;
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x9);
				let mut t108 = [0u32; 8];
				let mut t109 = t106;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8);
					t108[j] = t110;
				}
				t105 = regs2(t108);
			} else {
				t105 = i61236e0dd72aa90f(l, lid0, live, x9);
			}
			let t111 = splat(1u32);
			x16 = t105 - t111;
			let t112: R<2>;
			let t113 = bits(&live);
			if t113.count_ones() <= 2 {
				let t114 = words4(x8);
				let t115 = words2(x7);
				let t116 = words2(x11);
				let mut t117 = [0u32; 8];
				let mut t118 = t113;
				while t118 != 0 {
					let j = t118.trailing_zeros() as usize;
					t118 &= t118 - 1;
					let t119 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
					t117[j] = t119;
				}
				t112 = regs2(t117);
			} else {
				t112 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 4u32);
			}
			x17 = t112;
			let t120: R<2>;
			let t121 = bits(&live);
			if t121.count_ones() <= 2 {
				let t122 = words4(x8);
				let t123 = words2(x7);
				let t124 = words2(x11);
				let mut t125 = [0u32; 8];
				let mut t126 = t121;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j], t124[j], 3u32);
					t125[j] = t127;
				}
				t120 = regs2(t125);
			} else {
				t120 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 3u32);
			}
			let t128: R<2>;
			let t129 = bits(&live);
			if t129.count_ones() <= 2 {
				let t130 = words4(x8);
				let t131 = words2(x7);
				let t132 = words2(x11);
				let mut t133 = [0u32; 8];
				let mut t134 = t129;
				while t134 != 0 {
					let j = t134.trailing_zeros() as usize;
					t134 &= t134 - 1;
					let t135 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t130[8 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j], 2u32);
					t133[j] = t135;
				}
				t128 = regs2(t133);
			} else {
				t128 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 2u32);
			}
			let t136 = t128 - t111;
			let t137 = x14 & t136;
			let t138 = splat(4u32);
			let t139 = t138 * t137;
			x18 = t120 + t139;
			let t140: R<2> = lo(x18);
			let t141 = x8 + cat_w(t140, Z2);
			x19 = lda_u32(t141, live);
			let mut t142 = live;
			loop {
				let t143 = cne_r(x19, t4);
				t142 = t142 & t143;
				if !any(&t142) { break; }
				let mut t144 = Z2;
				x20 = x19 - t111;
				let t145: R<2>;
				let t146 = bits(&t142);
				if t146.count_ones() <= 2 {
					let t147 = words4(x9);
					let t148 = words2(x20);
					let mut t149 = [0u32; 8];
					let mut t150 = t146;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t147[8 + j] as u64) << 32 | t147[j] as u64) as usize as *const u8, t148[j]);
						t149[j] = t151 as u32;
					}
					t145 = regs2(t149);
				} else {
					t145 = i3a9a1e2bf6fa96be(l, lid0, t142, x9, x20);
				}
				let t152 = splat(0i32 as u32);
				let t153: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t145[r]), vreinterpretq_s32_u32(t152[r]))));
				let t154 = t142 & t153;
				if any(&t154) {
					t144 = t144 | t154;
				}
				let t155: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t142[r], live[r]), t144[r])));
				if any(&t155) {
					let t156: R<2>;
					let t157 = bits(&t155);
					if t157.count_ones() <= 2 {
						let mut t158 = [0u32; 8];
						let mut t159 = t157;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t161 = i18605706a9b4bec2(l, lid0, splat(u32::MAX), t160);
							t158[j] = if t161 { u32::MAX } else { 0 };
						}
						t156 = regs2(t158);
					} else {
						t156 = i4cfbcaa922c48da8(l, lid0, t155, x0b.wrapping_add(208u64 as usize), x0i);
					}
					let t162 = t155 & t156;
					let mut t163: R<2> = t156;
					if any(&t162) {
						let t164: R<4>;
						let t165 = bits(&t162);
						if t165.count_ones() <= 2 {
							let t166 = words4(x9);
							let t167 = words2(x20);
							let t168 = words2(x16);
							let mut t169 = [0u32; 16];
							let mut t170 = t165;
							while t170 != 0 {
								let j = t170.trailing_zeros() as usize;
								t170 &= t170 - 1;
								let t171 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j], t168[j]);
								let t172: u64 = t171 as u64;
								t169[j] = t172 as u32;
								t169[8 + j] = (t172 >> 32) as u32;
							}
							t164 = regs4(t169);
						} else {
							t164 = i1c5ec8f209decd30(l, lid0, t162, x9, x20, x16);
						}
						let t173 = ix_on(t162, t0);
						let t174 = ld_u32(x0b.wrapping_add(208u64 as usize).wrapping_add(40u64 as usize) as *const u8, t173, 256);
						let t175: R<2> = lo(t174);
						let t176 = ge64s(t164, cat_w(t175, Z2));
						t163 = bsl_r(t162, t176, t163);
					}
					let t177 = t155 & t163;
					if any(&t177) {
						t144 = t144 | t177;
					}
					let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t155[r], live[r]), t144[r])));
					if any(&t178) {
						let t179 = id4d5c15fffc92359(l, lid0, t178, x0b, x0i, x1, x9, x20);
						let t180 = !t179;
						let t181 = t178 & t180;
						if any(&t181) {
							t144 = t144 | t181;
						}
						let t182: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t144[r])));
						if any(&t182) {
							let t183 = splat(2147483648u32);
							let t184 = x20 | t183;
							let t185: R<2>;
							let t186 = bits(&t182);
							if t186.count_ones() <= 2 {
								let t187 = words2(x1);
								let t188 = words2(t184);
								let t189 = words4(x4);
								let t190 = words2(x5);
								let t191 = words2(x6);
								let mut t192 = [0u32; 8];
								let mut t193 = t186;
								while t193 != 0 {
									let j = t193.trailing_zeros() as usize;
									t193 &= t193 - 1;
									let t194 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t187[j], t188[j], 1i32, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
									t192[j] = t194;
								}
								t185 = regs2(t192);
							} else {
								let t195 = splat(1i32 as u32);
								t185 = ifcb6576a7d492083(l, lid0, t182, x0b, x0i, x1, t184, t195, x4, x5, x6);
							}
							x6 = bsl_r(t182, t185, x6);
							if x3 {
								res = bsl_r(t182, x6, res);
								live = live & !t182;
							}
						}
					}
				}
				let t196 = t142 & live;
				if any(&t196) {
					let t197 = x19 - t111;
					let t198 = t138 * t197;
					let t199 = x17 + t198;
					let t200: R<2> = lo(t199);
					let t201 = x8 + cat_w(t200, Z2);
					let t202 = lda_u32(t201, t196);
					x19 = bsl_r(t196, t202, x19);
				}
				t142 = t142 & live;
			}
			if any(&live) {
				res = bsl_r(live, x6, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ord_place_pass`.
pub(super) unsafe fn i054aeef4f7e8a6ee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ice860f928a9372d0(l, lid0, live, x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = i5dcac57446790785(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = splat(x9);
	let t11 = t10 + t9;
	let t12 = words2(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `delta_key_slot`.
#[inline]
pub(super) unsafe fn i0564154e4e0dd4d3(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `enc_put`.
pub(super) unsafe fn i05a51f3ecb90cf55(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>, x5: u32, x6: R<2>, x7: u32, arg5: *const u8) -> R<2> {
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x3i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x3b as *const u8, t1, 64);
	let t3 = Z2;
	let t4 = x2 + t3;
	let t5 = words2(t4);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x3b.wrapping_add(4u64 as usize) as *const u8, t6, 64);
	let t8 = splat(4u32);
	let t9 = x2 + t8;
	let t10 = words2(t9);
	stj_u32(live, t7, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x3b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = splat(8u32);
	let t14 = x2 + t13;
	let t15 = words2(t14);
	stj_u32(live, t12, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x3b.wrapping_add(8u64 as usize) as *const u8, t16, 64);
	let t18 = splat(12u32);
	let t19 = x2 + t18;
	let t20 = words2(t19);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = ix_on(live, t0);
	let t22 = ld_u32(x3b.wrapping_add(12u64 as usize) as *const u8, t21, 64);
	let t23 = splat(16u32);
	let t24 = x2 + t23;
	let t25 = words2(t24);
	stj_u32(live, t22, |j| (x0 as *mut u8).add(t25[j] as usize * 1));
	let t26 = x2 + t23;
	let t27 = t26 + t8;
	let t28 = words2(t27);
	stj_u32(live, t3, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = ix_on(live, t0);
	let t30 = ld_u64(x3b.wrapping_add(24u64 as usize) as *const u8, t29, 64);
	let t31 = splat(24u32);
	let t32 = x2 + t31;
	let t33 = words2(t32);
	stj_u64(live, t30, |j| (x0 as *mut u8).add(t33[j] as usize * 1));
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x3b.wrapping_add(32u64 as usize) as *const u8, t34, 64);
	let t36 = splat(32u32);
	let t37 = x2 + t36;
	let t38 = words2(t37);
	stj_u64(live, t35, |j| (x0 as *mut u8).add(t38[j] as usize * 1));
	let t39 = ix_on(live, t0);
	let t40 = ld_u64(x3b.wrapping_add(40u64 as usize) as *const u8, t39, 64);
	let t41 = splat(40u32);
	let t42 = x2 + t41;
	let t43 = words2(t42);
	stj_u64(live, t40, |j| (x0 as *mut u8).add(t43[j] as usize * 1));
	let t44 = splat(48u32);
	let t45 = x2 + t44;
	i56bee6919b727b41(l, lid0, live, x0, t45, t3, t3, 8u32);
	let t46 = splat(56u32);
	let t47 = x2 + t46;
	i56bee6919b727b41(l, lid0, live, x0, t47, t3, t3, 8u32);
	let t48 = ix_on(live, t0);
	let t49 = ld_u32(x3b as *const u8, t48, 64);
	let t50 = ceq_r(t49, t3);
	let t51 = t50 & live;
	if any(&t51) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t52 = ix_on(live, t0);
	let t53 = ld_u64(x3b.wrapping_add(48u64 as usize) as *const u8, t52, 64);
	x9 = lo(t53);
	let t54 = ix_on(live, t0);
	let t55 = ld_u64(x3b.wrapping_add(56u64 as usize) as *const u8, t54, 64);
	x10 = lo(t55);
	let t56 = x9 + x10;
	let t57 = t13 * t56;
	x11 = i112efd64e3ee41a7(l, lid0, live, arg5, 1u32, t57, t13);
	let t58 = splat(4294967295u32);
	let t59 = ceq_r(x11, t58);
	let t60 = live & t59;
	{
		let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t60, t61, res);
		live = live & !t60;
	}
	if any(&live) {
		let t62 = x2 + t44;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = words2(t62);
			let t65 = words2(x11);
			let t66 = words2(x9);
			let mut t67 = t63;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t64[j], t65[j], t66[j], 8u32);
			}
		} else {
			i56bee6919b727b41(l, lid0, live, x0, t62, x11, x9, 8u32);
		}
		let t68 = bits(&live);
		if t68.count_ones() <= 2 {
			let t69 = words2(x2);
			let t70 = words2(x9);
			let t71 = words2(x4);
			let t72 = words2(x6);
			let mut t73 = t68;
			while t73 != 0 {
				let j = t73.trailing_zeros() as usize;
				t73 &= t73 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t69[j], t70[j], 0u32, t71[j], x5, t72[j], x7);
			}
		} else {
			i68732970d93581a7(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		let t74 = ceq_r(x10, t3);
		let t75 = t74 & live;
		if any(&t75) {
			let t76 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
		if any(&live) {
			let t77 = x2 + t46;
			let t78 = t13 * x9;
			let t79 = x11 + t78;
			let t80 = bits(&live);
			if t80.count_ones() <= 2 {
				let t81 = words2(t77);
				let t82 = words2(t79);
				let t83 = words2(x10);
				let mut t84 = t80;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t81[j], t82[j], t83[j], 8u32);
				}
			} else {
				i56bee6919b727b41(l, lid0, live, x0, t77, t79, x10, 8u32);
			}
			let t85 = bits(&live);
			if t85.count_ones() <= 2 {
				let t86 = words2(x2);
				let t87 = words2(x10);
				let t88 = words2(x4);
				let t89 = words2(x6);
				let mut t90 = t85;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t86[j], t87[j], 1u32, t88[j], x5, t89[j], x7);
				}
			} else {
				i68732970d93581a7(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t91 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t91, res);
			live = live & !live;
		}
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn i05b3b35c49553914(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i225a120d0485d59d(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5 = cge_r(x2, t4);
		let t6 = t5 & t0;
		if any(&t6) {
			let t7 = splat(x4_48);
			let t8 = clt_r(x2, t7);
			let mut t9 = Z2;
			let t10 = t0 & t8;
			let t11 = t0 & !t8;
			{
				t9 = bsl_r(t10, x3, t9);
			}
			{
				t9 = bsl_r(t11, t1, t9);
			}
			res = bsl_r(t0, t9, res);
			live = live & !t0;
		}
		let t12 = t0 & live;
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = bsl_r(live, t14, res);
		return res;
	}
	res
}

/// `probe_may`.
pub(super) unsafe fn i05d49034a3bb906d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: bool = false;
	let mut x10: u32 = 0;
	let mut x11: i64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = if229e26828adcf7e(l, lid0, live, x0, x1);
	x3 = x2.wrapping_add(432usize);
	x4 = 0u32;
	x5 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		't1: {
			x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
			x7 = (x3.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x2.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as usize) as *const u64).read_unaligned();
			let mut t2: bool = ((x3.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned() & 16u32) != 0u32;
			if t2 {
				t2 = x7 == (x0.wrapping_add(300usize) as *const u32).read_unaligned();
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x8 != 0u64;
			}
			x9 = t3;
			x10 = 0u32;
			loop {
				let mut t4: bool = x10 < x7;
				if t4 {
					t4 = x9;
				}
				if !t4 { break; }
				let t5 = iaeb9ff0a51ffc48c(l, lid0, live, x0, x10);
				x9 = ((x3.wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32) == t5;
				let t6 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			if !(x9) {
				break 't1;
			}
			x11 = i6ff592d4c0c90ba2(l, lid0, live, x0, 0u32);
			if (((x0.wrapping_add(300usize) as *const u32).read_unaligned()) > (1u32)) {
				x12 = 2611923443488327891u64;
				x13 = 0u32;
				loop {
					if !(x13 < (x0.wrapping_add(300usize) as *const u32).read_unaligned()) { break; }
					let t7 = i6ff592d4c0c90ba2(l, lid0, live, x0, x13);
					x12 = ::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(x12), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(t7 as u64)).0;
					let t8 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t9 = ::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(x12), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64)).0;
				x11 = t9 as i64;
			}
			let t10 = ::rerail_reads::lanes::clif_bloom_hash(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(x11 as u64)).0;
			let t11 = ::rerail_reads::lanes::clif_bloom_may(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x8 as u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(t10)).0;
			if ((t11) == (0u32)) {
				res = 0i32 != 0;
				return res;
			}
		}
		let t12 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `ch_single`.
pub(super) unsafe fn i05de3240e6308578(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>, x3: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(180usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z2; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	let t1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x10 = i852db89ae6091f3d(l, lid0, live, x0, x2, x3, t1, t0, t0);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x10, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x7 = i547d633c175c2729(l, lid0, t2, x0, x10);
		x8 = i4fa3e96c831c2ff7(l, lid0, t2, x0, x10);
		x5 = 0i32 != 0;
		let t6 = splat(a0);
		let t7 = splat(4u32);
		let t8 = i2b13f9cbe198b186(l, lid0, t2, x0, t6, x10, t7);
		let t9: R<4>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t9 = regs4(t11);
		} else {
			let t15 = i2d811dd0d40d6ed8(l, lid0, t2, x1, 23u32);
			t9 = splat64(t15 as u64);
		}
		let t16 = eq64(t8, t9);
		let t17 = t2 & t16;
		if any(&t17) {
			t5 = t5 | t17;
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t18) {
			let t19 = splat(5u32);
			let t20 = i2b13f9cbe198b186(l, lid0, t18, x0, t6, x10, t19);
			let t21 = i17fce72910a26959(l, lid0, t18, x0, x2, x3, x7, x8);
			let t22: R<2>;
			let t23 = bits(&t18);
			if t23.count_ones() <= 2 {
				let t24 = words4(t20);
				let t25 = words2(t21);
				let mut t26 = [0u32; 8];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64, t25[j]);
					t26[j] = t28;
				}
				t22 = regs2(t26);
			} else {
				t22 = ia7d0f0f6849ad5f8(l, lid0, t18, x1, t20, t21);
			}
			let t29 = ceq_r(t22, t3);
			let t30 = t18 & t29;
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t5[r])));
			if any(&t32) {
				let t33 = Z2;
				x11 = id6c63cf8910aca81(l, lid0, t32, x0, x2, x3, x7, x8, t33);
				let t34 = ceq_r(x11, t3);
				let t35 = t32 & t34;
				{
					let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t35, t36, res);
					live = live & !t35;
				}
				let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t5[r])));
				if any(&t37) {
					let t38 = cat_w(lo(x11), Z2);
					let t39 = if01b32cc1c505ec7(l, lid0, t37, x0, x2, t38, &mut x12);
					let t40 = splat(1u32);
					let t41 = cne_r(t39, t40);
					let t42 = t37 & t41;
					{
						let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t42, t43, res);
						live = live & !t42;
					}
					let t44: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t5[r])));
					if any(&t44) {
						let t45 = ne64(x9, x12);
						let t46 = x6 & t45;
						let t47 = t44 & t46;
						{
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t47, t48, res);
							live = live & !t47;
						}
						let t49: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t44[r], live[r]), t5[r])));
						if any(&t49) {
							let t50 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = bsl_r(t49, t50, x4);
							let t51 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = bsl_r(t49, t51, x6);
							x9 = bsl_w(t49, x12, x9);
						}
					}
				}
			}
		}
		let t52 = t2 & live;
		let t53 = splat(if x5 { u32::MAX } else { 0 });
		let t54 = i852db89ae6091f3d(l, lid0, t52, x0, x2, x3, t53, x7, x8);
		x10 = bsl_r(t52, t54, x10);
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `wv_port`.
pub(super) unsafe fn i0627ae04eb7e01ae(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i6a4693e6cc2f6804(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = i9a17bea5323e9943(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	x7 = t1;
	let mut t4 = Z2;
	let t5 = live & x7;
	let t6 = live & !x7;
	{
		let t7 = splat(2147483648u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8 = Z2;
		t4 = bsl_r(t6, t8, t4);
	}
	res = x6 | t4;
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i068131c3cb8c4781(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: u32, x4: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x5 = i519f1e8d01e9d809(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = 1u32.wrapping_add(x3);
	x6 = ia3ea3b873bcc775e(l, lid0, live, x0, &mut (*x1), x2, t1, t0);
	x7 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)))));
	let t2 = splat(1023u32);
	let t3 = x4 & t2;
	let t4 = t3 * x5;
	let t5 = ie14263f264ff1a77(l, lid0, live, x0, &mut (*x1), x2, x6, t4, 8u32);
	x8 = t5 & x7;
	let t6 = eq64(x8, x7);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = x3.wrapping_add(1u32);
		let t11 = ia2dbc661e811cffd(l, lid0, t8, x0, &mut (*x1), x2, t10, x4);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x8, t7);
	}
	res = t7;
	return res;
}

/// `clif_f17_first_child`.
pub(super) unsafe fn i06a8ab37bd1cb432(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i61c408285e2dac91(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x3 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `merge_count_items_inner`.
pub(super) unsafe fn i06c5f53f53bf7329(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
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
							let t25 = ia434ba051f5e1263(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ia434ba051f5e1263(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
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

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i06f7cf3994947563(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i53751878b89cfad6(l, lid0, live, x0, x1, x2, x3);
	let t1 = i66a6b6c7883679aa(l, lid0, live, x0, x1, x2, x3);
	res = t0 + t1;
	return res;
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i07563fa947a53de0(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `layer_of`.
pub(super) unsafe fn i076c821ac94dc379(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i722fb90b65ee32d6(l, lid0, live, x0b, x0i, x1);
	let t0 = addrs_w(x2, live);
	let t1 = iaa7b42f3a701a2c4(l, lid0, live, x0b, x0i);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words2(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = i6f108149736d4ed5(l, lid0, t5, x2);
		}
		let t17 = words2(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<2>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = words2(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ied72f917e0f65c5c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i04ab54e9d4a11110(l, lid0, t5, x0b, x0i, t19);
		}
		let t26 = words2(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = ix_on(t5, t2);
		let t28 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t27, 80);
		let t29: R<2>;
		let t30 = bits(&t5);
		if t30.count_ones() <= 2 {
			let t31 = words4(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			t29 = ibac6f3f262721009(l, lid0, t5, x2);
		}
		let t35 = t28 + t29;
		let t36 = words2(t2);
		stj_u32(t5, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		let t37 = x2 + splat64(344u64);
		let t38: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
		let t40 = words2(t2);
		stj_u32(t5, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t40[j] as usize * 80));
		let t41 = x2 + splat64(348u64);
		let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
		let t44 = words2(t2);
		stj_u32(t5, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t44[j] as usize * 80));
		let t45 = x2 + splat64(344u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t47 = t45 + splat64(48u64);
		let t48: [usize; 8] = core::array::from_fn(|j| t46[j].wrapping_add(48u64 as u64 as usize));
		let t49 = words2(t2);
		stj_u64(t5, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t49[j] as usize * 80));
		let t50 = splat64(0u64);
		let t51 = words2(t2);
		stj_u64(t5, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t51[j] as usize * 80));
		let t52 = Z2;
		let t53 = words2(t2);
		stj_u32(t5, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t53[j] as usize * 80));
		let t54 = words2(t5);
		for j in 0..8 { if t54[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t5;
	}
	if any(&live) {
		let t55 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t56 = words2(t2);
		stj_u8(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t56[j] as usize * 80));
		let t57 = x2 + splat64(336u64);
		let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = words2(t2);
		stj_u64(live, t60, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t61[j] as usize * 80));
		let t62 = x2 + splat64(344u64);
		let t63: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t64 = ldj_u64(|j| (t63[j] as *const u8) as *const u8);
		let t65 = x2 + t64;
		let t66 = words2(t2);
		stj_u64(live, t65, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t66[j] as usize * 80));
		let t67 = x2 + splat64(352u64);
		let t68: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
		let t70 = x2 + t69;
		let t71 = words2(t2);
		stj_u64(live, t70, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 80));
		let t72 = ix_on(live, t2);
		let t73 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t72, 80);
		let t74: R<2>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let t76 = words4(t73);
			let mut t77 = [0u32; 8];
			let mut t78 = t75;
			while t78 != 0 {
				let j = t78.trailing_zeros() as usize;
				t78 &= t78 - 1;
				let t79 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8);
				t77[j] = t79;
			}
			t74 = regs2(t77);
		} else {
			t74 = ied1a1717c6a5b3c8(l, lid0, live, t73);
		}
		let t80 = words2(t2);
		stj_u32(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t80[j] as usize * 80));
		let t81 = x2 + splat64(444u64);
		let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
		let t84 = words2(t2);
		stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t84[j] as usize * 80));
		let t85 = ix_on(live, t2);
		let t86 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t85, 80);
		let t87 = Z2;
		let t88 = cne_r(t86, t87);
		let t89 = x2 + splat64(392u64);
		let t90: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t91 = ldj_u64(|j| (t90[j] as *const u8) as *const u8);
		let t92 = ne64(t91, splat64(0u64));
		let t93 = t88 & t92;
		let mut t94 = Z4;
		let t95 = live & t93;
		let t96 = live & !t93;
		{
			let t97 = x2 + splat64(392u64);
			let t98: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = x2 + t99;
			t94 = bsl_w(t95, t100, t94);
		}
		{
			let t101 = splat64(0u64);
			t94 = bsl_w(t96, t101, t94);
		}
		let t102 = words2(t2);
		stj_u64(live, t94, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t102[j] as usize * 80));
		let t103: R<2>;
		let t104 = bits(&live);
		if t104.count_ones() <= 2 {
			let t105 = words4(x2);
			let mut t106 = [0u32; 8];
			let mut t107 = t104;
			while t107 != 0 {
				let j = t107.trailing_zeros() as usize;
				t107 &= t107 - 1;
				let t108 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
				t106[j] = t108;
			}
			t103 = regs2(t106);
		} else {
			t103 = i80d312a2d43f62e0(l, lid0, live, x2);
		}
		let t109 = words2(t2);
		stj_u32(live, t103, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t109[j] as usize * 80));
		let t110 = ix_on(live, t2);
		let t111 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t110, 80);
		let t112 = t111 + splat64(4u64);
		let t113 = lda_u32(t112, live);
		let t114 = splat(64u32);
		let t115 = t113 & t114;
		let t116 = cne_r(t115, t87);
		let mut t117 = Z2;
		let t118 = live & t116;
		let t119 = live & !t116;
		if any(&t118) {
			let t120 = ix_on(t118, t2);
			let t121 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t120, 80);
			let t122 = t121 + splat64(208u64);
			let t123 = lda_u32(t122, t118);
			t117 = bsl_r(t118, t123, t117);
		}
		{
			let t124 = splat(4294967295u32);
			t117 = bsl_r(t119, t124, t117);
		}
		let t125 = words2(t2);
		stj_u32(live, t117, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t125[j] as usize * 80));
		let t126 = x2 + splat64(432u64);
		let t127: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t128 = ldj_u32(|j| (t127[j] as *const u8) as *const u8);
		let t129 = words2(t2);
		stj_u32(live, t128, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t129[j] as usize * 80));
		let t130 = x2 + splat64(436u64);
		let t131: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t132 = ldj_u32(|j| (t131[j] as *const u8) as *const u8);
		let t133 = words2(t2);
		stj_u32(live, t132, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t133[j] as usize * 80));
		let t134 = x2 + splat64(432u64);
		let t135: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t136 = t134 + splat64(48u64);
		let t137: [usize; 8] = core::array::from_fn(|j| t135[j].wrapping_add(48u64 as u64 as usize));
		let t138 = words2(t2);
		stj_u64(live, t136, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t138[j] as usize * 80));
		let t139 = words2(live);
		for j in 0..8 { if t139[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `atoms_word`.
#[inline]
pub(super) unsafe fn i0770a6795668aa05(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i079cd2af0685b5cb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = ix_on(t15, t0);
			let t17 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t16, 32);
			let t18 = clt_r(x4, t17);
			let t19 = ix_on(t15, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 32);
			let t21: R<2> = lo(x4);
			let t22 = t20 + cat_w(t21, Z2);
			let t23 = lda_u8(t22, t15);
			let t24 = splat(125i32 as u32);
			let t25 = cne_r(t23, t24);
			let t26 = t18 & t25;
			t15 = t15 & t26;
			if !any(&t15) { break; }
			let t27 = bits(&t15);
			if t27.count_ones() <= 2 {
				let mut t28 = t27;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = words2(x4);
					let mut x4_j: u32 = t29[j];
					loop {
						let mut t30: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t30 {
							t30 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t30 { break; }
						let t31 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t32 = words2(x4);
					t32[j] = x4_j as u32;
					x4 = regs2(t32);
				}
				break;
			}
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47: R<2>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = words4(t44);
			let t50 = words2(x2);
			let t51 = words2(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i7931f2f52c8e6078(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = regs2(t52);
		} else {
			t47 = i365c990c4cb435b6(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t55 = splat(4294967295u32);
		let t56 = ceq_r(x4, t55);
		let t57 = t42 & t56;
		{
			res = bsl_r(t57, t55, res);
			live = live & !t57;
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 32);
		let t60: R<2>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = words4(t59);
			let t63 = words2(x3);
			let t64 = words2(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = regs2(t65);
		} else {
			t60 = i3e28a35b8784092f(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t68 = splat(4294967295u32);
		let t69 = ceq_r(x6, t68);
		let t70 = live & t69;
		{
			res = bsl_r(t70, t68, res);
			live = live & !t70;
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72 = cge_r(x6, t71);
			let t73 = splat(56320u32);
			let t74 = clt_r(x6, t73);
			let t75 = t72 & t74;
			let t76 = splat(1u32);
			let t77 = x5 + t76;
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 32);
			let t80 = clt_r(t77, t79);
			let t81 = t75 & t80;
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 32);
			let t84: R<2> = lo(x5);
			let t85 = t83 + cat_w(t84, Z2);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88 = ceq_r(t86, t87);
			let t89 = t81 & t88;
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 32);
			let t92 = x5 + t76;
			let t93: R<2> = lo(t92);
			let t94 = t91 + cat_w(t93, Z2);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97 = ceq_r(t95, t96);
			let t98 = t89 & t97;
			let t99 = live & t98;
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 32);
				let t102 = splat(2u32);
				let t103 = x5 + t102;
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 32);
				let t106: R<2>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = words4(t101);
					let t109 = words2(t103);
					let t110 = words2(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i7931f2f52c8e6078(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = regs2(t111);
				} else {
					t106 = i365c990c4cb435b6(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114 = ceq_r(x7, t68);
				let mut t115 = Z2;
				let t116 = t99 & t114;
				let t117 = t99 & !t114;
				{
					t115 = bsl_r(t116, t68, t115);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 32);
					let t120 = x5 + t102;
					let t121: R<2>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = words4(t119);
						let t124 = words2(t120);
						let t125 = words2(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = regs2(t126);
					} else {
						t121 = i3e28a35b8784092f(l, lid0, t117, t119, t120, x7);
					}
					t115 = bsl_r(t117, t121, t115);
				}
				x8 = t115;
				let t129 = cge_r(x8, t73);
				let t130 = splat(57344u32);
				let t131 = clt_r(x8, t130);
				let t132 = t129 & t131;
				let t133 = t99 & t132;
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t133, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t134 = x6 - t71;
					let t135: R<2> = R(core::array::from_fn(|r| vshlq_u32(t134[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t136 = splat(65536u32);
					let t137 = t136 + t135;
					let t138 = x8 - t73;
					let t139 = t137 + t138;
					res = bsl_r(t133, t139, res);
					live = live & !t133;
				}
			}
			if any(&live) {
				let t140: R<2>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = words2(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = regs2(t143);
				} else {
					t140 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t146 = Z2;
				let t147 = live & t140;
				let t148 = live & !t140;
				{
					t146 = bsl_r(t147, x6, t146);
				}
				{
					t146 = bsl_r(t148, t68, t146);
				}
				res = bsl_r(live, t146, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `own_get`.
pub(super) unsafe fn i07ac1244e818bf56(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 352);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 352);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 352);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = ic81afe8f3f032668(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 352);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 352);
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
				let t30 = i5fe2aa3bcc5367a4(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t22 = regs4(t28);
		} else {
			t22 = i1a22eb798aeb1b95(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `enc_field_bits`.
pub(super) unsafe fn i07bd4dba42bff4f4(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `by_pos`.
#[inline]
pub(super) unsafe fn i08260c8d22bf6f66(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = t0 + x1;
	let t2 = iota(x2.wrapping_add(a0));
	res = i446eb0a78e9d053c(l, lid0, live, x0, t1, t2);
	return res;
}

/// `wv_kernel`.
pub(super) unsafe fn i082896c51fd76e0a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(7u32);
		let t7 = ceq_r(x0, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			let t11 = splat(1u32);
			t8 = bsl_r(t9, t11, t8);
		}
		{
			let t12 = splat(8u32);
			let t13 = ceq_r(x0, t12);
			let mut t14 = Z2;
			let t15 = t10 & t13;
			let t16 = t10 & !t13;
			{
				let t17 = splat(6u32);
				t14 = bsl_r(t15, t17, t14);
			}
			{
				t14 = bsl_r(t16, x0, t14);
			}
			t8 = bsl_r(t10, t14, t8);
		}
		t2 = bsl_r(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `clif_f17_end`.
pub(super) unsafe fn i084efc21c06bd909(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i7b62ae3aba1f4cfa(l, lid0, live, x0, x1, x2, x3);
	let t0 = i82c2eaaf27daba1b(l, lid0, live, x0, x1, x2, x3);
	let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x4)))));
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))));
	return res;
}

/// `ukl_tg_exclusive_max`.
pub(super) unsafe fn i08707481dad114a8(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, shared: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), x7, x8);
		let t0 = cgt_r(x9, x7);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3 = cge_r(t1, t2);
		let t4 = t3 & t0;
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z2;
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			x10 = bsl_r(t8, t6, x10);
		}
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(7u32);
		let t11 = ceq_r(t9, t10);
		let t12 = live & t11;
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (shared.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x7)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (shared.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17 = cgt_r(t16, x10);
	let mut t18 = Z2;
	let t19 = !t17;
	{
		let t20 = splat(x11);
		t18 = bsl_r(t17, t20, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 8];
	let t22 = words2(x15_0);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `intern_hash_items_n`.
#[inline]
pub(super) unsafe fn i087cb18e48ae4416(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6_16: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6_16 = (x2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i020a41f1fc91f3cf(l, lid0, live, t0.wrapping_add(x6_16 as usize), 24u64);
	return res;
}

/// `row_blob`.
pub(super) unsafe fn i087eed09742d1729(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8, x3: R<2>, x4: u32, x5: &mut [R<2>; 3]) -> R<2> {
	let mut x6: [R<4>; 4] = [Z4; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = i1c5ec8f209decd30(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = bsl_w(live, t2, x6[t3]);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t5 = splat(x1);
	res = i140b4a27b2d941c8(l, lid0, live, x0, t5, &mut x6, &mut (*x5));
	return res;
}

/// `ch_loc_src`.
#[inline]
pub(super) unsafe fn i08a8dcbf66ebc119(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t1 = splat(255u32);
	res = t0 & t1;
	return res;
}

/// `wv_xwalk`.
pub(super) unsafe fn i08b738bb0b660138(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x30, mut x31, mut x32, mut x35, mut x36] = [Z2; 27];
	let mut x19 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x5, t7);
	let t9 = live & t8;
	{
		res = bsl_r(t9, t6, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t10, 256);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = cne_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 256);
			let t24: R<2>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = i781c451ddbdf025e(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t31, 256);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t33, 256);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t35, 256);
			let t37: R<2>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = words4(t34);
				let t40 = words2(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				t37 = i3440cf059c1b5924(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<2> = lo(t37);
			let t45 = t32 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t21);
			let t47: R<2>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = words2(x5);
				let t50 = words2(t24);
				let t51 = words2(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i683b2cbf1e3ae082(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i60fd7db60c238969(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t55, 256);
			let t57: R<2>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let t60 = words2(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t64 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = ic60f8ba94bde5405(l, lid0, t21, t56, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65 = ceq_r(x7, t7);
			let t66 = t21 & t65;
			if any(&t66) {
				let t67 = cne_r(x8, t7);
				let mut t68 = Z2;
				let t69 = t66 & t67;
				let t70 = t66 & !t67;
				if any(&t69) {
					let t71 = iaf752cd4d604e316(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = bsl_r(t69, t71, t68);
				}
				{
					t68 = bsl_r(t70, t6, t68);
				}
				res = bsl_r(t66, t68, res);
				live = live & !t66;
			}
			let t72 = t21 & live;
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t73, 256);
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words4(t74);
					let t78 = words2(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = regs2(t79);
				} else {
					t75 = i781c451ddbdf025e(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = ceq_r(t75, t82);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t83, 256);
				let t85: R<2>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = words4(t84);
					let t88 = words2(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = regs2(t89);
				} else {
					t85 = iac98e9ce7091c25a(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92 = ceq_r(x10, t7);
				let t93 = x9 & t92;
				let t94 = t72 & t93;
				{
					res = bsl_r(t94, t6, res);
					live = live & !t94;
				}
				let t95 = t72 & live;
				if any(&t95) {
					let mut t96 = Z2;
					let t97 = t95 & x9;
					let t98 = t95 & !x9;
					if any(&t97) {
						let t99: R<2>;
						let t100 = bits(&t97);
						if t100.count_ones() <= 2 {
							let t101 = words2(x10);
							let mut t102 = [0u32; 8];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t101[j]);
								t102[j] = vgetq_lane_u32::<0>(t104[0]);
							}
							t99 = regs2(t102);
						} else {
							t99 = i2c8c435b98d56294(l, lid0, t97, x0b, x0i, x10);
						}
						t96 = bsl_r(t97, t99, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t105 = ix_on(t95, t0);
					let t106 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t105, 256);
					let t107: R<2>;
					let t108 = bits(&t95);
					if t108.count_ones() <= 2 {
						let t109 = words4(t106);
						let t110 = words2(x5);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t114 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t113, t110[j]);
							t111[j] = t114;
						}
						t107 = regs2(t111);
					} else {
						t107 = ic60f8ba94bde5405(l, lid0, t95, t106, x0b.wrapping_add(208u64 as usize), x0i, x5);
					}
					x12 = t107;
					let t115 = ix_on(t95, t0);
					let t116 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t115, 256);
					let t117: R<2>;
					let t118 = bits(&t95);
					if t118.count_ones() <= 2 {
						let t119 = words4(t116);
						let t120 = words2(x1);
						let mut t121 = [0u32; 8];
						let mut t122 = t118;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j]);
							t121[j] = t123;
						}
						t117 = regs2(t121);
					} else {
						t117 = i781c451ddbdf025e(l, lid0, t95, t116, x1);
					}
					let t124 = splat(3u32);
					let t125 = ceq_r(t117, t124);
					let t126 = t95 & t125;
					let mut t127: R<2> = t125;
					if any(&t126) {
						let t128 = ix_on(t126, t0);
						let t129 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t128, 256);
						let t130 = ix_on(t126, t0);
						let t131 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t130, 256);
						let t132 = ix_on(t126, t0);
						let t133 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t132, 256);
						let t134: R<2>;
						let t135 = bits(&t126);
						if t135.count_ones() <= 2 {
							let t136 = words4(t131);
							let t137 = words2(t133);
							let mut t138 = [0u32; 8];
							let mut t139 = t135;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
								t138[j] = t140;
							}
							t134 = regs2(t138);
						} else {
							t134 = i3440cf059c1b5924(l, lid0, t126, t131, t133, t19);
						}
						let t141: R<2> = lo(t134);
						let t142 = t129 + cat_w(t141, Z2);
						let t143 = lda_u32(t142, t126);
						let t144 = splat(0i32 as u32);
						let t145: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t143[r]), vreinterpretq_s32_u32(t144[r]))));
						t127 = bsl_r(t126, t145, t127);
					}
					x13 = t127;
					let t146 = icc47befa2b9f8aaf(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = i19f7e5894b078bf6(l, lid0, t95, t146.as_ptr() as *const u8, 0u32);
					let mut t147 = t95;
					loop {
						let t148 = cne_r(x15, t7);
						t147 = t147 & t148;
						if !any(&t147) { break; }
						let mut t149 = Z2;
						let t150 = t147 & x9;
						let mut t151: R<2> = x9;
						if any(&t150) {
							let t152 = cge_r(x15, x11);
							let t153 = t150 & !t152;
							let mut t154: R<2> = t152;
							if any(&t153) {
								let t155 = ie1225b3ff7435cca(l, lid0, t153, x0b, x0i, x10, x15);
								let t156 = !t155;
								t154 = bsl_r(t153, t156, t154);
							}
							t151 = bsl_r(t150, t154, t151);
						}
						let t157 = t147 & t151;
						if any(&t157) {
							t149 = t149 | t157;
						}
						let t158: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t147[r], live[r]), t149[r])));
						if any(&t158) {
							let t159 = id33e022a001d7be1(l, lid0, t158, x0b, x0i, x1, x5, x7, x15);
							let t160 = !t159;
							let t161 = t158 & t160;
							if any(&t161) {
								t149 = t149 | t161;
							}
							let t162: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t158[r], live[r]), t149[r])));
							if any(&t162) {
								let t163 = cne_r(x12, t7);
								let t164 = t162 & t163;
								let mut t165: R<2> = t163;
								if any(&t164) {
									let t166 = ix_on(t164, t0);
									let t167 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t166, 256);
									let t168 = i8b988316f66b19f6(l, lid0, t164, x0b, x0i, t167, x0b.wrapping_add(208u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t169 = !t168;
									t165 = bsl_r(t164, t169, t165);
								}
								let t170 = t162 & t165;
								if any(&t170) {
									t149 = t149 | t170;
								}
								let t171: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t162[r], live[r]), t149[r])));
								if any(&t171) {
									let t172: R<2>;
									let t173 = bits(&t171);
									if t173.count_ones() <= 2 {
										let t174 = words2(x1);
										let t175 = words2(x15);
										let t176 = words4(x3);
										let t177 = words2(x4);
										let t178 = words2(x6);
										let mut t179 = [0u32; 8];
										let mut t180 = t173;
										while t180 != 0 {
											let j = t180.trailing_zeros() as usize;
											t180 &= t180 - 1;
											let t181 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t174[j], t175[j], 1i32, ((t176[8 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8, t177[j], t178[j]);
											t179[j] = t181;
										}
										t172 = regs2(t179);
									} else {
										let t182 = splat(1i32 as u32);
										t172 = i245dd7727f7d567e(l, lid0, t171, x0b, x0i, x1, x15, t182, x3, x4, x6);
									}
									x6 = bsl_r(t171, t172, x6);
									if x2 {
										res = bsl_r(t171, x6, res);
										live = live & !t171;
									}
								}
							}
						}
						let t183 = t147 & live;
						let t184 = i19f7e5894b078bf6(l, lid0, t183, t146.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t183, t184, x15);
						t147 = t147 & live;
					}
					let t185 = t95 & live;
					if any(&t185) {
						let t186 = cne_r(x12, t7);
						let mut t187 = Z2;
						let t188 = t185 & t186;
						let t189 = t185 & !t186;
						if any(&t188) {
							let t190 = iaf752cd4d604e316(l, lid0, t188, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t187 = bsl_r(t188, t190, t187);
						}
						{
							t187 = bsl_r(t189, x6, t187);
						}
						res = bsl_r(t185, t187, res);
						live = live & !t185;
					}
				}
			}
		}
		if any(&live) {
			let t191 = ix_on(live, t0);
			let t192 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t191, 256);
			let t193: R<2>;
			let t194 = bits(&live);
			if t194.count_ones() <= 2 {
				let t195 = words4(t192);
				let t196 = words2(x5);
				let mut t197 = [0u32; 8];
				let mut t198 = t194;
				while t198 != 0 {
					let j = t198.trailing_zeros() as usize;
					t198 &= t198 - 1;
					let t199: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t200 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t199, t196[j]);
					t197[j] = t200;
				}
				t193 = regs2(t197);
			} else {
				t193 = i2b2ca66abf4c9f9f(l, lid0, live, t192, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x16 = t193;
			let t201 = cne_r(x16, t7);
			let t202 = live & t201;
			if any(&t202) {
				let t203: R<2>;
				let t204 = bits(&t202);
				if t204.count_ones() <= 2 {
					let t205 = words2(x16);
					let mut t206 = [0u32; 8];
					let mut t207 = t204;
					while t207 != 0 {
						let j = t207.trailing_zeros() as usize;
						t207 &= t207 - 1;
						let t208: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t209 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t208, t205[j]);
						t206[j] = t209;
					}
					t203 = regs2(t206);
				} else {
					t203 = ia6eb24c959ec6fb3(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x17 = t203;
				let t210: R<2>;
				let t211 = bits(&t202);
				if t211.count_ones() <= 2 {
					let t212 = words2(x16);
					let mut t213 = [0u32; 8];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t216 = i88757a78aa575d89(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = regs2(t213);
				} else {
					t210 = iff6431d6b59bd218(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x18 = t210;
				let t217 = cge_r(x17, x18);
				let t218 = t202 & t217;
				{
					res = bsl_r(t218, t6, res);
					live = live & !t218;
				}
				let t219 = t202 & live;
				if any(&t219) {
					let t220: R<4>;
					let t221 = bits(&t219);
					if t221.count_ones() <= 2 {
						let t222 = words2(x16);
						let mut t223 = [0u32; 16];
						let mut t224 = t221;
						while t224 != 0 {
							let j = t224.trailing_zeros() as usize;
							t224 &= t224 - 1;
							let t225: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t226 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t225, t222[j]);
							let t227: u64 = t226 as usize as u64;
							t223[j] = t227 as u32;
							t223[8 + j] = (t227 >> 32) as u32;
						}
						t220 = regs4(t223);
					} else {
						t220 = i81cebc37b9e827ea(l, lid0, t219, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x16);
					}
					x19 = t220;
					let t228 = addrs_w(x19, t219);
					x20 = x17;
					let mut t229 = t219;
					loop {
						let t230 = clt_r(x20, x18);
						t229 = t229 & t230;
						if !any(&t229) { break; }
						let mut t231 = Z2;
						let t232 = id4d5c15fffc92359(l, lid0, t229, x0b, x0i, x1, x19, x20);
						let t233 = !t232;
						let t234 = t229 & t233;
						if any(&t234) {
							t231 = t231 | t234;
						}
						let t235: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t229[r], live[r]), t231[r])));
						if any(&t235) {
							let t236: R<2>;
							let t237 = bits(&t235);
							if t237.count_ones() <= 2 {
								let t238 = words4(x19);
								let t239 = words2(x20);
								let mut t240 = [0u32; 8];
								let mut t241 = t237;
								while t241 != 0 {
									let j = t241.trailing_zeros() as usize;
									t241 &= t241 - 1;
									let t242 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t238[8 + j] as u64) << 32 | t238[j] as u64) as usize as *const u8, t239[j]);
									t240[j] = t242 as u32;
								}
								t236 = regs2(t240);
							} else {
								t236 = i3a9a1e2bf6fa96be(l, lid0, t235, x19, x20);
							}
							let t243: R<2>;
							let t244 = bits(&t235);
							if t244.count_ones() <= 2 {
								let t245 = words2(x1);
								let t246 = words2(x20);
								let t247 = words2(t236);
								let t248 = words4(x3);
								let t249 = words2(x4);
								let t250 = words2(x6);
								let mut t251 = [0u32; 8];
								let mut t252 = t244;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t245[j], t246[j], t247[j] as i32, ((t248[8 + j] as u64) << 32 | t248[j] as u64) as usize as *const u8, t249[j], t250[j]);
									t251[j] = t253;
								}
								t243 = regs2(t251);
							} else {
								t243 = i245dd7727f7d567e(l, lid0, t235, x0b, x0i, x1, x20, t236, x3, x4, x6);
							}
							x6 = bsl_r(t235, t243, x6);
							if x2 {
								res = bsl_r(t235, x6, res);
								live = live & !t235;
							}
						}
						let t254 = t229 & live;
						let t255 = x20;
						x20 = x20 - t254;
						t229 = t229 & live;
					}
					let t256 = t219 & live;
					if any(&t256) {
						res = bsl_r(t256, x6, res);
						live = live & !t256;
					}
				}
			}
			if any(&live) {
				let t257: R<2>;
				let t258 = bits(&live);
				if t258.count_ones() <= 2 {
					let mut t259 = [0u32; 8];
					let mut t260 = t258;
					while t260 != 0 {
						let j = t260.trailing_zeros() as usize;
						t260 &= t260 - 1;
						let t261: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t262 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t261);
						t259[j] = if t262 { u32::MAX } else { 0 };
					}
					t257 = regs2(t259);
				} else {
					t257 = i5c0ae0ceb5735082(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i);
				}
				let t263 = !t257;
				let t264 = live & t263;
				{
					res = bsl_r(t264, t6, res);
					live = live & !t264;
				}
				if any(&live) {
					let t265 = ix_on(live, t0);
					let t266 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t265, 256);
					let t267: R<2>;
					let t268 = bits(&live);
					if t268.count_ones() <= 2 {
						let t269 = words4(t266);
						let t270 = words2(x5);
						let mut t271 = [0u32; 8];
						let mut t272 = t268;
						while t272 != 0 {
							let j = t272.trailing_zeros() as usize;
							t272 &= t272 - 1;
							let t273 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t269[8 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, t270[j], 2u32);
							t271[j] = t273;
						}
						t267 = regs2(t271);
					} else {
						t267 = iac98e9ce7091c25a(l, lid0, live, t266, x5, 2u32);
					}
					x21 = bsl_r(live, t267, x21);
					let t274 = ix_on(live, t0);
					let t275 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t274, 256);
					let t276: R<2>;
					let t277 = bits(&live);
					if t277.count_ones() <= 2 {
						let t278 = words4(t275);
						let t279 = words2(x5);
						let mut t280 = [0u32; 8];
						let mut t281 = t277;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 3u32);
							t280[j] = t282;
						}
						t276 = regs2(t280);
					} else {
						t276 = iac98e9ce7091c25a(l, lid0, live, t275, x5, 3u32);
					}
					x22 = t276;
					let t283: R<2>;
					let t284 = bits(&live);
					if t284.count_ones() <= 2 {
						let t285 = words2(x21);
						let mut t286 = [0u32; 8];
						let mut t287 = t284;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t285[j]);
							t286[j] = vgetq_lane_u32::<0>(t288[0]);
						}
						t283 = regs2(t286);
					} else {
						t283 = i2c8c435b98d56294(l, lid0, live, x0b, x0i, x21);
					}
					x23 = t283;
					let t289 = ix_on(live, t0);
					let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 256);
					let t291: R<2>;
					let t292 = bits(&live);
					if t292.count_ones() <= 2 {
						let t293 = words4(t290);
						let t294 = words2(x1);
						let mut t295 = [0u32; 8];
						let mut t296 = t292;
						while t296 != 0 {
							let j = t296.trailing_zeros() as usize;
							t296 &= t296 - 1;
							let t297 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t293[8 + j] as u64) << 32 | t293[j] as u64) as usize as *const u8, t294[j]);
							t295[j] = if t297 { u32::MAX } else { 0 };
						}
						t291 = regs2(t295);
					} else {
						t291 = i263e13c2604cb973(l, lid0, live, t290, x1);
					}
					let mut t298 = Z2;
					let t299 = live & t291;
					let t300 = live & !t291;
					{
						let t301 = splat((-1i32) as u32);
						t298 = bsl_r(t299, t301, t298);
					}
					{
						let t302 = splat(1i32 as u32);
						t298 = bsl_r(t300, t302, t298);
					}
					x24 = t298;
					let t303: R<2>;
					let t304 = bits(&live);
					if t304.count_ones() <= 2 {
						let mut t305 = [0u32; 8];
						let mut t306 = t304;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = idbde7206d442c25b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)));
							t305[j] = vgetq_lane_u32::<0>(t307[0]);
						}
						t303 = regs2(t305);
					} else {
						t303 = idda97b4c84ffd154(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t303, x25);
					let t308: R<2>;
					let t309 = bits(&live);
					if t309.count_ones() <= 2 {
						let t310 = words2(x24);
						let t311 = words2(x25);
						let mut t312 = [0u32; 8];
						let mut t313 = t309;
						while t313 != 0 {
							let j = t313.trailing_zeros() as usize;
							t313 &= t313 - 1;
							let t314: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t315 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t314, t310[j] as i32, t311[j] != 0);
							t312[j] = if t315 { u32::MAX } else { 0 };
						}
						t308 = regs2(t312);
					} else {
						t308 = i77bf2ce460d4341b(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, x24, x25);
					}
					x26 = t308;
					let t316: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t317: R<2>;
					let t318 = bits(&live);
					if t318.count_ones() <= 2 {
						let t319 = words2(t316);
						let t320 = words2(x25);
						let mut t321 = [0u32; 8];
						let mut t322 = t318;
						while t322 != 0 {
							let j = t322.trailing_zeros() as usize;
							t322 &= t322 - 1;
							let t323: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t324 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t323, t319[j] as i32, t320[j] != 0);
							t321[j] = if t324 { u32::MAX } else { 0 };
						}
						t317 = regs2(t321);
					} else {
						t317 = i77bf2ce460d4341b(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, t316, x25);
					}
					x27 = t317;
					let t325 = ceq_r(x22, t7);
					let t326 = live & t325;
					if any(&t326) {
						let t327 = ceq_r(x21, t7);
						let t328 = !x27;
						let t329 = t327 | t328;
						let t330 = t326 & t329;
						{
							res = bsl_r(t330, t6, res);
							live = live & !t330;
						}
						let t331 = t326 & live;
						if any(&t331) {
							let t332 = ie75c1d7bbd14542e(l, lid0, t331, x0b, x0i, x21);
							x29 = i19f7e5894b078bf6(l, lid0, t331, t332.as_ptr() as *const u8, 0u32);
							let mut t333 = t331;
							loop {
								let t334 = cne_r(x29, t7);
								t333 = t333 & t334;
								if !any(&t333) { break; }
								let mut t335 = Z2;
								let t336 = id33e022a001d7be1(l, lid0, t333, x0b, x0i, x1, x5, x21, x29);
								let t337 = !t336;
								let t338 = t333 & !t337;
								let mut t339: R<2> = t337;
								if any(&t338) {
									let t340 = i53fcc476828fdf65(l, lid0, t338, x0b, x0i, x1, x5, x29, -1i32);
									let t341 = !t340;
									t339 = bsl_r(t338, t341, t339);
								}
								let t342 = t333 & t339;
								if any(&t342) {
									t335 = t335 | t342;
								}
								let t343: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t333[r], live[r]), t335[r])));
								if any(&t343) {
									let t344: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t345: R<2>;
									let t346 = bits(&t343);
									if t346.count_ones() <= 2 {
										let t347 = words2(x1);
										let t348 = words2(x29);
										let t349 = words2(t344);
										let t350 = words4(x3);
										let t351 = words2(x4);
										let t352 = words2(x6);
										let mut t353 = [0u32; 8];
										let mut t354 = t346;
										while t354 != 0 {
											let j = t354.trailing_zeros() as usize;
											t354 &= t354 - 1;
											let t355 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t347[j], t348[j], t349[j] as i32, ((t350[8 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, t351[j], t352[j]);
											t353[j] = t355;
										}
										t345 = regs2(t353);
									} else {
										t345 = i245dd7727f7d567e(l, lid0, t343, x0b, x0i, x1, x29, t344, x3, x4, x6);
									}
									x6 = bsl_r(t343, t345, x6);
									if x2 {
										res = bsl_r(t343, x6, res);
										live = live & !t343;
									}
								}
								let t356 = t333 & live;
								let t357 = i19f7e5894b078bf6(l, lid0, t356, t332.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t356, t357, x29);
								t333 = t333 & live;
							}
							let t358 = t331 & live;
							if any(&t358) {
								res = bsl_r(t358, x6, res);
								live = live & !t358;
							}
						}
					}
					if any(&live) {
						x30 = bsl_r(live, x23, x30);
						let mut t359 = Z2;
						let t360 = live & x26;
						let t361 = live & !x26;
						if any(&t360) {
							let t362: R<2>;
							let t363 = bits(&t360);
							if t363.count_ones() <= 2 {
								let t364 = words2(x22);
								let mut t365 = [0u32; 8];
								let mut t366 = t363;
								while t366 != 0 {
									let j = t366.trailing_zeros() as usize;
									t366 &= t366 - 1;
									let t367 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t364[j]);
									t365[j] = vgetq_lane_u32::<0>(t367[0]);
								}
								t362 = regs2(t365);
							} else {
								t362 = i2c8c435b98d56294(l, lid0, t360, x0b, x0i, x22);
							}
							t359 = bsl_r(t360, t362, t359);
						}
						{
							t359 = bsl_r(t361, x23, t359);
						}
						x31 = bsl_r(live, t359, x31);
						let mut t368 = live;
						loop {
							let t369 = clt_r(x30, x31);
							t368 = t368 & t369;
							if !any(&t368) { break; }
							let mut t370 = Z2;
							let t371 = ie1225b3ff7435cca(l, lid0, t368, x0b, x0i, x22, x30);
							let t372 = !t371;
							let t373 = t368 & !t372;
							let mut t374: R<2> = t372;
							if any(&t373) {
								let t375 = id33e022a001d7be1(l, lid0, t373, x0b, x0i, x1, x5, x22, x30);
								let t376 = !t375;
								t374 = bsl_r(t373, t376, t374);
							}
							let t377 = t368 & !t374;
							let mut t378: R<2> = t374;
							if any(&t377) {
								let t379 = i53fcc476828fdf65(l, lid0, t377, x0b, x0i, x1, x5, x30, 1i32);
								let t380 = !t379;
								t378 = bsl_r(t377, t380, t378);
							}
							let t381 = t368 & t378;
							if any(&t381) {
								t370 = t370 | t381;
							}
							let t382: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t370[r])));
							if any(&t382) {
								let t383: R<2>;
								let t384 = bits(&t382);
								if t384.count_ones() <= 2 {
									let t385 = words2(x1);
									let t386 = words2(x30);
									let t387 = words2(x24);
									let t388 = words4(x3);
									let t389 = words2(x4);
									let t390 = words2(x6);
									let mut t391 = [0u32; 8];
									let mut t392 = t384;
									while t392 != 0 {
										let j = t392.trailing_zeros() as usize;
										t392 &= t392 - 1;
										let t393 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t385[j], t386[j], t387[j] as i32, ((t388[8 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], t390[j]);
										t391[j] = t393;
									}
									t383 = regs2(t391);
								} else {
									t383 = i245dd7727f7d567e(l, lid0, t382, x0b, x0i, x1, x30, x24, x3, x4, x6);
								}
								x6 = bsl_r(t382, t383, x6);
								if x2 {
									res = bsl_r(t382, x6, res);
									live = live & !t382;
								}
							}
							let t394 = t368 & live;
							let t395 = x30;
							x30 = x30 - t394;
							t368 = t368 & live;
						}
						if any(&live) {
							let t396 = ceq_r(x21, t7);
							let t397 = !x27;
							let t398 = t396 | t397;
							let t399 = live & t398;
							{
								res = bsl_r(t399, x6, res);
								live = live & !t399;
							}
							if any(&live) {
								x32 = bsl_r(live, x22, x32);
								let mut t400 = live;
								loop {
									let t401 = cne_r(x32, t7);
									let t402 = cne_r(x32, x21);
									let t403 = t401 & t402;
									t400 = t400 & t403;
									if !any(&t400) { break; }
									let t404 = i31f277cb8ee6b3ec(l, lid0, t400, x0b, x0i, x32);
									let t405 = iota(0u32);
									let t406 = ix_on(t400, t405);
									let t407 = ld_u32((t404.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t406, 80);
									x32 = bsl_r(t400, t407, x32);
								}
								let t408 = ceq_r(x32, x21);
								let t409 = live & t408;
								if any(&t409) {
									x32 = x22;
									let mut t410 = t409;
									loop {
										let t411 = cne_r(x32, x21);
										t410 = t410 & t411;
										if !any(&t410) { break; }
										let mut t412 = Z2;
										let t413 = i31f277cb8ee6b3ec(l, lid0, t410, x0b, x0i, x32);
										x34 = 0u32;
										let t414: R<2>;
										let t415 = bits(&t410);
										if t415.count_ones() <= 2 {
											let mut t416 = [0u32; 8];
											let mut t417 = t415;
											while t417 != 0 {
												let j = t417.trailing_zeros() as usize;
												t417 &= t417 - 1;
												let t418: *const u8 = ((t413.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t419 = i65a23afd6e0d9404(l, lid0, splat(u32::MAX), t418);
												t416[j] = t419;
											}
											t414 = regs2(t416);
										} else {
											t414 = id46eb43c2b8c2f19(l, lid0, t410, t413.as_ptr() as *const u8, 0u32);
										}
										x35 = t414;
										let mut t420 = t410;
										loop {
											let t421 = splat(x34);
											let t422 = clt_r(t421, x35);
											t420 = t420 & t422;
											if !any(&t420) { break; }
											let mut t423 = Z2;
											let t424 = splat(x34);
											x36 = ib49e9ef1403aabd7(l, lid0, t420, x0b, x0i, t413.as_ptr() as *const u8, 0u32, t424);
											let t425 = ceq_r(x36, t7);
											let t426 = cge_r(x36, x23);
											let t427 = t425 | t426;
											let t428 = t420 & !t427;
											let mut t429: R<2> = t427;
											if any(&t428) {
												let t430 = iota(0u32);
												let t431 = ix_on(t428, t430);
												let t432 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t431, 80);
												let t433 = ie1225b3ff7435cca(l, lid0, t428, x0b, x0i, t432, x36);
												let t434 = !t433;
												t429 = bsl_r(t428, t434, t429);
											}
											let t435 = t420 & !t429;
											let mut t436: R<2> = t429;
											if any(&t435) {
												let t437 = id33e022a001d7be1(l, lid0, t435, x0b, x0i, x1, x5, x21, x36);
												let t438 = !t437;
												t436 = bsl_r(t435, t438, t436);
											}
											let t439 = t420 & !t436;
											let mut t440: R<2> = t436;
											if any(&t439) {
												let t441 = i53fcc476828fdf65(l, lid0, t439, x0b, x0i, x1, x5, x36, -1i32);
												let t442 = !t441;
												t440 = bsl_r(t439, t442, t440);
											}
											let t443 = t420 & t440;
											if any(&t443) {
												t423 = t423 | t443;
											}
											let t444: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t420[r], live[r]), t423[r])));
											if any(&t444) {
												let t445: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t446: R<2>;
												let t447 = bits(&t444);
												if t447.count_ones() <= 2 {
													let t448 = words2(x1);
													let t449 = words2(x36);
													let t450 = words2(t445);
													let t451 = words4(x3);
													let t452 = words2(x4);
													let t453 = words2(x6);
													let mut t454 = [0u32; 8];
													let mut t455 = t447;
													while t455 != 0 {
														let j = t455.trailing_zeros() as usize;
														t455 &= t455 - 1;
														let t456 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t448[j], t449[j], t450[j] as i32, ((t451[8 + j] as u64) << 32 | t451[j] as u64) as usize as *const u8, t452[j], t453[j]);
														t454[j] = t456;
													}
													t446 = regs2(t454);
												} else {
													t446 = i245dd7727f7d567e(l, lid0, t444, x0b, x0i, x1, x36, t445, x3, x4, x6);
												}
												x6 = bsl_r(t444, t446, x6);
												if x2 {
													res = bsl_r(t444, x6, res);
													live = live & !t444;
												}
											}
											let t457 = t420 & live;
											let t458 = x34;
											x34 = x34.wrapping_add(1u32);
											t420 = t420 & live;
										}
										let t459: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t410[r], live[r]), t412[r])));
										if any(&t459) {
											let t460 = iota(0u32);
											let t461 = ix_on(t459, t460);
											let t462 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t461, 80);
											x32 = bsl_r(t459, t462, x32);
										}
										let t463 = t410 & live;
										t410 = t410 & live;
									}
									let t464 = t409 & live;
									if any(&t464) {
										res = bsl_r(t464, x6, res);
										live = live & !t464;
									}
								}
								if any(&live) {
									x37 = 0u32;
									let mut t465 = live;
									loop {
										let t466 = splat(x37);
										let t467 = clt_r(t466, x23);
										t465 = t465 & t467;
										if !any(&t465) { break; }
										let mut t468 = Z2;
										let t469 = splat(x37);
										let t470 = ie1225b3ff7435cca(l, lid0, t465, x0b, x0i, x21, t469);
										let t471 = !t470;
										let t472 = t465 & !t471;
										let mut t473: R<2> = t471;
										if any(&t472) {
											let t474 = splat(x37);
											let t475 = ie1225b3ff7435cca(l, lid0, t472, x0b, x0i, x22, t474);
											t473 = bsl_r(t472, t475, t473);
										}
										let t476 = t465 & !t473;
										let mut t477: R<2> = t473;
										if any(&t476) {
											let t478 = splat(x37);
											let t479 = id33e022a001d7be1(l, lid0, t476, x0b, x0i, x1, x5, x21, t478);
											let t480 = !t479;
											t477 = bsl_r(t476, t480, t477);
										}
										let t481 = t465 & !t477;
										let mut t482: R<2> = t477;
										if any(&t481) {
											let t483 = splat(x37);
											let t484 = i53fcc476828fdf65(l, lid0, t481, x0b, x0i, x1, x5, t483, -1i32);
											let t485 = !t484;
											t482 = bsl_r(t481, t485, t482);
										}
										let t486 = t465 & t482;
										if any(&t486) {
											t468 = t468 | t486;
										}
										let t487: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t465[r], live[r]), t468[r])));
										if any(&t487) {
											let t488: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t489: R<2>;
											let t490 = bits(&t487);
											if t490.count_ones() <= 2 {
												let t491 = words2(x1);
												let t492 = words2(t488);
												let t493 = words4(x3);
												let t494 = words2(x4);
												let t495 = words2(x6);
												let mut t496 = [0u32; 8];
												let mut t497 = t490;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t491[j], x37, t492[j] as i32, ((t493[8 + j] as u64) << 32 | t493[j] as u64) as usize as *const u8, t494[j], t495[j]);
													t496[j] = t498;
												}
												t489 = regs2(t496);
											} else {
												let t499 = splat(x37);
												t489 = i245dd7727f7d567e(l, lid0, t487, x0b, x0i, x1, t499, t488, x3, x4, x6);
											}
											x6 = bsl_r(t487, t489, x6);
											if x2 {
												res = bsl_r(t487, x6, res);
												live = live & !t487;
											}
										}
										let t500 = t465 & live;
										let t501 = x37;
										x37 = x37.wrapping_add(1u32);
										t465 = t465 & live;
									}
									if any(&live) {
										res = bsl_r(live, x6, res);
										live = live & !live;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `n_out`.
#[inline]
pub(super) unsafe fn i09079509f58307b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f17_field`.
pub(super) unsafe fn i093945812fe99b45(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(x3);
	let t3 = t2 * t1;
	let t4 = splat(4u32);
	res = t4 + t3;
	return res;
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i094b80098ecd5406(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i2df0dfb5482fd82d(l, lid0, live, x0, x1, x2, x3);
	res = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t0), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())).0;
	return res;
}


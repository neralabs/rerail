//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_map_holds`.
pub(super) unsafe fn ic8ce4ea5898bbc61(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: *const u8, x3: R<2>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(8u32);
		let t9 = t8 * x7;
		let t10 = t9 + t5;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = splat(448u32);
		let t14 = t13 + t12;
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<2>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23 = t8 * x7;
		let t24 = t23 + t2;
		let t25 = t11 * t24;
		let t26 = t13 + t25;
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30 = clt_r(t29, x6);
			t28 = t28 & t30;
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = i2ba5fd86a8cd499b(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37 = t28 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t28 & live;
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = t28 & live;
		}
		let t41 = t7 & live;
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t41, t42, res);
			live = live & !t41;
		}
	}
	if any(&live) {
		let t43: R<4>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(x3);
			let mut t46 = [0u32; 16];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), x0, x2, t45[j]);
				let t49: u64 = t48 as usize as u64;
				t46[j] = t49 as u32;
				t46[8 + j] = (t49 >> 32) as u32;
			}
			t43 = regs4(t46);
		} else {
			t43 = i74c98d6871be6a1d(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t50 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t51 = live;
		loop {
			let t52 = splat(x13);
			let t53 = clt_r(t52, x6);
			t51 = t51 & t53;
			if !any(&t51) { break; }
			let t54: R<4>;
			let t55 = bits(&t51);
			if t55.count_ones() <= 2 {
				let t56 = words4(x12);
				let t57 = words2(x7);
				let mut t58 = [0u32; 16];
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], x13);
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t54 = regs4(t58);
			} else {
				let t62 = splat(x13);
				t54 = i1c5ec8f209decd30(l, lid0, t51, x12, x7, t62);
			}
			let t63 = iota(x5i);
			let t64 = ix_on(t51, t63);
			let t65 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t64, 128);
			let t66 = ne64(t54, t65);
			let t67 = t51 & t66;
			{
				let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t67, t68, res);
				live = live & !t67;
			}
			let t69 = t51 & live;
			let t70 = x13;
			x13 = x13.wrapping_add(1u32);
			t51 = t51 & live;
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t71, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_tape_u32`.
#[inline]
pub(super) unsafe fn ic9055e7edbf5b0da(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `ch_lower`.
pub(super) unsafe fn ic93258ad73578a0a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(180usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x47: u32 = 0;
	let mut x56: u32 = 0;
	let mut x67: u32 = 0;
	let mut x75: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x78, mut x79, mut x80, mut x81] = [Z2; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x49, mut x63, mut x69, mut x77] = [Z4; 18];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i586e0d738006e86b(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat(a0);
		let t6 = iota(x2);
		let t7 = Z2;
		x5 = i2b13f9cbe198b186(l, lid0, live, x0, t5, t6, t7);
		let t8 = splat(1u32);
		x6 = i2b13f9cbe198b186(l, lid0, live, x0, t5, t6, t8);
		let t9 = splat(2u32);
		x7 = i2b13f9cbe198b186(l, lid0, live, x0, t5, t6, t9);
		x8 = i05de3240e6308578(l, lid0, live, x0, x1, x5, x6);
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
		x9 = t10;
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
		x10 = t17;
		x11 = t1;
		x12 = t1;
		x13 = t7;
		x14 = t7;
		x15 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x16 = t24;
		x17 = t24;
		let t25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i852db89ae6091f3d(l, lid0, live, x0, x5, x6, t25, t24, t24);
		let mut t26 = live;
		loop {
			let t27 = cne_r(x18, t1);
			t26 = t26 & t27;
			if !any(&t26) { break; }
			x16 = i547d633c175c2729(l, lid0, t26, x0, x18);
			x17 = i4fa3e96c831c2ff7(l, lid0, t26, x0, x18);
			x15 = 0i32 != 0;
			let t28 = splat(a1);
			let t29 = splat(4u32);
			let t30 = i2b13f9cbe198b186(l, lid0, t26, x0, t28, x18, t29);
			let t31 = ne64(t30, x9);
			let t32 = t26 & t31;
			{
				let t33 = x14;
				x14 = x14 - t32;
				let t34 = splat(x3);
				let t35 = ceq_r(x14, t34);
				let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t35[r])));
				let t37 = t32 & t36;
				{
					x11 = bsl_r(t37, x18, x11);
					x12 = bsl_r(t37, x13, x12);
				}
			}
			let t38 = x13;
			x13 = x13 - t26;
			let t39 = t26 & live;
			let t40 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i852db89ae6091f3d(l, lid0, t39, x0, x5, x6, t40, x16, x17);
		}
		let t41 = !x8;
		let t42 = x14 + t8;
		let t43 = splat(x3);
		let t44 = ceq_r(t43, t42);
		x19 = t41 & t44;
		let t45 = splat64(((-1i32) as i64) as u64);
		let t46 = splat64(((-1i32) as i64) as u64);
		x20 = i17fce72910a26959(l, lid0, live, x0, x5, x6, t45, t46);
		let t47: R<2> = lo(x5);
		let t48 = x4 + t7;
		let t49 = words2(t48);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t49[j] as usize * 1));
		let t50: R<2> = lo(x6);
		let t51 = splat(4u32);
		let t52 = x4 + t51;
		let t53 = words2(t52);
		stj_u32(live, t50, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54: R<2> = lo(x7);
		let t55 = splat(8u32);
		let t56 = x4 + t55;
		let t57 = words2(t56);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t57[j] as usize * 1));
		let t58 = i24bf0c13cc24c0a1(l, lid0, live, x0, x5);
		let t59 = splat(12u32);
		let t60 = x4 + t59;
		let t61 = words2(t60);
		stj_u32(live, t58, |j| (x1 as *mut u8).add(t61[j] as usize * 1));
		let t62 = splat(16u32);
		let t63 = x4 + t62;
		let t64 = words2(t63);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t64[j] as usize * 1));
		let mut t65 = Z2;
		let t66 = live & x8;
		let t67 = live & !x8;
		{
			t65 = bsl_r(t66, t7, t65);
		}
		{
			let mut t68 = Z2;
			let t69 = t67 & x19;
			let t70 = t67 & !x19;
			{
				t68 = bsl_r(t69, t9, t68);
			}
			{
				t68 = bsl_r(t70, t8, t68);
			}
			t65 = bsl_r(t67, t68, t65);
		}
		let t71 = splat(20u32);
		let t72 = x4 + t71;
		let t73 = words2(t72);
		stj_u32(live, t65, |j| (x1 as *mut u8).add(t73[j] as usize * 1));
		let mut t74 = Z2;
		let t75 = live & x19;
		let t76 = live & !x19;
		{
			t74 = bsl_r(t75, t8, t74);
		}
		{
			t74 = bsl_r(t76, t7, t74);
		}
		let t77 = x13 + t74;
		let t78 = splat(24u32);
		let t79 = x4 + t78;
		let t80 = words2(t79);
		stj_u32(live, t77, |j| (x1 as *mut u8).add(t80[j] as usize * 1));
		let t81 = splat(28u32);
		let t82 = x4 + t81;
		let t83 = words2(t82);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
		let t84 = splat(32u32);
		let t85 = x4 + t84;
		let t86 = words2(t85);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(36u32);
		let t88 = x4 + t87;
		let t89 = words2(t88);
		stj_u32(live, t6, |j| (x1 as *mut u8).add(t89[j] as usize * 1));
		let t90 = splat(40u32);
		let t91 = x4 + t90;
		let t92 = splat(x3);
		let t93 = words2(t91);
		stj_u32(live, t92, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
		let t94 = splat(44u32);
		let t95 = x4 + t94;
		let t96 = words2(t95);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
		x21 = t59;
		x22 = t7;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t24;
		x26 = t24;
		let t97 = live & x19;
		if any(&t97) {
			let t98 = t51 * x21;
			let t99 = x4 + t98;
			let t100 = splat(7u32);
			let t101 = words2(t99);
			stj_u32(t97, t100, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102: R<2> = lo(x7);
			let t103 = x21 + t8;
			let t104 = t51 * t103;
			let t105 = x4 + t104;
			let t106 = words2(t105);
			stj_u32(t97, t102, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
			let t107 = x21 + t9;
			let t108 = t51 * t107;
			let t109 = x4 + t108;
			let t110 = words2(t109);
			stj_u32(t97, x20, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
			let t111 = splat(3u32);
			let t112 = x21 + t111;
			let t113 = t51 * t112;
			let t114 = x4 + t113;
			let t115 = splat(511u32);
			let t116 = words2(t114);
			stj_u32(t97, t115, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117 = x21 + t51;
			let t118 = t51 * t117;
			let t119 = x4 + t118;
			let t120 = words2(t119);
			stj_u32(t97, t1, |j| (x1 as *mut u8).add(t120[j] as usize * 1));
			let t121 = splat(5u32);
			let t122 = x21 + t121;
			let t123 = t51 * t122;
			let t124 = x4 + t123;
			let t125 = words2(t124);
			stj_u32(t97, t1, |j| (x1 as *mut u8).add(t125[j] as usize * 1));
			let t126 = splat(6u32);
			let t127 = x21 + t126;
			let t128 = t51 * t127;
			let t129 = x4 + t128;
			let t130 = words2(t129);
			stj_u32(t97, t7, |j| (x1 as *mut u8).add(t130[j] as usize * 1));
			x27 = t7;
			x28 = 0u32;
			let mut t131 = t97;
			loop {
				let t132 = splat(x28);
				let t133 = clt_r(t132, x20);
				t131 = t131 & t133;
				if !any(&t131) { break; }
				let t134 = splat64(((-1i32) as i64) as u64);
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat(x28);
				x29 = id6c63cf8910aca81(l, lid0, t131, x0, x5, x6, t134, t135, t136);
				let t137 = ceq_r(x29, t1);
				let t138 = t131 & t137;
				{
					res = bsl_r(t138, t55, res);
					live = live & !t138;
				}
				let t139 = t131 & live;
				if any(&t139) {
					let t140 = cat_w(lo(x29), Z2);
					x31 = if01b32cc1c505ec7(l, lid0, t139, x0, x5, t140, &mut x30);
					x32 = t7;
					let t141 = x21 + t55;
					let t142 = splat(4u32.wrapping_mul(x28));
					x33 = t141 + t142;
					let t143 = t51 * x33;
					let t144 = x4 + t143;
					let t145 = words2(t144);
					stj_u32(t139, t7, |j| (x1 as *mut u8).add(t145[j] as usize * 1));
					let t146 = ceq_r(x31, t8);
					let t147 = t139 & t146;
					if any(&t147) {
						let t148: R<2>;
						let t149 = bits(&t147);
						if t149.count_ones() <= 2 {
							let t150 = words2(x4);
							let t151 = words2(x33);
							let t152 = words4(x30);
							let mut t153 = [0u32; 8];
							let mut t154 = t149;
							while t154 != 0 {
								let j = t154.trailing_zeros() as usize;
								t154 &= t154 - 1;
								let t155 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t150[j], t151[j], ((t152[8 + j] as u64) << 32 | t152[j] as u64) as i64);
								t153[j] = t155;
							}
							t148 = regs2(t153);
						} else {
							t148 = i54bcb1da4862f156(l, lid0, t147, x1, x4, x33, x30);
						}
						x34 = t148;
						let t156 = cne_r(x34, t1);
						let t157 = t147 & t156;
						if any(&t157) {
							x31 = bsl_r(t157, t111, x31);
							let t158 = x34 + t8;
							let t159 = t51 * t158;
							let t160 = x4 + t159;
							let t161 = ix_on(t157, t160);
							let t162 = ld_u32(x1 as *const u8, t161, 1);
							x32 = bsl_r(t157, t162, x32);
						}
						let t163 = t147 & !t156;
						{
							let t164: R<2>;
							let t165 = bits(&t163);
							if t165.count_ones() <= 2 {
								let mut t166 = [0u32; 8];
								let mut t167 = t165;
								while t167 != 0 {
									let j = t167.trailing_zeros() as usize;
									t167 &= t167 - 1;
									let t168 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t166[j] = t168;
								}
								t164 = regs2(t166);
							} else {
								let t169 = i1810c14a5cd977f1(l, lid0, t163, 0u32, 254u32, x28);
								t164 = splat(t169);
							}
							x32 = bsl_r(t163, t164, x32);
						}
					}
					let t170 = t139 & !t146;
					if any(&t170) {
						let t171 = ceq_r(x31, t126);
						let t172 = t170 & t171;
						{
							res = bsl_r(t172, t126, res);
							live = live & !t172;
						}
						let t173 = t170 & !t171;
						if any(&t173) {
							let t174 = ceq_r(x31, t7);
							let t175 = t173 & t174;
							{
								res = bsl_r(t175, t55, res);
								live = live & !t175;
							}
						}
					}
					let t176 = t139 & live;
					if any(&t176) {
						let t177 = ceq_r(x31, t51);
						let t178 = ceq_r(x31, t121);
						let t179 = t177 | t178;
						let t180 = t176 & t179;
						{
							let t181 = splat(1u32.wrapping_shl(x28 as u32));
							let t182 = x27 | t181;
							x27 = bsl_r(t180, t182, x27);
						}
						let t183 = t51 * x33;
						let t184 = x4 + t183;
						let t185 = words2(t184);
						stj_u32(t176, x31, |j| (x1 as *mut u8).add(t185[j] as usize * 1));
						let t186 = x33 + t8;
						let t187 = t51 * t186;
						let t188 = x4 + t187;
						let t189 = words2(t188);
						stj_u32(t176, x32, |j| (x1 as *mut u8).add(t189[j] as usize * 1));
						let t190: R<2> = lo(x30);
						let t191 = x33 + t9;
						let t192 = t51 * t191;
						let t193 = x4 + t192;
						let t194 = words2(t193);
						stj_u32(t176, t190, |j| (x1 as *mut u8).add(t194[j] as usize * 1));
						let t195 = shr64(x30, 32u64 as u32);
						let t196: R<2> = lo(t195);
						let t197 = x33 + t111;
						let t198 = t51 * t197;
						let t199 = x4 + t198;
						let t200 = words2(t199);
						stj_u32(t176, t196, |j| (x1 as *mut u8).add(t200[j] as usize * 1));
					}
				}
				let t201 = t131 & live;
				let t202 = x28;
				x28 = x28.wrapping_add(1u32);
				t131 = t131 & live;
			}
			let t203 = t97 & live;
			if any(&t203) {
				let t204 = x21 + t100;
				let t205 = t51 * t204;
				let t206 = x4 + t205;
				let t207 = words2(t206);
				stj_u32(t203, x27, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
				let t208 = t51 * x20;
				let t209 = t55 + t208;
				let t210 = x21 + t209;
				x21 = bsl_r(t203, t210, x21);
				x22 = bsl_r(t203, t8, x22);
				let t211 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = bsl_r(t203, t211, x24);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t212 = live;
			loop {
				let t213 = splat(x35);
				let t214 = clt_r(t213, x13);
				t212 = t212 & t214;
				if !any(&t212) { break; }
				let t215 = cne_r(x11, t1);
				let t216: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t215[r])));
				let t217 = t212 & t216;
				{
					x36 = bsl_r(t217, x11, x36);
				}
				let t218 = t212 & !t216;
				if any(&t218) {
					let t219 = i852db89ae6091f3d(l, lid0, t218, x0, x5, x6, x23, x25, x26);
					x36 = bsl_r(t218, t219, x36);
					let t220 = ceq_r(x36, x11);
					let t221 = t218 & t220;
					if any(&t221) {
						let t222 = i547d633c175c2729(l, lid0, t221, x0, x36);
						x25 = bsl_w(t221, t222, x25);
						let t223 = i4fa3e96c831c2ff7(l, lid0, t221, x0, x36);
						x26 = bsl_w(t221, t223, x26);
						let t224 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = bsl_r(t221, t224, x23);
						let t225 = i852db89ae6091f3d(l, lid0, t221, x0, x5, x6, x23, x25, x26);
						x36 = bsl_r(t221, t225, x36);
					}
					let t226 = i547d633c175c2729(l, lid0, t218, x0, x36);
					x25 = bsl_w(t218, t226, x25);
					let t227 = i4fa3e96c831c2ff7(l, lid0, t218, x0, x36);
					x26 = bsl_w(t218, t227, x26);
					let t228 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = bsl_r(t218, t228, x23);
				}
				x37 = i547d633c175c2729(l, lid0, t212, x0, x36);
				x38 = i4fa3e96c831c2ff7(l, lid0, t212, x0, x36);
				let t229 = splat(a1);
				x39 = i2b13f9cbe198b186(l, lid0, t212, x0, t229, x36, t51);
				let t230 = splat(5u32);
				x40 = i2b13f9cbe198b186(l, lid0, t212, x0, t229, x36, t230);
				x41 = i17fce72910a26959(l, lid0, t212, x0, x5, x6, x37, x38);
				let t231 = cne_r(x11, t1);
				x42 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t231[r])));
				let t232 = ceq_r(x11, t1);
				let t233 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t234 = t232 | t233;
				let mut t235 = Z2;
				let t236 = t212 & t234;
				let t237 = t212 & !t234;
				{
					let t238 = splat(x35);
					t235 = bsl_r(t236, t238, t235);
				}
				{
					let t239 = splat(x35);
					let t240 = cgt_r(t239, x12);
					let mut t241 = Z2;
					let t242 = t237 & t240;
					let t243 = t237 & !t240;
					{
						t241 = bsl_r(t242, t8, t241);
					}
					{
						t241 = bsl_r(t243, t7, t241);
					}
					let t244 = splat(x35.wrapping_sub(1u32));
					let t245 = t244 + t241;
					t235 = bsl_r(t237, t245, t235);
				}
				x43 = t235;
				let t246 = ceq_r(x11, t1);
				let t247 = eq64(x39, x9);
				let t248 = t246 | t247;
				let mut t249 = Z2;
				let t250 = t212 & t248;
				let t251 = t212 & !t248;
				{
					t249 = bsl_r(t250, t7, t249);
				}
				{
					let mut t252 = Z2;
					let t253 = t251 & x42;
					let t254 = t251 & !x42;
					{
						t252 = bsl_r(t253, t9, t252);
					}
					{
						let t255 = clt_r(x43, x12);
						let mut t256 = Z2;
						let t257 = t254 & t255;
						let t258 = t254 & !t255;
						{
							t256 = bsl_r(t257, t51, t256);
						}
						{
							let t259 = splat(3u32);
							t256 = bsl_r(t258, t259, t256);
						}
						t252 = bsl_r(t254, t256, t252);
					}
					t249 = bsl_r(t251, t252, t249);
				}
				x44 = t249;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t260 = t212;
				loop {
					let t261 = splat(x47);
					let t262 = clt_r(t261, x41);
					t260 = t260 & t262;
					if !any(&t260) { break; }
					let t263 = splat(x47);
					x48 = id6c63cf8910aca81(l, lid0, t260, x0, x5, x6, x37, x38, t263);
					let t264 = ceq_r(x48, t1);
					let t265 = t260 & t264;
					{
						res = bsl_r(t265, t55, res);
						live = live & !t265;
					}
					let t266 = t260 & live;
					if any(&t266) {
						let t267 = cat_w(lo(x48), Z2);
						x50 = if01b32cc1c505ec7(l, lid0, t266, x0, x5, t267, &mut x49);
						let t268 = ceq_r(x50, t7);
						let t269 = t266 & t268;
						{
							res = bsl_r(t269, t55, res);
							live = live & !t269;
						}
						let t270 = t266 & live;
						if any(&t270) {
							let t271 = ceq_r(x50, t8);
							let t272 = t270 & t271;
							let mut t273: R<2> = t271;
							if any(&t272) {
								let t274: R<2>;
								let t275 = bits(&t272);
								if t275.count_ones() <= 2 {
									let t276 = words2(x4);
									let t277 = words2(x21);
									let t278 = words4(x49);
									let mut t279 = [0u32; 8];
									let mut t280 = t275;
									while t280 != 0 {
										let j = t280.trailing_zeros() as usize;
										t280 &= t280 - 1;
										let t281 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t276[j], t277[j], ((t278[8 + j] as u64) << 32 | t278[j] as u64) as i64);
										t279[j] = t281;
									}
									t274 = regs2(t279);
								} else {
									t274 = i54bcb1da4862f156(l, lid0, t272, x1, x4, x21, x49);
								}
								let t282 = ceq_r(t274, t1);
								t273 = bsl_r(t272, t282, t273);
							}
							let t283 = t270 & t273;
							{
								let t284 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = bsl_r(t283, t284, x45);
							}
							let t285 = splat(6u32);
							let t286 = ceq_r(x50, t285);
							let t287 = t270 & t286;
							{
								let t288 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = bsl_r(t287, t288, x46);
							}
						}
					}
					let t289 = t260 & live;
					let t290 = x47;
					x47 = x47.wrapping_add(1u32);
					t260 = t260 & live;
				}
				let t291 = t212 & live;
				if any(&t291) {
					let t292 = eq64(x39, x9);
					let mut t293 = Z2;
					let t294 = t291 & t292;
					let t295 = t291 & !t292;
					{
						t293 = bsl_r(t294, t1, t293);
					}
					if any(&t295) {
						let t296: R<2>;
						let t297 = bits(&t295);
						if t297.count_ones() <= 2 {
							let t298 = words4(x40);
							let t299 = words2(x41);
							let mut t300 = [0u32; 8];
							let mut t301 = t297;
							while t301 != 0 {
								let j = t301.trailing_zeros() as usize;
								t301 &= t301 - 1;
								let t302 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t298[8 + j] as u64) << 32 | t298[j] as u64) as i64, t299[j]);
								t300[j] = t302;
							}
							t296 = regs2(t300);
						} else {
							t296 = ia7d0f0f6849ad5f8(l, lid0, t295, x1, x40, x41);
						}
						t293 = bsl_r(t295, t296, t293);
					}
					x51 = t293;
					x54 = t7;
					let t303 = eq64(x39, x9);
					let t304 = t291 & t303;
					if any(&t304) {
						x55 = t1;
						x56 = 0u32;
						let mut t305 = t304;
						loop {
							let t306 = ceq_r(x55, t1);
							let t307: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t306[r])));
							t305 = t305 & t307;
							if !any(&t305) { break; }
							let t308: R<4>;
							let t309 = bits(&t305);
							if t309.count_ones() <= 2 {
								let mut t310 = [0u32; 16];
								let mut t311 = t309;
								while t311 != 0 {
									let j = t311.trailing_zeros() as usize;
									t311 &= t311 - 1;
									let t312 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t313: u64 = t312 as u64;
									t310[j] = t313 as u32;
									t310[8 + j] = (t313 >> 32) as u32;
								}
								t308 = regs4(t310);
							} else {
								let t314 = i2d811dd0d40d6ed8(l, lid0, t305, x1, 7u32.wrapping_add(x56));
								t308 = splat64(t314 as u64);
							}
							let t315 = ne64(t308, splat64(0i64 as u64));
							let t316 = t305 & t315;
							let mut t317: R<2> = t315;
							if any(&t316) {
								let t318: R<4>;
								let t319 = bits(&t316);
								if t319.count_ones() <= 2 {
									let mut t320 = [0u32; 16];
									let mut t321 = t319;
									while t321 != 0 {
										let j = t321.trailing_zeros() as usize;
										t321 &= t321 - 1;
										let t322 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t323: u64 = t322 as u64;
										t320[j] = t323 as u32;
										t320[8 + j] = (t323 >> 32) as u32;
									}
									t318 = regs4(t320);
								} else {
									let t324 = i2d811dd0d40d6ed8(l, lid0, t316, x1, 7u32.wrapping_add(x56));
									t318 = splat64(t324 as u64);
								}
								let t325 = eq64(t318, x40);
								t317 = bsl_r(t316, t325, t317);
							}
							let t326 = t305 & t317;
							{
								let t327 = splat(x56);
								x55 = bsl_r(t326, t327, x55);
							}
							let t328 = t305 & live;
							let t329 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t330 = ceq_r(x55, t1);
						let t331 = t304 & t330;
						{
							let t332 = splat(7u32);
							res = bsl_r(t331, t332, res);
							live = live & !t331;
						}
						let t333 = t304 & live;
						if any(&t333) {
							let t334 = x45 | x46;
							let t335 = t333 & t334;
							{
								res = bsl_r(t335, t230, res);
								live = live & !t335;
							}
							let t336 = t333 & live;
							if any(&t336) {
								x52 = bsl_r(t336, t230, x52);
								x53 = bsl_r(t336, x55, x53);
							}
						}
					}
					let t337 = t291 & !t303;
					if any(&t337) {
						let t338 = eq64(x39, x10);
						let t339 = t337 & t338;
						if any(&t339) {
							let t340 = !x42;
							let t341 = t340 & x45;
							let t342 = t339 & t341;
							{
								res = bsl_r(t342, t51, res);
								live = live & !t342;
							}
							let t343 = t339 & live;
							if any(&t343) {
								let mut t344 = Z2;
								let t345 = t343 & x42;
								let t346 = t343 & !x42;
								{
									t344 = bsl_r(t345, t8, t344);
								}
								{
									t344 = bsl_r(t346, t51, t344);
								}
								x52 = bsl_r(t343, t344, x52);
								let t347 = ceq_r(x51, t1);
								let mut t348 = Z2;
								let t349 = t343 & t347;
								let t350 = t343 & !t347;
								{
									let t351 = splat(255u32);
									t348 = bsl_r(t349, t351, t348);
								}
								{
									t348 = bsl_r(t350, x51, t348);
								}
								x53 = bsl_r(t343, t348, x53);
								x54 = bsl_r(t343, t8, x54);
							}
						}
						let t352 = t337 & !t338;
						if any(&t352) {
							let t353 = !x8;
							let t354 = x46 & t353;
							let t355 = !x19;
							let t356 = t354 & t355;
							let t357 = x45 | t356;
							let t358 = t352 & !t357;
							let mut t359: R<2> = t357;
							if any(&t358) {
								let t360 = !x8;
								let t361 = t358 & t360;
								let mut t362: R<2> = t360;
								if any(&t361) {
									let t363 = eq64(x40, x7);
									let t364 = t361 & !t363;
									let mut t365: R<2> = t363;
									if any(&t364) {
										let t366 = i29364e401824c70f(l, lid0, t364, x0, x40);
										t365 = bsl_r(t364, t366, t365);
									}
									t362 = bsl_r(t361, t365, t362);
								}
								t359 = bsl_r(t358, t362, t359);
							}
							x57 = t359;
							let t367 = x57 & x24;
							let t368 = x42 | t367;
							let mut t369 = Z2;
							let t370 = t352 & t368;
							let t371 = t352 & !t368;
							{
								t369 = bsl_r(t370, t8, t369);
							}
							{
								let mut t372 = Z2;
								let t373 = t371 & x57;
								let t374 = t371 & !x57;
								{
									t372 = bsl_r(t373, t9, t372);
								}
								{
									let t375 = splat(3u32);
									t372 = bsl_r(t374, t375, t372);
								}
								t369 = bsl_r(t371, t372, t369);
							}
							x52 = bsl_r(t352, t369, x52);
							let t376 = ceq_r(x51, t1);
							let mut t377 = Z2;
							let t378 = t352 & t376;
							let t379 = t352 & !t376;
							{
								let t380 = splat(255u32);
								t377 = bsl_r(t378, t380, t377);
							}
							{
								t377 = bsl_r(t379, x51, t377);
							}
							x53 = bsl_r(t352, t377, x53);
						}
					}
					let t381 = t291 & live;
					if any(&t381) {
						x58 = t1;
						x59 = splat(255u32);
						let t382 = ceq_r(x52, t8);
						let t383 = ceq_r(x52, t9);
						let t384 = t382 | t383;
						let t385 = t381 & t384;
						if any(&t385) {
							let t386 = ceq_r(x51, t1);
							let mut t387 = Z2;
							let t388 = t385 & t386;
							let t389 = t385 & !t386;
							{
								t387 = bsl_r(t388, t1, t387);
							}
							if any(&t389) {
								let t390: R<2>;
								let t391 = bits(&t389);
								if t391.count_ones() <= 2 {
									let t392 = words2(x51);
									let mut t393 = [0u32; 8];
									let mut t394 = t391;
									while t394 != 0 {
										let j = t394.trailing_zeros() as usize;
										t394 &= t394 - 1;
										let t395 = icf4397005e52595b(l, lid0, splat(u32::MAX), t392[j]);
										t393[j] = t395;
									}
									t390 = regs2(t393);
								} else {
									t390 = i85d1fdb37ae7eb81(l, lid0, t389, x51);
								}
								t387 = bsl_r(t389, t390, t387);
							}
							x60 = t387;
							x61 = t1;
							let t396 = cne_r(x60, t1);
							let t397 = t385 & t396;
							if any(&t397) {
								x62 = id6c63cf8910aca81(l, lid0, t397, x0, x5, x6, x37, x38, x60);
								let t398 = cne_r(x62, t1);
								let t399 = t397 & t398;
								let mut t400: R<2> = t398;
								if any(&t399) {
									let t401 = cat_w(lo(x62), Z2);
									let t402 = if01b32cc1c505ec7(l, lid0, t399, x0, x5, t401, &mut x63);
									let t403 = ceq_r(t402, t8);
									t400 = bsl_r(t399, t403, t400);
								}
								let t404 = t397 & t400;
								if any(&t404) {
									let t405: R<2>;
									let t406 = bits(&t404);
									if t406.count_ones() <= 2 {
										let t407 = words2(x4);
										let t408 = words2(x21);
										let t409 = words4(x63);
										let mut t410 = [0u32; 8];
										let mut t411 = t406;
										while t411 != 0 {
											let j = t411.trailing_zeros() as usize;
											t411 &= t411 - 1;
											let t412 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t407[j], t408[j], ((t409[8 + j] as u64) << 32 | t409[j] as u64) as i64);
											t410[j] = t412;
										}
										t405 = regs2(t410);
									} else {
										t405 = i54bcb1da4862f156(l, lid0, t404, x1, x4, x21, x63);
									}
									x64 = t405;
									let t413 = cne_r(x64, t1);
									let t414 = t404 & t413;
									if any(&t414) {
										let t415 = x64 + t8;
										let t416 = t51 * t415;
										let t417 = x4 + t416;
										let t418 = ix_on(t414, t417);
										x65 = ld_u32(x1 as *const u8, t418, 1);
										let t419: R<2>;
										let t420 = bits(&t414);
										if t420.count_ones() <= 2 {
											let t421 = words2(x65);
											let mut t422 = [0u32; 8];
											let mut t423 = t420;
											while t423 != 0 {
												let j = t423.trailing_zeros() as usize;
												t423 &= t423 - 1;
												let t424 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t421[j]);
												t422[j] = t424;
											}
											t419 = regs2(t422);
										} else {
											t419 = i08a8dcbf66ebc119(l, lid0, t414, x65);
										}
										let t425 = splat(6u32);
										let t426 = clt_r(t419, t425);
										let t427 = t414 & t426;
										let mut t428: R<2> = t426;
										if any(&t427) {
											let t429: R<2>;
											let t430 = bits(&t427);
											if t430.count_ones() <= 2 {
												let t431 = words2(x65);
												let mut t432 = [0u32; 8];
												let mut t433 = t430;
												while t433 != 0 {
													let j = t433.trailing_zeros() as usize;
													t433 &= t433 - 1;
													let t434 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t431[j]);
													t432[j] = t434;
												}
												t429 = regs2(t432);
											} else {
												t429 = i573ef13bf854d876(l, lid0, t427, x65);
											}
											let t435: R<2>;
											let t436 = bits(&t427);
											if t436.count_ones() <= 2 {
												let t437 = words2(x65);
												let mut t438 = [0u32; 8];
												let mut t439 = t436;
												while t439 != 0 {
													let j = t439.trailing_zeros() as usize;
													t439 &= t439 - 1;
													let t440 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t437[j]);
													t438[j] = t440;
												}
												t435 = regs2(t438);
											} else {
												t435 = i08a8dcbf66ebc119(l, lid0, t427, x65);
											}
											let t441: R<2>;
											let t442 = bits(&t427);
											if t442.count_ones() <= 2 {
												let t443 = words2(t435);
												let mut t444 = [0u32; 8];
												let mut t445 = t442;
												while t445 != 0 {
													let j = t445.trailing_zeros() as usize;
													t445 &= t445 - 1;
													let t446 = icf4397005e52595b(l, lid0, splat(u32::MAX), t443[j]);
													t444[j] = t446;
												}
												t441 = regs2(t444);
											} else {
												t441 = i85d1fdb37ae7eb81(l, lid0, t427, t435);
											}
											let t447 = ceq_r(t429, t441);
											t428 = bsl_r(t427, t447, t428);
										}
										let t448 = t414 & t428;
										{
											x61 = bsl_r(t448, x65, x61);
										}
									}
								}
							}
							let t449 = cne_r(x61, t1);
							let t450 = t385 & t449;
							{
								let t451: R<2>;
								let t452 = bits(&t450);
								if t452.count_ones() <= 2 {
									let t453 = words2(x61);
									let mut t454 = [0u32; 8];
									let mut t455 = t452;
									while t455 != 0 {
										let j = t455.trailing_zeros() as usize;
										t455 &= t455 - 1;
										let t456 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t453[j]);
										t454[j] = t456;
									}
									t451 = regs2(t454);
								} else {
									t451 = ia483ae27748a776f(l, lid0, t450, x61);
								}
								x59 = bsl_r(t450, t451, x59);
							}
							let t457 = t385 & !t449;
							{
								let t458 = splat(6u32);
								let t459 = ceq_r(x51, t458);
								let t460 = x8 & t459;
								let t461 = !t460;
								let t462 = t461 | x42;
								let t463 = t457 & t462;
								{
									x58 = bsl_r(t463, x22, x58);
									x59 = bsl_r(t463, x22, x59);
									let t464 = x22;
									x22 = x22 - t463;
								}
							}
						}
						let t465 = t51 * x21;
						let t466 = x4 + t465;
						let t467 = words2(t466);
						stj_u32(t381, x52, |j| (x1 as *mut u8).add(t467[j] as usize * 1));
						let t468: R<2> = lo(x40);
						let t469 = x21 + t8;
						let t470 = t51 * t469;
						let t471 = x4 + t470;
						let t472 = words2(t471);
						stj_u32(t381, t468, |j| (x1 as *mut u8).add(t472[j] as usize * 1));
						let t473 = x21 + t9;
						let t474 = t51 * t473;
						let t475 = x4 + t474;
						let t476 = words2(t475);
						stj_u32(t381, x41, |j| (x1 as *mut u8).add(t476[j] as usize * 1));
						let t477: R<2> = R(core::array::from_fn(|r| vshlq_u32(x44[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t478 = x53 | t477;
						let t479: R<2> = R(core::array::from_fn(|r| vshlq_u32(x54[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t480 = t478 | t479;
						let t481 = splat(3u32);
						let t482 = x21 + t481;
						let t483 = t51 * t482;
						let t484 = x4 + t483;
						let t485 = words2(t484);
						stj_u32(t381, t480, |j| (x1 as *mut u8).add(t485[j] as usize * 1));
						let t486: R<2> = lo(x37);
						let t487 = x21 + t51;
						let t488 = t51 * t487;
						let t489 = x4 + t488;
						let t490 = words2(t489);
						stj_u32(t381, t486, |j| (x1 as *mut u8).add(t490[j] as usize * 1));
						let t491: R<2> = lo(x38);
						let t492 = x21 + t230;
						let t493 = t51 * t492;
						let t494 = x4 + t493;
						let t495 = words2(t494);
						stj_u32(t381, t491, |j| (x1 as *mut u8).add(t495[j] as usize * 1));
						let t496 = splat(6u32);
						let t497 = x21 + t496;
						let t498 = t51 * t497;
						let t499 = x4 + t498;
						let t500 = words2(t499);
						stj_u32(t381, x58, |j| (x1 as *mut u8).add(t500[j] as usize * 1));
						x66 = t7;
						x67 = 0u32;
						let mut t501 = t381;
						loop {
							let t502 = splat(x67);
							let t503 = clt_r(t502, x41);
							t501 = t501 & t503;
							if !any(&t501) { break; }
							let t504 = splat(x67);
							x68 = id6c63cf8910aca81(l, lid0, t501, x0, x5, x6, x37, x38, t504);
							let t505 = cat_w(lo(x68), Z2);
							x70 = if01b32cc1c505ec7(l, lid0, t501, x0, x5, t505, &mut x69);
							x71 = t7;
							let t506 = x21 + t55;
							let t507 = splat(4u32.wrapping_mul(x67));
							x72 = t506 + t507;
							let t508 = t51 * x72;
							let t509 = x4 + t508;
							let t510 = words2(t509);
							stj_u32(t501, t7, |j| (x1 as *mut u8).add(t510[j] as usize * 1));
							let t511 = ceq_r(x70, t8);
							let t512 = t501 & t511;
							if any(&t512) {
								let t513: R<2>;
								let t514 = bits(&t512);
								if t514.count_ones() <= 2 {
									let t515 = words2(x4);
									let t516 = words2(x72);
									let t517 = words4(x69);
									let mut t518 = [0u32; 8];
									let mut t519 = t514;
									while t519 != 0 {
										let j = t519.trailing_zeros() as usize;
										t519 &= t519 - 1;
										let t520 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t515[j], t516[j], ((t517[8 + j] as u64) << 32 | t517[j] as u64) as i64);
										t518[j] = t520;
									}
									t513 = regs2(t518);
								} else {
									t513 = i54bcb1da4862f156(l, lid0, t512, x1, x4, x72, x69);
								}
								x73 = t513;
								let t521 = cne_r(x73, t1);
								let t522 = cge_r(x73, x21);
								let t523 = t521 & t522;
								let t524 = t512 & t523;
								if any(&t524) {
									x70 = bsl_r(t524, t481, x70);
									let t525 = x73 + t8;
									let t526 = t51 * t525;
									let t527 = x4 + t526;
									let t528 = ix_on(t524, t527);
									let t529 = ld_u32(x1 as *const u8, t528, 1);
									x71 = bsl_r(t524, t529, x71);
								}
								let t530 = t512 & !t523;
								if any(&t530) {
									let t531 = cne_r(x73, t1);
									let t532 = t530 & t531;
									if any(&t532) {
										x70 = bsl_r(t532, t9, x70);
										let t533 = x73 + t8;
										let t534 = t51 * t533;
										let t535 = x4 + t534;
										let t536 = ix_on(t532, t535);
										let t537 = ld_u32(x1 as *const u8, t536, 1);
										x71 = bsl_r(t532, t537, x71);
									}
									let t538 = t530 & !t531;
									{
										let t539 = cne_r(x51, t1);
										let t540 = x8 & t539;
										let t541 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t542 = t540 & t541;
										let t543 = t538 & t542;
										{
											let t544: R<2>;
											let t545 = bits(&t543);
											if t545.count_ones() <= 2 {
												let mut t546 = [0u32; 8];
												let mut t547 = t545;
												while t547 != 0 {
													let j = t547.trailing_zeros() as usize;
													t547 &= t547 - 1;
													let t548 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t546[j] = t548;
												}
												t544 = regs2(t546);
											} else {
												let t549 = i1810c14a5cd977f1(l, lid0, t543, 255u32, 255u32, 0u32);
												t544 = splat(t549);
											}
											x71 = bsl_r(t543, t544, x71);
										}
										let t550 = t538 & !t542;
										{
											let t551 = ceq_r(x51, t1);
											let mut t552 = Z2;
											let t553 = t550 & t551;
											let t554 = t550 & !t551;
											{
												let t555 = splat(254u32);
												t552 = bsl_r(t553, t555, t552);
											}
											{
												t552 = bsl_r(t554, x51, t552);
											}
											let t556: R<2>;
											let t557 = bits(&t550);
											if t557.count_ones() <= 2 {
												let t558 = words2(x59);
												let t559 = words2(t552);
												let mut t560 = [0u32; 8];
												let mut t561 = t557;
												while t561 != 0 {
													let j = t561.trailing_zeros() as usize;
													t561 &= t561 - 1;
													let t562 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t558[j], t559[j], x67);
													t560[j] = t562;
												}
												t556 = regs2(t560);
											} else {
												t556 = ice59b9c68fba87dd(l, lid0, t550, x59, t552, x67);
											}
											x71 = bsl_r(t550, t556, x71);
										}
									}
								}
							}
							let t563 = ceq_r(x70, t9);
							let t564 = ceq_r(x70, t51);
							let t565 = t563 | t564;
							let t566 = ceq_r(x70, t230);
							let t567 = t565 | t566;
							let t568 = t501 & t567;
							{
								let t569 = splat(1u32.wrapping_shl(x67 as u32));
								let t570 = x66 | t569;
								x66 = bsl_r(t568, t570, x66);
							}
							let t571 = t51 * x72;
							let t572 = x4 + t571;
							let t573 = words2(t572);
							stj_u32(t501, x70, |j| (x1 as *mut u8).add(t573[j] as usize * 1));
							let t574 = x72 + t8;
							let t575 = t51 * t574;
							let t576 = x4 + t575;
							let t577 = words2(t576);
							stj_u32(t501, x71, |j| (x1 as *mut u8).add(t577[j] as usize * 1));
							let t578: R<2> = lo(x69);
							let t579 = x72 + t9;
							let t580 = t51 * t579;
							let t581 = x4 + t580;
							let t582 = words2(t581);
							stj_u32(t501, t578, |j| (x1 as *mut u8).add(t582[j] as usize * 1));
							let t583 = shr64(x69, 32u64 as u32);
							let t584: R<2> = lo(t583);
							let t585 = x72 + t481;
							let t586 = t51 * t585;
							let t587 = x4 + t586;
							let t588 = words2(t587);
							stj_u32(t501, t584, |j| (x1 as *mut u8).add(t588[j] as usize * 1));
							let t589 = t501 & live;
							let t590 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t591 = splat(7u32);
						let t592 = x21 + t591;
						let t593 = t51 * t592;
						let t594 = x4 + t593;
						let t595 = words2(t594);
						stj_u32(t381, x66, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
						let t596 = t51 * x41;
						let t597 = t55 + t596;
						let t598 = x21 + t597;
						x21 = bsl_r(t381, t598, x21);
						let t599 = ne64(x39, x9);
						let t600 = t381 & t599;
						{
							let t601 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = bsl_r(t600, t601, x24);
						}
					}
				}
				let t602 = t212 & live;
				let t603 = x35;
				x35 = x35.wrapping_add(1u32);
				t212 = t212 & live;
			}
			if any(&live) {
				let t604 = live & x19;
				if any(&t604) {
					let t605 = t51 * x21;
					let t606 = x4 + t605;
					let t607 = words2(t606);
					stj_u32(t604, t55, |j| (x1 as *mut u8).add(t607[j] as usize * 1));
					let t608: R<2> = lo(x7);
					let t609 = x21 + t8;
					let t610 = t51 * t609;
					let t611 = x4 + t610;
					let t612 = words2(t611);
					stj_u32(t604, t608, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
					let t613 = x21 + t9;
					let t614 = t51 * t613;
					let t615 = x4 + t614;
					let t616 = words2(t615);
					stj_u32(t604, t7, |j| (x1 as *mut u8).add(t616[j] as usize * 1));
					let t617 = splat(3u32);
					let t618 = x21 + t617;
					let t619 = t51 * t618;
					let t620 = x4 + t619;
					let t621 = splat(255u32);
					let t622 = words2(t620);
					stj_u32(t604, t621, |j| (x1 as *mut u8).add(t622[j] as usize * 1));
					let t623 = x21 + t51;
					let t624 = t51 * t623;
					let t625 = x4 + t624;
					let t626 = words2(t625);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t626[j] as usize * 1));
					let t627 = splat(5u32);
					let t628 = x21 + t627;
					let t629 = t51 * t628;
					let t630 = x4 + t629;
					let t631 = words2(t630);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t631[j] as usize * 1));
					let t632 = splat(6u32);
					let t633 = x21 + t632;
					let t634 = t51 * t633;
					let t635 = x4 + t634;
					let t636 = words2(t635);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t636[j] as usize * 1));
					let t637 = splat(7u32);
					let t638 = x21 + t637;
					let t639 = t51 * t638;
					let t640 = x4 + t639;
					let t641 = words2(t640);
					stj_u32(t604, t7, |j| (x1 as *mut u8).add(t641[j] as usize * 1));
					let t642 = x4 + t81;
					let t643 = words2(t642);
					stj_u32(t604, x22, |j| (x1 as *mut u8).add(t643[j] as usize * 1));
					res = bsl_r(t604, t7, res);
					live = live & !t604;
				}
				if any(&live) {
					let t644 = t51 * x21;
					let t645 = x4 + t644;
					let t646 = splat(6u32);
					let t647 = words2(t645);
					stj_u32(live, t646, |j| (x1 as *mut u8).add(t647[j] as usize * 1));
					let t648: R<2> = lo(x7);
					let t649 = x21 + t8;
					let t650 = t51 * t649;
					let t651 = x4 + t650;
					let t652 = words2(t651);
					stj_u32(live, t648, |j| (x1 as *mut u8).add(t652[j] as usize * 1));
					let t653 = x21 + t9;
					let t654 = t51 * t653;
					let t655 = x4 + t654;
					let t656 = words2(t655);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t656[j] as usize * 1));
					let t657 = splat(3u32);
					let t658 = x21 + t657;
					let t659 = t51 * t658;
					let t660 = x4 + t659;
					let t661 = splat(255u32);
					let t662 = words2(t660);
					stj_u32(live, t661, |j| (x1 as *mut u8).add(t662[j] as usize * 1));
					let t663 = x21 + t51;
					let t664 = t51 * t663;
					let t665 = x4 + t664;
					let t666 = words2(t665);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t666[j] as usize * 1));
					let t667 = splat(5u32);
					let t668 = x21 + t667;
					let t669 = t51 * t668;
					let t670 = x4 + t669;
					let t671 = words2(t670);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t671[j] as usize * 1));
					let t672 = x21 + t646;
					let t673 = t51 * t672;
					let t674 = x4 + t673;
					let t675 = words2(t674);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t675[j] as usize * 1));
					x74 = t7;
					x75 = 0u32;
					let mut t676 = live;
					loop {
						let t677 = splat(x75);
						let t678 = clt_r(t677, x20);
						t676 = t676 & t678;
						if !any(&t676) { break; }
						let t679 = splat64(((-1i32) as i64) as u64);
						let t680 = splat64(((-1i32) as i64) as u64);
						let t681 = splat(x75);
						x76 = id6c63cf8910aca81(l, lid0, t676, x0, x5, x6, t679, t680, t681);
						let t682 = ceq_r(x76, t1);
						let t683 = t676 & t682;
						{
							res = bsl_r(t683, t55, res);
							live = live & !t683;
						}
						let t684 = t676 & live;
						if any(&t684) {
							let t685 = cat_w(lo(x76), Z2);
							x78 = if01b32cc1c505ec7(l, lid0, t684, x0, x5, t685, &mut x77);
							x79 = t7;
							let t686 = x21 + t55;
							let t687 = splat(4u32.wrapping_mul(x75));
							x80 = t686 + t687;
							let t688 = ceq_r(x78, t8);
							let t689 = t684 & t688;
							if any(&t689) {
								let t690: R<2>;
								let t691 = bits(&t689);
								if t691.count_ones() <= 2 {
									let t692 = words2(x4);
									let t693 = words2(x21);
									let t694 = words4(x77);
									let mut t695 = [0u32; 8];
									let mut t696 = t691;
									while t696 != 0 {
										let j = t696.trailing_zeros() as usize;
										t696 &= t696 - 1;
										let t697 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t692[j], t693[j], ((t694[8 + j] as u64) << 32 | t694[j] as u64) as i64);
										t695[j] = t697;
									}
									t690 = regs2(t695);
								} else {
									t690 = i54bcb1da4862f156(l, lid0, t689, x1, x4, x21, x77);
								}
								x81 = t690;
								let t698 = ceq_r(x81, t1);
								let t699 = t689 & t698;
								{
									res = bsl_r(t699, t646, res);
									live = live & !t699;
								}
								let t700 = t689 & live;
								if any(&t700) {
									x78 = bsl_r(t700, t9, x78);
									let t701 = x81 + t8;
									let t702 = t51 * t701;
									let t703 = x4 + t702;
									let t704 = ix_on(t700, t703);
									let t705 = ld_u32(x1 as *const u8, t704, 1);
									x79 = bsl_r(t700, t705, x79);
								}
							}
							let t706 = t684 & !t688;
							if any(&t706) {
								let t707 = ceq_r(x78, t646);
								let t708 = t706 & t707;
								{
									res = bsl_r(t708, t646, res);
									live = live & !t708;
								}
								let t709 = t706 & !t707;
								if any(&t709) {
									let t710 = ceq_r(x78, t7);
									let t711 = t709 & t710;
									{
										res = bsl_r(t711, t55, res);
										live = live & !t711;
									}
								}
							}
							let t712 = t684 & live;
							if any(&t712) {
								let t713 = splat(1u32.wrapping_shl(x75 as u32));
								let t714 = x74 | t713;
								x74 = bsl_r(t712, t714, x74);
								let t715 = t51 * x80;
								let t716 = x4 + t715;
								let t717 = words2(t716);
								stj_u32(t712, x78, |j| (x1 as *mut u8).add(t717[j] as usize * 1));
								let t718 = x80 + t8;
								let t719 = t51 * t718;
								let t720 = x4 + t719;
								let t721 = words2(t720);
								stj_u32(t712, x79, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
								let t722: R<2> = lo(x77);
								let t723 = x80 + t9;
								let t724 = t51 * t723;
								let t725 = x4 + t724;
								let t726 = words2(t725);
								stj_u32(t712, t722, |j| (x1 as *mut u8).add(t726[j] as usize * 1));
								let t727 = shr64(x77, 32u64 as u32);
								let t728: R<2> = lo(t727);
								let t729 = x80 + t657;
								let t730 = t51 * t729;
								let t731 = x4 + t730;
								let t732 = words2(t731);
								stj_u32(t712, t728, |j| (x1 as *mut u8).add(t732[j] as usize * 1));
							}
						}
						let t733 = t676 & live;
						let t734 = x75;
						x75 = x75.wrapping_add(1u32);
						t676 = t676 & live;
					}
					if any(&live) {
						let t735 = splat(7u32);
						let t736 = x21 + t735;
						let t737 = t51 * t736;
						let t738 = x4 + t737;
						let t739 = words2(t738);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t739[j] as usize * 1));
						let t740 = x4 + t81;
						let t741 = words2(t740);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t741[j] as usize * 1));
						res = bsl_r(live, t7, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `tot_a`.
#[inline]
pub(super) unsafe fn ic93a6a85e86a1c42(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(128u32));
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn ic94014b60cd41b88(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i5b6c1ac8cba5399c(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `clif_f17_end_of`.
#[inline]
pub(super) unsafe fn ic9536015ac64eb03(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i536c2dd047396ae5(l, lid0, live, x0, x1, x2, x3);
	res = idb5daa518df514c4(l, lid0, live, x0, x1, x2, x3, t0);
	return res;
}

/// `runs_net_at`.
#[inline]
pub(super) unsafe fn ic972f38fd6cce83b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie4787f40faf932a0(l, lid0, live, x0);
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(t0.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as usize))));
	return res;
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn ic9aa0cbc3045933c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_wave`.
#[inline]
pub(super) unsafe fn ic9e63fa5ddec24e2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i62155d9512bf46fa(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ica03df3bf1651481(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	i15decf39bf45a7f9(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1 = x1 - t0;
		let t2 = splat64(a2 as usize as u64);
		res = i1c5ec8f209decd30(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = i70f3ea17705bc53e(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<4>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6 = x1 - t5;
		let t7 = splat64(a4 as usize as u64);
		t4 = i91acf286741762a4(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9 = x1 - t8;
		let t10 = splat64(a4 as usize as u64);
		t4 = ia385fc427766afcc(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn ica40f2af5d38ade3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = t0 & t1;
	return res;
}

/// `consolidate_encplan_inner`.
pub(super) unsafe fn icac9a6945936dec3(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = ie27c81ffc5e4013b(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i8011cc25480912c7(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t14.as_ptr());
		let t17 = ic5c5ee0475732fa7(l, lid0, live, t15, t12.as_ptr(), t16);
		let t18 = i2b0cf20116878691(l, lid0, live, t12.as_ptr(), t14.as_ptr(), x35, t17.as_ptr());
		i68a602e33f77a052(l, lid0, live, t18.as_ptr(), x35, arg5);
	}
}

/// `consolidate_ranks_items_inner`.
pub(super) unsafe fn icad36a31b937633f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = ie9045a2cdf6433ce(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ie9045a2cdf6433ce(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `clif_f17_first_child`.
pub(super) unsafe fn icb157fc32cebf658(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i536c2dd047396ae5(l, lid0, live, x0, x1, x2, x3);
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

/// `enc_sample_wraps`.
pub(super) unsafe fn icb354077985fd1f4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(240usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		x5 = x4.checked_div(128u32).unwrap_or(0);
		let mut t0 = live;
		loop {
			let t1: R<2>;
			let t2 = bits(&t0);
			if t2.count_ones() <= 2 {
				let mut t3 = [0u32; 8];
				let mut t4 = t2;
				while t4 != 0 {
					let j = t4.trailing_zeros() as usize;
					t4 &= t4 - 1;
					let t5 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), x4.wrapping_add(256u32), x2);
					t3[j] = t5;
				}
				t1 = regs2(t3);
			} else {
				let t6 = i5448c2ef59dd0f74(l, lid0, t0, x4.wrapping_add(256u32), x2);
				t1 = splat(t6);
			}
			let t7 = splat(x5.wrapping_mul(128u32));
			let t8 = clt_r(t7, t1);
			t0 = t0 & t8;
			if !any(&t0) { break; }
			let t9 = t0 & !x3;
			let mut t10: R<2> = x3;
			if any(&t9) {
				let t11: R<2>;
				let t12 = bits(&t9);
				if t12.count_ones() <= 2 {
					let mut t13 = [0u32; 8];
					let mut t14 = t12;
					while t14 != 0 {
						let j = t14.trailing_zeros() as usize;
						t14 &= t14 - 1;
						let t15 = i4fb2673becf516c2(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x1, x5, 0u32);
						t13[j] = t15;
					}
					t11 = regs2(t13);
				} else {
					let t16 = i4fb2673becf516c2(l, lid0, t9, x0.wrapping_add(240usize), x1, x5, 0u32);
					t11 = splat(t16);
				}
				let t17 = splat(56u32);
				let t18 = t11 + t17;
				let t19 = ix_on(t9, t18);
				let t20 = ld_u32(a0 as *const u8, t19, 1);
				let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(t20[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t22 = Z2;
				let t23 = cne_r(t21, t22);
				t10 = bsl_r(t9, t23, t10);
			}
			x3 = bsl_r(t0, t10, x3);
			let t24 = t0 & live;
			let t25 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(2048u32);
	}
	res = x3;
	return res;
}

/// `clif_f17_cell`.
pub(super) unsafe fn icb3a2a91da3f531c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>, x4: R<2>, x5: u32, x6: u32, x7: R<2>) -> R<2> {
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = i32ecc1d6afb3d048(l, lid0, live, x0, &mut (*x1), x2, x5);
	let t1 = t0 + x4;
	x8 = ie14431386fb7f10f(l, lid0, live, x0, &mut (*x1), x2, x3, t1);
	let t2 = splat(255u32);
	let t3 = cne_r(x8, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x8, t4);
	}
	if any(&t6) {
		let t7 = ie188f76035815a5f(l, lid0, t6, x0, &mut (*x1), x2, x6, x7);
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn icb4d0604e86c9b86(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ib76ba3500ddd1a57(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `merge_place_items_inner`.
pub(super) unsafe fn icb6d26bf2df7ba92(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = i9d2aabe21dcfac72(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9d2aabe21dcfac72(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `rr_text`.
pub(super) unsafe fn icb758ebc6c42adf3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x2_8 = i90f42f751b201633(l, lid0, live, t6, t7, t11, x1);
	let t12 = x0 + splat64(8u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
	let t15 = x0 + splat64(32u64);
	let t16: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t17 = x0 + splat64(8u64);
	let t18: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	x2_12 = i530db00bece45f47(l, lid0, live, t14, t15, t19, x1);
	x2_16 = 0i32 != 0;
	let mut t20 = [[0u8; 24]; 8];
	let t21 = words4(x2_0);
	let t22 = words2(x2_8);
	let t23 = words2(x2_12);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t20[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t20[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t20[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t20[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `st_arity`.
pub(super) unsafe fn icbe997ebadc373c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `rr_string`.
pub(super) unsafe fn icc38ce688d6811bb(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = i60daf4c4ed15a183(l, lid0, splat(u32::MAX), x0, x1);
	let t1 = iota(0u32);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t1, 24);
	let t2 = addrs_w(x3_0, splat(u32::MAX));
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t1, 24);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t1, 24);
	let t3 = ic94014b60cd41b88(l, lid0, splat(u32::MAX), x0, x1);
	let t4 = splat(46u32);
	let t5 = cne_r(t3, t4);
	let t6 = x3_12 - x3_8;
	let t7 = splat(2u32);
	let t8 = clt_r(t6, t7);
	let t9 = t5 | t8;
	let t10: R<2> = lo(x3_8);
	let t11 = x3_0 + cat_w(t10, Z2);
	let t12 = lda_u8(t11, splat(u32::MAX));
	let t13 = splat(34i32 as u32);
	let t14 = cne_r(t12, t13);
	let t15 = t9 | t14;
	let t16 = splat(1u32);
	let t17 = x3_12 - t16;
	let t18: R<2> = lo(t17);
	let t19 = x3_0 + cat_w(t18, Z2);
	let t20 = lda_u8(t19, splat(u32::MAX));
	let t21 = cne_r(t20, t13);
	let t22 = t15 | t21;
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = live & !t22;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t24 = addrs_w(x4_0, live);
		let t25 = Z2;
		x4_8 = t25;
		x4_12 = t25;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t26 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t16;
		x4_12 = x3_12 - t16;
		x4_16 = 1i32 != 0;
		let t27 = words4(x4_0);
		let t28 = bits(&live);
		if t28 != 0 { let j = 31 - t28.leading_zeros() as usize; (x2 as *mut *const u8).write_unaligned(((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8); }
		let t29 = bits(&live);
		if t29 != 0 {
		    let j = 31 - t29.leading_zeros() as usize;
		    (x2.wrapping_add(8) as *mut u32).write_unaligned(words2(x4_8)[j]);
		}
		let t30 = bits(&live);
		if t30 != 0 {
		    let j = 31 - t30.leading_zeros() as usize;
		    (x2.wrapping_add(12) as *mut u32).write_unaligned(words2(x4_12)[j]);
		}
		if any(&live) { (x2.wrapping_add(16) as *mut bool).write_unaligned(x4_16); }
		if any(&live) { (x2.wrapping_add(17) as *mut u8).write_unaligned(x4_17); }
		if any(&live) { (x2.wrapping_add(18) as *mut u16).write_unaligned(x4_18); }
		if any(&live) { (x2.wrapping_add(20) as *mut u32).write_unaligned(x4_20); }
		let mut t31 = [[0u8; 24]; 8];
		let t32 = words4(x4_0);
		let t33 = words2(x4_8);
		let t34 = words2(x4_12);
		for j in 0..8 { (t31[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8); (t31[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t31[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t31[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t31[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t31[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t31[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t35: R<2>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let mut t37 = [0u32; 8];
			let mut t38 = t36;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39: *const u8 = ((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t40 = i27b3db16f66a4b2f(l, lid0, splat(u32::MAX), t39);
				t37[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t35 = regs2(t37);
		} else {
			t35 = if2bedaee70eec559(l, lid0, live, t31.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t35, res);
		live = live & !live;
	}
	res
}

/// `wv_xprobe`.
pub(super) unsafe fn icc47befa2b9f8aaf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 352]; 8] {
	let mut x12 = [[0u8; 352]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10, mut x11] = [Z2; 5];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 352]; 8] = [[0u8; 352]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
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
		let t5 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t4, 256);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14 = clt_r(t13, t6);
		let t15 = splat(2u32);
		let t16 = clt_r(x4, t15);
		let t17 = t14 & t16;
		t2 = t2 & t17;
		if !any(&t2) { break; }
		let mut t18 = Z2;
		let t19: R<2>;
		let t20 = bits(&t2);
		if t20.count_ones() <= 2 {
			let t21 = words2(x1);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i810d499c41928af9(l, lid0, splat(u32::MAX), t21[j], x9);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat(x9);
			t19 = ia1359a0fdae0f49b(l, lid0, t2, x1, t25);
		}
		x10 = t19;
		let t26 = ix_on(t2, t3);
		let t27 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t26, 256);
		let t28: R<2>;
		let t29 = bits(&t2);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x9);
				t32[j] = t34;
			}
			t28 = regs2(t32);
		} else {
			let t35 = splat(x9);
			t28 = i193d88961943e24a(l, lid0, t2, t27, x2, t35);
		}
		x11 = t28;
		let t36 = splat(4294967295u32);
		let t37 = ceq_r(x11, t36);
		let t38 = t2 & !t37;
		let mut t39: R<2> = t37;
		if any(&t38) {
			let t40 = ix_on(t38, t3);
			let t41 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t40, 256);
			let t42: R<2>;
			let t43 = bits(&t38);
			if t43.count_ones() <= 2 {
				let t44 = words4(t41);
				let t45 = words2(x10);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t42 = regs2(t46);
			} else {
				t42 = i6fc59f1b4ef46230(l, lid0, t38, t41, x10);
			}
			let t49 = !t42;
			t39 = bsl_r(t38, t49, t39);
		}
		let t50 = t2 & t39;
		if any(&t50) {
			t18 = t18 | t50;
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t51) {
			let t52 = ceq_r(x4, t0);
			let t53 = t51 & t52;
			if any(&t53) {
				x5 = bsl_r(t53, x11, x5);
				let t54 = ie52f37ce569ac964(l, lid0, t53, x0b, x0i, x10);
				x7 = bsl_w(t53, t54, x7);
			}
			let t55 = t51 & !t52;
			if any(&t55) {
				x6 = bsl_r(t55, x11, x6);
				let t56 = ie52f37ce569ac964(l, lid0, t55, x0b, x0i, x10);
				x8 = bsl_w(t55, t56, x8);
			}
			let t57 = x4;
			x4 = x4 - t51;
		}
		let t58 = t2 & live;
		let t59 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t60 = ie75c1d7bbd14542e(l, lid0, live, x0b, x0i, x3);
	let t61 = words2(live);
	for j in 0..8 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
	let t62 = iota(0u32);
	let t63 = words2(t62);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t63[j] as usize * 352));
	let t64: R<2> = lo(x6);
	let t65 = shl64(cat_w(t64, Z2), 4u64 as u32);
	let t66: R<2> = lo(x5);
	let t67 = cat_w(t66, Z2) | t65;
	let t68 = words2(t62);
	stj_u64(live, t67, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t68[j] as usize * 352));
	let t69 = words2(t62);
	stj_u64(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t69[j] as usize * 352));
	let t70 = words2(t62);
	stj_u64(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(272u64 as usize) as *mut u8).add(t70[j] as usize * 352));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `wv_levelled`.
#[inline]
pub(super) unsafe fn icc4d9245d95b658a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul(x1)).wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `clif_f17_field`.
#[inline]
pub(super) unsafe fn icc8941f011b8f63a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 4u32.wrapping_add(x3.wrapping_mul((x1.wrapping_add((40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	return res;
}

/// `own_len`.
pub(super) unsafe fn icc95846fb722cca6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 280);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 280);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 280);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 280);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words4(t12);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = if7097fcf22841b78(l, lid0, t6, t12, t14);
		}
		t4 = bsl_r(t6, t15, t4);
	}
	res = t4;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn iccbc0c3bac0a0114(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any(&t18) {
				let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<2> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<2> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `i128_min`.
#[inline]
pub(super) unsafe fn icd06b74128c6fbb7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i7e223387545d92bf(l, lid0, live, x1, x0);
	let t1 = i20c3674eb50ee109(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `wave_retract_header_items_inner`.
pub(super) unsafe fn icd2c5dcded925ee5(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
							let t25 = if6360a2178a491c6(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = if6360a2178a491c6(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `merge_ranks_items_n`.
pub(super) unsafe fn icd35317fa3ea0696(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i77d0fa05e70b412e(l, lid0, live, t6, t5);
		let t8 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t9 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t10 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i77d0fa05e70b412e(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `scan_marked`.
pub(super) unsafe fn icd652ada8d801c58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, mut x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1 = x2 + t0;
	let t2 = clt_r(x3, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = x2 + t0;
		x3 = x3 - t5;
		let t6: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-1))));
		let t7: R<4>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i615bbdcd81715c06(l, lid0, splat(u32::MAX), x0, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t7 = regs4(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t7 = icfb064eb423a1332(l, lid0, live, t14, t6);
		}
		let t15: R<2> = lo(t7);
		let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(1u32))));
		let t17 = splat(4u32);
		let t18 = t17 * t16;
		let t19 = t15 + t18;
		let t20 = ix_on(live, t19);
		x4 = ld_u32(x1 as *const u8, t20, 1);
		let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(1u32))));
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			let t27 = splat(4294967295u32);
			let t28 = ceq_r(x4, t27);
			let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t28[r])));
			t24 = bsl_r(t25, t29, t24);
		}
		{
			let t30 = splat(4294967295u32);
			let t31 = ceq_r(x4, t30);
			let t32 = splat(4294967294u32);
			let t33 = ceq_r(x4, t32);
			let t34 = t31 | t33;
			let t35: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t34[r])));
			t24 = bsl_r(t26, t35, t24);
		}
		let t36 = tst_r(t24, t24);
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `wave_head_scan_items_n`.
#[inline]
pub(super) unsafe fn icddbd400b99d1ea9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_step`.
pub(super) unsafe fn ice037572c33bfb1c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i62155d9512bf46fa(l, lid0, live, x0, x1);
	x4 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x3.wrapping_add(48u32);
	x6 = 0u32;
	loop {
		let mut t0: bool = x6 < x2;
		if t0 {
			t0 = x6 < x4;
		}
		if !t0 { break; }
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn ice2ec0769c6f4f4a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = lo(t0) & t1;
	return res;
}

/// `fx_runs`.
#[inline]
pub(super) unsafe fn ice4b29b35e9a9851(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> *const u8 {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0: u32 = (a0.wrapping_add((a1.wrapping_add(x2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	res = if229e26828adcf7e(l, lid0, live, x0, t0);
	return res;
}

/// `ch_loc`.
#[inline]
pub(super) unsafe fn ice59b9c68fba87dd(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t1 = x0 | t0;
	let t2 = splat(x2.wrapping_shl(16u32 as u32));
	res = t1 | t2;
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn ice860f928a9372d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x3;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `src_item`.
pub(super) unsafe fn ice9c84465b39e323(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 472);
	let t3 = i41a30226bf167d58(l, lid0, live, x0b, x0i, t2);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(if true { u32::MAX } else { 0 });
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = iota(0u32);
		let t8 = ix_on(t5, t7);
		let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		let t10 = ix_on(t5, t7);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
		x6 = t9 - t11;
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t17 = ieecd9ab7ae8a9fe1(l, lid0, splat(u32::MAX), t16);
				t14[j] = t17;
			}
			t12 = regs2(t14);
		} else {
			t12 = idb6fef0efbaffe0b(l, lid0, t5, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t12;
		let t18 = x6 + x7;
		let t19 = clt_r(x1, t18);
		let t20 = ix_on(t5, t0);
		let t21 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t20, 472);
		let t22 = splat(x5.wrapping_add(1u32));
		let t23 = ceq_r(t22, t21);
		let t24 = t19 | t23;
		let t25 = t5 & t24;
		if any(&t25) {
			let t26 = cge_r(x1, x6);
			(*x3) = bsl_r(t25, t26, *x3);
			let mut t27 = Z2;
			let t28 = t25 & (*x3);
			let t29 = t25 & !(*x3);
			if any(&t28) {
				let t30 = ix_on(t28, t7);
				let t31 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 80);
				let t32 = ix_on(t28, t7);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34: R<2>;
				let t35 = bits(&t28);
				if t35.count_ones() <= 2 {
					let t36 = words4(t33);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
						t37[j] = t39;
					}
					t34 = regs2(t37);
				} else {
					t34 = ied1a1717c6a5b3c8(l, lid0, t28, t33);
				}
				let t40 = t34 + x1;
				let t41 = t40 - x6;
				let t42: R<4>;
				let t43 = bits(&t28);
				if t43.count_ones() <= 2 {
					let t44 = words4(t31);
					let t45 = words2(t41);
					let mut t46 = [0u32; 16];
					let mut t47 = t43;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
						let t49: u64 = t48 as u64;
						t46[j] = t49 as u32;
						t46[8 + j] = (t49 >> 32) as u32;
					}
					t42 = regs4(t46);
				} else {
					let t50 = splat(1u32);
					t42 = i70f3ea17705bc53e(l, lid0, t28, t31, t41, t50);
				}
				let t51: R<2> = lo(t42);
				t27 = bsl_r(t28, t51, t27);
			}
			if any(&t29) {
				let t52 = ix_on(t29, t7);
				let t53 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t52, 80);
				let t54 = t53 + x1;
				t27 = bsl_r(t29, t54, t27);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t25, t27, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t55 = words2(t25);
			for j in 0..8 { if t55[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t25;
		}
		let t56 = t5 & live;
		if any(&t56) {
			let t57 = x6 + x7;
			x1 = x1 - t57;
			let t58 = ix_on(t56, t7);
			let t59 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t58, 80);
			let t60 = i41a30226bf167d58(l, lid0, t56, x0b, x0i, t59);
			let t61 = words2(t56);
			for j in 0..8 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t62 = t5 & live;
		let t63 = x5;
		x5 = x5.wrapping_add(1u32);
		t5 = t5 & live;
	}
	res
}

/// `sk_group_steps`.
pub(super) unsafe fn icea440b8b343527c(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<2>, x5: u32, x6: u32, shared: *const u8) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z2; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let mut t6: R<2>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0)), vld1q_u32(t7.add(4))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z2;
				let t11 = words2(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x11 = t4;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z2;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i08707481dad114a8(l, lid0, t13, x5, x6, shared);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z2;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z2;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t1 - x13;
			let t27: R<2>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = words2(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				let t33 = cat_w(lo(t26), Z2);
				t27 = ie04de57c446abec7(l, lid0, t23, t33);
			}
			let t34: R<2>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = words2(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = cat_w(lo(x11), Z2);
				t34 = ie04de57c446abec7(l, lid0, t23, t40);
			}
			let t41 = t27 + t34;
			t24 = bsl_r(t23, t41, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t42 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t24, x5, x6, shared);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43 = cne_r(x11, t0);
		let t44: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[r])));
		{
			let t45 = splat(x3);
			let t46 = t45 + x4;
			let t47 = t46 + x14_0;
			let t48 = t1 - x13;
			let t49: R<2>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = words2(t47);
				let t52 = words2(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = regs2(t53);
			} else {
				let t56 = cat_w(lo(t48), Z2);
				t49 = i6bfa34284e90deaa(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<2>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = words2(t49);
				let t60 = words2(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = regs2(t61);
			} else {
				let t64 = cat_w(lo(x11), Z2);
				t57 = i6bfa34284e90deaa(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = x4 + x14_4;
		let t65 = cne_r(x12_4, t0);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = x12_4 - t66;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `wv_index`.
pub(super) unsafe fn iceec65d8e458f02f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x4 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	x3 = splat64(0i64 as u64);
	x4 = i9142ab85f1120b5d(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x4, t2);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r])));
		if !any(&t0) { break; }
		let t4 = ceq_r(x4, x2);
		let t5 = t0 & t4;
		if any(&t5) {
			t1 = t1 | t5;
		}
		let t6: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t6) {
			let t7: R<2>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = words4(x0);
				let t10 = words2(x4);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i129c2c408ae6394c(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = regs2(t11);
			} else {
				t7 = i78558de92f6b1376(l, lid0, t6, x0, x4);
			}
			let t14 = t6 & t7;
			{
				let t15 = x3 + splat64(1i64 as u64);
				let t16 = x3;
				x3 = bsl_w(t14, t15, x3);
			}
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		let t18: R<2>;
		let t19 = bits(&t17);
		if t19.count_ones() <= 2 {
			let t20 = words4(x0);
			let t21 = words2(x1);
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i2d899b1a706b6969(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = vgetq_lane_u32::<0>(t25[0]);
			}
			t18 = regs2(t23);
		} else {
			t18 = i61228f1b7dbd0f92(l, lid0, t17, x0, x1, x4);
		}
		x4 = t18;
	}
	res = x3;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn icf041cc2ed59ef20(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i0302ff7628a26946(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t6, 200);
		let t8 = sx64(x3);
		let t9 = cat_w(lo(x2), Z2);
		i4e4124b10841d564(l, lid0, live, x1b, x1i, 1u32, t7, t9, t8, (-1i32) as i64, x4, x7);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x5);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i88ed7cbc582e2161(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j], 30u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = regs2(t13);
		} else {
			let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(200))));
			let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(200))));
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = icf90c48144062e11(l, lid0, live, t20, x5, 30u32);
		}
		x9 = t10;
		let t21 = splat(4294967295u32);
		let t22 = ceq_r(x9, t21);
		let mut t23 = Z2;
		let t24 = live & t22;
		let t25 = live & !t22;
		{
			t23 = bsl_r(t24, t21, t23);
		}
		if any(&t25) {
			let t26 = i3165fdc272a4cfcd(l, lid0, t25, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t23 = bsl_r(t25, t26, t23);
		}
		res = bsl_r(live, t23, res);
		live = live & !live;
	}
	res
}

/// `chunks_hold`.
#[inline]
pub(super) unsafe fn icf1c6ce9c599e276(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = iee58707c3c356a0e(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `src_get`.
pub(super) unsafe fn icf42319eb68de945(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 208);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 208);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = ibc1ab10d93776997(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 208);
			let t22 = i738c6775d4bb70a2(l, lid0, t18, x0b, x0i, t21, x3, x2);
			t17 = bsl_w(t18, t22, t17);
		}
		if any(&t19) {
			let t23 = ib124984319f09d93(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t23, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `ch_view_node_col`.
pub(super) unsafe fn icf4397005e52595b(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `pcol_whole`.
pub(super) unsafe fn icf7fba870d0e9c63(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i1f97cc149e811899(l, lid0, live, t1, x1);
	let t2 = Z2;
	let t3 = ceq_r(x2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x3, t4);
	}
	if any(&t6) {
		let t7: R<2> = lo(x2);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<4>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = regs4(t14);
		} else {
			t10 = i1f97cc149e811899(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = bsl_w(t6, t18, t4);
	}
	res = t4;
	return res;
}


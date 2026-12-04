//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_given`.
pub(super) unsafe fn id703945b938bb515(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 112);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 112);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 112);
		let t16: R<2>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i3440cf059c1b5924(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28 = t27 * t26;
		let t29 = Z2;
		let t30 = t28 + t29;
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = splat(480u32);
		let t34 = t33 + t32;
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37 = cne_r(t36, x3);
		t9 = bsl_r(t8, t37, t9);
	}
	let t38 = live & !t9;
	let mut t39: R<2> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 112);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 112);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 112);
		let t46: R<2>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = words4(t43);
			let t49 = words2(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = regs2(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i3440cf059c1b5924(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<2> = lo(t46);
		let t55 = t41 + cat_w(t54, Z2);
		let t56 = lda_u32(t55, t38);
		let t57: R<2>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = words2(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t63 = i20eabe5e36e4057b(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = id923755f335d64f4(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64 = !t57;
		t39 = bsl_r(t38, t64, t39);
	}
	let t65 = live & t39;
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t65, t66, res);
		live = live & !t65;
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 112);
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = words4(t68);
			let t72 = words2(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = regs2(t73);
		} else {
			t69 = iac98e9ce7091c25a(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 112);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 112);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 112);
		let t82: R<2>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = words4(t79);
			let t85 = words2(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = regs2(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i3440cf059c1b5924(l, lid0, live, t79, t81, t89);
		}
		let t90: R<2> = lo(t82);
		let t91 = t77 + cat_w(t90, Z2);
		x5 = lda_u32(t91, live);
		let t92 = ceq_r(x4, t6);
		let t93 = live & t92;
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t93, t94, res);
			live = live & !t93;
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 112);
				let t98: R<2>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = words4(t97);
					let t101 = words2(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = icbe997ebadc373c4(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106 = clt_r(t105, t98);
				t95 = t95 & t106;
				if !any(&t95) { break; }
				let t107: R<2>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = words2(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i810d499c41928af9(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = regs2(t110);
				} else {
					let t113 = splat(x6);
					t107 = ia1359a0fdae0f49b(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 112);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 112);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 112);
					let t126 = splat(x6);
					let t127 = i6bf107459ecff894(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 112);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 112);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 112);
					let t134 = splat(4u32);
					let t135 = x7 + t134;
					let t136: R<2> = lo(t135);
					let t137 = t133 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t120);
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t140 = splat(255u32);
					let t141 = t139 & t140;
					let t142 = i6bf107459ecff894(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = bsl_r(t120, t143, t121);
				}
				let t144 = t95 & t121;
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t144, t145, res);
					live = live & !t144;
				}
				let t146 = t95 & live;
				if any(&t146) {
					let t147 = splat(4u32);
					let t148 = ceq_r(x8, t147);
					let t149 = splat(5u32);
					let t150 = ceq_r(x8, t149);
					let t151 = t148 | t150;
					let t152 = t146 & t151;
					let mut t153: R<2> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 112);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 112);
						let t158 = splat(x6);
						let t159 = i6bf107459ecff894(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 112);
						let t162: R<4>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = words4(t161);
							let t165 = words2(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = regs4(t166);
						} else {
							t162 = i4cd05dd80ba711de(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = bsl_r(t152, t170, t153);
					}
					let t171 = t146 & t153;
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t171, t172, res);
						live = live & !t171;
					}
				}
				let t173 = t95 & live;
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = t95 & live;
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t175, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `merge_encwords_inner`.
pub(super) unsafe fn id79749d2c4ff773e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		if85fc865d743700d(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `src_item`.
pub(super) unsafe fn id7e51b8da91501c0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i4560adcb0cc2c4fa(l, lid0, live, a0, a1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = t6 - t8;
		let t9: R<2>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = regs2(t11);
		} else {
			t9 = i20da1b892bfed53a(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15 = x6 + x7;
		let t16 = clt_r(x1, t15);
		let t17 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t18 = t16 | t17;
		let t19 = t2 & t18;
		if any(&t19) {
			let t20 = cge_r(x1, x6);
			(*x3) = bsl_r(t19, t20, *x3);
			let mut t21 = Z2;
			let t22 = t19 & (*x3);
			let t23 = t19 & !(*x3);
			if any(&t22) {
				let t24 = ix_on(t22, t4);
				let t25 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t24, 80);
				let t26 = ix_on(t22, t4);
				let t27 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 80);
				let t28: R<2>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = words4(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
						t31[j] = t33;
					}
					t28 = regs2(t31);
				} else {
					t28 = ied1a1717c6a5b3c8(l, lid0, t22, t27);
				}
				let t34 = t28 + x1;
				let t35 = t34 - x6;
				let t36: R<4>;
				let t37 = bits(&t22);
				if t37.count_ones() <= 2 {
					let t38 = words4(t25);
					let t39 = words2(t35);
					let mut t40 = [0u32; 16];
					let mut t41 = t37;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], 1u32);
						t40[j] = vgetq_lane_u32::<0>(t42[0]);
						t40[8 + j] = vgetq_lane_u32::<0>(t42[2]);
					}
					t36 = regs4(t40);
				} else {
					let t43 = splat(1u32);
					t36 = iafb2cfadabd7f763(l, lid0, t22, t25, t35, t43);
				}
				let t44: R<2> = lo(t36);
				t21 = bsl_r(t22, t44, t21);
			}
			if any(&t23) {
				let t45 = ix_on(t23, t4);
				let t46 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47 = t46 + x1;
				t21 = bsl_r(t23, t47, t21);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, t21, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t48 = words2(t19);
			for j in 0..8 { if t48[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t19;
		}
		let t49 = t2 & live;
		if any(&t49) {
			let t50 = x6 + x7;
			x1 = x1 - t50;
			let t51 = ix_on(t49, t4);
			let t52 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = splat64(a0 as usize as u64);
			let t54 = ief9a5e5d927dcf60(l, lid0, t49, t53, t52);
			let t55 = words2(t49);
			for j in 0..8 { if t55[j] != 0 { core::ptr::copy(((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t56 = t2 & live;
		let t57 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = t2 & live;
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn id82f446fd66e91d4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 200);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 200);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 200);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 200);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 200);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 200);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 200);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 200);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 200);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 200);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_lang_fns_at`.
pub(super) unsafe fn id835f5f0473d9410(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = 336u32.wrapping_add(4u32.wrapping_mul(x1));
	res = x3.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x2.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(3u32) & (!3u32);
	return res;
}

/// `po_free`.
pub(super) unsafe fn id845b8467937f304(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	x3 = t0;
	x4 = 0u32;
	x5 = ic9fb086fe5f7ba05(l, lid0, live, x0, x1b, x1i, x2);
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x5);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		x6 = splat64(0i64 as u64);
		let t4 = i76174d3c7cb62979(l, lid0, t1, x0, x1b, x1i, x2, x4, &mut x6);
		let t5 = splat(6u32);
		let t6 = ceq_r(t4, t5);
		let t7 = t1 & t6;
		{
			let t8 = splat(1u32);
			x3 = bsl_r(t7, t8, x3);
		}
		let t9 = t1 & live;
		let t10 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = cne_r(x3, t0);
	return res;
}

/// `sk_labels_begin`.
pub(super) unsafe fn id84be3b65dfadb76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `wave_filter_scan_inner`.
pub(super) unsafe fn id88ff0683bb9f50e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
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
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib088d4c63183690b(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i6c8d9ff3a92adc0d(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = i42df9b8a8d868343(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't12;
				}
				let t14 = i9568d7140582a59f(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = ib088d4c63183690b(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = ib088d4c63183690b(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i8e0c80718530827d(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i6d204e5f9f891431(l, lid0, live, x11, x12, t24, x13, x18, 5u32);
		x23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i9568d7140582a59f(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 5u32 == 1u32;
		if !t32 {
			t32 = 5u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 5u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `wv_val`.
pub(super) unsafe fn id8ca0cc452a728e2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if (((x0.wrapping_add(((x5) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
		t0 = i4f520bfce9a59f11(l, lid0, live, x0, x1, x2, x3, x4, (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t1 = i9c44fd97a340ad79(l, lid0, live, x0, x5);
		t0 = splat64(t1 as u64);
	}
	res = t0;
	return res;
}

/// `k0_shape`.
pub(super) unsafe fn id8f000a05d7dd379(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z2; 11];
	let [mut x8, mut x11, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	x4 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x5 = ld_u32(x0b.wrapping_add(252u64 as usize) as *const u8, t2, 264);
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = Z2;
		let t6 = cgt_r(x5, t5);
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t6[r])));
		if !any(&t3) { break; }
		let mut t7 = Z2;
		let t8 = ix_on(t3, t1);
		let t9 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t8, 264);
		let t10 = ix_on(t3, t1);
		let t11 = ld_u32(x0b.wrapping_add(248u64 as usize) as *const u8, t10, 264);
		let t12: R<2>;
		let t13 = bits(&t3);
		if t13.count_ones() <= 2 {
			let t14 = words2(t11);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i70452d9e111f4238(l, lid0, splat(u32::MAX), t14[j]);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			t12 = iea6b2e69002da5e7(l, lid0, t3, t11);
		}
		let t18 = ix_on(t3, t1);
		let t19 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t18, 264);
		let t20 = ix_on(t3, t1);
		let t21 = ld_u32(x0b.wrapping_add(248u64 as usize) as *const u8, t20, 264);
		let t22: R<2>;
		let t23 = bits(&t3);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let mut t26 = [0u32; 8];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i9df818d002f3de21(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
				t26[j] = t28;
			}
			t22 = regs2(t26);
		} else {
			t22 = i504d712a2aafa43e(l, lid0, t3, t19, t21);
		}
		let t29 = splat(36u32);
		let t30 = t29 * t22;
		let t31 = t12 + t30;
		let t32 = splat(1u32);
		let t33 = x5 - t32;
		let t34 = splat(2u32);
		let t35 = t34 * t33;
		let t36 = t35 + t5;
		let t37 = splat(4u32);
		let t38 = t37 * t36;
		let t39 = t31 + t38;
		let t40: R<2> = lo(t39);
		let t41 = t9 + cat_w(t40, Z2);
		let t42 = lda_u32(t41, t3);
		let t43 = ix_on(t3, t1);
		let t44 = ld_u32(x0b.wrapping_add(256u64 as usize) as *const u8, t43, 264);
		let t45 = cne_r(t42, t44);
		let t46 = t3 & t45;
		if any(&t46) {
			t4 = t4 | t46;
		}
		let t47: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t7[r])));
		if any(&t47) {
			let t48 = ix_on(t47, t1);
			let t49 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t48, 264);
			let t50 = ix_on(t47, t1);
			let t51 = ld_u32(x0b.wrapping_add(248u64 as usize) as *const u8, t50, 264);
			let t52: R<2>;
			let t53 = bits(&t47);
			if t53.count_ones() <= 2 {
				let t54 = words2(t51);
				let mut t55 = [0u32; 8];
				let mut t56 = t53;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i70452d9e111f4238(l, lid0, splat(u32::MAX), t54[j]);
					t55[j] = t57;
				}
				t52 = regs2(t55);
			} else {
				t52 = iea6b2e69002da5e7(l, lid0, t47, t51);
			}
			let t58 = ix_on(t47, t1);
			let t59 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t58, 264);
			let t60 = ix_on(t47, t1);
			let t61 = ld_u32(x0b.wrapping_add(248u64 as usize) as *const u8, t60, 264);
			let t62: R<2>;
			let t63 = bits(&t47);
			if t63.count_ones() <= 2 {
				let t64 = words4(t59);
				let t65 = words2(t61);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = i9df818d002f3de21(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = t68;
				}
				t62 = regs2(t66);
			} else {
				t62 = i504d712a2aafa43e(l, lid0, t47, t59, t61);
			}
			let t69 = t29 * t62;
			let t70 = t52 + t69;
			let t71 = x5 - t32;
			let t72 = t34 * t71;
			let t73 = t72 + t32;
			let t74 = t37 * t73;
			let t75 = t70 + t74;
			let t76: R<2> = lo(t75);
			let t77 = t49 + cat_w(t76, Z2);
			x6 = lda_u32(t77, t47);
			let t78: R<2>;
			let t79 = bits(&t47);
			if t79.count_ones() <= 2 {
				let t80 = words2(x6);
				let mut t81 = [0u32; 8];
				let mut t82 = t79;
				while t82 != 0 {
					let j = t82.trailing_zeros() as usize;
					t82 &= t82 - 1;
					let t83 = ib55fea666c49caa6(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t80[j]);
					t81[j] = vgetq_lane_u32::<0>(t83[0]);
				}
				t78 = regs2(t81);
			} else {
				t78 = if6057d5f128f31fd(l, lid0, t47, x0b, x0i, x6);
			}
			let t84 = t47 & t78;
			if any(&t84) {
				t7 = t7 | t84;
			}
			let t85: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t4[r]), t7[r])));
			if any(&t85) {
				let t86: R<2>;
				let t87 = bits(&t85);
				if t87.count_ones() <= 2 {
					let t88 = words2(x6);
					let mut t89 = [0u32; 8];
					let mut t90 = t87;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t88[j]);
						t89[j] = vgetq_lane_u32::<0>(t91[0]);
					}
					t86 = regs2(t89);
				} else {
					let t92: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
					let t93: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
					let t94 = cat_w(lo(t92), lo(t93));
					let t95 = splat64(x0b as usize as u64) + t94;
					let t96 = cat_w(lo(t95), hi(t95));
					t86 = id0fda6ac88ec5cb5(l, lid0, t85, t96, x6);
				}
				let t97 = splat(21u32);
				let t98 = ceq_r(t86, t97);
				let t99 = t85 & t98;
				{
					x4 = bsl_r(t99, x6, x4);
				}
				t4 = t4 | t85;
			}
		}
		let t100: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
		let t101 = x5;
		x5 = x5 + t100;
	}
	let t102 = ceq_r(x4, t0);
	let mut t103 = Z2;
	let t104 = live & t102;
	let t105 = live & !t102;
	{
		t103 = bsl_r(t104, t0, t103);
	}
	if any(&t105) {
		let t106: R<2>;
		let t107 = bits(&t105);
		if t107.count_ones() <= 2 {
			let t108 = words2(x4);
			let mut t109 = [0u32; 8];
			let mut t110 = t107;
			while t110 != 0 {
				let j = t110.trailing_zeros() as usize;
				t110 &= t110 - 1;
				let t111 = i93b78ff77f687597(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t108[j], 26u32);
				t109[j] = vgetq_lane_u32::<0>(t111[0]);
			}
			t106 = regs2(t109);
		} else {
			let t112: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
			let t113: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
			let t114 = cat_w(lo(t112), lo(t113));
			let t115 = splat64(x0b as usize as u64) + t114;
			let t116 = cat_w(lo(t115), hi(t115));
			t106 = i7f7e7f8eb739d3e6(l, lid0, t105, t116, x4, 26u32);
		}
		t103 = bsl_r(t105, t106, t103);
	}
	x7 = t103;
	let t117 = ceq_r(x7, t0);
	let t118 = live & t117;
	if any(&t118) {
		let mut t119 = t118;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t119, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t120 = splat(14u32);
			res = bsl_r(t119, t120, res);
			live = live & !t119;
			t119 = t119 & live;
			if any(&t119) {
				let t121 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t119 = t119 & t121;
			}
			if !any(&t119) { break; }
		}
	}
	if any(&live) {
		let mut t122 = live;
		loop {
			x9 = icdff0903c1d1d73d(l, lid0, t122, x0b, x0i, x7, &mut x8, &mut (*x3));
			let t123 = cne_r(x9, t0);
			let t124 = t122 & t123;
			{
				res = bsl_r(t124, x9, res);
				live = live & !t124;
			}
			t122 = t122 & live;
			if any(&t122) {
				let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t122 = t122 & t125;
			}
			if !any(&t122) { break; }
		}
		if any(&live) {
			let t126 = Z2;
			x10 = t126;
			let t127 = splat64(0i64 as u64);
			x11 = t127;
			x12 = t127;
			let t128: R<2>;
			let t129 = bits(&live);
			if t129.count_ones() <= 2 {
				let t130 = words2(x2);
				let mut t131 = [0u32; 8];
				let mut t132 = t129;
				while t132 != 0 {
					let j = t132.trailing_zeros() as usize;
					t132 &= t132 - 1;
					let t133 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t130[j]);
					t131[j] = vgetq_lane_u32::<0>(t133[0]);
				}
				t128 = regs2(t131);
			} else {
				let t134: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
				let t135: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
				let t136 = cat_w(lo(t134), lo(t135));
				let t137 = splat64(x0b as usize as u64) + t136;
				let t138 = cat_w(lo(t137), hi(t137));
				t128 = i72547d548afc46df(l, lid0, live, t138, x2);
			}
			x13 = t128;
			let mut t139 = live;
			loop {
				let t140 = cne_r(x13, t0);
				t139 = t139 & t140;
				if !any(&t139) { break; }
				let mut t141 = Z2;
				let t142: R<2>;
				let t143 = bits(&t139);
				if t143.count_ones() <= 2 {
					let t144 = words2(x13);
					let mut t145 = [0u32; 8];
					let mut t146 = t143;
					while t146 != 0 {
						let j = t146.trailing_zeros() as usize;
						t146 &= t146 - 1;
						let t147 = i634a554b1170625f(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t144[j]);
						t145[j] = vgetq_lane_u32::<0>(t147[0]);
					}
					t142 = regs2(t145);
				} else {
					let t148: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
					let t149: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
					let t150 = cat_w(lo(t148), lo(t149));
					let t151 = splat64(x0b as usize as u64) + t150;
					let t152 = cat_w(lo(t151), hi(t151));
					t142 = i221d7c11e4a5eef4(l, lid0, t139, t152, x13);
				}
				let t153 = !t142;
				let t154 = t139 & !t153;
				let mut t155: R<2> = t153;
				if any(&t154) {
					let t156: R<2>;
					let t157 = bits(&t154);
					if t157.count_ones() <= 2 {
						let t158 = words2(x13);
						let mut t159 = [0u32; 8];
						let mut t160 = t157;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t158[j]);
							t159[j] = vgetq_lane_u32::<0>(t161[0]);
						}
						t156 = regs2(t159);
					} else {
						let t162: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
						let t163: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
						let t164 = cat_w(lo(t162), lo(t163));
						let t165 = splat64(x0b as usize as u64) + t164;
						let t166 = cat_w(lo(t165), hi(t165));
						t156 = i13b170812632ec14(l, lid0, t154, t166, x13);
					}
					let t167 = splat(12u32);
					let t168 = cne_r(t156, t167);
					t155 = bsl_r(t154, t168, t155);
				}
				let t169 = t139 & t155;
				if any(&t169) {
					t141 = t141 | t169;
				}
				let t170: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t139[r], live[r]), t141[r])));
				if any(&t170) {
					let t171: R<2>;
					let t172 = bits(&t170);
					if t172.count_ones() <= 2 {
						let t173 = words2(x13);
						let mut t174 = [0u32; 8];
						let mut t175 = t172;
						while t175 != 0 {
							let j = t175.trailing_zeros() as usize;
							t175 &= t175 - 1;
							let t176 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t173[j]);
							t174[j] = vgetq_lane_u32::<0>(t176[0]);
						}
						t171 = regs2(t174);
					} else {
						let t177: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
						let t178: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
						let t179 = cat_w(lo(t177), lo(t178));
						let t180 = splat64(x0b as usize as u64) + t179;
						let t181 = cat_w(lo(t180), hi(t180));
						t171 = id0fda6ac88ec5cb5(l, lid0, t170, t181, x13);
					}
					let t182 = splat(41u32);
					let t183 = cne_r(t171, t182);
					let t184 = t170 & t183;
					if any(&t184) {
						let mut t185 = t184;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t185, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t186 = splat(15u32);
							res = bsl_r(t185, t186, res);
							live = live & !t185;
							t185 = t185 & live;
							if any(&t185) {
								let t187 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t185 = t185 & t187;
							}
							if !any(&t185) { break; }
						}
					}
					let t188: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t170[r], live[r]), t141[r])));
					if any(&t188) {
						let t189 = ceq_r(x10, t126);
						let t190 = t188 & t189;
						{
							let t191: R<4>;
							let t192 = bits(&t190);
							if t192.count_ones() <= 2 {
								let t193 = words2(x13);
								let mut t194 = [0u32; 16];
								let mut t195 = t192;
								while t195 != 0 {
									let j = t195.trailing_zeros() as usize;
									t195 &= t195 - 1;
									let t196 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t193[j]);
									let t197: u64 = t196 as u64;
									t194[j] = t197 as u32;
									t194[8 + j] = (t197 >> 32) as u32;
								}
								t191 = regs4(t194);
							} else {
								let t198: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
								let t199: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
								let t200 = cat_w(lo(t198), lo(t199));
								let t201 = splat64(x0b as usize as u64) + t200;
								let t202 = cat_w(lo(t201), hi(t201));
								t191 = i1191676f798a88c6(l, lid0, t190, t202, x13);
							}
							x11 = bsl_w(t190, t191, x11);
						}
						let t203 = splat(1u32);
						let t204 = ceq_r(x10, t203);
						let t205 = t188 & t204;
						{
							let t206: R<4>;
							let t207 = bits(&t205);
							if t207.count_ones() <= 2 {
								let t208 = words2(x13);
								let mut t209 = [0u32; 16];
								let mut t210 = t207;
								while t210 != 0 {
									let j = t210.trailing_zeros() as usize;
									t210 &= t210 - 1;
									let t211 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t208[j]);
									let t212: u64 = t211 as u64;
									t209[j] = t212 as u32;
									t209[8 + j] = (t212 >> 32) as u32;
								}
								t206 = regs4(t209);
							} else {
								let t213: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
								let t214: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
								let t215 = cat_w(lo(t213), lo(t214));
								let t216 = splat64(x0b as usize as u64) + t215;
								let t217 = cat_w(lo(t216), hi(t216));
								t206 = i1191676f798a88c6(l, lid0, t205, t217, x13);
							}
							x12 = bsl_w(t205, t206, x12);
						}
						let t218 = x10;
						x10 = x10 - t188;
					}
				}
				let t219 = t139 & live;
				let t220: R<2>;
				let t221 = bits(&t219);
				if t221.count_ones() <= 2 {
					let t222 = words2(x2);
					let t223 = words2(x13);
					let mut t224 = [0u32; 8];
					let mut t225 = t221;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t222[j], t223[j]);
						t224[j] = vgetq_lane_u32::<0>(t226[0]);
					}
					t220 = regs2(t224);
				} else {
					let t227: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
					let t228: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
					let t229 = cat_w(lo(t227), lo(t228));
					let t230 = splat64(x0b as usize as u64) + t229;
					let t231 = cat_w(lo(t230), hi(t230));
					t220 = ib76dbaa90689c1a3(l, lid0, t219, t231, x2, x13);
				}
				x13 = bsl_r(t219, t220, x13);
				t139 = t139 & live;
			}
			if any(&live) {
				let t232 = ix_on(live, t1);
				let t233 = ld_u64(x0b.wrapping_add(224u64 as usize) as *const u8, t232, 264);
				let t234 = eq64(x12, t233);
				let t235 = ix_on(live, t1);
				let t236 = ld_u64(x0b.wrapping_add(224u64 as usize) as *const u8, t235, 264);
				let t237 = ne64(t236, splat64(0i64 as u64));
				let t238 = t234 & t237;
				let t239 = splat(3u32);
				let t240 = ceq_r(x10, t239);
				x14 = t238 & t240;
				let t241 = ix_on(live, t1);
				let t242 = ld_u64(x0b.wrapping_add(232u64 as usize) as *const u8, t241, 264);
				let t243 = eq64(x12, t242);
				let t244 = ix_on(live, t1);
				let t245 = ld_u64(x0b.wrapping_add(232u64 as usize) as *const u8, t244, 264);
				let t246 = ne64(t245, splat64(0i64 as u64));
				x15 = t243 & t246;
				let t247 = clt_r(x10, t239);
				let t248 = x14 | x15;
				let t249 = !t248;
				let t250 = t247 | t249;
				let t251 = live & t250;
				if any(&t251) {
					let mut t252 = t251;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t252, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t253 = splat(15u32);
						res = bsl_r(t252, t253, res);
						live = live & !t252;
						t252 = t252 & live;
						if any(&t252) {
							let t254 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t252 = t252 & t254;
						}
						if !any(&t252) { break; }
					}
				}
				if any(&live) {
					x16 = bsl_r(live, t126, x16);
					let t255: R<2>;
					let t256 = bits(&live);
					if t256.count_ones() <= 2 {
						let t257 = words2(x2);
						let mut t258 = [0u32; 8];
						let mut t259 = t256;
						while t259 != 0 {
							let j = t259.trailing_zeros() as usize;
							t259 &= t259 - 1;
							let t260 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t257[j]);
							t258[j] = vgetq_lane_u32::<0>(t260[0]);
						}
						t255 = regs2(t258);
					} else {
						let t261: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
						let t262: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
						let t263 = cat_w(lo(t261), lo(t262));
						let t264 = splat64(x0b as usize as u64) + t263;
						let t265 = cat_w(lo(t264), hi(t264));
						t255 = i72547d548afc46df(l, lid0, live, t265, x2);
					}
					x17 = bsl_r(live, t255, x17);
					let mut t266 = live;
					loop {
						let t267 = cne_r(x17, t0);
						t266 = t266 & t267;
						if !any(&t266) { break; }
						let mut t268 = Z2;
						let t269: R<2>;
						let t270 = bits(&t266);
						if t270.count_ones() <= 2 {
							let t271 = words2(x17);
							let mut t272 = [0u32; 8];
							let mut t273 = t270;
							while t273 != 0 {
								let j = t273.trailing_zeros() as usize;
								t273 &= t273 - 1;
								let t274 = i634a554b1170625f(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t271[j]);
								t272[j] = vgetq_lane_u32::<0>(t274[0]);
							}
							t269 = regs2(t272);
						} else {
							let t275: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
							let t276: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
							let t277 = cat_w(lo(t275), lo(t276));
							let t278 = splat64(x0b as usize as u64) + t277;
							let t279 = cat_w(lo(t278), hi(t278));
							t269 = i221d7c11e4a5eef4(l, lid0, t266, t279, x17);
						}
						let t280 = !t269;
						let t281 = t266 & !t280;
						let mut t282: R<2> = t280;
						if any(&t281) {
							let t283: R<2>;
							let t284 = bits(&t281);
							if t284.count_ones() <= 2 {
								let t285 = words2(x17);
								let mut t286 = [0u32; 8];
								let mut t287 = t284;
								while t287 != 0 {
									let j = t287.trailing_zeros() as usize;
									t287 &= t287 - 1;
									let t288 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t285[j]);
									t286[j] = vgetq_lane_u32::<0>(t288[0]);
								}
								t283 = regs2(t286);
							} else {
								let t289: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
								let t290: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
								let t291 = cat_w(lo(t289), lo(t290));
								let t292 = splat64(x0b as usize as u64) + t291;
								let t293 = cat_w(lo(t292), hi(t292));
								t283 = i13b170812632ec14(l, lid0, t281, t293, x17);
							}
							let t294 = splat(12u32);
							let t295 = cne_r(t283, t294);
							t282 = bsl_r(t281, t295, t282);
						}
						let t296 = t266 & t282;
						if any(&t296) {
							t268 = t268 | t296;
						}
						let t297: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t266[r], live[r]), t268[r])));
						if any(&t297) {
							let t298 = splat(2u32);
							let t299 = cge_r(x16, t298);
							let t300 = t297 & t299;
							if any(&t300) {
								let t301 = ix_on(t300, t1);
								let t302 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t301, 264);
								let t303: R<4>;
								let t304 = bits(&t300);
								if t304.count_ones() <= 2 {
									let t305 = words2(x17);
									let mut t306 = [0u32; 16];
									let mut t307 = t304;
									while t307 != 0 {
										let j = t307.trailing_zeros() as usize;
										t307 &= t307 - 1;
										let t308 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t305[j]);
										let t309: u64 = t308 as u64;
										t306[j] = t309 as u32;
										t306[8 + j] = (t309 >> 32) as u32;
									}
									t303 = regs4(t306);
								} else {
									let t310: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
									let t311: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
									let t312 = cat_w(lo(t310), lo(t311));
									let t313 = splat64(x0b as usize as u64) + t312;
									let t314 = cat_w(lo(t313), hi(t313));
									t303 = i1191676f798a88c6(l, lid0, t300, t314, x17);
								}
								let t315 = cat_w(lo(x2), Z2);
								i291dc1c62342b9aa(l, lid0, t300, x1b, x1i, 8u32, t302, x8, x11, x12, t303, t315);
							}
							let t316 = x16;
							x16 = x16 - t297;
						}
						let t317 = t266 & live;
						let t318: R<2>;
						let t319 = bits(&t317);
						if t319.count_ones() <= 2 {
							let t320 = words2(x2);
							let t321 = words2(x17);
							let mut t322 = [0u32; 8];
							let mut t323 = t319;
							while t323 != 0 {
								let j = t323.trailing_zeros() as usize;
								t323 &= t323 - 1;
								let t324 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(264)), t320[j], t321[j]);
								t322[j] = vgetq_lane_u32::<0>(t324[0]);
							}
							t318 = regs2(t322);
						} else {
							let t325: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(264))));
							let t326: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(264))));
							let t327 = cat_w(lo(t325), lo(t326));
							let t328 = splat64(x0b as usize as u64) + t327;
							let t329 = cat_w(lo(t328), hi(t328));
							t318 = ib76dbaa90689c1a3(l, lid0, t317, t329, x2, x17);
						}
						x17 = bsl_r(t317, t318, x17);
					}
					res = bsl_r(live, t0, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `st_rel`.
pub(super) unsafe fn id903ea0259d66032(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `fx_checked_here`.
pub(super) unsafe fn id923755f335d64f4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = splat(8u32);
	let t4 = t3 * x1;
	let t5 = splat(5u32);
	let t6 = t4 + t5;
	let t7 = splat(4u32);
	let t8 = t7 * t6;
	let t9 = splat(480u32);
	let t10 = t9 + t8;
	let t11: R<2> = lo(t10);
	let t12 = t2 + cat_w(t11, Z2);
	x2 = lda_u32(t12, live);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 112);
	let t15 = ceq_r(t14, t7);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t16, 112);
	let t18 = splat(1u32);
	let t19 = ceq_r(t17, t18);
	let t20 = t15 & t19;
	let t21 = live & t20;
	if any(&t21) {
		let t22 = ceq_r(x2, t18);
		let t23 = ix_on(t21, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 112);
		let t25 = t3 * x1;
		let t26 = t25 + t7;
		let t27 = t7 * t26;
		let t28 = t9 + t27;
		let t29: R<2> = lo(t28);
		let t30 = t24 + cat_w(t29, Z2);
		let t31 = lda_u32(t30, t21);
		let t32 = ix_on(t21, t0);
		let t33 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t32, 112);
		let t34 = ceq_r(t31, t33);
		let t35 = t22 & t34;
		res = bsl_r(t21, t35, res);
		live = live & !t21;
	}
	if any(&live) {
		let t36 = ix_on(live, t0);
		let t37 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t36, 112);
		let t38 = ceq_r(t37, t7);
		let t39 = t38 & live;
		if any(&t39) {
			let t40 = splat(3u32);
			let t41 = ceq_r(x2, t40);
			res = bsl_r(live, t41, res);
			live = live & !live;
		}
		if any(&live) {
			let t42 = Z2;
			let t43 = ceq_r(x2, t42);
			res = bsl_r(live, t43, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_xwalk`.
pub(super) unsafe fn id92c8560d5b3ee61(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z2; 27];
	let [mut x19, mut x30] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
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
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 112);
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
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 112);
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
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 112);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 112);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 112);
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
					let t54 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i2decb9f555bd8b30(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 112);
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
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t64 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = ia678df1c1eef456b(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t71 = i3a5857a4d1e46d8e(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 112);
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
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 112);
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
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 112);
						let t101: R<2>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = words4(t100);
							let t104 = words2(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = regs2(t105);
						} else {
							t101 = icc4964c5f18c2c5d(l, lid0, t97, t100, x10);
						}
						t96 = bsl_r(t97, t101, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 112);
					let t110: R<2>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = words4(t109);
						let t113 = words2(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t117 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = regs2(t114);
					} else {
						t110 = ia678df1c1eef456b(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 112);
					let t120: R<2>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = words4(t119);
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = regs2(t124);
					} else {
						t120 = i781c451ddbdf025e(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128 = ceq_r(t120, t127);
					let t129 = t95 & t128;
					let mut t130: R<2> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 112);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 112);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 112);
						let t137: R<2>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = words4(t134);
							let t140 = words2(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = regs2(t141);
						} else {
							t137 = i3440cf059c1b5924(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<2> = lo(t137);
						let t145 = t132 + cat_w(t144, Z2);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t146[r]), vreinterpretq_s32_u32(t147[r]))));
						t130 = bsl_r(t129, t148, t130);
					}
					x13 = t130;
					let t149 = i5f3eadd6a7976622(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = bits(&t95);
					if t150.count_ones() <= 2 {
						let t151 = words2(x5);
						let t152 = words2(x12);
						let mut t153 = t150;
						while t153 != 0 {
							let j = t153.trailing_zeros() as usize;
							t153 &= t153 - 1;
							let t154: *const u8 = ((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i7bd63c3f12c00107(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t154, t151[j], t152[j]);
						}
					} else {
						let t155 = iota(0u32);
						let t156: R<2> = R(core::array::from_fn(|r| vmulq_u32(t155[r], vdupq_n_u32(200))));
						let t157: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t155[r], vdupq_n_u32(200))));
						let t158 = cat_w(lo(t156), lo(t157));
						let t159 = splat64((t149.as_ptr() as *const u8) as usize as u64) + t158;
						let t160 = cat_w(lo(t159), hi(t159));
						i66ea30370277840c(l, lid0, t95, x0b, x0i, t160, x5, x12);
					}
					x15 = i840139ea1bf638e4(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t161 = t95;
					loop {
						let t162 = cne_r(x15, t7);
						t161 = t161 & t162;
						if !any(&t161) { break; }
						let mut t163 = Z2;
						let t164 = t161 & x9;
						let mut t165: R<2> = x9;
						if any(&t164) {
							let t166 = cge_r(x15, x11);
							let t167 = t164 & !t166;
							let mut t168: R<2> = t166;
							if any(&t167) {
								let t169 = ix_on(t167, t0);
								let t170 = ld_u64(x0b as *const u8, t169, 112);
								let t171 = ifd16ebe0544f57d1(l, lid0, t167, t170, x10, x15);
								let t172 = !t171;
								t168 = bsl_r(t167, t172, t168);
							}
							t165 = bsl_r(t164, t168, t165);
						}
						let t173 = t161 & t165;
						if any(&t173) {
							t163 = t163 | t173;
						}
						let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t163[r])));
						if any(&t174) {
							let t175 = i85d1088a9af8e9d0(l, lid0, t174, x0b, x0i, x1, x5, x7, x15);
							let t176 = !t175;
							let t177 = t174 & t176;
							if any(&t177) {
								t163 = t163 | t177;
							}
							let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t174[r], live[r]), t163[r])));
							if any(&t178) {
								let t179 = cne_r(x12, t7);
								let t180 = t178 & t179;
								let mut t181: R<2> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t0);
									let t183 = ld_u64(x0b as *const u8, t182, 112);
									let t184 = ix_on(t180, t0);
									let t185 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t184, 112);
									let t186 = i4d7a4d072c4f42ea(l, lid0, t180, t183, t185, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t187 = !t186;
									t181 = bsl_r(t180, t187, t181);
								}
								let t188 = t178 & t181;
								if any(&t188) {
									t163 = t163 | t188;
								}
								let t189: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t163[r])));
								if any(&t189) {
									let t190: R<2>;
									let t191 = bits(&t189);
									if t191.count_ones() <= 2 {
										let t192 = words2(x1);
										let t193 = words2(x15);
										let t194 = words4(x3);
										let t195 = words2(x4);
										let t196 = words2(x6);
										let mut t197 = [0u32; 8];
										let mut t198 = t191;
										while t198 != 0 {
											let j = t198.trailing_zeros() as usize;
											t198 &= t198 - 1;
											let t199 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t192[j], t193[j], 1i32, ((t194[8 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8, t195[j], t196[j]);
											t197[j] = t199;
										}
										t190 = regs2(t197);
									} else {
										let t200 = splat(1i32 as u32);
										t190 = i62f89217844e3b1c(l, lid0, t189, x0b, x0i, x1, x15, t200, x3, x4, x6);
									}
									x6 = bsl_r(t189, t190, x6);
									if x2 {
										res = bsl_r(t189, x6, res);
										live = live & !t189;
									}
								}
							}
						}
						let t201 = t161 & live;
						let t202 = i840139ea1bf638e4(l, lid0, t201, t149.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t201, t202, x15);
						t161 = t161 & live;
					}
					let t203 = t95 & live;
					if any(&t203) {
						let t204 = cne_r(x12, t7);
						let mut t205 = Z2;
						let t206 = t203 & t204;
						let t207 = t203 & !t204;
						if any(&t206) {
							let t208 = i3a5857a4d1e46d8e(l, lid0, t206, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t205 = bsl_r(t206, t208, t205);
						}
						{
							t205 = bsl_r(t207, x6, t205);
						}
						res = bsl_r(t203, t205, res);
						live = live & !t203;
					}
				}
			}
		}
		if any(&live) {
			let t209 = ix_on(live, t0);
			let t210 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t209, 112);
			let t211: R<2>;
			let t212 = bits(&live);
			if t212.count_ones() <= 2 {
				let t213 = words4(t210);
				let t214 = words2(x5);
				let mut t215 = [0u32; 8];
				let mut t216 = t212;
				while t216 != 0 {
					let j = t216.trailing_zeros() as usize;
					t216 &= t216 - 1;
					let t217: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t218 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t213[8 + j] as u64) << 32 | t213[j] as u64) as usize as *const u8, t217, t214[j]);
					t215[j] = t218;
				}
				t211 = regs2(t215);
			} else {
				t211 = iff449c080cb7f5a0(l, lid0, live, t210, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t211;
			let t219 = cne_r(x16, t7);
			let t220 = live & t219;
			if any(&t220) {
				let t221: R<2>;
				let t222 = bits(&t220);
				if t222.count_ones() <= 2 {
					let t223 = words2(x16);
					let mut t224 = [0u32; 8];
					let mut t225 = t222;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t227 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t226, t223[j]);
						t224[j] = t227;
					}
					t221 = regs2(t224);
				} else {
					t221 = i79cb560bf65695d2(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t221;
				let t228: R<2>;
				let t229 = bits(&t220);
				if t229.count_ones() <= 2 {
					let t230 = words2(x16);
					let mut t231 = [0u32; 8];
					let mut t232 = t229;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t234 = i630fa43a8988e92a(l, lid0, splat(u32::MAX), t233, t230[j]);
						t231[j] = t234;
					}
					t228 = regs2(t231);
				} else {
					t228 = ibd7728091cc82978(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t228;
				let t235 = cge_r(x17, x18);
				let t236 = t220 & t235;
				{
					res = bsl_r(t236, t6, res);
					live = live & !t236;
				}
				let t237 = t220 & live;
				if any(&t237) {
					let t238 = ix_on(t237, t0);
					let t239 = ld_u64(x0b as *const u8, t238, 112);
					let t240: R<4>;
					let t241 = bits(&t237);
					if t241.count_ones() <= 2 {
						let t242 = words4(t239);
						let t243 = words2(x16);
						let mut t244 = [0u32; 16];
						let mut t245 = t241;
						while t245 != 0 {
							let j = t245.trailing_zeros() as usize;
							t245 &= t245 - 1;
							let t246: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t247 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t242[8 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, t246, t243[j]);
							let t248: u64 = t247 as usize as u64;
							t244[j] = t248 as u32;
							t244[8 + j] = (t248 >> 32) as u32;
						}
						t240 = regs4(t244);
					} else {
						t240 = i334a7548cb65a4e4(l, lid0, t237, t239, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t240;
					let t249 = addrs_w(x19, t237);
					x20 = x17;
					let mut t250 = t237;
					loop {
						let t251 = clt_r(x20, x18);
						t250 = t250 & t251;
						if !any(&t250) { break; }
						let mut t252 = Z2;
						let t253 = ix_on(t250, t0);
						let t254 = ld_u64(x0b as *const u8, t253, 112);
						let t255: R<4>;
						let t256 = bits(&t250);
						if t256.count_ones() <= 2 {
							let t257 = words4(t254);
							let mut t258 = [0u32; 16];
							let mut t259 = t256;
							while t259 != 0 {
								let j = t259.trailing_zeros() as usize;
								t259 &= t259 - 1;
								let t260 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8);
								let t261: u64 = t260 as usize as u64;
								t258[j] = t261 as u32;
								t258[8 + j] = (t261 >> 32) as u32;
							}
							t255 = regs4(t258);
						} else {
							t255 = i2f5f39f1efc582e8(l, lid0, t250, t254);
						}
						i2d4adda9c378ce6a(l, lid0, t250, t255, 1u32);
						let t262 = i4f4379a5de1a28c0(l, lid0, t250, x0b, x0i, x1, x19, x20);
						let t263 = !t262;
						let t264 = t250 & t263;
						if any(&t264) {
							t252 = t252 | t264;
						}
						let t265: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t250[r], live[r]), t252[r])));
						if any(&t265) {
							let t266: R<2>;
							let t267 = bits(&t265);
							if t267.count_ones() <= 2 {
								let t268 = words4(x19);
								let t269 = words2(x20);
								let mut t270 = [0u32; 8];
								let mut t271 = t267;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j]);
									t270[j] = t272 as u32;
								}
								t266 = regs2(t270);
							} else {
								t266 = i3a9a1e2bf6fa96be(l, lid0, t265, x19, x20);
							}
							let t273: R<2>;
							let t274 = bits(&t265);
							if t274.count_ones() <= 2 {
								let t275 = words2(x1);
								let t276 = words2(x20);
								let t277 = words2(t266);
								let t278 = words4(x3);
								let t279 = words2(x4);
								let t280 = words2(x6);
								let mut t281 = [0u32; 8];
								let mut t282 = t274;
								while t282 != 0 {
									let j = t282.trailing_zeros() as usize;
									t282 &= t282 - 1;
									let t283 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t275[j], t276[j], t277[j] as i32, ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], t280[j]);
									t281[j] = t283;
								}
								t273 = regs2(t281);
							} else {
								t273 = i62f89217844e3b1c(l, lid0, t265, x0b, x0i, x1, x20, t266, x3, x4, x6);
							}
							x6 = bsl_r(t265, t273, x6);
							if x2 {
								res = bsl_r(t265, x6, res);
								live = live & !t265;
							}
						}
						let t284 = t250 & live;
						let t285 = x20;
						x20 = x20 - t284;
						t250 = t250 & live;
					}
					let t286 = t237 & live;
					if any(&t286) {
						res = bsl_r(t286, x6, res);
						live = live & !t286;
					}
				}
			}
			if any(&live) {
				let t287: R<2>;
				let t288 = bits(&live);
				if t288.count_ones() <= 2 {
					let mut t289 = [0u32; 8];
					let mut t290 = t288;
					while t290 != 0 {
						let j = t290.trailing_zeros() as usize;
						t290 &= t290 - 1;
						let t291: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t292 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t291);
						t289[j] = if t292 { u32::MAX } else { 0 };
					}
					t287 = regs2(t289);
				} else {
					t287 = i36af8b65c74b16d4(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t293 = !t287;
				let t294 = live & t293;
				{
					res = bsl_r(t294, t6, res);
					live = live & !t294;
				}
				if any(&live) {
					let t295 = ix_on(live, t0);
					let t296 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t295, 112);
					let t297: R<2>;
					let t298 = bits(&live);
					if t298.count_ones() <= 2 {
						let t299 = words4(t296);
						let t300 = words2(x5);
						let mut t301 = [0u32; 8];
						let mut t302 = t298;
						while t302 != 0 {
							let j = t302.trailing_zeros() as usize;
							t302 &= t302 - 1;
							let t303 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, t300[j], 2u32);
							t301[j] = t303;
						}
						t297 = regs2(t301);
					} else {
						t297 = iac98e9ce7091c25a(l, lid0, live, t296, x5, 2u32);
					}
					x21 = bsl_r(live, t297, x21);
					let t304 = ix_on(live, t0);
					let t305 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t304, 112);
					let t306: R<2>;
					let t307 = bits(&live);
					if t307.count_ones() <= 2 {
						let t308 = words4(t305);
						let t309 = words2(x5);
						let mut t310 = [0u32; 8];
						let mut t311 = t307;
						while t311 != 0 {
							let j = t311.trailing_zeros() as usize;
							t311 &= t311 - 1;
							let t312 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t308[8 + j] as u64) << 32 | t308[j] as u64) as usize as *const u8, t309[j], 3u32);
							t310[j] = t312;
						}
						t306 = regs2(t310);
					} else {
						t306 = iac98e9ce7091c25a(l, lid0, live, t305, x5, 3u32);
					}
					x22 = t306;
					let t313 = ix_on(live, t0);
					let t314 = ld_u64(x0b as *const u8, t313, 112);
					let t315: R<2>;
					let t316 = bits(&live);
					if t316.count_ones() <= 2 {
						let t317 = words4(t314);
						let t318 = words2(x21);
						let mut t319 = [0u32; 8];
						let mut t320 = t316;
						while t320 != 0 {
							let j = t320.trailing_zeros() as usize;
							t320 &= t320 - 1;
							let t321 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t317[8 + j] as u64) << 32 | t317[j] as u64) as usize as *const u8, t318[j]);
							t319[j] = vgetq_lane_u32::<0>(t321[0]);
						}
						t315 = regs2(t319);
					} else {
						t315 = icc4964c5f18c2c5d(l, lid0, live, t314, x21);
					}
					x23 = t315;
					let t322 = ix_on(live, t0);
					let t323 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t322, 112);
					let t324: R<2>;
					let t325 = bits(&live);
					if t325.count_ones() <= 2 {
						let t326 = words4(t323);
						let t327 = words2(x1);
						let mut t328 = [0u32; 8];
						let mut t329 = t325;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t326[8 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, t327[j]);
							t328[j] = if t330 { u32::MAX } else { 0 };
						}
						t324 = regs2(t328);
					} else {
						t324 = i263e13c2604cb973(l, lid0, live, t323, x1);
					}
					let mut t331 = Z2;
					let t332 = live & t324;
					let t333 = live & !t324;
					{
						let t334 = splat((-1i32) as u32);
						t331 = bsl_r(t332, t334, t331);
					}
					{
						let t335 = splat(1i32 as u32);
						t331 = bsl_r(t333, t335, t331);
					}
					x24 = t331;
					let t336: R<2>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let mut t338 = [0u32; 8];
						let mut t339 = t337;
						while t339 != 0 {
							let j = t339.trailing_zeros() as usize;
							t339 &= t339 - 1;
							let t340 = ife18e799b38e75b0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)));
							t338[j] = vgetq_lane_u32::<0>(t340[0]);
						}
						t336 = regs2(t338);
					} else {
						t336 = i818d8f54b485131b(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t336, x25);
					let t341: R<2>;
					let t342 = bits(&live);
					if t342.count_ones() <= 2 {
						let t343 = words2(x24);
						let t344 = words2(x25);
						let mut t345 = [0u32; 8];
						let mut t346 = t342;
						while t346 != 0 {
							let j = t346.trailing_zeros() as usize;
							t346 &= t346 - 1;
							let t347: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t348 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t347, t343[j] as i32, t344[j] != 0);
							t345[j] = if t348 { u32::MAX } else { 0 };
						}
						t341 = regs2(t345);
					} else {
						t341 = ieba21de73748c0d5(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t341;
					let t349: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t350: R<2>;
					let t351 = bits(&live);
					if t351.count_ones() <= 2 {
						let t352 = words2(t349);
						let t353 = words2(x25);
						let mut t354 = [0u32; 8];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t357 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t356, t352[j] as i32, t353[j] != 0);
							t354[j] = if t357 { u32::MAX } else { 0 };
						}
						t350 = regs2(t354);
					} else {
						t350 = ieba21de73748c0d5(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t349, x25);
					}
					x27 = t350;
					let t358 = ceq_r(x22, t7);
					let t359 = live & t358;
					if any(&t359) {
						let t360 = ceq_r(x21, t7);
						let t361 = !x27;
						let t362 = t360 | t361;
						let t363 = t359 & t362;
						{
							res = bsl_r(t363, t6, res);
							live = live & !t363;
						}
						let t364 = t359 & live;
						if any(&t364) {
							let t365 = ix_on(t364, t0);
							let t366 = ld_u64(x0b as *const u8, t365, 112);
							let t367 = i861fa077bfc2d100(l, lid0, t364, t366, x21);
							x29 = i840139ea1bf638e4(l, lid0, t364, t367.as_ptr() as *const u8, 0u32);
							let mut t368 = t364;
							loop {
								let t369 = cne_r(x29, t7);
								t368 = t368 & t369;
								if !any(&t368) { break; }
								let mut t370 = Z2;
								let t371 = i85d1088a9af8e9d0(l, lid0, t368, x0b, x0i, x1, x5, x21, x29);
								let t372 = !t371;
								let t373 = t368 & !t372;
								let mut t374: R<2> = t372;
								if any(&t373) {
									let t375 = ie2fec6210ead7e3a(l, lid0, t373, x0b, x0i, x1, x5, x29, -1i32);
									let t376 = !t375;
									t374 = bsl_r(t373, t376, t374);
								}
								let t377 = t368 & t374;
								if any(&t377) {
									t370 = t370 | t377;
								}
								let t378: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t370[r])));
								if any(&t378) {
									let t379: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t380: R<2>;
									let t381 = bits(&t378);
									if t381.count_ones() <= 2 {
										let t382 = words2(x1);
										let t383 = words2(x29);
										let t384 = words2(t379);
										let t385 = words4(x3);
										let t386 = words2(x4);
										let t387 = words2(x6);
										let mut t388 = [0u32; 8];
										let mut t389 = t381;
										while t389 != 0 {
											let j = t389.trailing_zeros() as usize;
											t389 &= t389 - 1;
											let t390 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t382[j], t383[j], t384[j] as i32, ((t385[8 + j] as u64) << 32 | t385[j] as u64) as usize as *const u8, t386[j], t387[j]);
											t388[j] = t390;
										}
										t380 = regs2(t388);
									} else {
										t380 = i62f89217844e3b1c(l, lid0, t378, x0b, x0i, x1, x29, t379, x3, x4, x6);
									}
									x6 = bsl_r(t378, t380, x6);
									if x2 {
										res = bsl_r(t378, x6, res);
										live = live & !t378;
									}
								}
								let t391 = t368 & live;
								let t392 = i840139ea1bf638e4(l, lid0, t391, t367.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t391, t392, x29);
								t368 = t368 & live;
							}
							let t393 = t364 & live;
							if any(&t393) {
								res = bsl_r(t393, x6, res);
								live = live & !t393;
							}
						}
					}
					if any(&live) {
						let t394 = ix_on(live, t0);
						let t395 = ld_u64(x0b as *const u8, t394, 112);
						let t396: R<4>;
						let t397 = bits(&live);
						if t397.count_ones() <= 2 {
							let t398 = words4(t395);
							let mut t399 = [0u32; 16];
							let mut t400 = t397;
							while t400 != 0 {
								let j = t400.trailing_zeros() as usize;
								t400 &= t400 - 1;
								let t401 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t398[8 + j] as u64) << 32 | t398[j] as u64) as usize as *const u8);
								let t402: u64 = t401 as usize as u64;
								t399[j] = t402 as u32;
								t399[8 + j] = (t402 >> 32) as u32;
							}
							t396 = regs4(t399);
						} else {
							t396 = i2f5f39f1efc582e8(l, lid0, live, t395);
						}
						x30 = t396;
						let t403 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t404 = Z2;
						let t405 = live & x26;
						let t406 = live & !x26;
						if any(&t405) {
							let t407 = ix_on(t405, t0);
							let t408 = ld_u64(x0b as *const u8, t407, 112);
							let t409: R<2>;
							let t410 = bits(&t405);
							if t410.count_ones() <= 2 {
								let t411 = words4(t408);
								let t412 = words2(x22);
								let mut t413 = [0u32; 8];
								let mut t414 = t410;
								while t414 != 0 {
									let j = t414.trailing_zeros() as usize;
									t414 &= t414 - 1;
									let t415 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j]);
									t413[j] = vgetq_lane_u32::<0>(t415[0]);
								}
								t409 = regs2(t413);
							} else {
								t409 = icc4964c5f18c2c5d(l, lid0, t405, t408, x22);
							}
							t404 = bsl_r(t405, t409, t404);
						}
						{
							t404 = bsl_r(t406, x23, t404);
						}
						x32 = bsl_r(live, t404, x32);
						let mut t416 = live;
						loop {
							let t417 = clt_r(x31, x32);
							t416 = t416 & t417;
							if !any(&t416) { break; }
							let mut t418 = Z2;
							i2d4adda9c378ce6a(l, lid0, t416, x30, 1u32);
							let t419 = ix_on(t416, t0);
							let t420 = ld_u64(x0b as *const u8, t419, 112);
							let t421 = ifd16ebe0544f57d1(l, lid0, t416, t420, x22, x31);
							let t422 = !t421;
							let t423 = t416 & !t422;
							let mut t424: R<2> = t422;
							if any(&t423) {
								let t425 = i85d1088a9af8e9d0(l, lid0, t423, x0b, x0i, x1, x5, x22, x31);
								let t426 = !t425;
								t424 = bsl_r(t423, t426, t424);
							}
							let t427 = t416 & !t424;
							let mut t428: R<2> = t424;
							if any(&t427) {
								let t429 = ie2fec6210ead7e3a(l, lid0, t427, x0b, x0i, x1, x5, x31, 1i32);
								let t430 = !t429;
								t428 = bsl_r(t427, t430, t428);
							}
							let t431 = t416 & t428;
							if any(&t431) {
								t418 = t418 | t431;
							}
							let t432: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t416[r], live[r]), t418[r])));
							if any(&t432) {
								let t433: R<2>;
								let t434 = bits(&t432);
								if t434.count_ones() <= 2 {
									let t435 = words2(x1);
									let t436 = words2(x31);
									let t437 = words2(x24);
									let t438 = words4(x3);
									let t439 = words2(x4);
									let t440 = words2(x6);
									let mut t441 = [0u32; 8];
									let mut t442 = t434;
									while t442 != 0 {
										let j = t442.trailing_zeros() as usize;
										t442 &= t442 - 1;
										let t443 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t435[j], t436[j], t437[j] as i32, ((t438[8 + j] as u64) << 32 | t438[j] as u64) as usize as *const u8, t439[j], t440[j]);
										t441[j] = t443;
									}
									t433 = regs2(t441);
								} else {
									t433 = i62f89217844e3b1c(l, lid0, t432, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t432, t433, x6);
								if x2 {
									res = bsl_r(t432, x6, res);
									live = live & !t432;
								}
							}
							let t444 = t416 & live;
							let t445 = x31;
							x31 = x31 - t444;
							t416 = t416 & live;
						}
						if any(&live) {
							let t446 = ceq_r(x21, t7);
							let t447 = !x27;
							let t448 = t446 | t447;
							let t449 = live & t448;
							{
								res = bsl_r(t449, x6, res);
								live = live & !t449;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t450 = live;
								loop {
									let t451 = cne_r(x33, t7);
									let t452 = cne_r(x33, x21);
									let t453 = t451 & t452;
									t450 = t450 & t453;
									if !any(&t450) { break; }
									let t454 = ix_on(t450, t0);
									let t455 = ld_u64(x0b as *const u8, t454, 112);
									let t456 = ief9a5e5d927dcf60(l, lid0, t450, t455, x33);
									let t457 = iota(0u32);
									let t458 = ix_on(t450, t457);
									let t459 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t458, 80);
									x33 = bsl_r(t450, t459, x33);
								}
								let t460 = ceq_r(x33, x21);
								let t461 = live & t460;
								if any(&t461) {
									x33 = x22;
									let mut t462 = t461;
									loop {
										let t463 = cne_r(x33, x21);
										t462 = t462 & t463;
										if !any(&t462) { break; }
										let mut t464 = Z2;
										let t465 = ix_on(t462, t0);
										let t466 = ld_u64(x0b as *const u8, t465, 112);
										let t467 = ief9a5e5d927dcf60(l, lid0, t462, t466, x33);
										x35 = 0u32;
										let t468: R<2>;
										let t469 = bits(&t462);
										if t469.count_ones() <= 2 {
											let mut t470 = [0u32; 8];
											let mut t471 = t469;
											while t471 != 0 {
												let j = t471.trailing_zeros() as usize;
												t471 &= t471 - 1;
												let t472: *const u8 = ((t467.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t473 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t472);
												t470[j] = t473;
											}
											t468 = regs2(t470);
										} else {
											t468 = i3236d08c000a06c2(l, lid0, t462, t467.as_ptr() as *const u8, 0u32);
										}
										x36 = t468;
										let mut t474 = t462;
										loop {
											let t475 = splat(x35);
											let t476 = clt_r(t475, x36);
											t474 = t474 & t476;
											if !any(&t474) { break; }
											let mut t477 = Z2;
											i2d4adda9c378ce6a(l, lid0, t474, x30, 1u32);
											let t478 = ix_on(t474, t0);
											let t479 = ld_u64(x0b as *const u8, t478, 112);
											let t480 = splat(x35);
											x37 = ib40858c6cd8936f6(l, lid0, t474, t479, t467.as_ptr() as *const u8, 0u32, t480);
											let t481 = ceq_r(x37, t7);
											let t482 = cge_r(x37, x23);
											let t483 = t481 | t482;
											let t484 = t474 & !t483;
											let mut t485: R<2> = t483;
											if any(&t484) {
												let t486 = ix_on(t484, t0);
												let t487 = ld_u64(x0b as *const u8, t486, 112);
												let t488 = iota(0u32);
												let t489 = ix_on(t484, t488);
												let t490 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t489, 80);
												let t491 = ifd16ebe0544f57d1(l, lid0, t484, t487, t490, x37);
												let t492 = !t491;
												t485 = bsl_r(t484, t492, t485);
											}
											let t493 = t474 & !t485;
											let mut t494: R<2> = t485;
											if any(&t493) {
												let t495 = i85d1088a9af8e9d0(l, lid0, t493, x0b, x0i, x1, x5, x21, x37);
												let t496 = !t495;
												t494 = bsl_r(t493, t496, t494);
											}
											let t497 = t474 & !t494;
											let mut t498: R<2> = t494;
											if any(&t497) {
												let t499 = ie2fec6210ead7e3a(l, lid0, t497, x0b, x0i, x1, x5, x37, -1i32);
												let t500 = !t499;
												t498 = bsl_r(t497, t500, t498);
											}
											let t501 = t474 & t498;
											if any(&t501) {
												t477 = t477 | t501;
											}
											let t502: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t474[r], live[r]), t477[r])));
											if any(&t502) {
												let t503: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t504: R<2>;
												let t505 = bits(&t502);
												if t505.count_ones() <= 2 {
													let t506 = words2(x1);
													let t507 = words2(x37);
													let t508 = words2(t503);
													let t509 = words4(x3);
													let t510 = words2(x4);
													let t511 = words2(x6);
													let mut t512 = [0u32; 8];
													let mut t513 = t505;
													while t513 != 0 {
														let j = t513.trailing_zeros() as usize;
														t513 &= t513 - 1;
														let t514 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t506[j], t507[j], t508[j] as i32, ((t509[8 + j] as u64) << 32 | t509[j] as u64) as usize as *const u8, t510[j], t511[j]);
														t512[j] = t514;
													}
													t504 = regs2(t512);
												} else {
													t504 = i62f89217844e3b1c(l, lid0, t502, x0b, x0i, x1, x37, t503, x3, x4, x6);
												}
												x6 = bsl_r(t502, t504, x6);
												if x2 {
													res = bsl_r(t502, x6, res);
													live = live & !t502;
												}
											}
											let t515 = t474 & live;
											let t516 = x35;
											x35 = x35.wrapping_add(1u32);
											t474 = t474 & live;
										}
										let t517: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t462[r], live[r]), t464[r])));
										if any(&t517) {
											let t518 = iota(0u32);
											let t519 = ix_on(t517, t518);
											let t520 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t519, 80);
											x33 = bsl_r(t517, t520, x33);
										}
										let t521 = t462 & live;
										t462 = t462 & live;
									}
									let t522 = t461 & live;
									if any(&t522) {
										res = bsl_r(t522, x6, res);
										live = live & !t522;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t523 = live;
									loop {
										let t524 = splat(x38);
										let t525 = clt_r(t524, x23);
										t523 = t523 & t525;
										if !any(&t523) { break; }
										let mut t526 = Z2;
										i2d4adda9c378ce6a(l, lid0, t523, x30, 1u32);
										let t527 = ix_on(t523, t0);
										let t528 = ld_u64(x0b as *const u8, t527, 112);
										let t529 = splat(x38);
										let t530 = ifd16ebe0544f57d1(l, lid0, t523, t528, x21, t529);
										let t531 = !t530;
										let t532 = t523 & !t531;
										let mut t533: R<2> = t531;
										if any(&t532) {
											let t534 = ix_on(t532, t0);
											let t535 = ld_u64(x0b as *const u8, t534, 112);
											let t536 = splat(x38);
											let t537 = ifd16ebe0544f57d1(l, lid0, t532, t535, x22, t536);
											t533 = bsl_r(t532, t537, t533);
										}
										let t538 = t523 & !t533;
										let mut t539: R<2> = t533;
										if any(&t538) {
											let t540 = splat(x38);
											let t541 = i85d1088a9af8e9d0(l, lid0, t538, x0b, x0i, x1, x5, x21, t540);
											let t542 = !t541;
											t539 = bsl_r(t538, t542, t539);
										}
										let t543 = t523 & !t539;
										let mut t544: R<2> = t539;
										if any(&t543) {
											let t545 = splat(x38);
											let t546 = ie2fec6210ead7e3a(l, lid0, t543, x0b, x0i, x1, x5, t545, -1i32);
											let t547 = !t546;
											t544 = bsl_r(t543, t547, t544);
										}
										let t548 = t523 & t544;
										if any(&t548) {
											t526 = t526 | t548;
										}
										let t549: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t523[r], live[r]), t526[r])));
										if any(&t549) {
											let t550: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t551: R<2>;
											let t552 = bits(&t549);
											if t552.count_ones() <= 2 {
												let t553 = words2(x1);
												let t554 = words2(t550);
												let t555 = words4(x3);
												let t556 = words2(x4);
												let t557 = words2(x6);
												let mut t558 = [0u32; 8];
												let mut t559 = t552;
												while t559 != 0 {
													let j = t559.trailing_zeros() as usize;
													t559 &= t559 - 1;
													let t560 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t553[j], x38, t554[j] as i32, ((t555[8 + j] as u64) << 32 | t555[j] as u64) as usize as *const u8, t556[j], t557[j]);
													t558[j] = t560;
												}
												t551 = regs2(t558);
											} else {
												let t561 = splat(x38);
												t551 = i62f89217844e3b1c(l, lid0, t549, x0b, x0i, x1, t561, t550, x3, x4, x6);
											}
											x6 = bsl_r(t549, t551, x6);
											if x2 {
												res = bsl_r(t549, x6, res);
												live = live & !t549;
											}
										}
										let t562 = t523 & live;
										let t563 = x38;
										x38 = x38.wrapping_add(1u32);
										t523 = t523 & live;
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

/// `cd_n`.
#[inline]
pub(super) unsafe fn id97af64fc56f8a79(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn id97b3361030aa52c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = ief1e61236c7f4f8c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ief1e61236c7f4f8c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `po_cheaper`.
#[inline]
pub(super) unsafe fn id97e938e9bdbf24a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<2>, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x2);
	let t1 = ceq_r(x0, x2);
	let t2 = lt64(x1, x3);
	let t3 = t1 & t2;
	res = t0 | t3;
	return res;
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn id9880e14d048917a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0d21aa6378918d48(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn id99151583d553e8f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x7 = lda_u32(t4, live);
	x8 = i20806e5a1a1214f9(l, lid0, live, x0, x4, x6);
	let t5: R<4>;
	let t6 = bits(&live);
	let t7 = words4(x0);
	let t8 = words2(x8);
	let t9 = words2(x7);
	let t10 = words2(x5);
	let mut t11 = [0u32; 16];
	let mut t12 = t6;
	while t12 != 0 {
		let j = t12.trailing_zeros() as usize;
		t12 &= t12 - 1;
		let t13 = ic8eea3aa1b823a87(l, lid0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], t9[j], t10[j]);
		t11[j] = vgetq_lane_u32::<0>(t13[0]);
		t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
	}
	t5 = regs4(t11);
	x9 = t5;
	res = x9;
	return res;
}

/// `merge_xpasses_again_inner`.
pub(super) unsafe fn id9a0a777d6db8c29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t7: R<2>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = regs2(t9);
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i5f5fda3f8d5031c6(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i4099ef71abfaffa2(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i4099ef71abfaffa2(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `i128_lt`.
pub(super) unsafe fn id9ca17cde85251c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 88);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}


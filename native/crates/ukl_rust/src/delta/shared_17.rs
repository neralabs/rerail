//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_line`.
pub(super) unsafe fn i5d0ac22400884ffa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: R<2>, x6: u64) {
	let mut x14: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x37, mut x39] = [Z2; 24];
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x34] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4u32);
	let t1 = t0 * x5;
	let t2 = splat((x1.wrapping_add(520usize) as *const u32).read_unaligned());
	let t3 = t2 + t1;
	let t4 = ix_on(live, t3);
	x7 = ld_u32(x1 as *const u8, t4, 1);
	let t5 = splat(1704u32);
	let t6 = t5 * x5;
	let t7 = splat(336u32);
	x8 = t7 + t6;
	let t8 = splat(16u32);
	let t9 = x7 + t8;
	let t10 = ix_on(live, t9);
	x9 = ld_u32(x1 as *const u8, t10, 1);
	let t11 = splat(20u32);
	let t12 = x7 + t11;
	let t13 = ix_on(live, t12);
	x10 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(36u32);
	let t15 = x7 + t14;
	let t16 = ix_on(live, t15);
	x11 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(40u32);
	let t18 = x7 + t17;
	let t19 = ix_on(live, t18);
	x12 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(416u32);
	let t21 = x8 + t20;
	let t22 = ix_on(live, t21);
	x13 = ld_u32(x2 as *const u8, t22, 1);
	let t23 = x8 + t20;
	let t24 = Z2;
	let t25 = words2(t23);
	stj_u32(live, t24, |j| (x2 as *mut u8).add(t25[j] as usize * 1));
	let t26 = ceq_r(x10, t24);
	let t27 = splat(5u32);
	let t28 = ceq_r(x10, t27);
	let t29 = t26 | t28;
	let t30 = splat(6u32);
	let t31 = ceq_r(x10, t30);
	let t32 = t29 | t31;
	let t33 = splat(24u32);
	let t34 = t33 * x11;
	let t35 = splat(2560u32);
	let t36 = t35 + t34;
	let t37 = splat(12u32);
	let t38 = t36 + t37;
	let t39 = ix_on(live, t38);
	let t40 = ld_u32(x1 as *const u8, t39, 1);
	let t41 = cne_r(t40, t24);
	let t42 = t32 | t41;
	let t43 = live & t42;
	if any(&t43) {
		let t44 = x8 + t8;
		let t45 = words2(t44);
		stj_u32(t43, t24, |j| (x2 as *mut u8).add(t45[j] as usize * 1));
		live = live & !t43;
	}
	if any(&live) {
		let t46 = i3e5d20ebe3d02d08(l, lid0, live, x0, x1, x3, x2, x5, x7);
		let t47 = iota(0u32);
		let t48 = ix_on(live, t47);
		let t49 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t48, 128);
		let t50 = ceq_r(t49, t24);
		let t51 = live & t50;
		{
			live = live & !t51;
		}
		if any(&live) {
			let t52 = splat(4294967295u32);
			let t53 = ceq_r(x9, t52);
			let mut t54 = Z4;
			let t55 = live & t53;
			let t56 = live & !t53;
			{
				let t57 = splat64(0u64);
				t54 = bsl_w(t55, t57, t54);
			}
			{
				let t58: R<2> = lo(x9);
				let t59 = shlv64(splat64(1u64), t58);
				t54 = bsl_w(t56, t59, t54);
			}
			x15 = t54;
			let t60 = splat(420u32);
			let t61 = x8 + t60;
			let t62 = ix_on(live, t61);
			let t63 = ld_u32(x2 as *const u8, t62, 1);
			x16 = cat_w(lo(t63), Z2);
			let t64 = eq64(x16, splat64(0u64));
			let t65 = live & t64;
			{
				let t66 = splat64(1u64);
				x16 = bsl_w(t65, t66, x16);
			}
			let t67 = splat64(0u64);
			x17 = t67;
			x18 = t67;
			x19 = t67;
			x20 = t67;
			x22 = t24;
			x23 = t24;
			x24 = t24;
			x25 = t24;
			x26 = t24;
			x27 = t24;
			x28 = t24;
			x29 = t24;
			if ((x6) != (0u64)) {
				i45a3b1fa6d0b1a77(l, lid0, live, x2, x8, x6, x5);
				x21 = t0;
			} else {
				let t68 = t46.as_ptr() as *const u8;
				let t69 = 0i32 != 0;
				x30 = iae88488a2813baf2(l, lid0, live, x0, t68, 0u32, x15, t24, &mut x18, &mut x26, x2, t69, &mut x23);
				let t70 = live & x30;
				let mut t71: R<2> = x30;
				if any(&t70) {
					let t72 = splat(1u32);
					let t73 = t46.as_ptr() as *const u8;
					let t74 = 0i32 != 0;
					let t75 = iae88488a2813baf2(l, lid0, t70, x0, t73, 0u32, x15, t72, &mut x19, &mut x27, x2, t74, &mut x24);
					t71 = bsl_r(t70, t75, t71);
				}
				x31 = t71;
				let t76 = !x30;
				let t77 = !x31;
				let t78 = t76 | t77;
				let t79 = live & t78;
				{
					let t80 = bits(&t79);
					if t80.count_ones() <= 2 {
						let t81 = words2(x8);
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							if464055420a9151c(l, lid0, splat(u32::MAX), x2, t81[j]);
						}
					} else {
						ie8d03947708eac90(l, lid0, t79, x2, x8);
					}
					x18 = bsl_w(t79, t67, x18);
					let t83 = splat(3u32);
					x21 = bsl_r(t79, t83, x21);
				}
				let t84 = live & !t78;
				if any(&t84) {
					let t85: R<2>;
					let t86 = bits(&t84);
					if t86.count_ones() <= 2 {
						let t87 = words2(x27);
						let t88 = words4(x19);
						let t89 = words2(x26);
						let t90 = words4(x18);
						let mut t91 = [0u32; 8];
						let mut t92 = t86;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i87327cd8dd0f58b9(l, lid0, splat(u32::MAX), t87[j], (t88[8 + j] as u64) << 32 | t88[j] as u64, t89[j], (t90[8 + j] as u64) << 32 | t90[j] as u64);
							t91[j] = if t93 { u32::MAX } else { 0 };
						}
						t85 = regs2(t91);
					} else {
						t85 = id97e938e9bdbf24a(l, lid0, t84, x27, x19, x26, x18);
					}
					x32 = t85;
					let mut t94 = Z2;
					let t95 = t84 & x32;
					let t96 = t84 & !x32;
					{
						let t97 = splat(1u32);
						t94 = bsl_r(t95, t97, t94);
					}
					{
						t94 = bsl_r(t96, t24, t94);
					}
					x33 = t94;
					let mut t98 = Z4;
					let t99 = t84 & x32;
					let t100 = t84 & !x32;
					{
						t98 = bsl_w(t99, x19, t98);
					}
					{
						t98 = bsl_w(t100, x18, t98);
					}
					x34 = t98;
					let mut t101 = Z2;
					let t102 = t84 & x32;
					let t103 = t84 & !x32;
					{
						t101 = bsl_r(t102, x27, t101);
					}
					{
						t101 = bsl_r(t103, x26, t101);
					}
					x35 = t101;
					let mut t104 = Z2;
					let t105 = t84 & x32;
					let t106 = t84 & !x32;
					{
						let t107 = splat(2u32);
						t104 = bsl_r(t105, t107, t104);
					}
					{
						let t108 = splat(1u32);
						t104 = bsl_r(t106, t108, t104);
					}
					x21 = bsl_r(t84, t104, x21);
					let t109 = splat(2u32);
					let t110 = ceq_r(x13, t109);
					let t111 = t84 & !t110;
					let mut t112: R<2> = t110;
					if any(&t111) {
						let t113 = shr64(x19, 16u64 as u32);
						let t114: R<4>;
						let t115 = bits(&t111);
						if t115.count_ones() <= 2 {
							let t116 = words4(t113);
							let t117 = words4(x16);
							let mut t118 = [0u32; 16];
							let mut t119 = t115;
							while t119 != 0 {
								let j = t119.trailing_zeros() as usize;
								t119 &= t119 - 1;
								let t120 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t116[8 + j] as u64) << 32 | t116[j] as u64, (t117[8 + j] as u64) << 32 | t117[j] as u64);
								let t121: u64 = t120;
								t118[j] = t121 as u32;
								t118[8 + j] = (t121 >> 32) as u32;
							}
							t114 = regs4(t118);
						} else {
							t114 = ifa48334e9f5ddb03(l, lid0, t111, t113, x16);
						}
						let t122 = ge64(t114, splat64(250u64));
						t112 = bsl_r(t111, t122, t112);
					}
					let t123 = t84 & t112;
					let mut t124: R<2> = t112;
					if any(&t123) {
						let t125 = splat(114704u32);
						let t126 = t125 * x5;
						let t127 = splat(320u32);
						let t128 = t127 + t126;
						let t129 = i94dd6a6ac529e07b(l, lid0, t123, x0, t46.as_ptr() as *const u8, 0u32, x15, x4, t128, x2);
						t124 = bsl_r(t123, t129, t124);
					}
					let t130 = t84 & t124;
					let mut t131: R<2> = t124;
					if any(&t130) {
						let t132 = t46.as_ptr() as *const u8;
						let t133 = 0i32 != 0;
						let t134 = iae88488a2813baf2(l, lid0, t130, x0, t132, 0u32, x15, t109, &mut x20, &mut x28, x2, t133, &mut x25);
						t131 = bsl_r(t130, t134, t131);
					}
					let t135 = t84 & t131;
					let mut t136: R<2> = t131;
					if any(&t135) {
						let t137: R<2>;
						let t138 = bits(&t135);
						if t138.count_ones() <= 2 {
							let t139 = words2(x28);
							let t140 = words4(x20);
							let t141 = words2(x35);
							let t142 = words4(x34);
							let mut t143 = [0u32; 8];
							let mut t144 = t138;
							while t144 != 0 {
								let j = t144.trailing_zeros() as usize;
								t144 &= t144 - 1;
								let t145 = i87327cd8dd0f58b9(l, lid0, splat(u32::MAX), t139[j], (t140[8 + j] as u64) << 32 | t140[j] as u64, t141[j], (t142[8 + j] as u64) << 32 | t142[j] as u64);
								t143[j] = if t145 { u32::MAX } else { 0 };
							}
							t137 = regs2(t143);
						} else {
							t137 = id97e938e9bdbf24a(l, lid0, t135, x28, x20, x35, x34);
						}
						t136 = bsl_r(t135, t137, t136);
					}
					let t146 = t84 & t136;
					{
						x33 = bsl_r(t146, t109, x33);
						x21 = bsl_r(t146, t27, x21);
					}
					let t147 = t46.as_ptr() as *const u8;
					let t148 = 1i32 != 0;
					let t149 = iae88488a2813baf2(l, lid0, t84, x0, t147, 0u32, x15, x33, &mut x17, &mut x29, x2, t148, &mut x22);
				}
			}
			let t150 = shr64(x17, 16u64 as u32);
			let t151 = x8 + t24;
			let t152 = words2(t151);
			stj_u64(live, t150, |j| (x2 as *mut u8).add(t152[j] as usize * 1));
			let t153 = shr64(x18, 16u64 as u32);
			let t154 = splat(8u32);
			let t155 = x8 + t154;
			let t156 = words2(t155);
			stj_u64(live, t153, |j| (x2 as *mut u8).add(t156[j] as usize * 1));
			let t157 = x8 + t8;
			let t158 = words2(t157);
			stj_u32(live, x21, |j| (x2 as *mut u8).add(t158[j] as usize * 1));
			let t159 = x8 + t11;
			let t160 = words2(t159);
			stj_u32(live, x22, |j| (x2 as *mut u8).add(t160[j] as usize * 1));
			let t161 = splat(44u32);
			let t162 = x7 + t161;
			let t163 = ix_on(live, t162);
			x36 = ld_u32(x1 as *const u8, t163, 1);
			let t164 = splat(48u32);
			x37 = x7 + t164;
			x38 = 0u32;
			let mut t165 = live;
			loop {
				let t166 = bits(&t165);
				if t166.count_ones() <= 2 {
					let mut t167 = t166;
					while t167 != 0 {
						let j = t167.trailing_zeros() as usize;
						t167 &= t167 - 1;
						let t168 = words2(x7);
						let mut x7_j: u32 = t168[j];
						let t169 = words2(x37);
						let mut x37_j: u32 = t169[j];
						let mut x38_j: u32 = x38;
						loop {
							if !(x38_j < (x1.wrapping_add((x7_j.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
							x37_j = x37_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x1.wrapping_add((x37_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
							let t170 = x38_j;
							x38_j = x38_j.wrapping_add(1u32);
						}
						let mut t171 = words2(x37);
						t171[j] = x37_j as u32;
						x37 = regs2(t171);
					}
					break;
				}
				let t172 = x7 + t33;
				let t173 = ix_on(t165, t172);
				let t174 = ld_u32(x1 as *const u8, t173, 1);
				let t175 = splat(x38);
				let t176 = clt_r(t175, t174);
				t165 = t165 & t176;
				if !any(&t165) { break; }
				let t177 = x37 + t154;
				let t178 = ix_on(t165, t177);
				let t179 = ld_u32(x1 as *const u8, t178, 1);
				let t180 = t0 * t179;
				let t181 = t154 + t180;
				let t182 = t0 * t181;
				let t183 = x37 + t182;
				x37 = bsl_r(t165, t183, x37);
				let t184 = t165 & live;
				let t185 = x38;
				x38 = x38.wrapping_add(1u32);
			}
			let t186 = x37 + t37;
			let t187 = ix_on(live, t186);
			let t188 = ld_u32(x1 as *const u8, t187, 1);
			let t189 = splat(16777216u32);
			x39 = t188 & t189;
			let t190 = x8 + t33;
			let t191 = i3ce5ca92d3ed72e5(l, lid0, live, x0, x1, x11, x12, x7, x2, t190, 1i32 != 0);
			let t192 = cne_r(t191, t24);
			let t193 = live & t192;
			if any(&t193) {
				let t194 = x8 + t33;
				let t195 = i3ce5ca92d3ed72e5(l, lid0, t193, x0, x1, x11, x12, x7, x2, t194, 0i32 != 0);
				let t196 = x8 + t8;
				let t197 = splat(3u32);
				let t198 = words2(t196);
				stj_u32(t193, t197, |j| (x2 as *mut u8).add(t198[j] as usize * 1));
			}
			let t199 = x7 + t161;
			let t200 = words2(t199);
			stj_u32(live, x36, |j| (x1 as *mut u8).add(t200[j] as usize * 1));
			let t201 = x37 + t37;
			let t202 = ix_on(live, t201);
			let t203 = ld_u32(x1 as *const u8, t202, 1);
			let t204 = t203 | x39;
			let t205 = words2(t201);
			stj_u32(live, t204, |j| (x1 as *mut u8).add(t205[j] as usize * 1));
		}
	}
}

/// `probe_of`.
pub(super) unsafe fn i5d3e5b9508453e67(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [u8; 208] {
	let mut x4 = [0u8; 208];
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	let t0 = ib9cfc5f245b6f12e(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 208); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(1u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(x2 as u64);
	let t1 = words4(x3);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x4.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(((t1[8 + j] as u64) << 32 | t1[j] as u64) as i64); }
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `house_hash_inner`.
pub(super) unsafe fn i5d5ab770c7e165e7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x15 = [[0u8; 32]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z2; 3];
	let mut x12 = Z4;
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
		x11 = i1985c62cc6a5e372(l, lid0, live, arg1, arg0, arg2);
		let t11 = ib982d6185cf64269(l, lid0, live, x11);
		let t12 = splat(t11);
		let t13 = cge_r(t0, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = splat64(x11 as usize as u64);
			let t16 = Z2;
			let t17 = i1c5ec8f209decd30(l, lid0, live, t15, t0, t16);
			let t18: R<2> = lo(t17);
			let t19 = splat64(arg0 as usize as u64);
			x12 = i09ae6b003498f218(l, lid0, live, t19, t18);
			let t20 = addrs_w(x12, live);
			let t21 = splat64(x11 as usize as u64);
			let t22 = splat(1u32);
			let t23 = i1c5ec8f209decd30(l, lid0, live, t21, t0, t22);
			x13 = lo(t23);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(2u32);
			let t26 = i1c5ec8f209decd30(l, lid0, live, t24, t0, t25);
			x14 = lo(t26);
			let t27 = words2(live);
			for j in 0..8 { if t27[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words2(t29);
			stj_u32(live, t28, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words2(t29);
			stj_u32(live, t31, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words2(t29);
			stj_u32(live, t33, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words2(t29);
			stj_u32(live, t35, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words2(t29);
			stj_u32(live, t37, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words2(t29);
			stj_u32(live, t39, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words2(t29);
			stj_u32(live, t41, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words2(t29);
			stj_u32(live, t43, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46 = x14 + t45;
			let t47 = splat(63u32);
			let t48 = t46 + t47;
			x16 = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32(-6))));
			x17 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x17);
				let t51 = clt_r(t50, x16);
				t49 = t49 & t51;
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words4(x12);
					let t54 = words2(x13);
					let t55 = words2(x14);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						i5ff0710f83c6c704(l, lid0, t57, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x17);
					}
				} else {
					i5933b9d96239eb6e(l, lid0, t49, x15.as_mut_ptr() as *const u8, 0u32, x12, x13, x14, x17);
				}
				let t58 = t49 & live;
				let t59 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = 0u32;
			loop {
				if !(x19 < 8u32) { break; }
				x20 = 0u32;
				loop {
					if !(x20 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<2> = R(core::array::from_fn(|r| vshlq_u32(t61[r], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x20)) & 31) as i32)))));
					let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(t62[r], vdupq_n_u32(255))));
					let t64: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x19)).wrapping_add(x20)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
					let t65 = words2(t64);
					stj_u8(live, t63, |j| (x18 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x20;
					x20 = x20.wrapping_add(1u32);
				}
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
}

/// `ch_list_of`.
pub(super) unsafe fn i5d69163e54acfd4b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	if ((x2) == (2u32)) {
		res = 3u32;
		return res;
	}
	if ((x2) == (3u32)) {
		res = 4u32;
		return res;
	}
	if ((x2) == (4u32)) {
		res = 5u32;
		return res;
	}
	if ((x2) == (5u32)) {
		res = 6u32;
		return res;
	}
	if ((x2) == (6u32)) {
		res = 7u32;
		return res;
	}
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		t0 = 1u32;
	} else {
		t0 = 2u32;
	}
	res = t0;
	return res;
}

/// `own_get`.
pub(super) unsafe fn i5de75ca0f8423b10(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 120);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = i1f0d9bc3a116b70c(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 120);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 120);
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

/// `enc_bits`.
#[inline]
pub(super) unsafe fn i5dff316fc1db7073(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i99da79998611ed9f(l, lid0, live, x0);
	res = 64u32.wrapping_sub(t0);
	return res;
}

/// `chains_count_items_inner`.
pub(super) unsafe fn i5dffad60e31c13e7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id298b33f7019bc12(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id298b33f7019bc12(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_group_work`.
pub(super) unsafe fn i5e07743418679495(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: *const u8, x5: u32, x6: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x6);
	let t2 = splat(2u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & !t3;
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
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x4 as usize as u64);
			let t12 = iota(x5);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, t4, t11, t12, t13);
		}
		let t14 = ix_on(t4, t6);
		let t15 = ld_u32(x4 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = words2(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ib7c12dc98e9d51e0(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			t16 = i4d09d2c046d1e3a3(l, lid0, t4, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		t5 = bsl_r(t4, t23, t5);
	}
	let t24 = live & t5;
	{
		let t25 = Z2;
		res = bsl_r(t24, t25, res);
		live = live & !t24;
	}
	if any(&live) {
		let t26 = Z2;
		x7 = t26;
		x8 = t26;
		let t27 = iota(x5);
		let t28 = ic62722e6e7455203(l, lid0, live, arg0, x1, x2, x4, t27, x3);
		let t29 = t28.as_ptr() as *const u8;
		x9 = i99d38810072213bd(l, lid0, live, t29, 0u32, x6, &mut x7, &mut x8);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x9, t30);
		let mut t32 = Z2;
		let t33 = live & t31;
		let t34 = live & !t31;
		{
			t32 = bsl_r(t33, x7, t32);
		}
		{
			t32 = bsl_r(t34, t26, t32);
		}
		let t35 = x8 + t32;
		res = bsl_r(live, t35, res);
		live = live & !live;
	}
	res
}

/// `ukl_stc_u32`.
pub(super) unsafe fn i5e2abd9e06a7ee54(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = ((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) & 3u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u32).write_unaligned(x2 as u32);
	} else {
		i4eeba803173490f2(l, lid0, live, x0, x1, x2, 32u32);
	}
}

/// `consolidate_sort_inner`.
pub(super) unsafe fn i5e516ba812a77489(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_16 = Z2;
	let mut x12_0 = Z4;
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t20 = ix_on(live, t13);
		let t21 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 48);
		let t22 = i64b0ec0dd58aa9b5(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t21, x10);
		let t23 = splat(4u32);
		let t24 = t23 * t22;
		let t25 = x12_16 + t24;
		let t26: R<2> = lo(t25);
		let t27 = x12_0 + cat_w(t26, Z2);
		sta_u32(t27, live, t0);
	}
}

/// `sk_label_remove`.
pub(super) unsafe fn i5e79fc73b24d01df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t1 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t2 = !t1;
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		x3 = i286f656df1121ce3(l, lid0, live, x0, x1);
		let t4 = ix_on(live, x3);
		x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t4, 16);
		let t5 = lt64(x2_w, x4);
		let mut t6 = Z4;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			t6 = bsl_w(t7, x2_w, t6);
		}
		{
			t6 = bsl_w(t8, x4, t6);
		}
		x2_w = t6;
		let t9 = ix_on(live, x3);
		let t10 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t9, 16);
		let t11 = ne64(t10, x1);
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = t11 | t12;
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = splat64(2u64) * x4;
			let t16 = t15 * x2_w;
			let t17 = x2_w * x2_w;
			let t18 = t16 - t17;
			let t19 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) - t18;
			let t20 = words4(t19);
			let t21 = bits(&live);
			if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t20[8 + j] as u64) << 32 | t20[j] as u64); }
			let t22 = ix_on(live, x3);
			let t23 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t22, 16);
			let t24 = t23 - x2_w;
			let t25 = words2(x3);
			stj_u64(live, t24, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t25[j] as usize * 16));
			let t26 = eq64(x4, x2_w);
			let t27 = live & t26;
			{
				let t28 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
				if any(&t27) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
		}
	}
}

/// `ukl_max`.
pub(super) unsafe fn i5e81ecd502428075(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `wave_source_count_items_n`.
#[inline]
pub(super) unsafe fn i5e985ed3fe41e709(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `runs_same`.
pub(super) unsafe fn i5eb7d00ccccb48d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x3 = 0u32;
	x4 = i41f7a573c6422e95(l, lid0, live, x0);
	't0: loop {
		if !(x3 < x4) { break; }
		let t1 = i6f40dc79b0e1cf37(l, lid0, live, x0, x1, x3);
		let t2 = i6f40dc79b0e1cf37(l, lid0, live, x0, x2, x3);
		if ((t1) != (t2)) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `runs_nets`.
#[inline]
pub(super) unsafe fn i5ec5b396dcd46c47(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `src_get`.
pub(super) unsafe fn i5ec7dafa6153cb4f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 192);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 192);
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
		let t16 = ia5b7d4da21a51c67(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 192);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 192);
			let t24 = ib22974c45b223b2c(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = id32b86ce211559fa(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `ch_pattern_hash`.
#[inline]
pub(super) unsafe fn i5ed37f2b5d2ace2c(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}

/// `rel_create`.
pub(super) unsafe fn i5ee4cb4d69e8beb0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i8eac44cf4742a1ab(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x8, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4 = x8 + t3;
			let t5 = splat64(0u64);
			let t6 = words2(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z2;
		let t8 = x8 + t7;
		let t9 = splat(x4);
		let t10 = words2(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12 = x8 + t11;
		let t13 = words2(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words2(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19 = x8 + t18;
		let t20 = splat(t17);
		let t21 = words2(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23 = x8 + t22;
		let t24 = splat(256u32);
		let t25 = x8 + t24;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i423a09ceaa830246(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = regs2(t28);
		} else {
			let t31 = i423a09ceaa830246(l, lid0, live, x6);
			t26 = splat(t31);
		}
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = words2(t23);
			let t34 = words2(t25);
			let t35 = words2(t26);
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ib1aa4692930c7f40(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], x3, x4, t35[j]);
			}
		} else {
			i1e129e640230e06e(l, lid0, live, x0, t23, t25, x3, x4, t26);
		}
		x10 = t7;
		x10 = splat(4u32);
		let t37 = splat(72u32);
		let t38 = x8 + t37;
		let t39 = x8 + t24;
		let t40 = splat(x4.wrapping_mul(776u32));
		let t41 = t39 + t40;
		let t42 = splat(6u32);
		i65137e85482f52db(l, lid0, live, x0, t38, t41, &mut x10, 1u32, t42);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_first_child`.
pub(super) unsafe fn i5ef3274d26c18235(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ibf112e3fa33cf74c(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `consolidate_encruns_items_inner`.
pub(super) unsafe fn i5f219a8c8c515de3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2ffaef4e2a9a988d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2ffaef4e2a9a988d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn i5f254c85d9d175fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_encwords_items_inner`.
pub(super) unsafe fn i5f3721ceaffc54cf(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i74dca5b7c086c34c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i74dca5b7c086c34c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_encruns_items_inner`.
pub(super) unsafe fn i5f411143bb015424(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id1724fbced14a698(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id1724fbced14a698(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_xpasses_more`.
pub(super) unsafe fn i5f5fda3f8d5031c6(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i09079509f58307b1(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i5f70eb002443962f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t8 & t2;
		if any(&t9) {
			let t10 = splat(4294967295u32);
			res = bsl_r(t2, t10, res);
			live = live & !t2;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		return res;
	}
	res
}

/// `made_text`.
pub(super) unsafe fn i5fbbf1cb85558746(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = 384u32.wrapping_add(16u32.wrapping_mul(x2));
	x5 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x0.wrapping_add((x4.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0 = i3fe142b93d45fd0e(l, lid0, live, x1, 328u32.wrapping_add(x5), 328u32.wrapping_add(x5).wrapping_add(x6));
	if any(&live) { core::ptr::copy(t0.as_ptr(), x3 as *mut u8, 24); }
	res = 1i32 != 0;
	return res;
}

/// `sha_block`.
pub(super) unsafe fn i5ff0710f83c6c704(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<2>; 64] = [Z2; 64];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 15];
	let mut live = splat(u32::MAX);
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		x8 = 0u32;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			if ((x10) < (x3)) {
				x11 = (x1.wrapping_add((x2.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32;
			} else {
				if ((x10) == (x3)) {
					x11 = 128u32;
				} else {
					x11 = 0u32;
				}
			}
			x8 = x8.wrapping_shl(8u32 as u32) | x11;
			let t0 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t1 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(x8);
		x6[t1] = t2;
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x12 = x3.wrapping_add(9u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	if (((x4).wrapping_add(1u32)) == (x12)) {
		let t4 = 14u64.wrapping_mul(4u64) as usize / 4;
		let t5 = splat(x3.wrapping_shr(29u32 as u32));
		x6[t4] = t5;
		let t6 = 15u64.wrapping_mul(4u64) as usize / 4;
		let t7 = splat(x3.wrapping_shl(3u32 as u32));
		x6[t6] = t7;
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t8 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t8], 7u32);
		let t10 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t11 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t10], 18u32);
		let t12 = t9 ^ t11;
		let t13 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t14: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t13][r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
		x14 = t12 ^ t14;
		let t15 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t15], 17u32);
		let t17 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t18 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t17], 19u32);
		let t19 = t16 ^ t18;
		let t20 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t20][r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
		x15 = t19 ^ t21;
		let t22 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t23 = x6[t22] + x14;
		let t24 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t25 = t23 + x6[t24];
		let t26 = t25 + x15;
		let t27 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t27] = t26;
		let t28 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	x16 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x21 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x22 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x23 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t29 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 6u32);
		let t30 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 11u32);
		let t31 = t29 ^ t30;
		let t32 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 25u32);
		x25 = t31 ^ t32;
		let t33 = x20 & x21;
		let t34 = !x20;
		let t35 = t34 & x22;
		x26 = t33 ^ t35;
		let t36 = x23 + x25;
		let t37 = t36 + x26;
		let t38 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t39 = t37 + t38;
		let t40 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = t39 + x6[t40];
		let t41 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 2u32);
		let t42 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 13u32);
		let t43 = t41 ^ t42;
		let t44 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 22u32);
		x28 = t43 ^ t44;
		let t45 = x16 & x17;
		let t46 = x16 & x18;
		let t47 = t45 ^ t46;
		let t48 = x17 & x18;
		x29 = t47 ^ t48;
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = x19 + x27;
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t49 = x27 + x28;
		x16 = t49 + x29;
		let t50 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t51 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t52 = t51 + x16;
	(x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t52[1]));
	let t53 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54 = t53 + x17;
	(x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t54[1]));
	let t55 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t56 = t55 + x18;
	(x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t56[1]));
	let t57 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t58 = t57 + x19;
	(x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t58[1]));
	let t59 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t60 = t59 + x20;
	(x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t60[1]));
	let t61 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t62 = t61 + x21;
	(x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t62[1]));
	let t63 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t64 = t63 + x22;
	(x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t64[1]));
	let t65 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t66 = t65 + x23;
	(x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t66[1]));
}

/// `wv_same`.
pub(super) unsafe fn i5ff93eb63dc1f382(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = iff65a2ae1240dfca(l, lid0, live, t5, t4, t6);
	let t7 = iafdd005d1fd8f8a5(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8 = ceq_r(t7, x9);
	let t9 = live & t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = i6ef72e7722b16952(l, lid0, t9, x1, x13);
		}
		let t17: R<2>;
		let t18 = bits(&t9);
		if t18.count_ones() <= 2 {
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x1, t19[j]);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			t17 = i6ef72e7722b16952(l, lid0, t9, x1, x8);
		}
		let t23 = ceq_r(t11, t17);
		t10 = bsl_r(t9, t23, t10);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t24 = live;
	loop {
		let t25: R<2>;
		let t26 = bits(&t24);
		if t26.count_ones() <= 2 {
			let t27 = words2(x8);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			t25 = i6ef72e7722b16952(l, lid0, t24, x1, x8);
		}
		let t31 = splat(x15);
		let t32 = clt_r(t31, t25);
		let t33 = t32 & x14;
		t24 = t24 & t33;
		if !any(&t24) { break; }
		let t34 = splat(x15);
		let t35 = if210923c833f34ea(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t34);
		let t36 = splat(x15);
		let t37 = if210923c833f34ea(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x10, x13, t36);
		let t38 = eq64(t35, t37);
		x14 = bsl_r(t24, t38, x14);
		let t39 = t24 & live;
		let t40 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `k0_total`.
pub(super) unsafe fn i6020f57824623ad6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(428u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u32(t5, live);
	return res;
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i6043c0ce46caf38a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_encsum_inner`.
pub(super) unsafe fn i604bd3afcc5aaf61(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i7ade6c3257ee762b(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `kill_rank`.
pub(super) unsafe fn i60602e4611bc1d82(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `delta_guard_inner`.
pub(super) unsafe fn i609859dd303f75a6(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a5: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a6: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a7: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a8: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a9: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a10: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a11: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5 = [0u8; 32];
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut x4 = Z4;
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
			let t4: R<4>;
			let t5 = bits(&live);
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, a0);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t4 = regs4(t6);
			x4 = t4;
			let t10 = addrs_w(x4, live);
			if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
			((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a1);
			((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a2);
			((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a3);
			((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(a4);
			((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(a5);
			((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(a6);
			((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(a7);
			((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(a8);
			x6 = 1i32 != 0;
			x7 = 0u32;
			loop {
				let mut t11: bool = x7 < a9;
				if t11 {
					t11 = x7 < 8u32;
				}
				if !t11 { break; }
				let t12 = x4 + splat64(320u64);
				let t13: [usize; 8] = core::array::from_fn(|j| t10[j].wrapping_add(320u64 as u64 as usize));
				let t14 = t12 + splat64(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
				let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64) as u64 as usize));
				let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
				x8 = cne_r(t16, t1);
				let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x8[r])));
				let t18 = splat(if (a10.wrapping_shr(x7 as u32) & 1u32) != 0u32 { 1 } else { 0 });
				let t19 = ceq_r(t17, t18);
				let t20 = t19 & live;
				if any(&t20) {
					x6 = 0i32 != 0;
				}
				let t21 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			if x6 {
				return;
			}
			x9 = 0u32;
			loop {
				if !(x9 < a11) { break; }
				x10 = 0u32;
				loop {
					if !(x10 < 32u32) { break; }
					(arg2.wrapping_add((x9.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(32u32).wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t22 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t23 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
	}
}

/// `src_item`.
pub(super) unsafe fn i60b7cd42badab747(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 312);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 312);
	let t5 = ief9a5e5d927dcf60(l, lid0, live, t2, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = t11 - t13;
		let t14: R<2>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = regs2(t16);
		} else {
			t14 = i20da1b892bfed53a(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20 = x6 + x7;
		let t21 = clt_r(x1, t20);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 312);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25 = ceq_r(t24, t23);
		let t26 = t21 | t25;
		let t27 = t7 & t26;
		if any(&t27) {
			let t28 = cge_r(x1, x6);
			(*x3) = bsl_r(t27, t28, *x3);
			let mut t29 = Z2;
			let t30 = t27 & (*x3);
			let t31 = t27 & !(*x3);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<2>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = words4(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = regs2(t39);
				} else {
					t36 = ied1a1717c6a5b3c8(l, lid0, t30, t35);
				}
				let t42 = t36 + x1;
				let t43 = t42 - x6;
				let t44: R<4>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = words4(t33);
					let t47 = words2(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[2]);
					}
					t44 = regs4(t48);
				} else {
					let t51 = splat(1u32);
					t44 = iafb2cfadabd7f763(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<2> = lo(t44);
				t29 = bsl_r(t30, t52, t29);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55 = t54 + x1;
				t29 = bsl_r(t31, t55, t29);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t27, t29, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t56 = words2(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t27;
		}
		let t57 = t7 & live;
		if any(&t57) {
			let t58 = x6 + x7;
			x1 = x1 - t58;
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 312);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = ief9a5e5d927dcf60(l, lid0, t57, t60, t62);
			let t64 = words2(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65 = t7 & live;
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `k0_pass_count_inner`.
pub(super) unsafe fn i60c290dc6ac520b3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 288]; 8];
	let mut x15 = [[0u8; 152]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x16] = [Z2; 4];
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
		let t11 = splat(4294967295u32);
		x13 = t11;
		let t12 = x11.as_mut_ptr() as *const u8;
		x14 = i43e436a9f37320ae(l, lid0, live, arg0, arg1, arg2, t0, t12, 0u32, &mut x12);
		let t13 = words2(live);
		for j in 0..8 { if t13[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
		let t14 = words2(live);
		for j in 0..8 { if t14[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t15 = Z2;
		let t16 = iota(0u32);
		let t17 = words2(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 152));
		let t18 = words2(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t19 = words2(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t19[j] as usize * 152));
		let t20 = words2(live);
		for j in 0..8 { if t20[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
		let t21 = splat64(0u64);
		let t22 = words2(t16);
		stj_u64(live, t21, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t22[j] as usize * 152));
		let t23 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t24 = words2(t16);
		stj_u8(live, t23, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t24[j] as usize * 152));
		let t25 = splat(0i32 as u32);
		let t26 = words2(t16);
		stj_u32(live, t25, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t26[j] as usize * 152));
		let t27 = x11.as_mut_ptr() as *const u8;
		let t28 = x15.as_mut_ptr() as *const u8;
		x16 = i1d0ecc8f7121e983(l, lid0, live, t27, 0u32, t28, 0u32, x14, &mut x13);
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x20 = i6416d751ff0676a5(l, lid0, live, x18);
		x21 = 0u32;
		loop {
			if !(x21 < 9u32) { break; }
			let t29 = ix_on(live, t16);
			let t30 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x21 as u64).wrapping_mul(4u64) as usize) as *const u8, t29, 152);
			let t31 = i447ab9bd3e9051b0(l, lid0, live, x20);
			let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(x21).wrapping_mul(4u32).wrapping_add(t31)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))));
			let t33 = words2(t32);
			stj_u32(live, t30, |j| (x17 as *mut u8).add(t33[j] as usize * 1));
			let t34 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t35 = cne_r(x16, t11);
		let t36 = live & t35;
		{
			let t37: R<2>;
			let t38 = bits(&t36);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x20);
					t39[j] = t41;
				}
				t37 = regs2(t39);
			} else {
				let t42 = i447ab9bd3e9051b0(l, lid0, t36, x20);
				t37 = splat(t42);
			}
			let t43: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))));
			let t44 = t37 + t43;
			let t45 = words2(t44);
			stj_u32(t36, t11, |j| (x17 as *mut u8).add(t45[j] as usize * 1));
		}
	}
}

/// `rg_of`.
pub(super) unsafe fn i60edf7a29f8d7168(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut R<2>, x3: &mut R<2>, x4: &mut R<2>) -> bool {
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(234881024u32);
	let t6 = t4 & t5;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vnegq_s32(vdupq_n_s32((25u32 & 31) as i32)))));
	let t7 = Z2;
	let t8 = ceq_r(x5, t7);
	let t9 = t8 & live;
	if any(&t9) {
		res = 0i32 != 0;
		return res;
	}
	x6 = x1;
	x7 = 0u32;
	loop {
		let t10 = splat(x7);
		let t11 = clt_r(t10, x5);
		let t12 = t11 & live;
		if !any(&t12) { break; }
		x6 = i7070d7e2f660838b(l, lid0, live, x0, x6);
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, x6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	res = i3da48f1230a6f698(l, lid0, live, x0, x1, x6, &mut (*x3), &mut (*x4));
	return res;
}

/// `po_joins`.
pub(super) unsafe fn i60f1dc78cb417d69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = id6083e0096e6dcb3(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = i655228825d41843c(l, lid0, live, t2, 26u32);
	let t4 = ne64(x3, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x1b as *const u8, t7, 128);
		let t9: R<4>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 25u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t9 = regs4(t12);
		} else {
			t9 = i655228825d41843c(l, lid0, t5, t8, 25u32);
		}
		let t16 = ne64(x3, t9);
		t6 = bsl_r(t5, t16, t6);
	}
	let t17 = live & t6;
	let mut t18: R<2> = t6;
	if any(&t17) {
		let t19 = ix_on(t17, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 128);
		let t21: R<4>;
		let t22 = bits(&t17);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, 27u32);
				let t27: u64 = t26 as u64;
				t24[j] = t27 as u32;
				t24[8 + j] = (t27 >> 32) as u32;
			}
			t21 = regs4(t24);
		} else {
			t21 = i655228825d41843c(l, lid0, t17, t20, 27u32);
		}
		let t28 = ne64(x3, t21);
		t18 = bsl_r(t17, t28, t18);
	}
	res = t18;
	return res;
}

/// `pcol_whole`.
pub(super) unsafe fn i60f50eb3de826f5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `runs_arity`.
#[inline]
pub(super) unsafe fn i61236e0dd72aa90f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `kill_place_pass`.
#[inline]
pub(super) unsafe fn i61293251d7a0c423(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ice860f928a9372d0(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = ifea1c13c539d0861(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}


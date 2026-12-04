//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xknown`.
pub(super) unsafe fn if9549e81fb373691(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i810d499c41928af9(l, lid0, live, x1, x2);
	x4 = (a0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	if ((x4) == (1u32)) {
		let t0 = i836b5d2101121677(l, lid0, live, x0, x2);
		let t1 = splat(4294967295u32);
		res = cne_r(t0, t1);
		return res;
	}
	let mut t2: bool = x4 == 2u32;
	if t2 {
		t2 = ((a0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == a1;
	}
	if t2 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = ib45829c242896b34(l, lid0, live, a0, x3);
	res = splat(if t3 { u32::MAX } else { 0 });
	return res;
}

/// `wv_hole`.
pub(super) unsafe fn if95e4e6dd2e959f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if736152a29a6eb13(l, lid0, live, x0);
	x3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		let t0: u32;
		if ((x4) == (0u32)) {
			t0 = 4294967295u32;
		} else {
			t0 = 0u32;
		}
		(x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `probe_next`.
pub(super) unsafe fn ifa0fd9df13f4070d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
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
			let t38 = if5e561875f91cac8(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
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
				let t48 = i59f38709b2d91b80(l, lid0, t41, t47, x0b.wrapping_add(16u64 as usize), x0i, x2);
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
				let t57 = i4ffa883fc754e496(l, lid0, t50, t52, t54, t56, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t58 = t50 & t57;
				if any(&t58) {
					let t59 = ix_on(t58, t4);
					let t60 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t59, 200);
					i9495b31cd8f4dbb3(l, lid0, t58, t60, 1u32);
					res = bsl_r(t58, x2, res);
					live = live & !t58;
				}
				let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t14[r])));
				if any(&t61) {
					let t62 = ix_on(t61, t4);
					let t63 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t62, 200);
					ia8fa35be53df36ef(l, lid0, t61, t63, 1u32);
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
						let t170 = if5e561875f91cac8(l, lid0, t161, t169, x0b.wrapping_add(16u64 as usize), x0i, x3, t164);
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
						let t185 = if5e561875f91cac8(l, lid0, t177, t184, x0b.wrapping_add(16u64 as usize), x0i, x3, t179);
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
							let t195 = i59f38709b2d91b80(l, lid0, t188, t194, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t189 = bsl_r(t188, t195, t189);
						}
						let t196 = t177 & t189;
						if any(&t196) {
							let t197 = ix_on(t196, t66);
							let t198 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t197, 200);
							i9495b31cd8f4dbb3(l, lid0, t196, t198, 1u32);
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
							let t206 = i4ffa883fc754e496(l, lid0, t199, t201, t203, t205, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t207 = t199 & t206;
							if any(&t207) {
								let t208 = ix_on(t207, t66);
								let t209 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t208, 200);
								i9495b31cd8f4dbb3(l, lid0, t207, t209, 1u32);
								res = bsl_r(t207, x3, res);
								live = live & !t207;
							}
							let t210: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t199[r], live[r]), t72[r])));
							if any(&t210) {
								let t211 = ix_on(t210, t66);
								let t212 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t211, 200);
								ia8fa35be53df36ef(l, lid0, t210, t212, 1u32);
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
					i12a48d207e5ba241(l, lid0, t220, x0b, x0i, t222);
				}
			}
		}
		let t223 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn ifa46a9c4b99a643c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x3);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		x4_44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
		let t7 = ix_on(t0, t5);
		x4_48 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48) as *const u8, t7, 80);
		let t8 = ix_on(t0, t5);
		x4_52 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52) as *const u8, t8, 80);
		let t9 = splat(x2);
		let t10 = cge_r(t9, x4_44);
		let t11 = t0 & t10;
		{
			let t12 = splat(x2);
			let t13 = clt_r(t12, x4_48);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, x3, t14);
			}
			{
				t14 = bsl_r(t16, t1, t14);
			}
			res = bsl_r(t11, t14, res);
			live = live & !t11;
		}
		let t17 = t0 & live;
		if any(&t17) {
			x3 = x4_52;
		}
		let t18 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}

/// `sk_label_add`.
pub(super) unsafe fn ifa49ba47416eaa35(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i19fcaa672e9c3893(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if1e07663626b592f(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `plan_lines_fold_items_n`.
#[inline]
pub(super) unsafe fn ifa8118d9fab40c17(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `src_written`.
pub(super) unsafe fn ifa83f7d732412d41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: bool = false;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = a0;
	x2 = 1i32 != 0;
	x3 = 0u32;
	loop {
		if !(x3 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x4 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x3);
		let mut t0: bool = x2;
		if t0 {
			let mut t1: bool = x4 == 8u32;
			if !t1 {
				t1 = x4 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x4 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x4 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x2 = t0;
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	x5 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	x6 = 0i32 != 0;
	x7 = 0u32;
	loop {
		if !(x7 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x6;
		if !t5 {
			let t6 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x7);
			t5 = t6 == 32u32;
		}
		x6 = t5;
		let t7 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t8: bool = x2;
	if t8 {
		t8 = x5 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x5 == 2u32;
		if t10 {
			t10 = x6;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		t11 = (x1.wrapping_add(0usize) as *const u32).read_unaligned() <= 16u32;
	}
	res = t11;
	return res;
}

/// `st_view`.
#[inline]
pub(super) unsafe fn ifb066e14d7cc12e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `entry_col`.
pub(super) unsafe fn ifb0d6a70d95b3f3a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = splat(2u32);
	let t2 = t1 * x1;
	let t3: R<2> = lo(t2);
	let t4 = t0 + cat_w(t3, Z2);
	res = lda_u16(t4, live);
	return res;
}

/// `state_live`.
pub(super) unsafe fn ifb4fe82a4a368ba3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = i46e8369a64d201c9(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `uglycl_gate_run_items_inner`.
pub(super) unsafe fn ifb5469049bfd0151(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8c42ab8d187c551f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8c42ab8d187c551f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_net`.
#[inline]
pub(super) unsafe fn ifb57c48b9450edad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = i324276ec227befc0(l, lid0, live, x0, t0);
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn ifb775c7899067a58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i6480e056465cad7e(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i6480e056465cad7e(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `wv_match_bound`.
pub(super) unsafe fn ifb8a3b91482cdae0(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = i1d307324dcf4171d(l, lid0, x0, x1, x2, x3, x4, x5);
	x7 = lo(x6);
	let t0 = shr64(x6, 32u64 as u32);
	x8 = lo(t0);
	x9 = Z2;
	let t1 = splat(1u32);
	let t2 = ceq_r(x8, t1);
	{
		res = bsl_r(t2, t1, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(3u32);
		let t4 = ceq_r(x8, t3);
		let t5 = live & t4;
		if any(&t5) {
			let t6: R<2>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i920e942b95977ca7(l, lid0, splat(u32::MAX), x1);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i920e942b95977ca7(l, lid0, t5, x1);
				t6 = splat(t11);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t12 = splat(2u32);
			let t13 = ceq_r(x8, t12);
			let t14 = live & t13;
			{
				let t15: R<2>;
				let t16 = bits(&t14);
				if t16.count_ones() <= 2 {
					let t17 = words2(x7);
					let mut t18 = [0u32; 8];
					let mut t19 = t16;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), x1, t17[j]);
						t18[j] = vgetq_lane_u32::<0>(t20[0]);
					}
					t15 = regs2(t18);
				} else {
					let t21 = splat64(x1 as usize as u64);
					t15 = i72547d548afc46df(l, lid0, t14, t21, x7);
				}
				x10 = t15;
				let mut t22 = t14;
				loop {
					let t23 = splat(4294967295u32);
					let t24 = cne_r(x10, t23);
					t22 = t22 & t24;
					if !any(&t22) { break; }
					let t25 = x9;
					x9 = x9 - t22;
					let t26 = t22 & live;
					let t27: R<2>;
					let t28 = bits(&t26);
					if t28.count_ones() <= 2 {
						let t29 = words2(x7);
						let t30 = words2(x10);
						let mut t31 = [0u32; 8];
						let mut t32 = t28;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), x1, t29[j], t30[j]);
							t31[j] = vgetq_lane_u32::<0>(t33[0]);
						}
						t27 = regs2(t31);
					} else {
						let t34 = splat64(x1 as usize as u64);
						t27 = ib76dbaa90689c1a3(l, lid0, t26, t34, x7, x10);
					}
					x10 = t27;
				}
			}
			res = bsl_r(live, x9, res);
			live = live & !live;
		}
	}
	res
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `gone_one`.
pub(super) unsafe fn ifbf7c7d56ed73c2c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2>;
	if ((x5) != (0u32)) {
		t0 = i0566ee45851f1e2e(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i76ba62ef6f89f1f9(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `sk_page_remove`.
pub(super) unsafe fn ifbf9035fa4b2c381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z4;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_w(t10, x2_w, t9);
		}
		{
			t9 = bsl_w(t11, x4, t9);
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = words4(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z2;
			let t24 = words2(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<2> = lo(x2_w);
			let t26 = t23 - t25;
			let t27 = words2(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z2;
			let t31 = words2(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z2;
			let t33 = ceq_r(t30, t32);
			let t34 = live & t33;
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `fx_n`.
pub(super) unsafe fn ifc0c6880d9b9385d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = splat(8u32);
	let t4 = t3 * x1;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7 = splat(4u32);
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t2 + cat_w(t9, Z2);
	res = lda_u32(t10, live);
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn ifc126db09d5a6d0f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = i28cd41d04e698da9(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `wv_px_chain`.
pub(super) unsafe fn ifc2dc792248371e5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = id0261111f972eda2(l, lid0, live, x0, 520u32, x1);
	} else {
		t0 = id0261111f972eda2(l, lid0, live, x0, 528u32, x1.wrapping_sub(x2));
	}
	res = t0;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ifc56bd0ba8570b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = i73e42819266dde6d(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `wave_gate_lowest_items_inner`.
pub(super) unsafe fn ifc6c0e9afde5720b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae8bbbbdcee838e6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae8bbbbdcee838e6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `atoms_of`.
pub(super) unsafe fn ifcad5b58eb78c146(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `rec_b`.
#[inline]
pub(super) unsafe fn ifd164391b4825da7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `state_live`.
pub(super) unsafe fn ifd16ebe0544f57d1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = i8f21f7a4087aa8cf(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `merge_xpasses_items_inner`.
pub(super) unsafe fn ifd48a9b0181774af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4099ef71abfaffa2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4099ef71abfaffa2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ranged_get`.
pub(super) unsafe fn ifd4caa56b51b686f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = ie0ed307f4b175115(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i858d8ff0e83197a8(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `atoms_set`.
#[inline]
pub(super) unsafe fn ifd980862627f80c9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) {
	let mut live = splat(u32::MAX);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `runs_diff`.
pub(super) unsafe fn ifdb3816370b19eb4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	if532d5805b2f1cbc(l, lid0, live, x0, x1, x2);
}

/// `state_end`.
pub(super) unsafe fn ifdbc22b1ff5e4746(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i73e42819266dde6d(l, lid0, live, x0, x1);
		t0 = (t1.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn ifdd8b38b53c3bef1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i1e5b5188ef48fa5e(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i1e5b5188ef48fa5e(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `wv_own_set_chain`.
pub(super) unsafe fn ife18e799b38e75b0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(40usize).wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, a0, a1, 0u32);
	x1 = (a0.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = i62155d9512bf46fa(l, lid0, live, a2, x1);
	let t2: u32 = (a2.wrapping_add((t1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x2 = ice037572c33bfb1c(l, lid0, live, a2, x1, t2);
	let t3 = if0a5a4c89b79c623(l, lid0, live, a2, x2);
	let mut t4: bool = t3 != 6u32;
	if !t4 {
		t4 = i6e4935fbf878fea9(l, lid0, live, a2, x2);
	}
	if t4 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t5 = i363b06b5ed58c25c(l, lid0, live, a2, x2);
	x3 = i2b9699e1792e407b(l, lid0, live, a3, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, t6, t8);
	}
	if any(&t10) {
		let t11: R<2>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = words2(x3);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(40usize), t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(a3 as usize as u64);
			t11 = i733c711fdad5643c(l, lid0, t10, t17, x0.wrapping_add(40usize), x3);
		}
		t8 = bsl_r(t10, t11, t8);
	}
	x4 = t8;
	let t18 = cne_r(x4, t6);
	let t19 = live & t18;
	let mut t20: R<2> = t18;
	if any(&t19) {
		let t21 = splat(a4.wrapping_mul(8u32));
		let t22 = t21 + x4;
		let t23: R<2>;
		let t24 = bits(&t19);
		if t24.count_ones() <= 2 {
			let t25 = words2(t22);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), a3, t25[j]);
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t23 = regs2(t26);
		} else {
			let t29 = splat64(a3 as usize as u64);
			t23 = i8012ae76150c141c(l, lid0, t19, t29, t22);
		}
		t20 = bsl_r(t19, t23, t20);
	}
	res = t20;
	return res;
}

/// `po_group_walk`.
pub(super) unsafe fn ife24992a45049e59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x10: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x5, mut x6, mut x11, mut x12, mut x13, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 10];
	let [mut x7, mut x8, mut x9, mut x16, mut x21, mut x22, mut x23, mut x24] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = ic9fb086fe5f7ba05(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = Z2;
	x6 = t0;
	let t1 = ied5914bc243abef0(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = live & t1;
	{
		let t3 = splat64(18446744073709551615u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2> = lo(x2);
		let t5 = shlv64(splat64(1u64), t4);
		x7 = x3 | t5;
		x8 = x4;
		let t6 = splat64(0u64);
		x9 = t6;
		x10 = 0u32;
		let mut t7 = live;
		loop {
			let t8 = iota(x1i);
			let t9 = ix_on(t7, t8);
			let t10 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t9, 64);
			let t11 = splat(x10);
			let t12 = clt_r(t11, t10);
			t7 = t7 & t12;
			if !any(&t7) { break; }
			let mut t13 = Z2;
			let t14 = splat(4294967295u32);
			x11 = t14;
			x12 = t14;
			x13 = t0;
			x14 = t0;
			let t15 = splat(x10);
			let t16 = ceq_r(t15, x2);
			let t17 = shr64(x3, (x10 as u64) as u32);
			let t18 = splat(1u32);
			let t19 = lo(t17) & t18;
			let t20 = ne64(cat_w(t19, Z2), splat64(0u64));
			let t21 = t16 | t20;
			let t22 = t7 & !t21;
			let mut t23: R<2> = t21;
			if any(&t22) {
				let t24 = splat(x10);
				let t25 = i9a55abe1162de748(l, lid0, t22, x0, x1b, x1i, t24);
				let t26 = !t25;
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = t7 & !t23;
			let mut t28: R<2> = t23;
			if any(&t27) {
				let t29 = splat(x10);
				let t30 = ied5914bc243abef0(l, lid0, t27, x0, x1b, x1i, t29);
				t28 = bsl_r(t27, t30, t28);
			}
			let t31 = t7 & !t28;
			let mut t32: R<2> = t28;
			if any(&t31) {
				let t33 = splat(x10);
				let t34 = if88781f810fdb086(l, lid0, t31, x0, x1b, x1i, t33, &mut x11, &mut x12);
				let t35 = ceq_r(t34, t14);
				t32 = bsl_r(t31, t35, t32);
			}
			let t36 = t7 & t32;
			if any(&t36) {
				t13 = t13 | t36;
			}
			let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t13[r])));
			if any(&t37) {
				let t38 = splat(x10);
				let t39 = if1f4199c45f5fdfe(l, lid0, t37, x0, x1b, x1i, t38, x7, &mut x13);
				let t40 = ceq_r(x13, t0);
				let t41 = t37 & t40;
				if any(&t41) {
					t13 = t13 | t41;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t13[r])));
				if any(&t42) {
					x15 = 0u32;
					let mut t43 = t42;
					loop {
						let t44 = splat(x15);
						let t45 = clt_r(t44, x5);
						t43 = t43 & t45;
						if !any(&t43) { break; }
						x16 = splat64(0i64 as u64);
						let t46 = i4ec000103e886063(l, lid0, t43, x0, x1b, x1i, x2, x15, &mut x16);
						let t47 = ceq_r(t46, t18);
						let t48 = t43 & t47;
						let mut t49: R<2> = t47;
						if any(&t48) {
							let t50 = i14edca7021cd8e9a(l, lid0, t48, x0, x1b, x1i, x16, x3);
							let t51 = !t50;
							t49 = bsl_r(t48, t51, t49);
						}
						let t52 = t43 & t49;
						let mut t53: R<2> = t49;
						if any(&t52) {
							let t54 = ie217abb7b807c130(l, lid0, t52, x0, x1b, x1i, x10, x16);
							let t55 = !t54;
							t53 = bsl_r(t52, t55, t53);
						}
						let t56 = t43 & t53;
						{
							x14 = bsl_r(t56, t18, x14);
						}
						let t57 = t43 & live;
						let t58 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t59 = cne_r(x14, t0);
					let t60 = t42 & t59;
					if any(&t60) {
						t13 = t13 | t60;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t13[r])));
					if any(&t61) {
						let t62 = cne_r(x12, t14);
						let mut t63 = Z2;
						let t64 = t61 & t62;
						let t65 = t61 & !t62;
						{
							t63 = bsl_r(t64, x12, t63);
						}
						{
							t63 = bsl_r(t65, x11, t63);
						}
						x17 = t63;
						let t66 = ceq_r(x17, t14);
						let t67 = t61 & t66;
						if any(&t67) {
							t13 = t13 | t67;
						}
						let t68: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t61[r], live[r]), t13[r])));
						if any(&t68) {
							let t69 = splat(x10);
							x18 = if1f4199c45f5fdfe(l, lid0, t68, x0, x1b, x1i, t69, x3, &mut x13);
							let t70 = ceq_r(x18, t0);
							let t71 = t68 & t70;
							if any(&t71) {
								t13 = t13 | t71;
							}
							let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t68[r], live[r]), t13[r])));
							if any(&t72) {
								x19 = t0;
								x20 = t0;
								x21 = t6;
								let t73 = splat(x10);
								let t74 = ic9fb086fe5f7ba05(l, lid0, t72, x0, x1b, x1i, t73);
								x22 = ic6fe18415dee801c(l, lid0, t72, t74, x18, &mut x19);
								x23 = ib340fd9fe66808b6(l, lid0, t72, a0, x17, x22, x19, &mut x21);
								let t75: R<4>;
								let t76 = bits(&t72);
								if t76.count_ones() <= 2 {
									let t77 = words2(x17);
									let mut t78 = [0u32; 16];
									let mut t79 = t76;
									while t79 != 0 {
										let j = t79.trailing_zeros() as usize;
										t79 &= t79 - 1;
										let t80 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t77[j], 0u64, 0u32);
										t78[j] = vgetq_lane_u32::<0>(t80[0]);
										t78[8 + j] = vgetq_lane_u32::<0>(t80[2]);
									}
									t75 = regs4(t78);
								} else {
									t75 = i977548d325894b7d(l, lid0, t72, a0, x17, t6, t0);
								}
								let t81 = splat(x10);
								x24 = ia6bed0cc4fef9089(l, lid0, t72, x0, x1b, x1i, t81, x17, x18, t75, &mut x20);
								let t82 = lt64(x24, x8);
								let t83 = t72 & t82;
								{
									x8 = bsl_w(t83, x24, x8);
								}
								let t84: R<4>;
								let t85 = bits(&t72);
								if t85.count_ones() <= 2 {
									let t86 = words4(x9);
									let t87 = words4(x23);
									let mut t88 = [0u32; 16];
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t86[8 + j] as u64) << 32 | t86[j] as u64, (t87[8 + j] as u64) << 32 | t87[j] as u64);
										let t91: u64 = t90;
										t88[j] = t91 as u32;
										t88[8 + j] = (t91 >> 32) as u32;
									}
									t84 = regs4(t88);
								} else {
									t84 = i439aef31cc1a78b9(l, lid0, t72, x9, x23);
								}
								x9 = bsl_w(t72, t84, x9);
								x6 = bsl_r(t72, t18, x6);
							}
						}
					}
				}
			}
			let t92 = t7 & live;
			let t93 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t94 = cne_r(x6, t0);
		let mut t95 = Z4;
		let t96 = live & t94;
		let t97 = live & !t94;
		if any(&t96) {
			let t98: R<4>;
			let t99 = bits(&t96);
			if t99.count_ones() <= 2 {
				let t100 = words4(x9);
				let mut t101 = [0u32; 16];
				let mut t102 = t99;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ice0ab666fb82e7e9(l, lid0, splat(u32::MAX), (t100[8 + j] as u64) << 32 | t100[j] as u64, 65536u64);
					let t104: u64 = t103;
					t101[j] = t104 as u32;
					t101[8 + j] = (t104 >> 32) as u32;
				}
				t98 = regs4(t101);
			} else {
				let t105 = splat64(65536u64);
				t98 = i2854e9782280abb1(l, lid0, t96, x9, t105);
			}
			let t106: R<4>;
			let t107 = bits(&t96);
			if t107.count_ones() <= 2 {
				let t108 = words4(x8);
				let t109 = words4(t98);
				let mut t110 = [0u32; 16];
				let mut t111 = t107;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t108[8 + j] as u64) << 32 | t108[j] as u64, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					let t113: u64 = t112;
					t110[j] = t113 as u32;
					t110[8 + j] = (t113 >> 32) as u32;
				}
				t106 = regs4(t110);
			} else {
				t106 = i439aef31cc1a78b9(l, lid0, t96, x8, t98);
			}
			t95 = bsl_w(t96, t106, t95);
		}
		{
			let t114 = splat64(18446744073709551615u64);
			t95 = bsl_w(t97, t114, t95);
		}
		res = bsl_w(live, t95, res);
		live = live & !live;
	}
	res
}

/// `extra_col`.
pub(super) unsafe fn ife423366230c8253(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 32u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = (x0.wrapping_add((64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64) as usize) as *const u8).read_unaligned() as u32;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `k0_pass_place_items_n`.
pub(super) unsafe fn ife6d16f2ab6a1b66(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i9df818d002f3de21(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
}

/// `wv_known_mask`.
pub(super) unsafe fn ife986f66a3317ca9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let t3 = words4(x0);
			let t4 = words2(x1);
			let mut t5 = [0u32; 8];
			let mut t6 = t2;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8, t4[j]);
				t5[j] = t7;
			}
			t1 = regs2(t5);
		} else {
			t1 = icbe997ebadc373c4(l, lid0, t0, x0, x1);
		}
		let t8 = splat(x3);
		let t9 = clt_r(t8, t1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words2(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], x3);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat(x3);
			t10 = ia1359a0fdae0f49b(l, lid0, t0, x1, t16);
		}
		let t17: R<2>;
		let t18 = bits(&t0);
		if t18.count_ones() <= 2 {
			let t19 = words4(x0);
			let t20 = words2(t10);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = if t23 { u32::MAX } else { 0 };
			}
			t17 = regs2(t21);
		} else {
			t17 = i6fc59f1b4ef46230(l, lid0, t0, x0, t10);
		}
		let t24 = t0 & t17;
		{
			let t25 = splat(1u32.wrapping_shl(x3 as u32));
			let t26 = x2 | t25;
			x2 = bsl_r(t24, t26, x2);
		}
		let t27 = t0 & live;
		let t28 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `ukl_atomic_cas`.
pub(super) unsafe fn ife9d57c6dc79fc4e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4))]);
	return res;
}

/// `kill_place`.
pub(super) unsafe fn ifea1c13c539d0861(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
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
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x6 = x4.wrapping_mul(16u32);
	x7 = x5.checked_div(x6).unwrap_or(0).wrapping_mul(x6);
	x8 = x5.checked_div(x4).unwrap_or(0).wrapping_mul(x4);
	x9 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned();
	x10 = x7.wrapping_add(x5.wrapping_sub(x8));
	let t0: u32;
	if (((x3).wrapping_sub(x7)) < (x6)) {
		t0 = x3;
	} else {
		t0 = x7.wrapping_add(x6);
	}
	x11 = t0;
	x12 = x7;
	't1: loop {
		if !(x12 < x11) { break; }
		't2: {
			if ((x12) == (x8)) {
				break 't2;
			}
			x13 = x12;
			let t3: u32;
			if (((x11).wrapping_sub(x12)) < (x4)) {
				t3 = x11;
			} else {
				t3 = x12.wrapping_add(x4);
			}
			x14 = t3;
			loop {
				if !(x13 < x14) { break; }
				x15 = x13.wrapping_add(x14).checked_div(2u32).unwrap_or(0);
				let t4: u32 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x15)) as u64) as usize) as *const u32).read_unaligned();
				let t5 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, t4, x9);
				if t5 {
					x13 = x15.wrapping_add(1u32);
				} else {
					x14 = x15;
				}
			}
			x10 = x10.wrapping_add(x13.wrapping_sub(x12));
		}
		x12 = x12.wrapping_add(x4);
	}
	res = x10;
	return res;
}

/// `px_at`.
#[inline]
pub(super) unsafe fn ifecf60dd9925c101(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 328u32.wrapping_add(4u32.wrapping_mul(x0));
	return res;
}

/// `state_end`.
pub(super) unsafe fn ifee354f3b36d2602(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((x1) == (4294967295u32)) {
		t0 = Z2;
	} else {
		let t1 = i4560adcb0cc2c4fa(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		t0 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
	}
	res = t0;
	return res;
}

/// `po_close`.
pub(super) unsafe fn ifeee0faa721e4f98(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: &mut R<4>, x3: &mut R<4>, x4: &mut R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x6 = 0u32;
		let mut t3 = t0;
		loop {
			let t4 = iota(x1i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t5, 64);
			let t7 = splat(x6);
			let t8 = clt_r(t7, t6);
			t3 = t3 & t8;
			if !any(&t3) { break; }
			let mut t9 = Z2;
			let t10 = shr64((*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0], (x6 as u64) as u32);
			let t11 = splat(1u32);
			let t12 = lo(t10) & t11;
			let t13 = ne64(cat_w(t12, Z2), splat64(0u64));
			let t14 = t3 & t13;
			if any(&t14) {
				t9 = t9 | t14;
			}
			let t15: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r])));
			if any(&t15) {
				let t16 = splat(x6);
				let t17 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0];
				let t18 = if1f4199c45f5fdfe(l, lid0, t15, x0, x1b, x1i, t16, t17, &mut x7);
				let t19 = Z2;
				let t20 = ceq_r(x7, t19);
				let t21 = t15 & !t20;
				let mut t22: R<2> = t20;
				if any(&t21) {
					let t23 = splat(x6);
					let t24 = i466924c03b6f7748(l, lid0, t21, x0, x1b, x1i, t23, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
					let t25 = !t24;
					t22 = bsl_r(t21, t25, t22);
				}
				let t26 = t15 & t22;
				if any(&t26) {
					t9 = t9 | t26;
				}
				let t27: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t15[r], live[r]), t9[r])));
				if any(&t27) {
					let t28 = splat(x6);
					let t29 = i3ea84193773f112c(l, lid0, t27, x0, x1b, x1i, t28, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
					let t30 = iota(0u32);
					let t31 = ix_on(t27, t30);
					let t32 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t31, 48);
					let t33 = ceq_r(t32, t19);
					let t34 = t27 & t33;
					{
						let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t34, t35, res);
						live = live & !t34;
					}
					let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t27[r], live[r]), t9[r])));
					if any(&t36) {
						let t37: R<4>;
						let t38 = bits(&t36);
						if t38.count_ones() <= 2 {
							let t39 = words4((*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
							let t40 = words4((*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
							let mut t41 = [0u32; 16];
							let mut t42 = t38;
							while t42 != 0 {
								let j = t42.trailing_zeros() as usize;
								t42 &= t42 - 1;
								let t43: *const u8 = ((t29.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t44 = i025dfe3168e63efa(l, lid0, splat(u32::MAX), t43, (t39[8 + j] as u64) << 32 | t39[j] as u64, (t40[8 + j] as u64) << 32 | t40[j] as u64);
								let t45: u64 = t44;
								t41[j] = t45 as u32;
								t41[8 + j] = (t45 >> 32) as u32;
							}
							t37 = regs4(t41);
						} else {
							t37 = i4f63b893f0b2e6ea(l, lid0, t36, t29.as_ptr() as *const u8, 0u32, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
						}
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t36, t37, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
						let t46 = ix_on(t36, t30);
						let t47 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t46, 48);
						let t48: R<4>;
						let t49 = bits(&t36);
						if t49.count_ones() <= 2 {
							let t50 = words4((*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
							let t51 = words4(t47);
							let mut t52 = [0u32; 16];
							let mut t53 = t49;
							while t53 != 0 {
								let j = t53.trailing_zeros() as usize;
								t53 &= t53 - 1;
								let t54 = i99c9379ce0cd9f77(l, lid0, splat(u32::MAX), (t50[8 + j] as u64) << 32 | t50[j] as u64, (t51[8 + j] as u64) << 32 | t51[j] as u64);
								let t55: u64 = t54;
								t52[j] = t55 as u32;
								t52[8 + j] = (t55 >> 32) as u32;
							}
							t48 = regs4(t52);
						} else {
							t48 = i616d0a8b86b7a04e(l, lid0, t36, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0], t47);
						}
						(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t36, t48, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
						let t56 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] | splat64(1u64.wrapping_shl((x6 as u64) as u32));
						(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(t36, t56, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
						let t57 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x5 = bsl_r(t36, t57, x5);
					}
				}
			}
			let t58 = t3 & live;
			let t59 = x6;
			x6 = x6.wrapping_add(1u32);
			t3 = t3 & live;
		}
		let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t60) {
			let t61 = !x5;
			let t62 = t60 & t61;
			{
				let t63 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t62, t63, res);
				live = live & !t62;
			}
		}
		let t64 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `xt_full`.
pub(super) unsafe fn ifef9623367d65c30(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>) -> [[u8; 112]; 8] {
	let mut x12 = [[0u8; 112]; 8];
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 112));
	let t2 = words2(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 112));
	let t3 = words2(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 112));
	let t4 = words2(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 112));
	let t5 = words2(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 112));
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 48); } }
	let t7 = words2(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t7[j] as usize * 112));
	let t8 = words2(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = words2(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t9[j] as usize * 112));
	let t10 = words2(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t10[j] as usize * 112));
	let t11 = words2(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = words2(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t12[j] as usize * 112));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `ch_term`.
pub(super) unsafe fn iff197201f43448af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: &mut R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(live, t0, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
	x4 = i501f45b7e52fd6e9(l, lid0, live, a0, a1, x1, x2);
	let t1 = splat(4294967295u32);
	let t2 = cne_r(x4, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = splat64(a0 as usize as u64);
		let t5 = splat(a1);
		let t6 = splat(2u32);
		let t7 = ib22974c45b223b2c(l, lid0, t3, t4, t5, x4, t6);
		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t3, t7, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
		let t8 = splat(1u32);
		res = bsl_r(t3, t8, res);
		live = live & !t3;
	}
	if any(&live) {
		x4 = i501f45b7e52fd6e9(l, lid0, live, a0, a2, x1, x2);
		let t9 = cne_r(x4, t1);
		let t10 = live & t9;
		if any(&t10) {
			let t11 = splat64(a0 as usize as u64);
			let t12 = splat(a2);
			let t13 = splat(2u32);
			let t14 = ib22974c45b223b2c(l, lid0, t10, t11, t12, x4, t13);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t10, t14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
			let t15 = splat(4u32);
			res = bsl_r(t10, t15, res);
			live = live & !t10;
		}
		if any(&live) {
			x4 = i501f45b7e52fd6e9(l, lid0, live, a0, a3, x1, x2);
			let t16 = cne_r(x4, t1);
			let t17 = live & t16;
			if any(&t17) {
				let t18 = splat64(a0 as usize as u64);
				let t19 = splat(a3);
				let t20 = splat(2u32);
				let t21 = ib22974c45b223b2c(l, lid0, t17, t18, t19, x4, t20);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t17, t21, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
				let t22 = splat(5u32);
				res = bsl_r(t17, t22, res);
				live = live & !t17;
			}
			if any(&live) {
				let t23 = i501f45b7e52fd6e9(l, lid0, live, a0, a4, x1, x2);
				let t24 = cne_r(t23, t1);
				let t25 = live & t24;
				{
					let t26 = splat(6u32);
					res = bsl_r(t25, t26, res);
					live = live & !t25;
				}
				if any(&live) {
					let t27 = Z2;
					res = bsl_r(live, t27, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `fx_own`.
pub(super) unsafe fn iff449c080cb7f5a0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t4, 112);
	let t6 = ceq_r(t2, t5);
	let t7 = t1 & t6;
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		let t11: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, t0, t8);
	}
	res = t8;
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn iff4ebd37a1d09a7a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = ix_on(t0, x1i);
		let t2 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 80);
		let t3 = splat(x4);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = i86d79f21cbc1c474(l, lid0, t0, x1b, x1i, x2, t5);
		let t7: R<4>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let t9 = words4(x3);
			let t10 = words4(t6);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t9[8 + j] as u64) << 32 | t9[j] as u64, (t10[8 + j] as u64) << 32 | t10[j] as u64);
				let t14: u64 = t13;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = regs4(t11);
		} else {
			let t15 = splat64(0u64);
			t7 = icc0936314fd6ce59(l, lid0, t0, t15, 0u32, x3, t6);
		}
		x3 = bsl_w(t0, t7, x3);
		let t16 = t0 & live;
		let t17 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t18 = splat64(0u64);
	let t19 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t18, 0u32, x3, t19);
	x5 = i72350347cc867eff(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t20: R<2> = lo(x3);
	let t21 = splat(x6);
	x7 = t20 & t21;
	let mut t22 = live;
	loop {
		let t23 = splat(if true { u32::MAX } else { 0 });
		t22 = t22 & t23;
		if !any(&t22) { break; }
		let t24: R<2>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let t26 = words2(x7);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = icb00ca30815f117c(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t26[j] as usize).wrapping_mul(4)));
				t27[j] = t29;
			}
			t24 = regs2(t27);
		} else {
			let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t32 = cat_w(t30, t31);
			let t33 = splat64(x5 as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			t24 = ib6e985dd9d3ad122(l, lid0, t22, t34);
		}
		x8 = t24;
		let t35 = Z2;
		let t36 = ceq_r(x8, t35);
		let t37 = t22 & t36;
		{
			let t38 = splat(0i32 as u32);
			res = bsl_r(t37, t38, res);
			live = live & !t37;
		}
		let t39 = t22 & live;
		if any(&t39) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t40 = t39;
			loop {
				let t41 = ix_on(t40, x1i);
				let t42 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t41, 80);
				let t43 = splat(x10);
				let t44 = clt_r(t43, t42);
				let t45 = t44 & x9;
				t40 = t40 & t45;
				if !any(&t40) { break; }
				let t46 = splat(1u32);
				let t47 = x8 - t46;
				let t48: R<4>;
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = words2(t47);
					let mut t51 = [0u32; 16];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a0, t50[j], x10);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t48 = regs4(t51);
				} else {
					let t55 = splat64(a0 as usize as u64);
					let t56 = splat(x10);
					t48 = i1c5ec8f209decd30(l, lid0, t40, t55, t47, t56);
				}
				let t57 = splat(x10);
				let t58 = i86d79f21cbc1c474(l, lid0, t40, x1b, x1i, x2, t57);
				let t59 = eq64(t48, t58);
				x9 = bsl_r(t40, t59, x9);
				let t60 = t40 & live;
				let t61 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t62 = t39 & x9;
			if any(&t62) {
				let t63: R<2>;
				let t64 = bits(&t62);
				if t64.count_ones() <= 2 {
					let t65 = words2(x7);
					let mut t66 = [0u32; 8];
					let mut t67 = t64;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i324276ec227befc0(l, lid0, splat(u32::MAX), a0, t65[j]);
						t66[j] = t68 as u32;
					}
					t63 = regs2(t66);
				} else {
					let t69 = splat64(a0 as usize as u64);
					t63 = i52b2d9e8950f5c65(l, lid0, t62, t69, x7);
				}
				res = bsl_r(t62, t63, res);
				live = live & !t62;
			}
		}
		let t70 = t22 & live;
		let t71 = splat(1u32);
		let t72 = x7 + t71;
		let t73 = splat(x6);
		x7 = t72 & t73;
		t22 = t22 & live;
	}
	res
}

/// `merge_passes_items_inner`.
pub(super) unsafe fn iffba30d21bf8b187(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i767fbd2cdd00b70c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i767fbd2cdd00b70c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `chains_place_items_n`.
#[inline]
pub(super) unsafe fn iffd6eb248d0b419a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i96dd00cb5a01aa24(l, lid0, live, arg0, x2);
	return res;
}


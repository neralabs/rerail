//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_sketch`.
pub(super) unsafe fn i207dba518fa931b4(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<4>, x3: R<2>, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x21] = [Z2; 9];
	let [mut x9, mut x10] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let t0 = x2 + splat64((383u32 & (!63u32)) as u64);
	let t1 = splat(84352u32);
	let t2 = x3 * t1;
	let t3: R<2> = lo(t2);
	x9 = t0 + cat_w(t3, Z2);
	let t4 = addrs_w(x9, splat(u32::MAX));
	let t5 = splat64(0u64);
	x10 = t5;
	let t6 = addrs_w(x10, splat(u32::MAX));
	let t7 = splat(4294967295u32);
	x11 = t7;
	let t8 = Z2;
	x12 = t8;
	let t9 = iota(x0i);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
	let t11 = cne_r(t10, t7);
	if any(&t11) {
		let t12 = ld_u64(x0b as *const u8, t9, 40);
		let t13 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
		x10 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t12, t13);
		let t14 = addrs_w(x10, splat(u32::MAX));
		let t15 = x10 + splat64(336u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t14[j].wrapping_add(336u64 as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		x13 = lo(t17);
		let t18 = splat(216u32);
		let t19 = x13 + t18;
		x14 = i1c43e472eaa43ec5(l, lid0, splat(u32::MAX), x10, t19, 1u32);
		let t20 = x13 + t18;
		let t21 = ie9d32d32f2cbad6b(l, lid0, splat(u32::MAX), x10, t20);
		let t22 = splat(8u32);
		let t23 = t22 * x3;
		let t24 = cgt_r(t21, t23);
		let mut t25: R<2> = t24;
		if any(&t24) {
			let t26 = t22 * x3;
			let t27 = x14 + t26;
			let t28: R<2>;
			let t29 = bits(&t24);
			if t29.count_ones() <= 2 {
				let t30 = words4(x10);
				let t31 = words2(t27);
				let mut t32 = [0u32; 8];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = splat64((((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8) as usize as u64);
					let t35 = splat(t31[j]);
					let t36 = ie9d32d32f2cbad6b(l, lid0, splat(u32::MAX), t34, t35);
					t32[j] = vgetq_lane_u32::<0>(t36[0]);
				}
				t28 = regs2(t32);
			} else {
				t28 = ie9d32d32f2cbad6b(l, lid0, t24, x10, t27);
			}
			let t37 = cgt_r(t28, t8);
			t25 = bsl_r(t24, t37, t25);
		}
		if any(&t25) {
			let t38 = t22 * x3;
			let t39 = x14 + t38;
			x11 = i1c43e472eaa43ec5(l, lid0, splat(u32::MAX), x10, t39, 1u32);
			let t40 = t22 * x3;
			let t41 = x14 + t40;
			let t42 = ie9d32d32f2cbad6b(l, lid0, splat(u32::MAX), x10, t41);
			x12 = x11 + t42;
		}
	}
	let t43 = cne_r(x11, t7);
	if any(&t43) {
		i31aa27c69e576bf8(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x15 = i7e9ddf756fd72bc6(l, lid0, splat(u32::MAX), x1);
	x16 = i0cfbf23dbc87b2ca(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t44 = iota(x4);
		let t45 = ceq_r(t44, t8);
		let t46 = live & t45;
		if any(&t46) {
			let t47 = bits(&t46);
			if t47.count_ones() <= 2 {
				let t48 = words4(x9);
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = splat64((((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8) as usize as u64);
					i6eb3ab090d767fc8(l, lid0, splat(u32::MAX), t50);
				}
			} else {
				i6eb3ab090d767fc8(l, lid0, t46, x9);
			}
			let t51 = cne_r(x11, t7);
			let t52 = t46 & t51;
			let mut t53: R<2> = t51;
			if any(&t52) {
				let t54: R<2>;
				let t55 = bits(&t52);
				if t55.count_ones() <= 2 {
					let t56 = words4(x9);
					let t57 = words4(x10);
					let t58 = words2(x11);
					let t59 = words2(x12);
					let mut t60 = [0u32; 8];
					let mut t61 = t55;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = splat64((((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8) as usize as u64);
						let t63 = splat64((((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8) as usize as u64);
						let t64 = splat(t58[j]);
						let t65 = splat(t59[j]);
						let t66 = ibcdbf6548d86d064(l, lid0, splat(u32::MAX), t62, t63, t64, t65);
						t60[j] = vgetq_lane_u32::<0>(t66[0]);
					}
					t54 = regs2(t60);
				} else {
					t54 = ibcdbf6548d86d064(l, lid0, t52, x9, x10, x11, x12);
				}
				let t67 = !t54;
				t53 = bsl_r(t52, t67, t53);
			}
			let t68 = t53 & t46;
			if any(&t68) {
				let t69 = bits(&t46);
				if t69.count_ones() <= 2 {
					let t70 = words4(x9);
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = splat64((((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8) as usize as u64);
						i6eb3ab090d767fc8(l, lid0, splat(u32::MAX), t72);
					}
				} else {
					i6eb3ab090d767fc8(l, lid0, t46, x9);
				}
			}
			x17 = 0u32;
			let t73: R<2>;
			let t74 = bits(&t46);
			if t74.count_ones() <= 2 {
				let t75 = words4(x1);
				let t76 = words2(x15);
				let mut t77 = [0u32; 8];
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = splat64((((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8) as usize as u64);
					let t80 = splat(t76[j]);
					let t81 = if7097fcf22841b78(l, lid0, splat(u32::MAX), t79, t80);
					t77[j] = vgetq_lane_u32::<0>(t81[0]);
				}
				t73 = regs2(t77);
			} else {
				t73 = if7097fcf22841b78(l, lid0, t46, x1, x15);
			}
			x18 = t73;
			loop {
				let t82 = splat(x17);
				let t83 = clt_r(t82, x18);
				let t84 = t83 & t46;
				if !any(&t84) { break; }
				let t85: R<4>;
				let t86 = bits(&t46);
				if t86.count_ones() <= 2 {
					let t87 = words4(x1);
					let t88 = words2(x15);
					let t89 = words2(x3);
					let mut t90 = [0u32; 16];
					let mut t91 = t86;
					while t91 != 0 {
						let j = t91.trailing_zeros() as usize;
						t91 &= t91 - 1;
						let t92 = splat64((((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8) as usize as u64);
						let t93 = splat(t88[j]);
						let t94 = splat(x17);
						let t95 = splat(t89[j]);
						let t96 = if3d59384c74ec282(l, lid0, splat(u32::MAX), t92, t93, t94, t95);
						t90[j] = vgetq_lane_u32::<0>(t96[0]);
						t90[8 + j] = vgetq_lane_u32::<0>(t96[2]);
					}
					t85 = regs4(t90);
				} else {
					let t97 = splat(x17);
					t85 = if3d59384c74ec282(l, lid0, t46, x1, x15, t97, x3);
				}
				let t98 = bits(&t46);
				if t98.count_ones() <= 2 {
					let t99 = words4(x9);
					let t100 = words4(t85);
					let mut t101 = t98;
					while t101 != 0 {
						let j = t101.trailing_zeros() as usize;
						t101 &= t101 - 1;
						let t102 = splat64((((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8) as usize as u64);
						let t103 = splat64((((t100[8 + j] as u64) << 32 | t100[j] as u64) as i64) as u64);
						i9c5892037c3a1d8e(l, lid0, splat(u32::MAX), t102, t103, 1u64);
					}
				} else {
					i9c5892037c3a1d8e(l, lid0, t46, x9, t85, 1u64);
				}
				let t104 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x19 = 0u32;
			let t105: R<2>;
			let t106 = bits(&t46);
			if t106.count_ones() <= 2 {
				let t107 = words4(x1);
				let t108 = words2(x16);
				let mut t109 = [0u32; 8];
				let mut t110 = t106;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111 = splat64((((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8) as usize as u64);
					let t112 = splat(t108[j]);
					let t113 = if7097fcf22841b78(l, lid0, splat(u32::MAX), t111, t112);
					t109[j] = vgetq_lane_u32::<0>(t113[0]);
				}
				t105 = regs2(t109);
			} else {
				t105 = if7097fcf22841b78(l, lid0, t46, x1, x16);
			}
			x20 = t105;
			loop {
				let t114 = splat(x19);
				let t115 = clt_r(t114, x20);
				let t116 = t115 & t46;
				if !any(&t116) { break; }
				let t117 = ix_on(t46, t9);
				let t118 = ld_u64(x0b as *const u8, t117, 40);
				let t119 = ix_on(t46, t9);
				let t120 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t119, 40);
				let t121: R<4>;
				let t122 = bits(&t46);
				if t122.count_ones() <= 2 {
					let t123 = words4(x1);
					let t124 = words2(x16);
					let mut t125 = [0u32; 16];
					let mut t126 = t122;
					while t126 != 0 {
						let j = t126.trailing_zeros() as usize;
						t126 &= t126 - 1;
						let t127 = splat64((((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8) as usize as u64);
						let t128 = splat(t124[j]);
						let t129 = splat(x19);
						let t130 = splat(1u32);
						let t131 = if3d59384c74ec282(l, lid0, splat(u32::MAX), t127, t128, t129, t130);
						t125[j] = vgetq_lane_u32::<0>(t131[0]);
						t125[8 + j] = vgetq_lane_u32::<0>(t131[2]);
					}
					t121 = regs4(t125);
				} else {
					let t132 = splat(x19);
					let t133 = splat(1u32);
					t121 = if3d59384c74ec282(l, lid0, t46, x1, x16, t132, t133);
				}
				let t134: R<2> = lo(t121);
				let t135 = i045bb557640c7e01(l, lid0, t46, t118, t120, t134, x3);
				let t136 = bits(&t46);
				if t136.count_ones() <= 2 {
					let t137 = words4(x9);
					let t138 = words4(t135);
					let mut t139 = t136;
					while t139 != 0 {
						let j = t139.trailing_zeros() as usize;
						t139 &= t139 - 1;
						let t140 = splat64((((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8) as usize as u64);
						let t141 = splat64((((t138[8 + j] as u64) << 32 | t138[j] as u64) as i64) as u64);
						i2906d53969ff9dba(l, lid0, splat(u32::MAX), t140, t141, 1u64);
					}
				} else {
					i2906d53969ff9dba(l, lid0, t46, x9, t135, 1u64);
				}
				let t142 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x21 = i59b9e762b07ac965(l, lid0, x9, t5, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t143 = iota(x4);
		let t144 = ceq_r(t143, t8);
		let t145 = live & t144;
		{
			let t146 = splat(8u32);
			let t147 = i9768c76b245be2e4(l, lid0, t145, arg5, 1u32, x21, t146);
			let t148 = bits(&t145);
			if t148 != 0 {
			    let j = 31 - t148.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t147)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t149 = i59b9e762b07ac965(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t150 = iota(x4);
		let t151 = ceq_r(t150, t8);
		let t152 = live & t151;
		{
			let t153 = splat(216u32);
			let t154 = x15 + t153;
			let t155: R<2>;
			let t156 = bits(&t152);
			if t156.count_ones() <= 2 {
				let t157 = words4(x1);
				let t158 = words2(t154);
				let mut t159 = [0u32; 8];
				let mut t160 = t156;
				while t160 != 0 {
					let j = t160.trailing_zeros() as usize;
					t160 &= t160 - 1;
					let t161 = splat64((((t157[8 + j] as u64) << 32 | t157[j] as u64) as usize as *const u8) as usize as u64);
					let t162 = splat(t158[j]);
					let t163 = i1c43e472eaa43ec5(l, lid0, splat(u32::MAX), t161, t162, 1u32);
					t159[j] = vgetq_lane_u32::<0>(t163[0]);
				}
				t155 = regs2(t159);
			} else {
				t155 = i1c43e472eaa43ec5(l, lid0, t152, x1, t154, 1u32);
			}
			let t164 = splat(8u32);
			let t165 = t164 * x3;
			let t166 = t155 + t165;
			let t167 = bits(&t152);
			if t167.count_ones() <= 2 {
				let t168 = words4(x1);
				let t169 = words2(t166);
				let t170 = words2(x21);
				let mut t171 = t167;
				while t171 != 0 {
					let j = t171.trailing_zeros() as usize;
					t171 &= t171 - 1;
					let t172 = splat64((((t168[8 + j] as u64) << 32 | t168[j] as u64) as usize as *const u8) as usize as u64);
					let t173 = splat(t169[j]);
					let t174 = splat(x22);
					let t175 = splat(t170[j]);
					i50b1cfffbbf9ec63(l, lid0, splat(u32::MAX), t172, t173, t174, t175, 1u32);
				}
			} else {
				let t176 = splat(x22);
				i50b1cfffbbf9ec63(l, lid0, t152, x1, t166, t176, x21, 1u32);
			}
		}
	}
}

/// `phase_gone`.
pub(super) unsafe fn i20f00ba61ebf72b0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = splat(24u32);
	let t10 = i7b686d80dd133358(l, lid0, live, t4, t9, t6, t8);
	let t11 = splat(4u32);
	let t12 = t11 * x3;
	let t13 = t10 + t12;
	let t14: R<2> = lo(t13);
	let t15 = t2 + cat_w(t14, Z2);
	x4 = lda_u32(t15, live);
	let t16 = ix_on(live, t0);
	let t17 = ld_u64(x1b as *const u8, t16, 64);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 64);
	let t20 = t11 * x4;
	let t21 = t19 + t20;
	let t22: R<2> = lo(t21);
	let t23 = t17 + cat_w(t22, Z2);
	let t24 = lda_u32(t23, live);
	let t25 = i4e95350f6e635b18(l, lid0, live, x1b, x1i, t24);
	let t26 = iota(0u32);
	let t27 = ix_on(live, t26);
	x5_0 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t27, 24);
	let t28 = ix_on(live, t26);
	x5_16 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 24);
	let t29 = ix_on(live, t26);
	x5_20 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(20) as *const u8, t29, 24);
	x6 = x3 - x5_0;
	let t30 = cge_r(x6, x5_16);
	let t31 = live & t30;
	{
		live = live & !t31;
	}
	if any(&live) {
		let t32 = i0cfbf23dbc87b2ca(l, lid0, live, x2);
		let t33 = x5_20 + x6;
		let t34 = ic62212d0eea14a16(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		i567485f0766ed501(l, lid0, live, x2, t32, t33, 0u32, t34);
		let t35 = i0cfbf23dbc87b2ca(l, lid0, live, x2);
		let t36 = x5_20 + x6;
		let t37 = ix_on(live, t0);
		let t38 = ld_u64(x1b as *const u8, t37, 64);
		let t39 = ix_on(live, t0);
		let t40 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t39, 64);
		let t41 = t11 * x4;
		let t42 = t40 + t41;
		let t43: R<2> = lo(t42);
		let t44 = t38 + cat_w(t43, Z2);
		let t45 = lda_u32(t44, live);
		let t46 = cat_w(lo(t45), Z2);
		i567485f0766ed501(l, lid0, live, x2, t35, t36, 1u32, t46);
	}
}

/// `src_arity`.
#[inline]
pub(super) unsafe fn i20fd5c7dce12d036(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn i20fe465c40948e92(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = i353a211a8494d5a8(l, lid0, live, x0, x1);
	let t3 = t2 + splat64(4u64);
	let t4 = t1 + t3;
	res = lda_u32(t4, live);
	return res;
}

/// `k0_pass_place_items_n`.
pub(super) unsafe fn i21435ef6c41af668(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x9 = Z2;
	let [mut x6, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i70be7940f727e75f(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i42e747b7a081e899(l, lid0, live, x7);
	let t7 = x6 + splat64(320u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(320u64 as u64 as usize));
	let t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10 = ne64(t9, splat64(18446744073709551615u64));
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words4(x6);
			let t18 = words2(x9);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as usize as u64);
				let t22 = splat(t18[j]);
				let t23 = i3f99d7c884144aec(l, lid0, splat(u32::MAX), t21, t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t15 = regs2(t19);
		} else {
			t15 = i3f99d7c884144aec(l, lid0, t13, x6, x9);
		}
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i2175cc5a4b105577(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i664deaf38b72b8fe(l, lid0, live, x0);
	let t0 = Z2;
	let t1 = ceq_r(x4, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = idaceecb81b4f4f0d(l, lid0, live, x0);
	let t3 = i37a6938286dd50dd(l, lid0, live, x1, x2, x3);
	let t4 = splat(1u32);
	let t5 = x4 - t4;
	x6 = t3 & t5;
	't6: loop {
		if !true { break; }
		let t7 = splat(4u32);
		let t8 = t7 * x6;
		let t9 = x5 + t8;
		let t10: R<2> = lo(t9);
		let t11 = x0 + cat_w(t10, Z2);
		x7 = lda_u32(t11, live);
		let t12 = ceq_r(x7, t0);
		let t13 = t12 & live;
		if any(&t13) {
			res = splat(4294967295u32);
			return res;
		}
		let t14 = ica7e7b75ab05df4b(l, lid0, live, x0, x7, x1, x2, x3);
		let t15 = t14 & live;
		if any(&t15) {
			res = x7;
			return res;
		}
		let t16 = x6 + t4;
		let t17 = x4 - t4;
		x6 = t16 & t17;
	}
	res
}

/// `consolidate_count_inner`.
pub(super) unsafe fn i21fa468017d7dfb2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [Z2; 8];
	let [mut x17, mut x16_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t21 = iota(0u32);
	x15_36 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36) as *const u8, t21, 40);
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t22, t23);
	let t25 = ie013b1464237841f(l, lid0, splat(u32::MAX), t24, x15_36);
	x16_0 = ld_u64((t25.as_ptr() as *const u8) as *const u8, t21, 64);
	let t26 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(24) as *const u8, t21, 64);
	x16_28 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(28) as *const u8, t21, 64);
	x16_32 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(32) as *const u8, t21, 64);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		let t30 = splat(64u32);
		let t31 = x13 * t30;
		let t32 = splat(x20);
		let t33 = t31 + t32;
		let t34 = iota(x9);
		x21 = t33 + t34;
		let t35 = clt_r(x21, x15_36);
		let t36 = iota(x9.wrapping_add(x20));
		let t37 = clt_r(t36, t30);
		let t38 = t37 & t35;
		let mut t39 = Z2;
		let t40 = !t38;
		{
			let t41 = splat(4u32);
			let t42 = t41 * x21;
			let t43 = x16_24 + t42;
			let t44: R<2> = lo(t43);
			let t45 = x16_0 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t38);
			t39 = bsl_r(t38, t46, t39);
		}
		{
			let t47 = splat(0i32 as u32);
			t39 = bsl_r(t40, t47, t39);
		}
		x22 = t39;
		let t48 = splat(0i32 as u32);
		let t49 = cne_r(x22, t48);
		let mut t50 = Z2;
		let t51 = !t49;
		{
			let t52 = splat(1u32);
			t50 = bsl_r(t49, t52, t50);
		}
		{
			t50 = bsl_r(t51, t0, t50);
		}
		let t53 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t50, x9, x10, arg8);
		x18 = x18.wrapping_add(t53);
		let t54: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t48[r]))));
		let mut t55 = Z2;
		let t56 = !t54;
		{
			let t57 = splat(1u32);
			t55 = bsl_r(t54, t57, t55);
		}
		{
			t55 = bsl_r(t56, t0, t55);
		}
		let t58 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t55, x9, x10, arg8);
		x19 = x19.wrapping_add(t58);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t59 = iota(x9);
		let t60 = ceq_r(t59, t0);
		let t61 = live & t60;
		{
			let t62 = splat(4u32);
			let t63 = t62 * x13;
			let t64 = x16_28 + t63;
			let t65: R<2> = lo(t64);
			let t66 = x16_0 + cat_w(t65, Z2);
			let t67 = splat(x18);
			sta_u32(t66, t61, t67);
			let t68 = t62 * x13;
			let t69 = x16_32 + t68;
			let t70: R<2> = lo(t69);
			let t71 = x16_0 + cat_w(t70, Z2);
			let t72 = splat(x19);
			sta_u32(t71, t61, t72);
		}
	}
}

/// `cache_grows`.
pub(super) unsafe fn i22096ba073fa4f71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(368u64);
	let t1 = lda_u64(t0, live);
	let t2: R<2> = lo(t1);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let t5 = splat(2u32);
	let t6 = t5 * t4;
	let t7 = i664deaf38b72b8fe(l, lid0, live, x0);
	res = cgt_r(t6, t7);
	return res;
}

/// `names_of`.
pub(super) unsafe fn i2288ed412098fc2e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	x2 = ib6564e4a9565916e(l, lid0, live, x0, x1);
	let t0 = i17cc26a1d5881cc1(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t8 = iota(0u32);
	let t9 = words2(t8);
	stj_u8(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = live & !t12;
	let mut t14: R<2> = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = t13 & t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19: R<2>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let t21 = words4(x0);
				let t22 = words2(x1);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = splat64((((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8) as usize as u64);
					let t26 = splat(t22[j]);
					let t27 = id9441a028714fcbc(l, lid0, splat(u32::MAX), t25, t26);
					t23[j] = vgetq_lane_u32::<0>(t27[0]);
				}
				t19 = regs2(t23);
			} else {
				t19 = id9441a028714fcbc(l, lid0, t17, x0, x1);
			}
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t28: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
	let t29 = words2(t8);
	stj_u8(live, t28, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t29[j] as usize * 56));
	let t30 = ie1e7617f18503bde(l, lid0, live, x0, x1, (x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
	let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r])));
	let t32 = words2(t8);
	stj_u8(live, t31, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t32[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `atom_is`.
pub(super) unsafe fn i22ac91309745e595(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i7cfc61b6699ca9a1(l, lid0, live, x0, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<4>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i3ef2e6037b3adfc2(l, lid0, splat(u32::MAX), x0, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = i3ef2e6037b3adfc2(l, lid0, t3, x0, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i3ef2e6037b3adfc2(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = ibd3aaf17f8c667e3(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = Z2;
		let t16 = cne_r(t14, t15);
		let t17 = splat(4294967295u32);
		let t18 = cne_r(x8, t17);
		let t19 = t16 & t18;
		t13 = t13 & t19;
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t20 = t13;
		loop {
			let t21 = splat(x9);
			let t22 = clt_r(t21, x8);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = ge64(x4, x5);
			let t24 = splat64(x3) + x4;
			let t25 = cat_w(t20, t20);
			let t26 = t24 & t25;
			let t27 = splat64(a1 as usize as u64) + t26;
			let t28 = lda_u8(t27, t20);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t23 | t32;
			let t34 = t20 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t20 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4 + splat64(1u64);
			let t39 = x4;
			x4 = bsl_w(t36, t38, x4);
			t20 = t20 & live;
		}
		t13 = t13 & live;
	}
	if any(&live) {
		let t40 = Z2;
		let t41 = ceq_r(x8, t40);
		let t42 = eq64(x4, x5);
		let t43 = t41 & t42;
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `cache_hash`.
pub(super) unsafe fn i22de05caadc2fc73(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words4(x2);
				let mut x2_j: *const u8 = ((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8;
				let t5 = words4(x3);
				let mut x3_j: u64 = (t5[8 + j] as u64) << 32 | t5[j] as u64;
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x1_j) { break; }
					x3_j = x3_j | ((x2_j.wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4_j) as u64) as u32);
					let t6 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x3);
				t7[j] = x3_j as u32;
				t7[8 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs4(t7);
			}
			break;
		}
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10 = x2 + splat64((x4 as u64).wrapping_mul(4u64));
		let t11 = lda_u32(t10, t0);
		let t12: R<2> = lo(t11);
		let t13 = shl64(cat_w(t12, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		let t14 = x3 | t13;
		x3 = bsl_w(t0, t14, x3);
		let t15 = t0 & live;
		let t16 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t17: R<2> = lo(x1);
	let t18 = shl64(cat_w(t17, Z2), 40u64 as u32);
	let t19: R<2> = lo(x0);
	let t20 = cat_w(t19, Z2) ^ t18;
	x5 = t20 * splat64(11400714819323198485u64);
	let t21 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t21;
	let t22 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t22;
	let t23 = shr64(x5, 32u64 as u32);
	res = lo(t23);
	return res;
}

/// `kill_place_pass`.
pub(super) unsafe fn i231ef193f122d217(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i7b686d80dd133358(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7da03fe01ac64df7(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x3 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = i9e774061aca8e711(l, lid0, live, x0, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x3 + cat_w(t13, Z2);
	sta_u32(t14, live, t7);
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i232802f0db455027(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ifcc8e73c2f3f0142(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `reach`.
pub(super) unsafe fn i232d6db3e563b71e(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = live & t0;
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = Z2;
		let t5 = live & t3;
		let t6 = live & !t3;
		{
			let t7 = splat(4294967295u32);
			t4 = bsl_r(t5, t7, t4);
		}
		{
			let t8: R<2> = lo(x2);
			t4 = bsl_r(t6, t8, t4);
		}
		let t9 = id4dc394187a5c3ac(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn i241b5fc5f6cc75d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = i3beb80533c0f0d14(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `kill_less`.
pub(super) unsafe fn i242d02716d9b09dc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14 = t5 * x2;
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t11 + cat_w(t16, Z2);
	x4 = lda_u32(t17, live);
	let t18 = cne_r(x3, x4);
	let t19 = live & t18;
	{
		let t20 = clt_r(x3, x4);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25 = t5 * x1;
		let t26 = t24 + t25;
		let t27: R<2> = lo(t26);
		let t28 = t22 + cat_w(t27, Z2);
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33 = t5 * x2;
		let t34 = t32 + t33;
		let t35: R<2> = lo(t34);
		let t36 = t30 + cat_w(t35, Z2);
		x6 = lda_u32(t36, live);
		let t37 = cne_r(x5, x6);
		let t38 = live & t37;
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		if any(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = live & !live;
		}
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i244df549aa371225(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i8cf3167f87344fbf(l, lid0, live, x0, x1, x2);
	let t1 = i4f33b62979af996e(l, lid0, live, x0, t0);
	res = i91e57efecbe1179a(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `phase_scan`.
pub(super) unsafe fn i24c40516e951543a(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = iota(x0i);
	let t1 = ld_u64(x0b as *const u8, t0, 64);
	let t2 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t0, 64);
	x4 = ic11b45f2b46008a3(l, lid0, t1, t2, t3, x1, x2, arg8);
	let t4 = ld_u64(x0b as *const u8, t0, 64);
	let t5 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t6 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t0, 64);
	x5 = ic11b45f2b46008a3(l, lid0, t4, t5, t6, x1, x2, arg8);
	if (((x1) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 7))) {
		return;
	} else {
		let t7 = iota(x1);
		let t8 = Z2;
		let t9 = cne_r(t7, t8);
		let t10 = live & t9;
		{
			live = live & !t10;
		}
		if any(&live) {
			let t11 = ix_on(live, t0);
			let t12 = ld_u64(x0b as *const u8, t11, 64);
			let t13 = ix_on(live, t0);
			let t14 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t13, 64);
			let t15 = ix_on(live, t0);
			let t16 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t15, 64);
			let t17 = splat(4u32);
			let t18 = t17 * t16;
			let t19 = t14 + t18;
			let t20: R<2> = lo(t19);
			let t21 = t12 + cat_w(t20, Z2);
			sta_u32(t21, live, x4);
			let t22 = ix_on(live, t0);
			let t23 = ld_u64(x0b as *const u8, t22, 64);
			let t24 = ix_on(live, t0);
			let t25 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t24, 64);
			let t26 = ix_on(live, t0);
			let t27 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t26, 64);
			let t28 = t17 * t27;
			let t29 = t25 + t28;
			let t30: R<2> = lo(t29);
			let t31 = t23 + cat_w(t30, Z2);
			sta_u32(t31, live, x5);
			let t32 = ix_on(live, t0);
			let t33 = ld_u64(x0b as *const u8, t32, 64);
			let t34 = t33 + splat64(0u64);
			sta_u32(t34, live, x4);
			let t35 = ix_on(live, t0);
			let t36 = ld_u64(x0b as *const u8, t35, 64);
			let t37 = t36 + splat64(4u64);
			sta_u32(t37, live, x5);
			let t38 = ix_on(live, t0);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(live, t0);
			let t41 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t40, 64);
			let t42 = t17 * x4;
			let t43 = t41 + t42;
			let t44: R<2> = lo(t43);
			let t45 = t39 + cat_w(t44, Z2);
			sta_u32(t45, live, x5);
		}
	}
}

/// `merge_ranges_items_inner`.
pub(super) unsafe fn i24c44664994f91ad(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i58cf8c3dddb5ec36(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_sg_inclusive_sum_total`.
pub(super) unsafe fn i24f139d26e4ebc99(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: &mut R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i6febb20068fdc779(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = id32fa7f0a36c2bff(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	res = x3;
	return res;
}

/// `ukl_tg_exclusive_sum_u64`.
pub(super) unsafe fn i24f7515e5b43807d(l: &Launch, lid0: u32, x0: R<4>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = i149db4536e109112(l, lid0, x7, x8);
		if ((x4) as u64 + 7) < ((x8) as u64) {
		} else if (((x4) as u64 + 7) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = live & t2;
			{
				let t4 = x7 + x9;
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(7u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<2> = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<2> = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t12)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 8];
	let t18 = words4(x14_0);
	for j in 0..8 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[8 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..8 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i250c2f09619b5fdb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64) -> R<2> {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 0u64;
	x2 = x1;
	x3 = x2.wrapping_add(40u64);
	x4 = i41f0833f903b59dc(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `stat_items`.
pub(super) unsafe fn i2536748b5c1d2bee(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t1, 36);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t3, 36);
	let t5 = t2 * t4;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t6, 36);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u8, t8, 36);
	let t10 = t7 * t9;
	let t11 = t5 + t10;
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(12u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t12, 36);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x0b.wrapping_add(24u64 as usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u8, t14, 36);
	let t16 = t13 * t15;
	res = t11 + t16;
	return res;
}

/// `drop_parts_drop_items_inner`.
pub(super) unsafe fn i2549f9352dd10381(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = i47ee47e1a735a2b7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `phase_ranges`.
pub(super) unsafe fn i25d0fbc36e59ad03(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z2;
	x4 = t0;
	x5 = x3;
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = words2(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = words2(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words2(x4);
				t8[j] = x4_j as u32;
				x4 = regs2(t8);
				let mut t9 = words2(x5);
				t9[j] = x5_j as u32;
				x5 = regs2(t9);
				let mut t10 = words2(x6);
				t10[j] = x6_j as u32;
				x6 = regs2(t10);
			}
			break;
		}
		let t11 = iota(x2i);
		let t12: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t13: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t14;
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t19 = cat_w(t17, t18);
		let t20 = t16 + t19;
		let t21 = lda_u32(t20, t1);
		let t22 = cge_r(x5, t21);
		t1 = t1 & t22;
		if !any(&t1) { break; }
		let t23: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t24: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t25;
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = lda_u32(t31, t1);
		let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t1);
		let t43 = t32 * t42;
		let t44 = x6 + t43;
		x6 = bsl_r(t1, t44, x6);
		let t45: R<2> = R(core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36))));
		let t46: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36))));
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t47;
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t51: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t52 = cat_w(t50, t51);
		let t53 = t49 + t52;
		let t54 = lda_u32(t53, t1);
		let t55 = x5 - t54;
		x5 = bsl_r(t1, t55, x5);
		let t56 = x4;
		x4 = x4 - t1;
	}
	let t57 = iota(x2i);
	let t58: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
	let t59: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t60;
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t65 = cat_w(t63, t64);
	let t66 = t62 + t65;
	let t67 = lda_u32(t66, live);
	let t68 = x5 * t67;
	x6 = x6 + t68;
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = bits(&t69);
		if t70.count_ones() <= 2 {
			let mut t71 = t70;
			while t71 != 0 {
				let j = t71.trailing_zeros() as usize;
				t71 &= t71 - 1;
				let t72 = words2(x4);
				let mut x4_j: u32 = t72[j];
				let t73 = words2(x6);
				let mut x6_j: u32 = t73[j];
				let t74 = words4(x7);
				let mut x7_j: i64 = ((t74[8 + j] as u64) << 32 | t74[j] as u64) as i64;
				let t75 = words4(x8);
				let mut x8_j: i64 = ((t75[8 + j] as u64) << 32 | t75[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t76 = words4(x10);
				let mut x10_j: i64 = ((t76[8 + j] as u64) << 32 | t76[j] as u64) as i64;
				let t77 = words4(x11);
				let mut x11_j: i64 = ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(36)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t78: i64;
					if ((x10_j) < (x7_j)) {
						t78 = x10_j;
					} else {
						t78 = x7_j;
					}
					x7_j = t78;
					let t79: i64;
					if ((x11_j) > (x8_j)) {
						t79 = x11_j;
					} else {
						t79 = x8_j;
					}
					x8_j = t79;
					let t80 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t81 = words4(x7);
				t81[j] = x7_j as u32;
				t81[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs4(t81);
				let mut t82 = words4(x8);
				t82[j] = x8_j as u32;
				t82[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs4(t82);
				let mut t83 = words4(x10);
				t83[j] = x10_j as u32;
				t83[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs4(t83);
				let mut t84 = words4(x11);
				t84[j] = x11_j as u32;
				t84[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs4(t84);
			}
			break;
		}
		let t85: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
		let t86: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t87;
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t91: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t92 = cat_w(t90, t91);
		let t93 = t89 + t92;
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96 = clt_r(t95, t94);
		t69 = t69 & t96;
		if !any(&t69) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 40);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
		let t102 = splat(x9);
		let t103 = x6 + t102;
		let t104 = splat(16u32);
		let t105 = t104 * t103;
		let t106 = t101 + t105;
		let t107: R<2> = lo(t106);
		let t108 = t99 + cat_w(t107, Z2);
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 40);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 40);
		let t113 = splat(x9);
		let t114 = x6 + t113;
		let t115 = t104 * t114;
		let t116 = t112 + t115;
		let t117 = splat(8u32);
		let t118 = t116 + t117;
		let t119: R<2> = lo(t118);
		let t120 = t110 + cat_w(t119, Z2);
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = Z4;
		let t123 = t69 & t121;
		let t124 = t69 & !t121;
		{
			t122 = bsl_w(t123, x10, t122);
		}
		{
			t122 = bsl_w(t124, x7, t122);
		}
		x7 = bsl_w(t69, t122, x7);
		let t125 = lt64s(x8, x11);
		let mut t126 = Z4;
		let t127 = t69 & t125;
		let t128 = t69 & !t125;
		{
			t126 = bsl_w(t127, x11, t126);
		}
		{
			t126 = bsl_w(t128, x8, t126);
		}
		x8 = bsl_w(t69, t126, x8);
		let t129 = t69 & live;
		let t130 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t131: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36))));
	let t132: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36))));
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = splat64(x2b as usize as u64) + t133;
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t137: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t138 = cat_w(t136, t137);
	let t139 = t135 + t138;
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142 = t140 + t141;
	x12 = i1c43e472eaa43ec5(l, lid0, live, x0, t142, 8u32);
	let t143 = splat(16u32);
	let t144 = t143 * x5;
	let t145 = x12 + t144;
	let t146: R<2> = lo(t145);
	let t147 = x0 + cat_w(t146, Z2);
	sta_u64(t147, live, x7);
	let t148 = t143 * x5;
	let t149 = x12 + t148;
	let t150 = splat(8u32);
	let t151 = t149 + t150;
	let t152: R<2> = lo(t151);
	let t153 = x0 + cat_w(t152, Z2);
	sta_u64(t153, live, x8);
}

/// `clif_f16_size`.
pub(super) unsafe fn i2616548eddfc42a5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i6660580624c1ca44(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat(t10[j]);
				let t14 = i5e81ecd502428075(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `order_fences_inner`.
pub(super) unsafe fn i263a81c9fdbdf6a4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = ic7c3c4386fa88b48(l, lid0, live, arg0, arg1, arg2);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t17 = addrs_w(x11, live);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t19, 128);
		let t21 = splat(4u32);
		let t22 = t21 * x9;
		let t23 = splat(64u32);
		let t24 = t22 * t23;
		let t25 = t20 + t24;
		let t26: R<2> = lo(t25);
		let t27 = x11 + cat_w(t26, Z2);
		let t28 = lda_u32(t27, live);
		let t29 = ix_on(live, t18);
		let t30 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t29, 128);
		let t31 = i26d42efdd441292e(l, lid0, live, t14.as_ptr() as *const u8, 0u32, t28, t30);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t32, 128);
		let t34 = t1 * x9;
		let t35 = t33 + t34;
		let t36: R<2> = lo(t35);
		let t37 = x11 + cat_w(t36, Z2);
		sta_u64(t37, live, t31);
	}
}

/// `sk_byte`.
pub(super) unsafe fn i2699c92794237580(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u32(t0, live);
	let t2 = x0 + splat64(12u64);
	let t3 = lda_u32(t2, live);
	let t4 = cge_r(t1, t3);
	let t5 = t4 & live;
	if any(&t5) {
		let t6 = x0 + splat64(16u64);
		let t7 = words4(t6);
		let t8 = words2(live);
		for j in 0..8 { if t8[j] != 0 { ((((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as *mut u8).write_unaligned((0i32 != 0) as u8); } }
		res = splat(0u8 as u32);
		return res;
	}
	let t9 = addrs_w(x0, live);
	let t10 = ldj_u64(|j| (t9[j] as *const u8) as *const u8);
	let t11 = x0 + splat64(8u64);
	let t12: [usize; 8] = core::array::from_fn(|j| t9[j].wrapping_add(8u64 as u64 as usize));
	let t13 = ldj_u32(|j| (t12[j] as *const u8) as *const u8);
	let t14 = t13;
	let t15 = splat(1u32);
	let t16 = t13 + t15;
	sta_u32(t11, live, t16);
	let t17: R<2> = lo(t14);
	let t18 = t10 + cat_w(t17, Z2);
	res = lda_u8(t18, live);
	return res;
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i26baeda43a1752b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i26d42efdd441292e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 128);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 128);
	res = ifae7371b4c1011fc(l, lid0, live, t4, x1, x2);
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i26da74c4d2143b61(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (x1 as *const u32).read_unaligned();
	let mut t0: bool = x2 < a0;
	if t0 {
		t0 = ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as i32) == 123i32;
	}
	if t0 {
		x3 = x2.wrapping_add(1u32);
		x4 = splat(x3);
		let mut t1 = live;
		loop {
			let t2 = bits(&t1);
			if t2.count_ones() <= 2 {
				let mut t3 = t2;
				while t3 != 0 {
					let j = t3.trailing_zeros() as usize;
					t3 &= t3 - 1;
					let t4 = words2(x4);
					let mut x4_j: u32 = t4[j];
					loop {
						let mut t5: bool = x4_j < a0;
						if t5 {
							t5 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t5 { break; }
						let t6 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t7 = words2(x4);
					t7[j] = x4_j as u32;
					x4 = regs2(t7);
				}
				break;
			}
			let t8 = splat(a0);
			let t9 = clt_r(x4, t8);
			let t10 = ix_on(t1, x4);
			let t11 = ld_u8(a1 as *const u8, t10, 1);
			let t12 = splat(125i32 as u32);
			let t13 = cne_r(t11, t12);
			let t14 = t9 & t13;
			t1 = t1 & t14;
			if !any(&t1) { break; }
			let t15 = t1 & live;
			let t16 = x4;
			x4 = x4 - t15;
		}
		let t17 = splat(a0);
		let t18 = clt_r(x4, t17);
		let mut t19 = Z2;
		let t20 = live & t18;
		let t21 = live & !t18;
		{
			let t22 = splat(1u32);
			let t23 = x4 + t22;
			t19 = bsl_r(t20, t23, t19);
		}
		{
			t19 = bsl_r(t21, x4, t19);
		}
		x5 = t19;
	} else {
		x3 = x2;
		let t24 = splat64(a1 as usize as u64);
		let t25 = splat(x2);
		let t26 = splat(a0);
		let t27 = ia06205cb649db67e(l, lid0, live, t24, t25, t26, 4u32);
		x5 = t27;
		x4 = t27;
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(x4, t28);
		let t30 = live & t29;
		{
			res = bsl_r(t30, t28, res);
			live = live & !t30;
		}
	}
	if any(&live) {
		let t31: R<2>;
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = words2(x4);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = splat64(a1 as usize as u64);
				let t37 = splat(x3);
				let t38 = splat(t33[j]);
				let t39 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t36, t37, t38);
				t34[j] = vgetq_lane_u32::<0>(t39[0]);
			}
			t31 = regs2(t34);
		} else {
			let t40 = splat64(a1 as usize as u64);
			let t41 = splat(x3);
			t31 = i3e28a35b8784092f(l, lid0, live, t40, t41, x4);
		}
		x6 = t31;
		let t42 = bits(&live);
		if t42 != 0 {
		    let j = 31 - t42.leading_zeros() as usize;
		    (x1 as *mut u32).write_unaligned(words2(x5)[j]);
		}
		let t43 = splat(4294967295u32);
		let t44 = ceq_r(x6, t43);
		let t45 = live & t44;
		{
			res = bsl_r(t45, t43, res);
			live = live & !t45;
		}
		if any(&live) {
			let t46 = splat(55296u32);
			let t47 = cge_r(x6, t46);
			let t48 = splat(56320u32);
			let t49 = clt_r(x6, t48);
			let t50 = t47 & t49;
			let t51 = splat(1u32);
			let t52 = x5 + t51;
			let t53 = splat(a0);
			let t54 = clt_r(t52, t53);
			let t55 = t50 & t54;
			let t56 = ix_on(live, x5);
			let t57 = ld_u8(a1 as *const u8, t56, 1);
			let t58 = splat(92i32 as u32);
			let t59 = ceq_r(t57, t58);
			let t60 = t55 & t59;
			let t61 = x5 + t51;
			let t62 = ix_on(live, t61);
			let t63 = ld_u8(a1 as *const u8, t62, 1);
			let t64 = splat(117i32 as u32);
			let t65 = ceq_r(t63, t64);
			let t66 = t60 & t65;
			let t67 = live & t66;
			if any(&t67) {
				let t68 = splat(2u32);
				let t69 = x5 + t68;
				let t70: R<2>;
				let t71 = bits(&t67);
				if t71.count_ones() <= 2 {
					let t72 = words2(t69);
					let mut t73 = [0u32; 8];
					let mut t74 = t71;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = splat64(a1 as usize as u64);
						let t76 = splat(t72[j]);
						let t77 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t75, t76, t53, 4u32);
						t73[j] = vgetq_lane_u32::<0>(t77[0]);
					}
					t70 = regs2(t73);
				} else {
					let t78 = splat64(a1 as usize as u64);
					t70 = ia06205cb649db67e(l, lid0, t67, t78, t69, t53, 4u32);
				}
				x7 = t70;
				let t79 = ceq_r(x7, t43);
				let mut t80 = Z2;
				let t81 = t67 & t79;
				let t82 = t67 & !t79;
				{
					t80 = bsl_r(t81, t43, t80);
				}
				if any(&t82) {
					let t83 = x5 + t68;
					let t84: R<2>;
					let t85 = bits(&t82);
					if t85.count_ones() <= 2 {
						let t86 = words2(t83);
						let t87 = words2(x7);
						let mut t88 = [0u32; 8];
						let mut t89 = t85;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = splat64(a1 as usize as u64);
							let t91 = splat(t86[j]);
							let t92 = splat(t87[j]);
							let t93 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t90, t91, t92);
							t88[j] = vgetq_lane_u32::<0>(t93[0]);
						}
						t84 = regs2(t88);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t84 = i3e28a35b8784092f(l, lid0, t82, t94, t83, x7);
					}
					t80 = bsl_r(t82, t84, t80);
				}
				x8 = t80;
				let t95 = cge_r(x8, t48);
				let t96 = splat(57344u32);
				let t97 = clt_r(x8, t96);
				let t98 = t95 & t97;
				let t99 = t67 & t98;
				if any(&t99) {
					let t100 = bits(&t99);
					if t100 != 0 {
					    let j = 31 - t100.leading_zeros() as usize;
					    (x1 as *mut u32).write_unaligned(words2(x7)[j]);
					}
					let t101 = x6 - t46;
					let t102: R<2> = R(core::array::from_fn(|r| vshlq_u32(t101[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t103 = splat(65536u32);
					let t104 = t103 + t102;
					let t105 = x8 - t48;
					let t106 = t104 + t105;
					res = bsl_r(t99, t106, res);
					live = live & !t99;
				}
			}
			if any(&live) {
				let t107: R<2>;
				let t108 = bits(&live);
				if t108.count_ones() <= 2 {
					let t109 = words2(x6);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = splat(t109[j]);
						let t113 = i39de85c81bc55f60(l, lid0, splat(u32::MAX), t112);
						t110[j] = vgetq_lane_u32::<0>(t113[0]);
					}
					t107 = regs2(t110);
				} else {
					t107 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t114 = Z2;
				let t115 = live & t107;
				let t116 = live & !t107;
				{
					t114 = bsl_r(t115, x6, t114);
				}
				{
					t114 = bsl_r(t116, t43, t114);
				}
				res = bsl_r(live, t114, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `consolidate_sort_items_n`.
pub(super) unsafe fn i2705c99455e725b8(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = i0e4a0d14d7354857(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `merge_pscan_inner`.
pub(super) unsafe fn i274e3c7dafb5146e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9: R<2>;
				let t10 = bits(&t7);
				if t10.count_ones() <= 2 {
					let mut t11 = [0u32; 8];
					let mut t12 = t10;
					while t12 != 0 {
						let j = t12.trailing_zeros() as usize;
						t12 &= t12 - 1;
						let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
						t11[j] = if t13 { u32::MAX } else { 0 };
					}
					t9 = regs2(t11);
				} else {
					let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
					t9 = splat(if t14 { u32::MAX } else { 0 });
				}
				t8 = bsl_r(t7, t9, t8);
			}
			let mut t15 = Z2;
			let t16 = t4 & t8;
			let t17 = t4 & !t8;
			{
				let t18 = splat(1u32);
				t15 = bsl_r(t16, t18, t15);
			}
			{
				t15 = bsl_r(t17, t0, t15);
			}
			let t19 = bits(&t4);
			if t19 != 0 {
			    let j = 31 - t19.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t15)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t20 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t21 = splat64(arg0 as usize as u64);
	let t22 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t23 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t21, t22);
	let t24 = iota(0u32);
	let t25 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t26 = ie013b1464237841f(l, lid0, splat(u32::MAX), t23, t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x17, splat(u32::MAX));
	let t30 = splat64(arg0 as usize as u64);
	let t31 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
	let t34 = i57cae44a7d4446b8(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t35 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t24, 184);
	let t36 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t26.as_ptr() as *const u8, 0u32);
	let t37 = t35 * t36;
	let t38 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t32, t33, t37);
	i550b4578c8b86582(l, lid0, t26.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	ia83b9cd9bce2899a(l, lid0, t26.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `clif_f16_column`.
pub(super) unsafe fn i27659de0b5698625(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = x3 * t0;
	let t2 = i04a02a0bfd8b94c1(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = i04a02a0bfd8b94c1(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn i276c53702ee3d741(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>) -> [[u8; 168]; 8] {
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = x1 + cat_w(t7, Z2);
	let t9 = lda_u64(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = ia3e80698c8502d14(l, lid0, live, t11, t10);
	let t13 = t0 * x3;
	let t14 = splat(4u32);
	let t15 = t13 + t14;
	let t16 = t0 * t15;
	let t17 = t5 + t16;
	let t18: R<2> = lo(t17);
	let t19 = x1 + cat_w(t18, Z2);
	let t20 = lda_u64(t19, live);
	let t21 = t0 * x3;
	let t22 = splat(2u32);
	let t23 = t21 + t22;
	let t24 = t0 * t23;
	let t25 = t5 + t24;
	let t26: R<2> = lo(t25);
	let t27 = x1 + cat_w(t26, Z2);
	let t28 = lda_u64(t27, live);
	let t29: R<2> = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = ia3e80698c8502d14(l, lid0, live, t30, t29);
	let t32 = t0 * x3;
	let t33 = splat(6u32);
	let t34 = t32 + t33;
	let t35 = t0 * t34;
	let t36 = t5 + t35;
	let t37: R<2> = lo(t36);
	let t38 = x1 + cat_w(t37, Z2);
	let t39 = lda_u64(t38, live);
	let t40 = t0 * x3;
	let t41 = splat(3u32);
	let t42 = t40 + t41;
	let t43 = t0 * t42;
	let t44 = t5 + t43;
	let t45: R<2> = lo(t44);
	let t46 = x1 + cat_w(t45, Z2);
	let t47 = lda_u64(t46, live);
	let t48: R<2> = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = ia3e80698c8502d14(l, lid0, live, t49, t48);
	let t51 = i4c8fadfa41542ed9(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..8 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_places_items_inner`.
pub(super) unsafe fn i27c62676781a24e4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ie60ead38163c4ae4(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_place_inner`.
pub(super) unsafe fn i2826e6201c2d5bbe(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 8];
	let mut x18 = [[0u8; 136]; 8];
	let mut x8: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x17] = [Z2; 6];
	let [mut x14, mut x15, mut x16] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(8u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t11[j] = if t13 { u32::MAX } else { 0 };
			}
			t9 = regs2(t11);
		} else {
			let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
			t9 = splat(if t14 { u32::MAX } else { 0 });
		}
		t8 = bsl_r(t7, t9, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		x12 = splat(4294967295u32);
		let t15 = x10.as_mut_ptr() as *const u8;
		x13 = idb5890cf94efa19e(l, lid0, live, arg0, arg1, arg2, x9, t15, 0u32, &mut x11);
		let t16 = splat64(arg0 as usize as u64);
		let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = ia3e80698c8502d14(l, lid0, live, t16, t17);
		let t18 = addrs_w(x14, live);
		x15 = id9bfec23755621fc(l, lid0, live, arg0, arg2);
		let t19 = addrs_w(x15, live);
		let t20 = splat64(arg0 as usize as u64);
		let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ia3e80698c8502d14(l, lid0, live, t20, t21);
		let t22 = addrs_w(x16, live);
		x17 = i42e747b7a081e899(l, lid0, live, x15);
		let t23 = words2(live);
		for j in 0..8 { if t23[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t24 = words2(live);
		for j in 0..8 { if t24[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t25 = iota(0u32);
		let t26 = words2(t25);
		stj_u32(live, t0, |j| ((x18.as_mut_ptr() as *const u8) as *mut u8).add(t26[j] as usize * 136));
		let t27 = words2(live);
		for j in 0..8 { if t27[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t28 = words2(t25);
		stj_u32(live, t0, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t28[j] as usize * 136));
		let t29 = words2(live);
		for j in 0..8 { if t29[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t30 = splat64(0u64);
		let t31 = words2(t25);
		stj_u64(live, t30, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t31[j] as usize * 136));
		let t32 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t33 = words2(t25);
		stj_u8(live, t32, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t33[j] as usize * 136));
		let t34 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t35 = words2(t25);
		stj_u32(live, t34, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t35[j] as usize * 136));
		x19 = 0u32;
		loop {
			if !(x19 < 8u32) { break; }
			let t36 = ia4bb37e588b9217d(l, lid0, live, x17);
			let t37 = t2 * x9;
			let t38 = splat(x19);
			let t39 = t37 + t38;
			let t40 = splat(4u32);
			let t41 = t40 * t39;
			let t42 = t36 + t41;
			let t43: R<2> = lo(t42);
			let t44 = x14 + cat_w(t43, Z2);
			let t45 = lda_u32(t44, live);
			let t46 = words2(t25);
			stj_u32(live, t45, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t46[j] as usize * 136));
			let t47: u32 = (arg1.wrapping_add((4u32.wrapping_add(x19) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t48 = splat64(arg0 as usize as u64);
			let t49 = splat(t47);
			let t50 = ia3e80698c8502d14(l, lid0, live, t48, t49);
			let t51 = words2(t25);
			stj_u64(live, t50, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x19 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t51[j] as usize * 136));
			let t52 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t53 = x10.as_mut_ptr() as *const u8;
		let t54 = x18.as_mut_ptr() as *const u8;
		let t55 = icfabf8a01a917656(l, lid0, live, t53, 0u32, t54, 0u32, x13, &mut x12);
	}
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i28a850379607b0aa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i4c5515736cf5a08c(l, lid0, live, x0, x1, x2);
	let t1 = i4f33b62979af996e(l, lid0, live, x0, t0);
	res = ice2d56291c481414(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `consolidate_rowsout_inner`.
pub(super) unsafe fn i28d796c89ee9bb4a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let mut t10 = [0u32; 8];
			let mut t11 = t9;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t10[j] = if t12 { u32::MAX } else { 0 };
			}
			t8 = regs2(t10);
		} else {
			let t13 = ia64281cdbdba3f28(l, lid0, t6, arg5);
			t8 = splat(if t13 { u32::MAX } else { 0 });
		}
		t7 = bsl_r(t6, t8, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t14 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t15 = splat64(arg0 as usize as u64);
		let t16 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = ia3e80698c8502d14(l, lid0, live, t15, t16);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t19, 40);
		let t21 = ie013b1464237841f(l, lid0, live, t17, t20);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = splat64(arg0 as usize as u64);
		let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t27 = ia3e80698c8502d14(l, lid0, live, t25, t26);
		let t28 = ix_on(live, t18);
		let t29 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t28, 40);
		let t30 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t18);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 184);
		let t33 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t34 = t32 * t33;
		let t35 = iabc79fb61febd41e(l, lid0, live, t27, t29, t34);
		let t36 = i64061235876550ca(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t37 = clt_r(x9, t36);
		let t38 = live & t37;
		if any(&t38) {
			i7eaf2737e05abc46(l, lid0, t38, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, x9);
			id32b15f20f478e00(l, lid0, t38, t14.as_ptr() as *const u8, 0u32, t21.as_ptr() as *const u8, 0u32, x9);
		}
		let t39 = i803995b7480c73df(l, lid0, live, t14.as_ptr() as *const u8, 0u32);
		let t40 = ix_on(live, t18);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = i85c279888c4e1613(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let t43 = t41 * t42;
		let t44 = clt_r(x9, t43);
		let t45 = live & t44;
		if any(&t45) {
			let t46 = i0281f153c182b400(l, lid0, t45, t14.as_ptr() as *const u8, 0u32, x12);
			let t47 = bits(&t45);
			if t47.count_ones() <= 2 {
				let t48 = words4(x12);
				let t49 = words2(x9);
				let mut t50 = t47;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t52: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					let t53 = splat64((((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8) as usize as u64);
					let t54 = splat(t49[j]);
					iaadd44f65a95b3eb(l, lid0, splat(u32::MAX), t53, t51, t52, t54);
				}
			} else {
				icb2bf7c09e68a2c0(l, lid0, t45, x12, t35.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, x9);
			}
		}
	}
}

/// `sk_remove`.
pub(super) unsafe fn i2906d53969ff9dba(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x4, mut x9, mut x10, mut x11] = [Z2; 4];
	let [mut x3, mut x8] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t1 = addrs_w(x0, live);
	let t2 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t3 = lt64(x2_w, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x2_w, t4);
	}
	{
		let t7 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
		t4 = bsl_w(t6, t7, t4);
	}
	x2_w = t4;
	let t8 = eq64(x2_w, splat64(0u64));
	let t9 = t8 & live;
	if any(&t9) {
		return;
	}
	x3 = i7073a4a70e5df7c9(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = ifdc090c5cd4618af(l, lid0, live, x3);
	let t10 = splat64(0u64) - x2_w;
	i09af2ee84df78b3d(l, lid0, live, x0, x3, t10);
	let t11 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t12 = t11 - x2_w;
	sta_u64(x0, live, t12);
	let t13 = x0 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16 = eq64(t15, splat64(2u64));
	let t17 = t16 & live;
	if any(&t17) {
		idea3bad5f7343790(l, lid0, live, x0, x1, x2_w);
	} else {
		let t18 = x0 + splat64(8u64);
		let t19: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(1u64));
		let t22 = t21 & live;
		if any(&t22) {
			i6ac2f51250ff38ac(l, lid0, live, x0, x1, x2_w);
		} else {
			let t23 = x0 + splat64(8u64);
			let t24: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
			let t25 = ldj_u64(|j| (t24[j] as *const u8) as *const u8);
			let t26 = eq64(t25, splat64(0u64));
			let t27 = t26 & live;
			if any(&t27) {
				let t28 = ie6c97e72967b7c24(l, lid0, live, x0, x1, x2_w);
				let t29 = ne64(t28, splat64(0i64 as u64));
				let t30 = t29 & live;
				if any(&t30) {
					return;
				}
				x6 = 0u32;
				loop {
					if !(x6 < 256u32) { break; }
					let t31 = x0 + splat64(80u64);
					let t32: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t33 = t31 + splat64(x6 as u64);
					let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add((x6 as u64) as u64 as usize));
					let t35 = splat(0u8 as u32);
					sta_u8(t33, live, t35);
					let t36 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t37 = live;
				loop {
					let t38 = x0 + splat64(16u64);
					let t39: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(16u64 as u64 as usize));
					let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
					let t41 = lt64(splat64(x7 as u64), t40);
					t37 = t37 & t41;
					if !any(&t37) { break; }
					let mut t42 = Z2;
					let t43 = x0 + splat64(1360u64);
					let t44: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
					let t45 = t43 + splat64((x7 as u64).wrapping_mul(16u64));
					let t46: [usize; 8] = core::array::from_fn(|j| t44[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
					let t47 = t45 + splat64(1u64.wrapping_mul(8u64));
					let t48: [usize; 8] = core::array::from_fn(|j| t46[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
					let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
					let t50 = ge64s(splat64(0i64 as u64), t49);
					let t51 = t50 & t37;
					if any(&t51) {
						t42 = t42 | t37;
					}
					let t52: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t42[r])));
					if any(&t52) {
						let t53 = x0 + splat64(1360u64);
						let t54: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
						let t55 = t53 + splat64((x7 as u64).wrapping_mul(16u64));
						let t56: [usize; 8] = core::array::from_fn(|j| t54[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
						let t57 = t55 + splat64(0u64.wrapping_mul(8u64));
						let t58: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
						let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
						let t60: R<4>;
						let t61 = bits(&t37);
						if t61.count_ones() <= 2 {
							let t62 = words4(t59);
							let mut t63 = [0u32; 16];
							let mut t64 = t61;
							while t64 != 0 {
								let j = t64.trailing_zeros() as usize;
								t64 &= t64 - 1;
								let t65 = splat64((((t62[8 + j] as u64) << 32 | t62[j] as u64) as i64) as u64);
								let t66 = i7073a4a70e5df7c9(l, lid0, splat(u32::MAX), t65);
								t63[j] = vgetq_lane_u32::<0>(t66[0]);
								t63[8 + j] = vgetq_lane_u32::<0>(t66[2]);
							}
							t60 = regs4(t63);
						} else {
							t60 = i7073a4a70e5df7c9(l, lid0, t37, t59);
						}
						x8 = t60;
						let t67: R<2>;
						let t68 = bits(&t37);
						if t68.count_ones() <= 2 {
							let t69 = words4(x8);
							let mut t70 = [0u32; 8];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = splat64((t69[8 + j] as u64) << 32 | t69[j] as u64);
								let t73 = id3920262b53e903a(l, lid0, splat(u32::MAX), t72);
								t70[j] = vgetq_lane_u32::<0>(t73[0]);
							}
							t67 = regs2(t70);
						} else {
							t67 = id3920262b53e903a(l, lid0, t37, x8);
						}
						x9 = t67;
						let t74: R<2>;
						let t75 = bits(&t37);
						if t75.count_ones() <= 2 {
							let t76 = words4(x8);
							let mut t77 = [0u32; 8];
							let mut t78 = t75;
							while t78 != 0 {
								let j = t78.trailing_zeros() as usize;
								t78 &= t78 - 1;
								let t79 = splat64((t76[8 + j] as u64) << 32 | t76[j] as u64);
								let t80 = ifdc090c5cd4618af(l, lid0, splat(u32::MAX), t79);
								t77[j] = t80;
							}
							t74 = regs2(t77);
						} else {
							let t81 = ifdc090c5cd4618af(l, lid0, t37, x8);
							t74 = splat(t81);
						}
						x10 = t74;
						let t82 = x0 + splat64(80u64);
						let t83: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
						let t84: R<2> = lo(x9);
						let t85 = t82 + cat_w(t84, Z2);
						let t86 = lda_u8(t85, t37);
						let t87 = cgt_r(x10, t86);
						let t88 = t87 & t37;
						if any(&t88) {
							let t89: R<2> = R(core::array::from_fn(|r| vandq_u32(x10[r], vdupq_n_u32(255))));
							let t90 = x0 + splat64(80u64);
							let t91: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
							let t92: R<2> = lo(x9);
							let t93 = t90 + cat_w(t92, Z2);
							sta_u8(t93, t37, t89);
						}
					}
					let t94 = t37 & live;
					let t95 = x7;
					x7 = x7.wrapping_add(1u32);
				}
			} else {
				x11 = if539e22d375b85b3(l, lid0, live, x4, x5);
				let t96 = x0 + splat64(51536u64);
				let t97: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t98: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t99: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t100 = cat_w(t98, t99);
				let t101 = t96 + t100;
				let t102 = lda_u32(t101, live);
				let t103: R<2> = lo(x2_w);
				let t104 = cgt_r(t102, t103);
				let mut t105 = Z2;
				let t106 = live & t104;
				let t107 = live & !t104;
				{
					let t108 = x0 + splat64(51536u64);
					let t109: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
					let t110: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t111: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t112 = cat_w(t110, t111);
					let t113 = t108 + t112;
					let t114 = lda_u32(t113, t106);
					let t115: R<2> = lo(x2_w);
					let t116 = t114 - t115;
					t105 = bsl_r(t106, t116, t105);
				}
				{
					let t117 = Z2;
					t105 = bsl_r(t107, t117, t105);
				}
				let t118 = x0 + splat64(51536u64);
				let t119: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t120: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t121: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t122 = cat_w(t120, t121);
				let t123 = t118 + t122;
				sta_u32(t123, live, t105);
				let t124: u32;
				if ((x5) < (32u32)) {
					t124 = x5;
				} else {
					t124 = 32u32;
				}
				x12 = t124;
				let t125 = x0 + splat64(51536u64);
				let t126: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t127: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t128: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t129 = cat_w(t127, t128);
				let t130 = t125 + t129;
				let t131 = lda_u32(t130, live);
				let t132 = Z2;
				let t133 = ceq_r(t131, t132);
				let t134 = x0 + splat64(80u64);
				let t135: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
				let t136: R<2> = lo(x4);
				let t137 = t134 + cat_w(t136, Z2);
				let t138 = lda_u8(t137, live);
				let t139 = splat(x12);
				let t140 = cge_r(t139, t138);
				let t141 = t133 & t140;
				let t142 = t141 & live;
				if any(&t142) {
					let t143 = id864c6828bf275a4(l, lid0, live, x0, x4);
					let t144 = x0 + splat64(80u64);
					let t145: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t146: R<2> = lo(x4);
					let t147 = t144 + cat_w(t146, Z2);
					let t148 = splat(t143 as u32);
					sta_u8(t147, live, t148);
				}
			}
		}
	}
}

/// `row_blob`.
pub(super) unsafe fn i2918abefd5352608(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<4>, x3: R<2>, x4: u32, x5b: *const u8, x5i: u32) -> R<2> {
	let mut x6: [R<4>; 4] = [Z4; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat(x4.wrapping_add(x7));
		let t1 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t0);
		let t2 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t2] = bsl_w(live, t1, x6[t2]);
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = i170fa418fca14c42(l, lid0, live, arg0, x1, &mut x6, x5b, x5i);
	return res;
}

/// `probe_of`.
pub(super) unsafe fn i29449ef87ecca910(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> [[u8; 112]; 8] {
	let mut x4 = [[0u8; 112]; 8];
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 112));
	let t3 = splat(x1);
	let t4 = words2(t1);
	stj_u32(live, t3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t4[j] as usize * 112));
	let t5 = splat(4294967295u32);
	let t6 = words2(t1);
	stj_u32(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t6[j] as usize * 112));
	let t7 = splat(x1);
	let t8 = words2(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = splat(x2);
	let t10 = words2(t1);
	stj_u32(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t10[j] as usize * 112));
	let t11 = words2(t1);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = splat(2u32);
	let t13 = words2(t1);
	stj_u32(live, t12, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t13[j] as usize * 112));
	let t14 = words2(t1);
	stj_u32(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t14[j] as usize * 112));
	let t15 = Z2;
	let t16 = words2(t1);
	stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t16[j] as usize * 112));
	let t17 = words2(t1);
	stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t17[j] as usize * 112));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i2a76591c8f9f602c(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i1b554501d0d294f8(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i2a9cac71882e0356(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i54706db59eccdb9f(l, lid0, live, x0, x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `ix_entry`.
pub(super) unsafe fn i2b170609c6dafd00(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0.wrapping_add(112u32));
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2 = splat(120u32);
	let t3 = x2 * t2;
	res = t1 + t3;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn i2b38508513266efa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x3, mut x4, mut x5] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<4>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i3ef2e6037b3adfc2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = i68321b031149ebd5(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i68321b031149ebd5(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i322123045216bc8b(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = Z2;
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = t18 & t20;
		t15 = t15 & t21;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = t22 & t24;
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = x3 + x4;
			let t30 = t28 + t29;
			let t31 = lda_u8(t30, t22);
			let t32: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t33 = splat(255u32);
			let t34 = t32 & t33;
			let t35 = cne_r(t31, t34);
			let t36 = t25 | t35;
			let t37 = t22 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t22 & live;
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = x4 + splat64(1u64);
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = t22 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t43 = Z2;
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = t44 & t45;
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `text_byte`.
pub(super) unsafe fn i2c38be092f79a20e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(36u64);
	let t1 = lda_u32(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = lda_u32(t2, live);
	let t4 = ceq_r(t1, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = x0 + splat64(24u64);
		let t7 = x0 + splat64(28u64);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words4(x0);
			let t11 = words4(t6);
			let t12 = words4(t7);
			let mut t13 = [0u32; 8];
			let mut t14 = t9;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = iab4c8dc05050ee53(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as u64 as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t8 = regs2(t13);
		} else {
			t8 = if9385eee74987c82(l, lid0, t5, x0, t6, t7);
		}
		let t16 = x0 + splat64(32u64);
		sta_u32(t16, t5, t8);
		let t17 = x0 + splat64(36u64);
		let t18 = Z2;
		sta_u32(t17, t5, t18);
		let t19 = x0 + splat64(32u64);
		let t20 = lda_u32(t19, t5);
		let t21 = ceq_r(t20, t18);
		let t22 = t5 & t21;
		{
			let t23 = splat((-1i32) as u32);
			res = bsl_r(t22, t23, res);
			live = live & !t22;
		}
		let t24 = t5 & live;
		if any(&t24) {
			let t25 = x0 + splat64(32u64);
			let t26 = lda_u32(t25, t24);
			let t27 = splat(4294967295u32);
			let t28 = ceq_r(t26, t27);
			let t29 = t24 & t28;
			{
				let t30 = splat((-2i32) as u32);
				res = bsl_r(t29, t30, res);
				live = live & !t29;
			}
		}
	}
	if any(&live) {
		let t31 = x0 + splat64(28u64);
		let t32 = lda_u32(t31, live);
		let t33 = x0 + splat64(36u64);
		let t34 = lda_u32(t33, live);
		let t35 = t34;
		let t36 = splat(1u32);
		let t37 = t34 + t36;
		sta_u32(t33, live, t37);
		let t38 = splat(8u32);
		let t39 = t38 * t35;
		let t40: R<2> = R(core::array::from_fn(|r| vshlq_u32(t32[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t39[r], vdupq_n_u32(31)))))));
		let t41 = splat(255u32);
		let t42 = t40 & t41;
		res = bsl_r(live, t42, res);
		live = live & !live;
	}
	res
}


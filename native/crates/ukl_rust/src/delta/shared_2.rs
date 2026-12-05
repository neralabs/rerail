//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_shape`.
pub(super) unsafe fn i079fff2bee6a0af7(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 37], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z2; 11];
	let [mut x8, mut x11, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	x4 = t0;
	x5 = *((*x0)[35].as_mut_ptr().add(1 * 2) as *mut R<2>);
	let mut t1 = live;
	let mut t2 = Z2;
	loop {
		let t3 = Z2;
		let t4 = cgt_r(x5, t3);
		t1 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t1[r], t2[r]), t4[r])));
		if !any(&t1) { break; }
		let mut t5 = Z2;
		let t6: R<2>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = words2(*((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i3f296b648cb85c21(l, lid0, splat(u32::MAX), t8[j]);
				t9[j] = t11;
			}
			t6 = regs2(t9);
		} else {
			t6 = i31ef643cf0d07c16(l, lid0, t1, *((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
		}
		let t12: R<2>;
		let t13 = bits(&t1);
		if t13.count_ones() <= 2 {
			let t14 = words4((*x0)[34]);
			let t15 = words2(*((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i04e8b1d19b388ab6(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i23b1f571ee3af9e9(l, lid0, t1, (*x0)[34], *((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
		}
		let t19 = splat(36u32);
		let t20 = t19 * t12;
		let t21 = t6 + t20;
		let t22 = splat(1u32);
		let t23 = x5 - t22;
		let t24 = splat(2u32);
		let t25 = t24 * t23;
		let t26 = t25 + t3;
		let t27 = splat(4u32);
		let t28 = t27 * t26;
		let t29 = t21 + t28;
		let t30: R<2> = lo(t29);
		let t31 = (*x0)[34] + cat_w(t30, Z2);
		let t32 = lda_u32(t31, t1);
		let t33 = cne_r(t32, *((*x0)[36].as_mut_ptr().add(0 * 2) as *mut R<2>));
		let t34 = t1 & t33;
		if any(&t34) {
			t2 = t2 | t34;
		}
		let t35: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t1[r], live[r]), t2[r]), t5[r])));
		if any(&t35) {
			let t36: R<2>;
			let t37 = bits(&t35);
			if t37.count_ones() <= 2 {
				let t38 = words2(*((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
				let mut t39 = [0u32; 8];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i3f296b648cb85c21(l, lid0, splat(u32::MAX), t38[j]);
					t39[j] = t41;
				}
				t36 = regs2(t39);
			} else {
				t36 = i31ef643cf0d07c16(l, lid0, t35, *((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
			}
			let t42: R<2>;
			let t43 = bits(&t35);
			if t43.count_ones() <= 2 {
				let t44 = words4((*x0)[34]);
				let t45 = words2(*((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i04e8b1d19b388ab6(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = t48;
				}
				t42 = regs2(t46);
			} else {
				t42 = i23b1f571ee3af9e9(l, lid0, t35, (*x0)[34], *((*x0)[35].as_mut_ptr().add(0 * 2) as *mut R<2>));
			}
			let t49 = t19 * t42;
			let t50 = t36 + t49;
			let t51 = x5 - t22;
			let t52 = t24 * t51;
			let t53 = t52 + t22;
			let t54 = t27 * t53;
			let t55 = t50 + t54;
			let t56: R<2> = lo(t55);
			let t57 = (*x0)[34] + cat_w(t56, Z2);
			x6 = lda_u32(t57, t35);
			let t58 = i6f4fc0c45d7dd118(l, lid0, t35, &mut (*x0), x6);
			let t59 = t35 & t58;
			if any(&t59) {
				t5 = t5 | t59;
			}
			let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t35[r], live[r]), t2[r]), t5[r])));
			if any(&t60) {
				let t61 = i1b7400bd36db0219(l, lid0, t60, &mut (*x0), x6);
				let t62 = splat(21u32);
				let t63 = ceq_r(t61, t62);
				let t64 = t60 & t63;
				{
					x4 = bsl_r(t64, x6, x4);
				}
				t2 = t2 | t60;
			}
		}
		let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t2[r])));
		let t66 = x5;
		x5 = x5 + t65;
	}
	let t67 = ceq_r(x4, t0);
	let mut t68 = Z2;
	let t69 = live & t67;
	let t70 = live & !t67;
	{
		t68 = bsl_r(t69, t0, t68);
	}
	if any(&t70) {
		let t71 = i778813583b779684(l, lid0, t70, &mut (*x0), x4, 26u32);
		t68 = bsl_r(t70, t71, t68);
	}
	x7 = t68;
	let t72 = ceq_r(x7, t0);
	let t73 = live & t72;
	if any(&t73) {
		let mut t74 = t73;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t74, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t75 = splat(14u32);
			res = bsl_r(t74, t75, res);
			live = live & !t74;
			t74 = t74 & live;
			if any(&t74) {
				let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t74 = t74 & t76;
			}
			if !any(&t74) { break; }
		}
	}
	if any(&live) {
		let mut t77 = live;
		loop {
			x9 = ie2a4b90f310d0a25(l, lid0, t77, &mut (*x0), x7, &mut x8, &mut (*x3));
			let t78 = cne_r(x9, t0);
			let t79 = t77 & t78;
			{
				res = bsl_r(t79, x9, res);
				live = live & !t79;
			}
			t77 = t77 & live;
			if any(&t77) {
				let t80 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t77 = t77 & t80;
			}
			if !any(&t77) { break; }
		}
		if any(&live) {
			let t81 = Z2;
			x10 = t81;
			let t82 = splat64(0i64 as u64);
			x11 = t82;
			x12 = t82;
			x13 = i4619b8d23e73c712(l, lid0, live, &mut (*x0), x2);
			let mut t83 = live;
			loop {
				let t84 = cne_r(x13, t0);
				t83 = t83 & t84;
				if !any(&t83) { break; }
				let mut t85 = Z2;
				let t86 = icf5ae1853fb32bec(l, lid0, t83, &mut (*x0), x13);
				let t87 = !t86;
				let t88 = t83 & !t87;
				let mut t89: R<2> = t87;
				if any(&t88) {
					let t90 = i32ffcf8f29a506d8(l, lid0, t88, &mut (*x0), x13);
					let t91 = splat(12u32);
					let t92 = cne_r(t90, t91);
					t89 = bsl_r(t88, t92, t89);
				}
				let t93 = t83 & t89;
				if any(&t93) {
					t85 = t85 | t93;
				}
				let t94: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t83[r], live[r]), t85[r])));
				if any(&t94) {
					let t95 = i1b7400bd36db0219(l, lid0, t94, &mut (*x0), x13);
					let t96 = splat(41u32);
					let t97 = cne_r(t95, t96);
					let t98 = t94 & t97;
					if any(&t98) {
						let mut t99 = t98;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t99, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t100 = splat(15u32);
							res = bsl_r(t99, t100, res);
							live = live & !t99;
							t99 = t99 & live;
							if any(&t99) {
								let t101 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t99 = t99 & t101;
							}
							if !any(&t99) { break; }
						}
					}
					let t102: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t94[r], live[r]), t85[r])));
					if any(&t102) {
						let t103 = ceq_r(x10, t81);
						let t104 = t102 & t103;
						{
							let t105 = i905c4c9da9f74b94(l, lid0, t104, &mut (*x0), x13);
							x11 = bsl_w(t104, t105, x11);
						}
						let t106 = splat(1u32);
						let t107 = ceq_r(x10, t106);
						let t108 = t102 & t107;
						{
							let t109 = i905c4c9da9f74b94(l, lid0, t108, &mut (*x0), x13);
							x12 = bsl_w(t108, t109, x12);
						}
						let t110 = x10;
						x10 = x10 - t102;
					}
				}
				let t111 = t83 & live;
				let t112 = i12ee3646c104aaa4(l, lid0, t111, &mut (*x0), x2, x13);
				x13 = bsl_r(t111, t112, x13);
				t83 = t83 & live;
			}
			if any(&live) {
				let t113 = eq64(x12, (*x0)[29]);
				let t114 = live & t113;
				let mut t115: R<2> = t113;
				if any(&t114) {
					let t116 = ne64((*x0)[29], splat64(0i64 as u64));
					t115 = bsl_r(t114, t116, t115);
				}
				let t117 = splat(3u32);
				let t118 = ceq_r(x10, t117);
				x14 = t115 & t118;
				let t119 = eq64(x12, (*x0)[30]);
				let t120 = live & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ne64((*x0)[30], splat64(0i64 as u64));
					t121 = bsl_r(t120, t122, t121);
				}
				x15 = t121;
				let t123 = clt_r(x10, t117);
				let t124 = x14 | x15;
				let t125 = !t124;
				let t126 = t123 | t125;
				let t127 = live & t126;
				if any(&t127) {
					let mut t128 = t127;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t128, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t129 = splat(15u32);
						res = bsl_r(t128, t129, res);
						live = live & !t128;
						t128 = t128 & live;
						if any(&t128) {
							let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t128 = t128 & t130;
						}
						if !any(&t128) { break; }
					}
				}
				if any(&live) {
					x16 = bsl_r(live, t81, x16);
					let t131 = i4619b8d23e73c712(l, lid0, live, &mut (*x0), x2);
					x17 = bsl_r(live, t131, x17);
					let mut t132 = live;
					loop {
						let t133 = cne_r(x17, t0);
						t132 = t132 & t133;
						if !any(&t132) { break; }
						let mut t134 = Z2;
						let t135 = icf5ae1853fb32bec(l, lid0, t132, &mut (*x0), x17);
						let t136 = !t135;
						let t137 = t132 & !t136;
						let mut t138: R<2> = t136;
						if any(&t137) {
							let t139 = i32ffcf8f29a506d8(l, lid0, t137, &mut (*x0), x17);
							let t140 = splat(12u32);
							let t141 = cne_r(t139, t140);
							t138 = bsl_r(t137, t141, t138);
						}
						let t142 = t132 & t138;
						if any(&t142) {
							t134 = t134 | t142;
						}
						let t143: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t132[r], live[r]), t134[r])));
						if any(&t143) {
							let t144 = splat(2u32);
							let t145 = cge_r(x16, t144);
							let t146 = t143 & t145;
							if any(&t146) {
								let t147 = i905c4c9da9f74b94(l, lid0, t146, &mut (*x0), x17);
								let t148 = cat_w(lo(x2), Z2);
								i72022d2461ad8206(l, lid0, t146, x1b, x1i, 8u32, (*x0)[22], x8, x11, x12, t147, t148);
							}
							let t149 = x16;
							x16 = x16 - t143;
						}
						let t150 = t132 & live;
						let t151 = i12ee3646c104aaa4(l, lid0, t150, &mut (*x0), x2, x17);
						x17 = bsl_r(t150, t151, x17);
					}
					res = bsl_r(live, t0, res);
					live = live & !live;
				}
			}
		}
	}
	res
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

/// `seq_val`.
pub(super) unsafe fn i07efd32e0ead7505(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i35d9cab48509a4d3(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13 = cge_r(t11, t12);
		let t14 = i0881f5d584297174(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<4>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words2(t9);
			let t18 = words4(x3);
			let t19 = words4(t14);
			let mut t20 = [0u32; 16];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), t17[j], ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t15 = regs4(t20);
		} else {
			t15 = i0f612c864f074189(l, lid0, t6, t9, x3, t14);
		}
		t5 = bsl_w(t6, t15, t5);
	}
	{
		t5 = bsl_w(t7, x3, t5);
	}
	res = t5;
	return res;
}

/// `cands_of`.
pub(super) unsafe fn i08007d7c799f00d3(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [u8; 24] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: bool = false;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 24] = [0u8; 24];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = a1;
	x4 = 0u32;
	loop {
		let mut t0: bool = x3 != 4294967295u32;
		if t0 {
			t0 = x3 != a0;
		}
		if !t0 { break; }
		let t1 = i73e42819266dde6d(l, lid0, splat(u32::MAX), arg0, x3);
		let t2 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t1.as_ptr());
		x4 = x4.wrapping_add(t2);
		x3 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	let mut t3: bool = a0 == 4294967295u32;
	if !t3 {
		t3 = x3 != a0;
	}
	x2_20 = t3;
	let t4: u32;
	if x2_20 {
		let t5: u32;
		if ((x2_8) > (x2_12)) {
			t5 = x2_8;
		} else {
			t5 = x2_12;
		}
		t4 = t5;
	} else {
		t4 = x2_12.wrapping_sub(x2_8).wrapping_add(x4);
	}
	x2_16 = t4;
	let mut t6 = [0u8; 24];
	(t6.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t6.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t6.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t6.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t6.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t6.as_mut_ptr().add(20) as *mut bool).write_unaligned(x2_20);
	(t6.as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21);
	(t6.as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22);
	res = (t6.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `replace_rows_header_inner`.
pub(super) unsafe fn i08297e06bc79c72f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13: *const u8 = t12.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			i45fa684c90fd0cc6(l, lid0, live, t11, t13);
			let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wave_semi_count_items_inner`.
pub(super) unsafe fn i08520b3fdd6f31d5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie20bbb39a8cbf658(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie20bbb39a8cbf658(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_lower`.
pub(super) unsafe fn i0858665069bc3e0e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x19: bool = false;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x45: u32 = 0;
	let mut x63: u32 = 0;
	let mut x72: u32 = 0;
	let mut x83: u32 = 0;
	let mut x91: u32 = 0;
	let [mut x11, mut x15, mut x16, mut x17, mut x18, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x33, mut x34, mut x35, mut x36, mut x38, mut x39, mut x41, mut x46, mut x48, mut x53, mut x54, mut x55, mut x56, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x84, mut x86, mut x87, mut x88, mut x89, mut x90, mut x92, mut x94, mut x95, mut x96, mut x97] = [Z2; 59];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x14, mut x20, mut x21, mut x28, mut x32, mut x44, mut x47, mut x49, mut x50, mut x51, mut x52, mut x65, mut x79, mut x85, mut x93] = [Z4; 20];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i0783555482ba722f(l, lid0, live, x0, x2);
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
		x8 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t9);
		x11 = ibff467199dbc8629(l, lid0, live, x0, x1, x8, x9);
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = regs4(t12);
		} else {
			let t16 = i2d811dd0d40d6ed8(l, lid0, live, x1, 29u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<4>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 28u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, live, x1, 28u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		let t24: R<4>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 16];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 30u32);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t24 = regs4(t26);
		} else {
			let t30 = i2d811dd0d40d6ed8(l, lid0, live, x1, 30u32);
			t24 = splat64(t30 as u64);
		}
		x14 = t24;
		x15 = t1;
		x16 = t1;
		x17 = t7;
		x18 = t7;
		x19 = 1i32 != 0;
		let t31 = splat64(0i64 as u64);
		x20 = t31;
		x21 = t31;
		x22 = i0394297a2d3236d8(l, lid0, live, x0, x8, x9, 1i32 != 0, t31, t31);
		let mut t32 = live;
		loop {
			let t33 = cne_r(x22, t1);
			t32 = t32 & t33;
			if !any(&t32) { break; }
			x20 = i1402d12c24b15e5d(l, lid0, t32, x0, x22);
			x21 = ic73746ec1e691f71(l, lid0, t32, x0, x22);
			x19 = 0i32 != 0;
			let t34 = splat(a2);
			let t35 = splat(4u32);
			let t36 = i6fd4fd02b9903dc0(l, lid0, t32, t5, t34, x22, t35);
			let t37 = splat(5u32);
			let t38 = i6fd4fd02b9903dc0(l, lid0, t32, t5, t34, x22, t37);
			let t39: R<2>;
			let t40 = bits(&t32);
			if t40.count_ones() <= 2 {
				let t41 = words4(t36);
				let t42 = words4(t38);
				let mut t43 = [0u32; 8];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = i086753cbbbf23873(l, lid0, splat(u32::MAX), x1, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as i64, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64);
					t43[j] = if t45 { u32::MAX } else { 0 };
				}
				t39 = regs2(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t39 = ia96ed6cf68e2dfc8(l, lid0, t32, t46, t36, t38);
			}
			let t47 = !t39;
			let t48 = t32 & t47;
			{
				let t49 = x18;
				x18 = x18 - t48;
				let t50 = cgt_r(x3, t7);
				let t51 = ceq_r(x18, x3);
				let t52 = t50 & t51;
				let t53 = t48 & t52;
				{
					x15 = bsl_r(t53, x22, x15);
					x16 = bsl_r(t53, x17, x16);
				}
			}
			let t54 = x17;
			x17 = x17 - t32;
			let t55 = t32 & live;
			x22 = i0394297a2d3236d8(l, lid0, t55, x0, x8, x9, x19, x20, x21);
		}
		let t56 = !x11;
		let t57 = x18 + t8;
		let t58 = ceq_r(x3, t57);
		x23 = t56 & t58;
		let t59 = splat64(((-1i32) as i64) as u64);
		let t60 = splat64(((-1i32) as i64) as u64);
		x24 = i0fef4c6c6236848c(l, lid0, live, x0, x8, x9, t59, t60);
		let t61: R<2> = lo(x8);
		let t62 = x4 + t7;
		let t63 = words2(t62);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let t64: R<2> = lo(x9);
		let t65 = splat(4u32);
		let t66 = x4 + t65;
		let t67 = words2(t66);
		stj_u32(live, t64, |j| (x1 as *mut u8).add(t67[j] as usize * 1));
		let t68: R<2> = lo(x10);
		let t69 = splat(8u32);
		let t70 = x4 + t69;
		let t71 = words2(t70);
		stj_u32(live, t68, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
		let t72 = iec52126f3e375dfb(l, lid0, live, x0, x8);
		let t73 = splat(12u32);
		let t74 = x4 + t73;
		let t75 = words2(t74);
		stj_u32(live, t72, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let t76 = splat(16u32);
		let t77 = x4 + t76;
		let t78 = words2(t77);
		stj_u32(live, x16, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let mut t79 = Z2;
		let t80 = live & x11;
		let t81 = live & !x11;
		{
			t79 = bsl_r(t80, t7, t79);
		}
		{
			let mut t82 = Z2;
			let t83 = t81 & x23;
			let t84 = t81 & !x23;
			{
				t82 = bsl_r(t83, t9, t82);
			}
			{
				t82 = bsl_r(t84, t8, t82);
			}
			t79 = bsl_r(t81, t82, t79);
		}
		let t85 = splat(20u32);
		let t86 = x4 + t85;
		let t87 = words2(t86);
		stj_u32(live, t79, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let mut t88 = Z2;
		let t89 = live & x23;
		let t90 = live & !x23;
		{
			t88 = bsl_r(t89, t8, t88);
		}
		{
			t88 = bsl_r(t90, t7, t88);
		}
		let t91 = x17 + t88;
		let t92 = splat(24u32);
		let t93 = x4 + t92;
		let t94 = words2(t93);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(28u32);
		let t96 = x4 + t95;
		let t97 = words2(t96);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		let t98 = splat(32u32);
		let t99 = x4 + t98;
		let t100 = words2(t99);
		stj_u32(live, x24, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101 = splat(36u32);
		let t102 = x4 + t101;
		let t103 = words2(t102);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t103[j] as usize * 1));
		let t104 = splat(40u32);
		let t105 = x4 + t104;
		let t106 = words2(t105);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		let t107 = splat(44u32);
		let t108 = x4 + t107;
		let t109 = words2(t108);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t109[j] as usize * 1));
		x25 = t73;
		x26 = t7;
		x27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x28 = splat64(0u64);
		let t110 = live & x23;
		if any(&t110) {
			let t111 = t65 * x25;
			let t112 = x4 + t111;
			let t113 = splat(7u32);
			let t114 = words2(t112);
			stj_u32(t110, t113, |j| (x1 as *mut u8).add(t114[j] as usize * 1));
			let t115: R<2> = lo(x10);
			let t116 = x25 + t8;
			let t117 = t65 * t116;
			let t118 = x4 + t117;
			let t119 = words2(t118);
			stj_u32(t110, t115, |j| (x1 as *mut u8).add(t119[j] as usize * 1));
			let t120 = x25 + t9;
			let t121 = t65 * t120;
			let t122 = x4 + t121;
			let t123 = words2(t122);
			stj_u32(t110, x24, |j| (x1 as *mut u8).add(t123[j] as usize * 1));
			let t124 = splat(3u32);
			let t125 = x25 + t124;
			let t126 = t65 * t125;
			let t127 = x4 + t126;
			let t128 = splat(511u32);
			let t129 = words2(t127);
			stj_u32(t110, t128, |j| (x1 as *mut u8).add(t129[j] as usize * 1));
			let t130 = x25 + t65;
			let t131 = t65 * t130;
			let t132 = x4 + t131;
			let t133 = words2(t132);
			stj_u32(t110, t1, |j| (x1 as *mut u8).add(t133[j] as usize * 1));
			let t134 = splat(5u32);
			let t135 = x25 + t134;
			let t136 = t65 * t135;
			let t137 = x4 + t136;
			let t138 = words2(t137);
			stj_u32(t110, t1, |j| (x1 as *mut u8).add(t138[j] as usize * 1));
			let t139 = splat(6u32);
			let t140 = x25 + t139;
			let t141 = t65 * t140;
			let t142 = x4 + t141;
			let t143 = words2(t142);
			stj_u32(t110, t7, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
			x29 = t7;
			x30 = 0u32;
			let mut t144 = t110;
			loop {
				let t145 = splat(x30);
				let t146 = clt_r(t145, x24);
				t144 = t144 & t146;
				if !any(&t144) { break; }
				let t147 = splat64(((-1i32) as i64) as u64);
				let t148 = splat64(((-1i32) as i64) as u64);
				let t149 = splat64((x30 as i64) as u64);
				x31 = i6b9055e007f22be3(l, lid0, t144, x0, x8, x9, t147, t148, t149);
				let t150 = ceq_r(x31, t1);
				let t151 = t144 & t150;
				{
					res = bsl_r(t151, t69, res);
					live = live & !t151;
				}
				let t152 = t144 & live;
				if any(&t152) {
					let t153 = cat_w(lo(x31), Z2);
					x33 = idda650566f6ef327(l, lid0, t152, x0, x8, t153, &mut x32);
					x34 = t7;
					let t154 = x25 + t69;
					let t155 = splat(4u32.wrapping_mul(x30));
					x35 = t154 + t155;
					let t156 = t65 * x35;
					let t157 = x4 + t156;
					let t158 = words2(t157);
					stj_u32(t152, t7, |j| (x1 as *mut u8).add(t158[j] as usize * 1));
					let t159 = ceq_r(x33, t8);
					let t160 = t152 & t159;
					if any(&t160) {
						let t161: R<2>;
						let t162 = bits(&t160);
						if t162.count_ones() <= 2 {
							let t163 = words2(x4);
							let t164 = words2(x35);
							let t165 = words4(x32);
							let mut t166 = [0u32; 8];
							let mut t167 = t162;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t163[j], t164[j], ((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64);
								t166[j] = t168;
							}
							t161 = regs2(t166);
						} else {
							t161 = i54bcb1da4862f156(l, lid0, t160, x1, x4, x35, x32);
						}
						x36 = t161;
						let t169 = cne_r(x36, t1);
						let t170 = t160 & t169;
						if any(&t170) {
							x33 = bsl_r(t170, t124, x33);
							let t171 = x36 + t8;
							let t172 = t65 * t171;
							let t173 = x4 + t172;
							let t174 = ix_on(t170, t173);
							let t175 = ld_u32(x1 as *const u8, t174, 1);
							x34 = bsl_r(t170, t175, x34);
						}
						let t176 = t160 & !t169;
						{
							let t177: R<2>;
							let t178 = bits(&t176);
							if t178.count_ones() <= 2 {
								let mut t179 = [0u32; 8];
								let mut t180 = t178;
								while t180 != 0 {
									let j = t180.trailing_zeros() as usize;
									t180 &= t180 - 1;
									let t181 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x30);
									t179[j] = t181;
								}
								t177 = regs2(t179);
							} else {
								let t182 = i1810c14a5cd977f1(l, lid0, t176, 0u32, 254u32, x30);
								t177 = splat(t182);
							}
							x34 = bsl_r(t176, t177, x34);
						}
					}
					let t183 = t152 & !t159;
					if any(&t183) {
						let t184 = ceq_r(x33, t139);
						let t185 = t183 & t184;
						{
							res = bsl_r(t185, t139, res);
							live = live & !t185;
						}
						let t186 = t183 & !t184;
						if any(&t186) {
							let t187 = ceq_r(x33, t7);
							let t188 = t186 & t187;
							{
								res = bsl_r(t188, t69, res);
								live = live & !t188;
							}
						}
					}
					let t189 = t152 & live;
					if any(&t189) {
						let t190 = ceq_r(x33, t65);
						let t191 = ceq_r(x33, t134);
						let t192 = t190 | t191;
						let t193 = t189 & t192;
						{
							let t194 = splat(1u32.wrapping_shl(x30 as u32));
							let t195 = x29 | t194;
							x29 = bsl_r(t193, t195, x29);
						}
						let t196 = t65 * x35;
						let t197 = x4 + t196;
						let t198 = words2(t197);
						stj_u32(t189, x33, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
						let t199 = x35 + t8;
						let t200 = t65 * t199;
						let t201 = x4 + t200;
						let t202 = words2(t201);
						stj_u32(t189, x34, |j| (x1 as *mut u8).add(t202[j] as usize * 1));
						let t203: R<2> = lo(x32);
						let t204 = x35 + t9;
						let t205 = t65 * t204;
						let t206 = x4 + t205;
						let t207 = words2(t206);
						stj_u32(t189, t203, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
						let t208 = shr64(x32, 32u64 as u32);
						let t209: R<2> = lo(t208);
						let t210 = x35 + t124;
						let t211 = t65 * t210;
						let t212 = x4 + t211;
						let t213 = words2(t212);
						stj_u32(t189, t209, |j| (x1 as *mut u8).add(t213[j] as usize * 1));
					}
				}
				let t214 = t144 & live;
				let t215 = x30;
				x30 = x30.wrapping_add(1u32);
				t144 = t144 & live;
			}
			let t216 = t110 & live;
			if any(&t216) {
				let t217 = x25 + t113;
				let t218 = t65 * t217;
				let t219 = x4 + t218;
				let t220 = words2(t219);
				stj_u32(t216, x29, |j| (x1 as *mut u8).add(t220[j] as usize * 1));
				let t221 = t65 * x24;
				let t222 = t69 + t221;
				let t223 = x25 + t222;
				x25 = bsl_r(t216, t223, x25);
				x26 = bsl_r(t216, t8, x26);
				let t224 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x27 = bsl_r(t216, t224, x27);
			}
		}
		if any(&live) {
			x37 = 0u32;
			let mut t225 = live;
			loop {
				let t226 = splat(x37);
				let t227 = clt_r(t226, x17);
				t225 = t225 & t227;
				if !any(&t225) { break; }
				let mut t228 = Z2;
				x38 = t1;
				let t229 = cne_r(x15, t1);
				let t230: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t229[r])));
				let t231 = t225 & t230;
				{
					x38 = bsl_r(t231, x16, x38);
				}
				let t232 = t225 & !t230;
				if any(&t232) {
					let t233 = cne_r(x15, t1);
					let t234: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x37 > 0u32 { u32::MAX } else { 0 }), t233[r])));
					x39 = t234 | x23;
					x40 = 0u32;
					let mut t235 = t232;
					loop {
						let t236 = splat(x40);
						let t237 = clt_r(t236, x17);
						let t238 = ceq_r(x38, t1);
						let t239 = t237 & t238;
						let t240 = t239 & x39;
						t235 = t235 & t240;
						if !any(&t235) { break; }
						let t241 = shr64(x28, (x40 as u64) as u32);
						let t242 = lo(t241) & t8;
						let t243 = eq64(cat_w(t242, Z2), splat64(0u64));
						let t244 = t235 & t243;
						let mut t245: R<2> = t243;
						if any(&t244) {
							let t246 = splat(x40);
							let t247 = if325b24a298b10d1(l, lid0, t244, x0, x8, x9, t246);
							let t248 = i4e349fc1e136197e(l, lid0, t244, x0, x1, x4, x25, x8, x9, t247, x11, x23, x10);
							t245 = bsl_r(t244, t248, t245);
						}
						let t249 = t235 & t245;
						{
							let t250 = splat(x40);
							x38 = bsl_r(t249, t250, x38);
						}
						let t251 = t235 & live;
						let t252 = x40;
						x40 = x40.wrapping_add(1u32);
					}
					x41 = cne_r(x38, t1);
					x42 = 0u32;
					let mut t253 = t232;
					loop {
						let t254 = splat(x42);
						let t255 = clt_r(t254, x17);
						let t256 = ceq_r(x38, t1);
						let t257 = t255 & t256;
						t253 = t253 & t257;
						if !any(&t253) { break; }
						let t258 = shr64(x28, (x42 as u64) as u32);
						let t259 = lo(t258) & t8;
						let t260 = eq64(cat_w(t259, Z2), splat64(0u64));
						let t261 = t253 & t260;
						let mut t262: R<2> = t260;
						if any(&t261) {
							let t263 = splat(x42);
							let t264 = if325b24a298b10d1(l, lid0, t261, x0, x8, x9, t263);
							let t265 = i72aff8f9ce8ef8fe(l, lid0, t261, x0, x1, x4, x25, x8, x9, t264);
							t262 = bsl_r(t261, t265, t262);
						}
						let t266 = t253 & t262;
						{
							let t267 = splat(x42);
							x38 = bsl_r(t266, t267, x38);
						}
						let t268 = t253 & live;
						let t269 = x42;
						x42 = x42.wrapping_add(1u32);
					}
					x43 = 0u32;
					let mut t270 = t232;
					loop {
						let t271 = bits(&t270);
						if t271.count_ones() <= 2 {
							let mut t272 = t271;
							while t272 != 0 {
								let j = t272.trailing_zeros() as usize;
								t272 &= t272 - 1;
								let t273 = words2(x17);
								let mut x17_j: u32 = t273[j];
								let t274 = words4(x28);
								let mut x28_j: u64 = (t274[8 + j] as u64) << 32 | t274[j] as u64;
								let t275 = words2(x38);
								let mut x38_j: u32 = t275[j];
								let mut x43_j: u32 = x43;
								loop {
									let mut t276: bool = x43_j < x17_j;
									if t276 {
										t276 = x38_j == 4294967295u32;
									}
									if !t276 { break; }
									if (((((x28_j).wrapping_shr((((x43_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x38_j = x43_j;
									}
									let t277 = x43_j;
									x43_j = x43_j.wrapping_add(1u32);
								}
								let mut t278 = words2(x38);
								t278[j] = x38_j as u32;
								x38 = regs2(t278);
							}
							break;
						}
						let t279 = splat(x43);
						let t280 = clt_r(t279, x17);
						let t281 = ceq_r(x38, t1);
						let t282 = t280 & t281;
						t270 = t270 & t282;
						if !any(&t270) { break; }
						let t283 = shr64(x28, (x43 as u64) as u32);
						let t284 = lo(t283) & t8;
						let t285 = eq64(cat_w(t284, Z2), splat64(0u64));
						let t286 = t270 & t285;
						{
							let t287 = splat(x43);
							x38 = bsl_r(t286, t287, x38);
						}
						let t288 = t270 & live;
						let t289 = x43;
						x43 = x43.wrapping_add(1u32);
					}
					let t290 = cne_r(x38, t1);
					let t291 = splat(if x7 { u32::MAX } else { 0 });
					let t292 = t290 & t291;
					let t293 = !x41;
					let t294 = t292 & t293;
					let t295 = t232 & t294;
					if any(&t295) {
						let t296 = if325b24a298b10d1(l, lid0, t295, x0, x8, x9, x38);
						let t297 = splat(a2);
						x44 = i6fd4fd02b9903dc0(l, lid0, t295, t5, t297, t296, t65);
						let t298 = ne64(x44, x12);
						let t299 = ne64(x44, x13);
						let t300 = t298 & t299;
						let t301 = ne64(x44, x14);
						let t302 = t300 & t301;
						let t303 = t295 & t302;
						let mut t304: R<2> = t302;
						if any(&t303) {
							let t305 = if325b24a298b10d1(l, lid0, t303, x0, x8, x9, x38);
							let t306 = i72aff8f9ce8ef8fe(l, lid0, t303, x0, x1, x4, x25, x8, x9, t305);
							t304 = bsl_r(t303, t306, t304);
						}
						let t307 = t295 & t304;
						if any(&t307) {
							x38 = bsl_r(t307, t1, x38);
							x45 = 0u32;
							let mut t308 = t307;
							loop {
								let t309 = ceq_r(x38, t1);
								let t310: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x45 < 64u32 { u32::MAX } else { 0 }), t309[r])));
								t308 = t308 & t310;
								if !any(&t308) { break; }
								let t311 = splat(x45);
								let t312 = x6 + t311;
								let t313 = ix_on(t308, t312);
								x46 = ld_u8(x5 as *const u8, t313, 1);
								let t314 = clt_r(x46, x17);
								let mut t315 = Z4;
								let t316 = t308 & t314;
								let t317 = t308 & !t314;
								if any(&t316) {
									let t318 = if325b24a298b10d1(l, lid0, t316, x0, x8, x9, x46);
									let t319 = i6fd4fd02b9903dc0(l, lid0, t316, t5, t297, t318, t65);
									t315 = bsl_w(t316, t319, t315);
								}
								{
									t315 = bsl_w(t317, x12, t315);
								}
								x47 = t315;
								let t320 = clt_r(x46, x17);
								let t321: R<2> = lo(x46);
								let t322 = shrv64(x28, t321);
								let t323 = lo(t322) & t8;
								let t324 = eq64(cat_w(t323, Z2), splat64(0u64));
								let t325 = t320 & t324;
								let t326 = ne64(x47, x12);
								let t327 = t325 & t326;
								let t328 = ne64(x47, x13);
								let t329 = t327 & t328;
								let t330 = ne64(x47, x14);
								let t331 = t329 & t330;
								let t332 = t308 & t331;
								let mut t333: R<2> = t331;
								if any(&t332) {
									let t334 = if325b24a298b10d1(l, lid0, t332, x0, x8, x9, x46);
									let t335 = i72aff8f9ce8ef8fe(l, lid0, t332, x0, x1, x4, x25, x8, x9, t334);
									t333 = bsl_r(t332, t335, t333);
								}
								let t336 = t308 & t333;
								{
									x38 = bsl_r(t336, x46, x38);
								}
								let t337 = t308 & live;
								let t338 = x45;
								x45 = x45.wrapping_add(1u32);
							}
						}
					}
				}
				let t339: R<2> = lo(x38);
				let t340 = shlv64(splat64(1u64), t339);
				let t341 = x28 | t340;
				x28 = bsl_w(t225, t341, x28);
				x48 = if325b24a298b10d1(l, lid0, t225, x0, x8, x9, x38);
				x49 = i1402d12c24b15e5d(l, lid0, t225, x0, x48);
				x50 = ic73746ec1e691f71(l, lid0, t225, x0, x48);
				let t342 = splat(a2);
				x51 = i6fd4fd02b9903dc0(l, lid0, t225, t5, t342, x48, t65);
				let t343 = splat(5u32);
				x52 = i6fd4fd02b9903dc0(l, lid0, t225, t5, t342, x48, t343);
				x53 = i0fef4c6c6236848c(l, lid0, t225, x0, x8, x9, x49, x50);
				let t344 = eq64(x51, x14);
				let t345 = t225 & t344;
				if any(&t345) {
					x54 = x25;
					x55 = i91a89e74fd2ba224(l, lid0, t345, x0, x1, x4, x25, x8, x9, x48, &mut x26, &mut x54);
					let t346 = cne_r(x55, t7);
					let t347 = t345 & t346;
					{
						res = bsl_r(t347, x55, res);
						live = live & !t347;
					}
					let t348: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t345[r], live[r]), t228[r])));
					if any(&t348) {
						x25 = bsl_r(t348, x54, x25);
						t228 = t228 | t348;
					}
				}
				let t349: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t225[r], live[r]), t228[r])));
				if any(&t349) {
					let t350: R<2>;
					let t351 = bits(&t349);
					if t351.count_ones() <= 2 {
						let t352 = words4(x51);
						let t353 = words4(x52);
						let mut t354 = [0u32; 8];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356 = ie0c0fb6d2d085759(l, lid0, splat(u32::MAX), x1, ((t352[8 + j] as u64) << 32 | t352[j] as u64) as i64, ((t353[8 + j] as u64) << 32 | t353[j] as u64) as i64);
							t354[j] = t356;
						}
						t350 = regs2(t354);
					} else {
						let t357 = splat64(x1 as usize as u64);
						t350 = i4917a2f5c9305601(l, lid0, t349, t357, x51, x52);
					}
					x56 = t350;
					let t358 = cne_r(x56, t7);
					let t359 = t349 & t358;
					if any(&t359) {
						x57 = x25;
						let t360 = ceq_r(x56, t9);
						let t361 = eq64(x51, x13);
						x58 = i1d5f9a5426b0a6ae(l, lid0, t359, x0, x1, x4, x25, x8, x9, x48, t360, t361, &mut x26, &mut x57);
						let t362 = cne_r(x58, t7);
						let t363 = t359 & t362;
						{
							res = bsl_r(t363, x58, res);
							live = live & !t363;
						}
						let t364: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t359[r], live[r]), t228[r])));
						if any(&t364) {
							x25 = bsl_r(t364, x57, x25);
							t228 = t228 | t364;
						}
					}
					let t365: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t349[r], live[r]), t228[r])));
					if any(&t365) {
						let t366 = cne_r(x15, t1);
						x59 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t366[r])));
						let t367 = ceq_r(x15, t1);
						let t368 = eq64(x51, x12);
						let t369 = t367 | t368;
						let mut t370 = Z2;
						let t371 = t365 & t369;
						let t372 = t365 & !t369;
						{
							t370 = bsl_r(t371, t7, t370);
						}
						{
							let mut t373 = Z2;
							let t374 = t372 & x59;
							let t375 = t372 & !x59;
							{
								t373 = bsl_r(t374, t9, t373);
							}
							{
								let t376 = clt_r(x38, x16);
								let mut t377 = Z2;
								let t378 = t375 & t376;
								let t379 = t375 & !t376;
								{
									t377 = bsl_r(t378, t65, t377);
								}
								{
									let t380 = splat(3u32);
									t377 = bsl_r(t379, t380, t377);
								}
								t373 = bsl_r(t375, t377, t373);
							}
							t370 = bsl_r(t372, t373, t370);
						}
						x60 = t370;
						x61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x63 = 0u32;
						let mut t381 = t365;
						loop {
							let t382 = splat(x63);
							let t383 = clt_r(t382, x53);
							t381 = t381 & t383;
							if !any(&t381) { break; }
							let t384 = splat64((x63 as i64) as u64);
							x64 = i6b9055e007f22be3(l, lid0, t381, x0, x8, x9, x49, x50, t384);
							let t385 = ceq_r(x64, t1);
							let t386 = t381 & t385;
							{
								res = bsl_r(t386, t69, res);
								live = live & !t386;
							}
							let t387 = t381 & live;
							if any(&t387) {
								let t388 = cat_w(lo(x64), Z2);
								x66 = idda650566f6ef327(l, lid0, t387, x0, x8, t388, &mut x65);
								let t389 = ceq_r(x66, t7);
								let t390 = t387 & t389;
								{
									res = bsl_r(t390, t69, res);
									live = live & !t390;
								}
								let t391 = t387 & live;
								if any(&t391) {
									let t392 = ceq_r(x66, t8);
									let t393 = t391 & t392;
									let mut t394: R<2> = t392;
									if any(&t393) {
										let t395: R<2>;
										let t396 = bits(&t393);
										if t396.count_ones() <= 2 {
											let t397 = words2(x4);
											let t398 = words2(x25);
											let t399 = words4(x65);
											let mut t400 = [0u32; 8];
											let mut t401 = t396;
											while t401 != 0 {
												let j = t401.trailing_zeros() as usize;
												t401 &= t401 - 1;
												let t402 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t397[j], t398[j], ((t399[8 + j] as u64) << 32 | t399[j] as u64) as i64);
												t400[j] = t402;
											}
											t395 = regs2(t400);
										} else {
											t395 = i54bcb1da4862f156(l, lid0, t393, x1, x4, x25, x65);
										}
										let t403 = ceq_r(t395, t1);
										t394 = bsl_r(t393, t403, t394);
									}
									let t404 = t391 & t394;
									{
										let t405 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x61 = bsl_r(t404, t405, x61);
									}
									let t406 = splat(6u32);
									let t407 = ceq_r(x66, t406);
									let t408 = t391 & t407;
									{
										let t409 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x62 = bsl_r(t408, t409, x62);
									}
								}
							}
							let t410 = t381 & live;
							let t411 = x63;
							x63 = x63.wrapping_add(1u32);
							t381 = t381 & live;
						}
						let t412: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t365[r], live[r]), t228[r])));
						if any(&t412) {
							let t413 = eq64(x51, x12);
							let mut t414 = Z2;
							let t415 = t412 & t413;
							let t416 = t412 & !t413;
							{
								t414 = bsl_r(t415, t1, t414);
							}
							if any(&t416) {
								let t417: R<2>;
								let t418 = bits(&t416);
								if t418.count_ones() <= 2 {
									let t419 = words4(x52);
									let t420 = words2(x53);
									let mut t421 = [0u32; 8];
									let mut t422 = t418;
									while t422 != 0 {
										let j = t422.trailing_zeros() as usize;
										t422 &= t422 - 1;
										let t423 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t419[8 + j] as u64) << 32 | t419[j] as u64) as i64, t420[j]);
										t421[j] = t423;
									}
									t417 = regs2(t421);
								} else {
									let t424 = splat64(x1 as usize as u64);
									t417 = iec951196566f6949(l, lid0, t416, t424, x52, x53);
								}
								t414 = bsl_r(t416, t417, t414);
							}
							x67 = t414;
							x70 = t7;
							let t425 = eq64(x51, x12);
							let t426 = t412 & t425;
							if any(&t426) {
								x71 = t1;
								x72 = 0u32;
								let mut t427 = t426;
								loop {
									let t428 = ceq_r(x71, t1);
									let t429: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x72 < 6u32 { u32::MAX } else { 0 }), t428[r])));
									t427 = t427 & t429;
									if !any(&t427) { break; }
									let t430: R<4>;
									let t431 = bits(&t427);
									if t431.count_ones() <= 2 {
										let mut t432 = [0u32; 16];
										let mut t433 = t431;
										while t433 != 0 {
											let j = t433.trailing_zeros() as usize;
											t433 &= t433 - 1;
											let t434 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x72));
											let t435: u64 = t434 as u64;
											t432[j] = t435 as u32;
											t432[8 + j] = (t435 >> 32) as u32;
										}
										t430 = regs4(t432);
									} else {
										let t436 = i2d811dd0d40d6ed8(l, lid0, t427, x1, 7u32.wrapping_add(x72));
										t430 = splat64(t436 as u64);
									}
									let t437 = ne64(t430, splat64(0i64 as u64));
									let t438 = t427 & t437;
									let mut t439: R<2> = t437;
									if any(&t438) {
										let t440: R<4>;
										let t441 = bits(&t438);
										if t441.count_ones() <= 2 {
											let mut t442 = [0u32; 16];
											let mut t443 = t441;
											while t443 != 0 {
												let j = t443.trailing_zeros() as usize;
												t443 &= t443 - 1;
												let t444 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x72));
												let t445: u64 = t444 as u64;
												t442[j] = t445 as u32;
												t442[8 + j] = (t445 >> 32) as u32;
											}
											t440 = regs4(t442);
										} else {
											let t446 = i2d811dd0d40d6ed8(l, lid0, t438, x1, 7u32.wrapping_add(x72));
											t440 = splat64(t446 as u64);
										}
										let t447 = eq64(t440, x52);
										t439 = bsl_r(t438, t447, t439);
									}
									let t448 = t427 & t439;
									{
										let t449 = splat(x72);
										x71 = bsl_r(t448, t449, x71);
									}
									let t450 = t427 & live;
									let t451 = x72;
									x72 = x72.wrapping_add(1u32);
								}
								let t452 = ceq_r(x71, t1);
								let t453 = t426 & t452;
								{
									let t454 = splat(7u32);
									res = bsl_r(t453, t454, res);
									live = live & !t453;
								}
								let t455: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t426[r], live[r]), t228[r])));
								if any(&t455) {
									let t456 = x61 | x62;
									let t457 = t455 & t456;
									{
										res = bsl_r(t457, t343, res);
										live = live & !t457;
									}
									let t458: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t455[r], live[r]), t228[r])));
									if any(&t458) {
										x68 = bsl_r(t458, t343, x68);
										x69 = bsl_r(t458, x71, x69);
									}
								}
							}
							let t459 = t412 & !t425;
							if any(&t459) {
								let t460 = eq64(x51, x13);
								let t461 = t459 & t460;
								if any(&t461) {
									let t462 = !x59;
									let t463 = t462 & x61;
									let t464 = t461 & t463;
									{
										res = bsl_r(t464, t65, res);
										live = live & !t464;
									}
									let t465: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t461[r], live[r]), t228[r])));
									if any(&t465) {
										let mut t466 = Z2;
										let t467 = t465 & x59;
										let t468 = t465 & !x59;
										{
											t466 = bsl_r(t467, t8, t466);
										}
										{
											t466 = bsl_r(t468, t65, t466);
										}
										x68 = bsl_r(t465, t466, x68);
										let t469 = ceq_r(x67, t1);
										let mut t470 = Z2;
										let t471 = t465 & t469;
										let t472 = t465 & !t469;
										{
											let t473 = splat(255u32);
											t470 = bsl_r(t471, t473, t470);
										}
										{
											t470 = bsl_r(t472, x67, t470);
										}
										x69 = bsl_r(t465, t470, x69);
										x70 = bsl_r(t465, t8, x70);
									}
								}
								let t474 = t459 & !t460;
								if any(&t474) {
									let t475 = !x11;
									let t476 = x62 & t475;
									let t477 = !x23;
									let t478 = t476 & t477;
									let t479 = x61 | t478;
									let t480 = t474 & !t479;
									let mut t481: R<2> = t479;
									if any(&t480) {
										let t482 = !x11;
										let t483 = t480 & t482;
										let mut t484: R<2> = t482;
										if any(&t483) {
											let t485 = eq64(x52, x10);
											let t486 = t483 & !t485;
											let mut t487: R<2> = t485;
											if any(&t486) {
												let t488 = i9aea369e64cc41cb(l, lid0, t486, x0, x52);
												t487 = bsl_r(t486, t488, t487);
											}
											t484 = bsl_r(t483, t487, t484);
										}
										t481 = bsl_r(t480, t484, t481);
									}
									x73 = t481;
									let t489 = x73 & x27;
									let t490 = x59 | t489;
									let mut t491 = Z2;
									let t492 = t474 & t490;
									let t493 = t474 & !t490;
									{
										t491 = bsl_r(t492, t8, t491);
									}
									{
										let mut t494 = Z2;
										let t495 = t493 & x73;
										let t496 = t493 & !x73;
										{
											t494 = bsl_r(t495, t9, t494);
										}
										{
											let t497 = splat(3u32);
											t494 = bsl_r(t496, t497, t494);
										}
										t491 = bsl_r(t493, t494, t491);
									}
									x68 = bsl_r(t474, t491, x68);
									let t498 = ceq_r(x67, t1);
									let mut t499 = Z2;
									let t500 = t474 & t498;
									let t501 = t474 & !t498;
									{
										let t502 = splat(255u32);
										t499 = bsl_r(t500, t502, t499);
									}
									{
										t499 = bsl_r(t501, x67, t499);
									}
									x69 = bsl_r(t474, t499, x69);
								}
							}
							let t503: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t412[r], live[r]), t228[r])));
							if any(&t503) {
								x74 = t1;
								x75 = splat(255u32);
								let t504 = ceq_r(x68, t8);
								let t505 = ceq_r(x68, t9);
								let t506 = t504 | t505;
								let t507 = t503 & t506;
								if any(&t507) {
									let t508 = ceq_r(x67, t1);
									let mut t509 = Z2;
									let t510 = t507 & t508;
									let t511 = t507 & !t508;
									{
										t509 = bsl_r(t510, t1, t509);
									}
									if any(&t511) {
										let t512: R<2>;
										let t513 = bits(&t511);
										if t513.count_ones() <= 2 {
											let t514 = words2(x67);
											let mut t515 = [0u32; 8];
											let mut t516 = t513;
											while t516 != 0 {
												let j = t516.trailing_zeros() as usize;
												t516 &= t516 - 1;
												let t517 = icf4397005e52595b(l, lid0, splat(u32::MAX), t514[j]);
												t515[j] = t517;
											}
											t512 = regs2(t515);
										} else {
											t512 = i85d1fdb37ae7eb81(l, lid0, t511, x67);
										}
										t509 = bsl_r(t511, t512, t509);
									}
									x76 = t509;
									x77 = t1;
									let t518 = cne_r(x76, t1);
									let t519 = t507 & t518;
									if any(&t519) {
										let t520 = cat_w(lo(x76), Z2);
										x78 = i6b9055e007f22be3(l, lid0, t519, x0, x8, x9, x49, x50, t520);
										let t521 = cne_r(x78, t1);
										let t522 = t519 & t521;
										let mut t523: R<2> = t521;
										if any(&t522) {
											let t524 = cat_w(lo(x78), Z2);
											let t525 = idda650566f6ef327(l, lid0, t522, x0, x8, t524, &mut x79);
											let t526 = ceq_r(t525, t8);
											t523 = bsl_r(t522, t526, t523);
										}
										let t527 = t519 & t523;
										if any(&t527) {
											let t528: R<2>;
											let t529 = bits(&t527);
											if t529.count_ones() <= 2 {
												let t530 = words2(x4);
												let t531 = words2(x25);
												let t532 = words4(x79);
												let mut t533 = [0u32; 8];
												let mut t534 = t529;
												while t534 != 0 {
													let j = t534.trailing_zeros() as usize;
													t534 &= t534 - 1;
													let t535 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t530[j], t531[j], ((t532[8 + j] as u64) << 32 | t532[j] as u64) as i64);
													t533[j] = t535;
												}
												t528 = regs2(t533);
											} else {
												t528 = i54bcb1da4862f156(l, lid0, t527, x1, x4, x25, x79);
											}
											x80 = t528;
											let t536 = cne_r(x80, t1);
											let t537 = t527 & t536;
											if any(&t537) {
												let t538 = x80 + t8;
												let t539 = t65 * t538;
												let t540 = x4 + t539;
												let t541 = ix_on(t537, t540);
												x81 = ld_u32(x1 as *const u8, t541, 1);
												let t542: R<2>;
												let t543 = bits(&t537);
												if t543.count_ones() <= 2 {
													let t544 = words2(x81);
													let mut t545 = [0u32; 8];
													let mut t546 = t543;
													while t546 != 0 {
														let j = t546.trailing_zeros() as usize;
														t546 &= t546 - 1;
														let t547 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t544[j]);
														t545[j] = t547;
													}
													t542 = regs2(t545);
												} else {
													t542 = i08a8dcbf66ebc119(l, lid0, t537, x81);
												}
												let t548 = splat(6u32);
												let t549 = clt_r(t542, t548);
												let t550 = t537 & t549;
												let mut t551: R<2> = t549;
												if any(&t550) {
													let t552: R<2>;
													let t553 = bits(&t550);
													if t553.count_ones() <= 2 {
														let t554 = words2(x81);
														let mut t555 = [0u32; 8];
														let mut t556 = t553;
														while t556 != 0 {
															let j = t556.trailing_zeros() as usize;
															t556 &= t556 - 1;
															let t557 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t554[j]);
															t555[j] = t557;
														}
														t552 = regs2(t555);
													} else {
														t552 = i573ef13bf854d876(l, lid0, t550, x81);
													}
													let t558: R<2>;
													let t559 = bits(&t550);
													if t559.count_ones() <= 2 {
														let t560 = words2(x81);
														let mut t561 = [0u32; 8];
														let mut t562 = t559;
														while t562 != 0 {
															let j = t562.trailing_zeros() as usize;
															t562 &= t562 - 1;
															let t563 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t560[j]);
															t561[j] = t563;
														}
														t558 = regs2(t561);
													} else {
														t558 = i08a8dcbf66ebc119(l, lid0, t550, x81);
													}
													let t564: R<2>;
													let t565 = bits(&t550);
													if t565.count_ones() <= 2 {
														let t566 = words2(t558);
														let mut t567 = [0u32; 8];
														let mut t568 = t565;
														while t568 != 0 {
															let j = t568.trailing_zeros() as usize;
															t568 &= t568 - 1;
															let t569 = icf4397005e52595b(l, lid0, splat(u32::MAX), t566[j]);
															t567[j] = t569;
														}
														t564 = regs2(t567);
													} else {
														t564 = i85d1fdb37ae7eb81(l, lid0, t550, t558);
													}
													let t570 = ceq_r(t552, t564);
													t551 = bsl_r(t550, t570, t551);
												}
												let t571 = t537 & t551;
												{
													x77 = bsl_r(t571, x81, x77);
												}
											}
										}
									}
									let t572 = cne_r(x77, t1);
									let t573 = t507 & t572;
									{
										let t574: R<2>;
										let t575 = bits(&t573);
										if t575.count_ones() <= 2 {
											let t576 = words2(x77);
											let mut t577 = [0u32; 8];
											let mut t578 = t575;
											while t578 != 0 {
												let j = t578.trailing_zeros() as usize;
												t578 &= t578 - 1;
												let t579 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t576[j]);
												t577[j] = t579;
											}
											t574 = regs2(t577);
										} else {
											t574 = ia483ae27748a776f(l, lid0, t573, x77);
										}
										x75 = bsl_r(t573, t574, x75);
									}
									let t580 = t507 & !t572;
									{
										let t581 = splat(6u32);
										let t582 = ceq_r(x67, t581);
										let t583 = x11 & t582;
										let t584 = !t583;
										let t585 = t584 | x59;
										let t586 = t580 & t585;
										{
											x74 = bsl_r(t586, x26, x74);
											x75 = bsl_r(t586, x26, x75);
											let t587 = x26;
											x26 = x26 - t586;
										}
									}
								}
								let t588 = t65 * x25;
								let t589 = x4 + t588;
								let t590 = words2(t589);
								stj_u32(t503, x68, |j| (x1 as *mut u8).add(t590[j] as usize * 1));
								let t591: R<2> = lo(x52);
								let t592 = x25 + t8;
								let t593 = t65 * t592;
								let t594 = x4 + t593;
								let t595 = words2(t594);
								stj_u32(t503, t591, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
								let t596 = x25 + t9;
								let t597 = t65 * t596;
								let t598 = x4 + t597;
								let t599 = words2(t598);
								stj_u32(t503, x53, |j| (x1 as *mut u8).add(t599[j] as usize * 1));
								let t600: R<2> = R(core::array::from_fn(|r| vshlq_u32(x60[r], vdupq_n_s32((8u32 & 31) as i32))));
								let t601 = x69 | t600;
								let t602: R<2> = R(core::array::from_fn(|r| vshlq_u32(x70[r], vdupq_n_s32((16u32 & 31) as i32))));
								let t603 = t601 | t602;
								let t604 = splat(3u32);
								let t605 = x25 + t604;
								let t606 = t65 * t605;
								let t607 = x4 + t606;
								let t608 = words2(t607);
								stj_u32(t503, t603, |j| (x1 as *mut u8).add(t608[j] as usize * 1));
								let t609: R<2> = lo(x49);
								let t610 = x25 + t65;
								let t611 = t65 * t610;
								let t612 = x4 + t611;
								let t613 = words2(t612);
								stj_u32(t503, t609, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
								let t614: R<2> = lo(x50);
								let t615 = x25 + t343;
								let t616 = t65 * t615;
								let t617 = x4 + t616;
								let t618 = words2(t617);
								stj_u32(t503, t614, |j| (x1 as *mut u8).add(t618[j] as usize * 1));
								let t619 = splat(6u32);
								let t620 = x25 + t619;
								let t621 = t65 * t620;
								let t622 = x4 + t621;
								let t623 = words2(t622);
								stj_u32(t503, x74, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
								x82 = t7;
								x83 = 0u32;
								let mut t624 = t503;
								loop {
									let t625 = splat(x83);
									let t626 = clt_r(t625, x53);
									t624 = t624 & t626;
									if !any(&t624) { break; }
									let t627 = splat64((x83 as i64) as u64);
									x84 = i6b9055e007f22be3(l, lid0, t624, x0, x8, x9, x49, x50, t627);
									let t628 = cat_w(lo(x84), Z2);
									x86 = idda650566f6ef327(l, lid0, t624, x0, x8, t628, &mut x85);
									x87 = t7;
									let t629 = x25 + t69;
									let t630 = splat(4u32.wrapping_mul(x83));
									x88 = t629 + t630;
									let t631 = t65 * x88;
									let t632 = x4 + t631;
									let t633 = words2(t632);
									stj_u32(t624, t7, |j| (x1 as *mut u8).add(t633[j] as usize * 1));
									let t634 = ceq_r(x86, t8);
									let t635 = t624 & t634;
									if any(&t635) {
										let t636: R<2>;
										let t637 = bits(&t635);
										if t637.count_ones() <= 2 {
											let t638 = words2(x4);
											let t639 = words2(x88);
											let t640 = words4(x85);
											let mut t641 = [0u32; 8];
											let mut t642 = t637;
											while t642 != 0 {
												let j = t642.trailing_zeros() as usize;
												t642 &= t642 - 1;
												let t643 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t638[j], t639[j], ((t640[8 + j] as u64) << 32 | t640[j] as u64) as i64);
												t641[j] = t643;
											}
											t636 = regs2(t641);
										} else {
											t636 = i54bcb1da4862f156(l, lid0, t635, x1, x4, x88, x85);
										}
										x89 = t636;
										let t644 = cne_r(x89, t1);
										let t645 = cge_r(x89, x25);
										let t646 = t644 & t645;
										let t647 = t635 & t646;
										if any(&t647) {
											x86 = bsl_r(t647, t604, x86);
											let t648 = x89 + t8;
											let t649 = t65 * t648;
											let t650 = x4 + t649;
											let t651 = ix_on(t647, t650);
											let t652 = ld_u32(x1 as *const u8, t651, 1);
											x87 = bsl_r(t647, t652, x87);
										}
										let t653 = t635 & !t646;
										if any(&t653) {
											let t654 = cne_r(x89, t1);
											let t655 = t653 & t654;
											if any(&t655) {
												x86 = bsl_r(t655, t9, x86);
												let t656 = x89 + t8;
												let t657 = t65 * t656;
												let t658 = x4 + t657;
												let t659 = ix_on(t655, t658);
												let t660 = ld_u32(x1 as *const u8, t659, 1);
												x87 = bsl_r(t655, t660, x87);
											}
											let t661 = t653 & !t654;
											{
												let t662 = cne_r(x67, t1);
												let t663 = x11 & t662;
												let t664 = splat(if x83 == 0u32 { u32::MAX } else { 0 });
												let t665 = t663 & t664;
												let t666 = t661 & t665;
												{
													let t667: R<2>;
													let t668 = bits(&t666);
													if t668.count_ones() <= 2 {
														let mut t669 = [0u32; 8];
														let mut t670 = t668;
														while t670 != 0 {
															let j = t670.trailing_zeros() as usize;
															t670 &= t670 - 1;
															let t671 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
															t669[j] = t671;
														}
														t667 = regs2(t669);
													} else {
														let t672 = i1810c14a5cd977f1(l, lid0, t666, 255u32, 255u32, 0u32);
														t667 = splat(t672);
													}
													x87 = bsl_r(t666, t667, x87);
												}
												let t673 = t661 & !t665;
												{
													let t674 = ceq_r(x67, t1);
													let mut t675 = Z2;
													let t676 = t673 & t674;
													let t677 = t673 & !t674;
													{
														let t678 = splat(254u32);
														t675 = bsl_r(t676, t678, t675);
													}
													{
														t675 = bsl_r(t677, x67, t675);
													}
													let t679: R<2>;
													let t680 = bits(&t673);
													if t680.count_ones() <= 2 {
														let t681 = words2(x75);
														let t682 = words2(t675);
														let mut t683 = [0u32; 8];
														let mut t684 = t680;
														while t684 != 0 {
															let j = t684.trailing_zeros() as usize;
															t684 &= t684 - 1;
															let t685 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t681[j], t682[j], x83);
															t683[j] = t685;
														}
														t679 = regs2(t683);
													} else {
														let t686 = splat(x83);
														t679 = i5328004069e48e58(l, lid0, t673, x75, t675, t686);
													}
													x87 = bsl_r(t673, t679, x87);
												}
											}
										}
									}
									let t687 = ceq_r(x86, t9);
									let t688 = ceq_r(x86, t65);
									let t689 = t687 | t688;
									let t690 = ceq_r(x86, t343);
									let t691 = t689 | t690;
									let t692 = t624 & t691;
									{
										let t693 = splat(1u32.wrapping_shl(x83 as u32));
										let t694 = x82 | t693;
										x82 = bsl_r(t692, t694, x82);
									}
									let t695 = t65 * x88;
									let t696 = x4 + t695;
									let t697 = words2(t696);
									stj_u32(t624, x86, |j| (x1 as *mut u8).add(t697[j] as usize * 1));
									let t698 = x88 + t8;
									let t699 = t65 * t698;
									let t700 = x4 + t699;
									let t701 = words2(t700);
									stj_u32(t624, x87, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
									let t702: R<2> = lo(x85);
									let t703 = x88 + t9;
									let t704 = t65 * t703;
									let t705 = x4 + t704;
									let t706 = words2(t705);
									stj_u32(t624, t702, |j| (x1 as *mut u8).add(t706[j] as usize * 1));
									let t707 = shr64(x85, 32u64 as u32);
									let t708: R<2> = lo(t707);
									let t709 = x88 + t604;
									let t710 = t65 * t709;
									let t711 = x4 + t710;
									let t712 = words2(t711);
									stj_u32(t624, t708, |j| (x1 as *mut u8).add(t712[j] as usize * 1));
									let t713 = t624 & live;
									let t714 = x83;
									x83 = x83.wrapping_add(1u32);
								}
								let t715 = splat(7u32);
								let t716 = x25 + t715;
								let t717 = t65 * t716;
								let t718 = x4 + t717;
								let t719 = words2(t718);
								stj_u32(t503, x82, |j| (x1 as *mut u8).add(t719[j] as usize * 1));
								let t720 = t65 * x53;
								let t721 = t69 + t720;
								let t722 = x25 + t721;
								x25 = bsl_r(t503, t722, x25);
								let t723 = ne64(x51, x12);
								let t724 = t503 & t723;
								{
									let t725 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x27 = bsl_r(t724, t725, x27);
								}
							}
						}
					}
				}
				let t726 = t225 & live;
				let t727 = x37;
				x37 = x37.wrapping_add(1u32);
				t225 = t225 & live;
			}
			if any(&live) {
				let t728 = live & x23;
				if any(&t728) {
					let t729 = t65 * x25;
					let t730 = x4 + t729;
					let t731 = words2(t730);
					stj_u32(t728, t69, |j| (x1 as *mut u8).add(t731[j] as usize * 1));
					let t732: R<2> = lo(x10);
					let t733 = x25 + t8;
					let t734 = t65 * t733;
					let t735 = x4 + t734;
					let t736 = words2(t735);
					stj_u32(t728, t732, |j| (x1 as *mut u8).add(t736[j] as usize * 1));
					let t737 = x25 + t9;
					let t738 = t65 * t737;
					let t739 = x4 + t738;
					let t740 = words2(t739);
					stj_u32(t728, t7, |j| (x1 as *mut u8).add(t740[j] as usize * 1));
					let t741 = splat(3u32);
					let t742 = x25 + t741;
					let t743 = t65 * t742;
					let t744 = x4 + t743;
					let t745 = splat(255u32);
					let t746 = words2(t744);
					stj_u32(t728, t745, |j| (x1 as *mut u8).add(t746[j] as usize * 1));
					let t747 = x25 + t65;
					let t748 = t65 * t747;
					let t749 = x4 + t748;
					let t750 = words2(t749);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t750[j] as usize * 1));
					let t751 = splat(5u32);
					let t752 = x25 + t751;
					let t753 = t65 * t752;
					let t754 = x4 + t753;
					let t755 = words2(t754);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t755[j] as usize * 1));
					let t756 = splat(6u32);
					let t757 = x25 + t756;
					let t758 = t65 * t757;
					let t759 = x4 + t758;
					let t760 = words2(t759);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t760[j] as usize * 1));
					let t761 = splat(7u32);
					let t762 = x25 + t761;
					let t763 = t65 * t762;
					let t764 = x4 + t763;
					let t765 = words2(t764);
					stj_u32(t728, t7, |j| (x1 as *mut u8).add(t765[j] as usize * 1));
					let t766 = x4 + t95;
					let t767 = words2(t766);
					stj_u32(t728, x26, |j| (x1 as *mut u8).add(t767[j] as usize * 1));
					res = bsl_r(t728, t7, res);
					live = live & !t728;
				}
				if any(&live) {
					let t768 = t65 * x25;
					let t769 = x4 + t768;
					let t770 = splat(6u32);
					let t771 = words2(t769);
					stj_u32(live, t770, |j| (x1 as *mut u8).add(t771[j] as usize * 1));
					let t772: R<2> = lo(x10);
					let t773 = x25 + t8;
					let t774 = t65 * t773;
					let t775 = x4 + t774;
					let t776 = words2(t775);
					stj_u32(live, t772, |j| (x1 as *mut u8).add(t776[j] as usize * 1));
					let t777 = x25 + t9;
					let t778 = t65 * t777;
					let t779 = x4 + t778;
					let t780 = words2(t779);
					stj_u32(live, x24, |j| (x1 as *mut u8).add(t780[j] as usize * 1));
					let t781 = splat(3u32);
					let t782 = x25 + t781;
					let t783 = t65 * t782;
					let t784 = x4 + t783;
					let t785 = splat(255u32);
					let t786 = words2(t784);
					stj_u32(live, t785, |j| (x1 as *mut u8).add(t786[j] as usize * 1));
					let t787 = x25 + t65;
					let t788 = t65 * t787;
					let t789 = x4 + t788;
					let t790 = words2(t789);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t790[j] as usize * 1));
					let t791 = splat(5u32);
					let t792 = x25 + t791;
					let t793 = t65 * t792;
					let t794 = x4 + t793;
					let t795 = words2(t794);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t795[j] as usize * 1));
					let t796 = x25 + t770;
					let t797 = t65 * t796;
					let t798 = x4 + t797;
					let t799 = words2(t798);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t799[j] as usize * 1));
					x90 = bsl_r(live, t7, x90);
					x91 = 0u32;
					let mut t800 = live;
					loop {
						let t801 = splat(x91);
						let t802 = clt_r(t801, x24);
						t800 = t800 & t802;
						if !any(&t800) { break; }
						let t803 = splat64(((-1i32) as i64) as u64);
						let t804 = splat64(((-1i32) as i64) as u64);
						let t805 = splat64((x91 as i64) as u64);
						x92 = i6b9055e007f22be3(l, lid0, t800, x0, x8, x9, t803, t804, t805);
						let t806 = ceq_r(x92, t1);
						let t807 = t800 & t806;
						{
							res = bsl_r(t807, t69, res);
							live = live & !t807;
						}
						let t808 = t800 & live;
						if any(&t808) {
							let t809 = cat_w(lo(x92), Z2);
							x94 = idda650566f6ef327(l, lid0, t808, x0, x8, t809, &mut x93);
							x95 = t7;
							let t810 = x25 + t69;
							let t811 = splat(4u32.wrapping_mul(x91));
							x96 = t810 + t811;
							let t812 = ceq_r(x94, t8);
							let t813 = t808 & t812;
							if any(&t813) {
								let t814: R<2>;
								let t815 = bits(&t813);
								if t815.count_ones() <= 2 {
									let t816 = words2(x4);
									let t817 = words2(x25);
									let t818 = words4(x93);
									let mut t819 = [0u32; 8];
									let mut t820 = t815;
									while t820 != 0 {
										let j = t820.trailing_zeros() as usize;
										t820 &= t820 - 1;
										let t821 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t816[j], t817[j], ((t818[8 + j] as u64) << 32 | t818[j] as u64) as i64);
										t819[j] = t821;
									}
									t814 = regs2(t819);
								} else {
									t814 = i54bcb1da4862f156(l, lid0, t813, x1, x4, x25, x93);
								}
								x97 = t814;
								let t822 = ceq_r(x97, t1);
								let t823 = t813 & t822;
								{
									res = bsl_r(t823, t770, res);
									live = live & !t823;
								}
								let t824 = t813 & live;
								if any(&t824) {
									x94 = bsl_r(t824, t9, x94);
									let t825 = x97 + t8;
									let t826 = t65 * t825;
									let t827 = x4 + t826;
									let t828 = ix_on(t824, t827);
									let t829 = ld_u32(x1 as *const u8, t828, 1);
									x95 = bsl_r(t824, t829, x95);
								}
							}
							let t830 = t808 & !t812;
							if any(&t830) {
								let t831 = ceq_r(x94, t770);
								let t832 = t830 & t831;
								{
									res = bsl_r(t832, t770, res);
									live = live & !t832;
								}
								let t833 = t830 & !t831;
								if any(&t833) {
									let t834 = ceq_r(x94, t7);
									let t835 = t833 & t834;
									{
										res = bsl_r(t835, t69, res);
										live = live & !t835;
									}
								}
							}
							let t836 = t808 & live;
							if any(&t836) {
								let t837 = splat(1u32.wrapping_shl(x91 as u32));
								let t838 = x90 | t837;
								x90 = bsl_r(t836, t838, x90);
								let t839 = t65 * x96;
								let t840 = x4 + t839;
								let t841 = words2(t840);
								stj_u32(t836, x94, |j| (x1 as *mut u8).add(t841[j] as usize * 1));
								let t842 = x96 + t8;
								let t843 = t65 * t842;
								let t844 = x4 + t843;
								let t845 = words2(t844);
								stj_u32(t836, x95, |j| (x1 as *mut u8).add(t845[j] as usize * 1));
								let t846: R<2> = lo(x93);
								let t847 = x96 + t9;
								let t848 = t65 * t847;
								let t849 = x4 + t848;
								let t850 = words2(t849);
								stj_u32(t836, t846, |j| (x1 as *mut u8).add(t850[j] as usize * 1));
								let t851 = shr64(x93, 32u64 as u32);
								let t852: R<2> = lo(t851);
								let t853 = x96 + t781;
								let t854 = t65 * t853;
								let t855 = x4 + t854;
								let t856 = words2(t855);
								stj_u32(t836, t852, |j| (x1 as *mut u8).add(t856[j] as usize * 1));
							}
						}
						let t857 = t800 & live;
						let t858 = x91;
						x91 = x91.wrapping_add(1u32);
						t800 = t800 & live;
					}
					if any(&live) {
						let t859 = splat(7u32);
						let t860 = x25 + t859;
						let t861 = t65 * t860;
						let t862 = x4 + t861;
						let t863 = words2(t862);
						stj_u32(live, x90, |j| (x1 as *mut u8).add(t863[j] as usize * 1));
						let t864 = x4 + t95;
						let t865 = words2(t864);
						stj_u32(live, x26, |j| (x1 as *mut u8).add(t865[j] as usize * 1));
						res = bsl_r(live, t7, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `wv_hole`.
pub(super) unsafe fn i086009866102a0b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x4: u32 = 0;
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i1b770397930c0f71(l, lid0, live, x0);
	let t0 = Z2;
	x3 = i3440cf059c1b5924(l, lid0, live, x0, x1, t0);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = 4294967295u32;
		} else {
			t4 = 0u32;
		}
		let t5 = splat(4u32.wrapping_mul(x4));
		let t6 = x3 + t5;
		let t7: R<2> = lo(t6);
		let t8 = x0 + cat_w(t7, Z2);
		let t9 = splat(t4);
		sta_u32(t8, t1, t9);
		let t10 = t1 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `ch_reads_none`.
pub(super) unsafe fn i086753cbbbf23873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i2d811dd0d40d6ed8(l, lid0, live, x0, 29u32);
	let mut t1: bool = x1 == t0;
	if !t1 {
		let t2 = i2d811dd0d40d6ed8(l, lid0, live, x0, 30u32);
		t1 = x1 == t2;
	}
	let mut t3: bool = t1;
	if !t3 {
		let t4 = ie0c0fb6d2d085759(l, lid0, live, x0, x1, x2);
		t3 = t4 != 0u32;
	}
	res = t3;
	return res;
}

/// `wv_scans`.
pub(super) unsafe fn i086fb20c1506afcf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x2, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	x2 = ld_u32(x0 as *const u8, t0, 1);
	let t1 = splat(1u32);
	let t2 = cne_r(x2, t1);
	let t3 = splat(2u32);
	let t4 = cne_r(x2, t3);
	let t5 = t2 & t4;
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8: R<2>;
		let t9 = bits(&t6);
		if t9.count_ones() <= 2 {
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i64766a7a4af7cd88(l, lid0, t6, t14, x1);
		}
		let t15 = splat(255u32);
		let t16 = cne_r(t8, t15);
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = live & !t7;
	let mut t18: R<2> = t7;
	if any(&t17) {
		let t19: R<2>;
		let t20 = bits(&t17);
		if t20.count_ones() <= 2 {
			let t21 = words2(x1);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x0, t21[j]);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			t19 = i781c451ddbdf025e(l, lid0, t17, t25, x1);
		}
		let t26 = ceq_r(t19, t3);
		t18 = bsl_r(t17, t26, t18);
	}
	let t27 = live & t18;
	{
		let t28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t27, t28, res);
		live = live & !t27;
	}
	if any(&live) {
		x3 = 0u32;
		let t29: R<2>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = words2(x1);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x0, t31[j]);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x0 as usize as u64);
			t29 = icbe997ebadc373c4(l, lid0, live, t35, x1);
		}
		x4 = t29;
		let mut t36 = live;
		loop {
			let t37 = splat(x3);
			let t38 = clt_r(t37, x4);
			t36 = t36 & t38;
			if !any(&t36) { break; }
			let t39: R<2>;
			let t40 = bits(&t36);
			if t40.count_ones() <= 2 {
				let t41 = words2(x1);
				let mut t42 = [0u32; 8];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = i810d499c41928af9(l, lid0, splat(u32::MAX), t41[j], x3);
					t42[j] = t44;
				}
				t39 = regs2(t42);
			} else {
				let t45 = splat(x3);
				t39 = ia1359a0fdae0f49b(l, lid0, t36, x1, t45);
			}
			let t46 = ix_on(t36, t39);
			x5 = ld_u32(x0 as *const u8, t46, 1);
			let t47 = ceq_r(x5, t3);
			let t48 = splat(4u32);
			let t49 = ceq_r(x5, t48);
			let t50 = t47 | t49;
			let t51 = splat(5u32);
			let t52 = ceq_r(x5, t51);
			let t53 = t50 | t52;
			let t54 = t36 & t53;
			{
				let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = live & !t54;
			}
			let t56 = t36 & live;
			let t57 = x3;
			x3 = x3.wrapping_add(1u32);
			t36 = t36 & live;
		}
		if any(&live) {
			let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t58, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_varint`.
pub(super) unsafe fn i08719beb2fe0c168(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if x2 < 64u32 { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x3 = i1553032534d0b7f9(l, lid0, t1, x0b, x0i);
		let t3 = splat(127u32);
		let t4 = x3 & t3;
		let t5: R<2> = lo(t4);
		let t6 = shl64(cat_w(t5, Z2), (x2 as u64) as u32);
		x1 = x1 | t6;
		let t7 = splat(128u32);
		let t8 = x3 & t7;
		let t9 = Z2;
		let t10 = ceq_r(t8, t9);
		let t11 = t1 & t10;
		{
			res = bsl_w(t11, x1, res);
			live = live & !t11;
		}
		let t12 = t1 & live;
		x2 = x2.wrapping_add(7u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t13 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t14 = iota(x0i);
		let t15 = words2(t14);
		stj_u8(live, t13, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t15[j] as usize * 24));
		res = bsl_w(live, t0, res);
		live = live & !live;
	}
	res
}

/// `enc_b`.
pub(super) unsafe fn i0881f5d584297174(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = x3 & t4;
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t9, 32);
		let t11 = t10 + x2;
		let t12 = i8eb8ac1a0e4737b7(l, lid0, t7, x0b, x0i, t11, t3);
		t6 = bsl_w(t7, t12, t6);
	}
	{
		let t13 = splat64(0i64 as u64);
		t6 = bsl_w(t8, t13, t6);
	}
	res = t6;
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

/// `consolidate_enckeys_inner`.
pub(super) unsafe fn i093592d198c3e47d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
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
		i5b2ca7b4eb107ddd(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `ukl_tg_sum`.
pub(super) unsafe fn i095ce40603a4dd25(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i67b9bdc4ea8e86ce(l, lid0, live, x0);
		return res;
	}
	x7 = i67b9bdc4ea8e86ce(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t8 = words2(x8);
				t8[j] = x8_j as u32;
				x8 = regs2(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = t4 & t11;
		if !any(&t4) { break; }
		let mut t12: R<2>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z2;
			let t17 = words2(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = x8 + t12;
		x8 = bsl_r(t4, t18, x8);
		let t19 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i67b9bdc4ea8e86ce(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `wave_gate_gate_inner`.
pub(super) unsafe fn i096503ebf4769a94(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: bool = false;
	let mut x16: bool = false;
	let mut x17: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23, mut x24] = [Z2; 5];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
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
		let mut t11 = live;
		let mut t12 = Z2;
		loop {
			let mut t13 = Z2;
			x11 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x12 = (arg2 as *const u32).read_unaligned();
			let mut t14: bool = x12 == 4u32;
			if !t14 {
				t14 = x12 == 3u32;
			}
			if t14 {
				let t15: R<4>;
				let t16 = bits(&t11);
				if t16.count_ones() <= 2 {
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t20: u64 = t19 as usize as u64;
						t17[j] = t20 as u32;
						t17[8 + j] = (t20 >> 32) as u32;
					}
					t15 = regs4(t17);
				} else {
					let t21 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t15 = splat64(t21 as usize as u64);
				}
				let t22: R<2>;
				let t23 = bits(&t11);
				if t23.count_ones() <= 2 {
					let t24 = words4(t15);
					let mut t25 = [0u32; 8];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = id97af64fc56f8a79(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
						t25[j] = t27;
					}
					t22 = regs2(t25);
				} else {
					t22 = i4ced0396fb2023ef(l, lid0, t11, t15);
				}
				let t28 = splat(4u32);
				let t29 = t28 * t22;
				let t30 = splat(384u32);
				let t31 = t30 + t29;
				let t32 = cat_w(lo(t31), Z2);
				let t33 = ic39b5577d2f0ba3d(l, lid0, t11, arg5, 10u32, t32);
				if !(t33) {
					t12 = t12 | t11;
				}
				let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t34) {
					let t35: R<4>;
					let t36 = bits(&t11);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 16];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t35 = regs4(t37);
					} else {
						let t41 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					let t42 = t35 + splat64(320u64);
					let t43 = Z2;
					sta_u32(t42, t11, t43);
					if ((x12) == (3u32)) {
						t12 = t12 | t11;
					}
				}
			}
			let t44: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
			if any(&t44) {
				let t45: R<4>;
				let t46 = bits(&t11);
				if t46.count_ones() <= 2 {
					let mut t47 = [0u32; 16];
					let mut t48 = t46;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t50: u64 = t49 as usize as u64;
						t47[j] = t50 as u32;
						t47[8 + j] = (t50 >> 32) as u32;
					}
					t45 = regs4(t47);
				} else {
					let t51 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t45 = splat64(t51 as usize as u64);
				}
				x13 = t45;
				let t52 = addrs_w(x13, t11);
				let t53: R<4>;
				let t54 = bits(&t11);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = regs4(t55);
				} else {
					let t59 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t53 = splat64(t59 as usize as u64);
				}
				x14 = t53;
				let t60 = addrs_w(x14, t11);
				let t61 = x14 + splat64(352u64);
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
				let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
				let t64 = Z2;
				let t65 = ceq_r(t63, t64);
				let t66 = t11 & !t65;
				let mut t67: R<2> = t65;
				if any(&t66) {
					let t68 = x14 + splat64(356u64);
					let t69: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
					let t70 = ldj_u32(|j| (t69[j] as *const u8) as *const u8);
					let t71 = cne_r(t70, t64);
					t67 = bsl_r(t66, t71, t67);
				}
				let t72 = t67 & t11;
				if any(&t72) {
					t12 = t12 | t11;
				}
				let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t73) {
					let t74 = x14 + splat64(324u64);
					let t75: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(324u64 as u64 as usize));
					let t76 = ldj_u32(|j| (t75[j] as *const u8) as *const u8);
					let t77 = cne_r(t76, t64);
					let t78 = t77 & t11;
					if any(&t78) {
						let t79 = x14 + splat64(356u64);
						let t80: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
						let t81 = splat(1u32);
						sta_u32(t79, t11, t81);
						t12 = t12 | t11;
					}
					let t82: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
					if any(&t82) {
						x15 = 0i32 != 0;
						x16 = 0i32 != 0;
						x17 = 0u32;
						't83: loop {
							if !(x17 < 8u32) { break; }
							't84: {
								let t85: R<2>;
								let t86 = bits(&t11);
								if t86.count_ones() <= 2 {
									let t87 = words4(x13);
									let mut t88 = [0u32; 8];
									let mut t89 = t86;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, x11.wrapping_mul(8u32).wrapping_add(x17));
										t88[j] = if t90 { u32::MAX } else { 0 };
									}
									t85 = regs2(t88);
								} else {
									let t91 = splat(x11.wrapping_mul(8u32).wrapping_add(x17));
									t85 = i8012ae76150c141c(l, lid0, t11, x13, t91);
								}
								let t92 = !t85;
								let t93 = t92 & t11;
								if any(&t93) {
									break 't84;
								}
								let t94: R<4>;
								let t95 = bits(&t11);
								if t95.count_ones() <= 2 {
									let mut t96 = [0u32; 16];
									let mut t97 = t95;
									while t97 != 0 {
										let j = t97.trailing_zeros() as usize;
										t97 &= t97 - 1;
										let t98: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t99 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t98);
										let t100: u64 = t99 as usize as u64;
										t96[j] = t100 as u32;
										t96[8 + j] = (t100 >> 32) as u32;
									}
									t94 = regs4(t96);
								} else {
									let t101: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t102 = if760e5411abc21d8(l, lid0, t11, arg0, t101);
									t94 = splat64(t102 as usize as u64);
								}
								x18 = t94;
								let t103 = addrs_w(x18, t11);
								let t104: R<2>;
								let t105 = bits(&t11);
								if t105.count_ones() <= 2 {
									let t106 = words4(x18);
									let mut t107 = [0u32; 8];
									let mut t108 = t105;
									while t108 != 0 {
										let j = t108.trailing_zeros() as usize;
										t108 &= t108 - 1;
										let t109 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
										t107[j] = if t109 { u32::MAX } else { 0 };
									}
									t104 = regs2(t107);
								} else {
									t104 = idf1bf0d3e4699a50(l, lid0, t11, x18);
								}
								x19 = t104;
								let mut t110 = Z2;
								let t111 = t11 & x19;
								let t112 = t11 & !x19;
								if any(&t111) {
									let t113: R<2>;
									let t114 = bits(&t111);
									if t114.count_ones() <= 2 {
										let t115 = words4(x18);
										let mut t116 = [0u32; 8];
										let mut t117 = t114;
										while t117 != 0 {
											let j = t117.trailing_zeros() as usize;
											t117 &= t117 - 1;
											let t118 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
											t116[j] = t118;
										}
										t113 = regs2(t116);
									} else {
										t113 = ibac6f3f262721009(l, lid0, t111, x18);
									}
									t110 = bsl_r(t111, t113, t110);
								}
								{
									t110 = bsl_r(t112, t64, t110);
								}
								x20 = t110;
								let mut t119 = Z2;
								let t120 = t11 & x19;
								let t121 = t11 & !x19;
								{
									let t122 = x18 + splat64(340u64);
									let t123: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add(340u64 as u64 as usize));
									let t124 = ldj_u32(|j| (t123[j] as *const u8) as *const u8);
									t119 = bsl_r(t120, t124, t119);
								}
								{
									t119 = bsl_r(t121, t64, t119);
								}
								x21 = t119;
								x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
								let t125 = x14 + splat64(x22.wrapping_add(4u32) as u64);
								let t126: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
								x23 = ldj_u32(|j| (t126[j] as *const u8) as *const u8);
								let t127 = cgt_r(x21, t64);
								let t128 = t127 & t11;
								if any(&t128) {
									x16 = 1i32 != 0;
								}
								let t129 = cgt_r(x20, x23);
								let t130 = t129 & t11;
								if any(&t130) {
									x15 = 1i32 != 0;
								}
								if ((x12) == (2u32)) {
									let t131 = x14 + splat64(x22 as u64);
									let t132: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22 as u64) as u64 as usize));
									sta_u32(t131, t11, x23);
									let t133 = x14 + splat64(x22.wrapping_add(4u32) as u64);
									let t134: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t133, t11, x20);
								}
							}
							let t135 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						if ((x12) == (2u32)) {
							t12 = t12 | t11;
						}
						let t136: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
						if any(&t136) {
							if x16 {
								let t137 = x14 + splat64(356u64);
								let t138: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
								let t139 = splat(2u32);
								sta_u32(t137, t11, t139);
								t12 = t12 | t11;
							}
							let t140: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
							if any(&t140) {
								let t141 = x14 + splat64(364u64);
								let t142: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
								let t143 = ldj_u32(|j| (t142[j] as *const u8) as *const u8);
								let t144 = splat(1u32);
								let t145 = ceq_r(t143, t144);
								let t146 = t145 & t11;
								if any(&t146) {
									let t147 = x14 + splat64(372u64);
									let t148: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									x24 = ldj_u32(|j| (t148[j] as *const u8) as *const u8);
									let t149 = x14 + splat64(372u64);
									let t150: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t149, t11, t64);
									let t151 = cne_r(x24, t64);
									let t152 = t151 & t11;
									if any(&t152) {
										let t153 = splat(4294967295u32);
										let t154 = t153 - x24;
										let t155 = x14 + splat64(368u64);
										let t156: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t155, t11, t154);
									} else {
										let t157 = x14 + splat64(364u64);
										let t158: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
										let t159 = splat(2u32);
										sta_u32(t157, t11, t159);
									}
								} else {
									let t160 = x14 + splat64(364u64);
									let t161: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t160, t11, t64);
									if !(x15) {
										let t162 = x14 + splat64(356u64);
										let t163: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t162, t11, t144);
										t12 = t12 | t11;
									}
								}
								let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
								if any(&t164) {
									let t165 = x14 + splat64(352u64);
									let t166: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
									let t167 = ldj_u32(|j| (t166[j] as *const u8) as *const u8);
									let t168 = splat(1024u32);
									let t169 = cge_r(t167, t168);
									let t170 = t169 & t11;
									if any(&t170) {
										let t171 = x14 + splat64(356u64);
										let t172: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t171, t11, t144);
										i2329d7a816eb4e40(l, lid0, t11, x14, arg5, 6u32);
										t12 = t12 | t11;
									}
									let t173: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
									if any(&t173) {
										let t174 = x14 + splat64(352u64);
										let t175: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										let t176 = ldj_u32(|j| (t175[j] as *const u8) as *const u8);
										let t177 = t176 + t144;
										let t178 = x14 + splat64(352u64);
										let t179: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t178, t11, t177);
									}
								}
							}
						}
					}
				}
			}
			t11 = t11 & !t12;
			if any(&t11) {
				let t180 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t11 = t11 & t180;
			}
			if !any(&t11) { break; }
		}
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x26).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t181: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t181 {
				t181 = (x25.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t182: u32;
			if t181 {
				t182 = 1u32;
			} else {
				t182 = 0u32;
			}
			let t183 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add((x26 as u64) as usize) as *mut u32).write_unaligned(t182);
		}
	}
}

/// `src_place`.
pub(super) unsafe fn i0a1d0ab473e42538(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let t1 = iota(x5);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	x7 = t3 * x6;
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<2> = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	x8 = t5 * x4;
	let t6: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = t1 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = splat(4u32);
				let t33 = t32 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x1 + cat_w(t35, Z2);
				let t37 = lda_u32(t36, t29);
				let t38 = i548c77de3e1dded3(l, lid0, t29, x0b, x0i, t37, x9);
				let t39 = t29 & t38;
				{
					let t40 = splat(1u32);
					let t41 = x15 + t40;
					x13 = bsl_r(t39, t41, x13);
				}
				let t42 = t29 & !t38;
				{
					x14 = bsl_r(t42, x15, x14);
				}
			}
			let t43 = x13 - x12;
			let t44 = x10 + t43;
			x10 = bsl_r(t22, t44, x10);
		}
		let t45 = t17 & live;
		let t46 = x12 + x4;
		x12 = bsl_r(t45, t46, x12);
	}
	res = x10;
	return res;
}

/// `wave_head_settle_items_inner`.
pub(super) unsafe fn i0a210019d9fd2f19(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8e130cc70f0c6372(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8e130cc70f0c6372(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_item_head`.
#[inline]
pub(super) unsafe fn i0a3f2b58f943b389(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((2784u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_first`.
#[inline]
pub(super) unsafe fn i0a4d444644e35857(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i72350347cc867eff(l, lid0, live, x0);
	let t1 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	let t2 = icb00ca30815f117c(l, lid0, live, t0.wrapping_add((t1 as u64).wrapping_mul(4u64) as usize));
	res = t2 == x1.wrapping_add(1u32);
	return res;
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn i0a4e63736ece0b4f(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64(11400714819323198485u64);
	let t1 = shr64(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}


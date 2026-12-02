//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_group_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f9937c3a60fcd7a(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let mut x13 = Z2;
	let mut live = splat(u32::MAX);
	x9 = iae1f517d99912b43(l, lid0, splat(u32::MAX), x3, x4);
	if ((x9) == (0u32)) {
		return;
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) != (3u64)) {
		if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
		} else {
			let t0 = iota(x6);
			let t1 = Z1;
			let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			if any(&t3) {
				idad36bd2ea344e16(l, lid0, t3, x0, x1, x2, x3, x4, x5, 0u32, x9);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		return;
	}
	x10 = (x0 as *const u64).read_unaligned();
	let t4: u32;
	if ((x10) < (((x9) as u64))) {
		t4 = x10 as u32;
	} else {
		t4 = x9;
	}
	x11 = t4;
	x12 = x6;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7: R<1> = R([vcltq_u32(t5[0], t6[0])]);
		if !all(&t7) { break; }
		let t8 = splat64(x3 as usize as u64);
		let t9 = splat(x4);
		let t10 = splat(1u32);
		let t11 = i5d27fc58b0be2896(l, lid0, splat(u32::MAX), t8, t9, t5, t10);
		let t12: R<1> = R([t11[0]]);
		let t13 = splat64(x1 as usize as u64);
		let t14 = splat(x2);
		let t15 = splat(x5);
		let t16 = i4804dd4dc680e9c6(l, lid0, splat(u32::MAX), t13, t14, t12, t15);
		x13 = i2359ab7ea0ed9f54(l, lid0, splat(u32::MAX), t16);
		let t17 = ie2ce9d5c0b08a4d6(l, lid0, splat(u32::MAX), x13);
		let t18 = i8fa391c66739d81b(l, lid0, splat(u32::MAX), x13);
		let t19: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t18[0])))]);
		i53125de833df590d(l, lid0, splat(u32::MAX), x0.wrapping_add(336usize), t17, t19);
		let t20 = i5aa00a19c3fbfef0(l, lid0, splat(u32::MAX), x13);
		let t21 = i29557fe04999b2a7(l, lid0, splat(u32::MAX), x13);
		let t22 = if322c36acae7367f(l, lid0, splat(u32::MAX), t20, t21);
		if95734dc60f87a8b(l, lid0, splat(u32::MAX), x0.wrapping_add(51536usize), t22);
		x12 = x12.wrapping_add(x7);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x12);
		let t25 = splat(x11);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27: R<2>;
		let t28 = bits(&t23);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 16];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i7a883994139c7412(l, lid0, splat(u32::MAX), x3, x4, x12.wrapping_add(j as u32), 1u32);
				t29[j] = vgetq_lane_u32::<0>(t31[0]);
				t29[8 + j] = vgetq_lane_u32::<0>(t31[1]);
			}
			t27 = core::mem::transmute::<[u32; 16], R<2>>(t29);
		} else {
			let t32 = splat64(x3 as usize as u64);
			let t33 = splat(x4);
			let t34 = splat(1u32);
			t27 = i5d27fc58b0be2896(l, lid0, t23, t32, t33, t24, t34);
		}
		let t35: R<1> = R([t27[0]]);
		let t36 = splat64(x1 as usize as u64);
		let t37 = splat(x2);
		let t38 = splat(x5);
		let t39 = i4804dd4dc680e9c6(l, lid0, t23, t36, t37, t35, t38);
		let t40: R<2>;
		let t41 = bits(&t23);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let mut t43 = [0u32; 16];
			let mut t44 = t41;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i39a4a961c3a90a2e(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t40 = core::mem::transmute::<[u32; 16], R<2>>(t43);
		} else {
			t40 = i2359ab7ea0ed9f54(l, lid0, t23, t39);
		}
		x13 = t40;
		let t47: R<1>;
		let t48 = bits(&t23);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t50 = [0u32; 8];
			let mut t51 = t48;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i55fab4fe745dd830(l, lid0, splat(u32::MAX), (t49[8 + j] as u64) << 32 | t49[j] as u64);
				t50[j] = t52;
			}
			t47 = core::mem::transmute::<[u32; 8], R<1>>(t50);
		} else {
			t47 = ie2ce9d5c0b08a4d6(l, lid0, t23, x13);
		}
		let t53: R<1>;
		let t54 = bits(&t23);
		if t54.count_ones() <= 2 {
			let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t56 = [0u32; 8];
			let mut t57 = t54;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i9ef947b75eb11bf3(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64);
				t56[j] = t58 as u32;
			}
			t53 = core::mem::transmute::<[u32; 8], R<1>>(t56);
		} else {
			t53 = i8fa391c66739d81b(l, lid0, t23, x13);
		}
		let t59: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(t53[0])))]);
		i53125de833df590d(l, lid0, t23, x0.wrapping_add(336usize), t47, t59);
		let t60: R<1>;
		let t61 = bits(&t23);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i3baf8410a39a5cfd(l, lid0, splat(u32::MAX), (t62[8 + j] as u64) << 32 | t62[j] as u64);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i5aa00a19c3fbfef0(l, lid0, t23, x13);
		}
		let t66: R<1>;
		let t67 = bits(&t23);
		if t67.count_ones() <= 2 {
			let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
			let mut t69 = [0u32; 8];
			let mut t70 = t67;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i1b82f67f19904546(l, lid0, splat(u32::MAX), (t68[8 + j] as u64) << 32 | t68[j] as u64);
				t69[j] = t71;
			}
			t66 = core::mem::transmute::<[u32; 8], R<1>>(t69);
		} else {
			t66 = i29557fe04999b2a7(l, lid0, t23, x13);
		}
		let t72: R<1>;
		let t73 = bits(&t23);
		if t73.count_ones() <= 2 {
			let t74 = core::mem::transmute::<R<1>, [u32; 8]>(t60);
			let t75 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
			let mut t76 = [0u32; 8];
			let mut t77 = t73;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = i02c133942fbd0384(l, lid0, splat(u32::MAX), t74[j], t75[j]);
				t76[j] = t78;
			}
			t72 = core::mem::transmute::<[u32; 8], R<1>>(t76);
		} else {
			t72 = if322c36acae7367f(l, lid0, t23, t60, t66);
		}
		if95734dc60f87a8b(l, lid0, t23, x0.wrapping_add(51536usize), t72);
		let t79: R<1> = R([vandq_u32(t23[0], live[0])]);
		x12 = x12.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t80 = iota(x6);
		let t81 = Z1;
		let t82: R<1> = R([vceqq_u32(t80[0], t81[0])]);
		let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
		{
			if any(&t83) { (x0 as *mut u64).write_unaligned(x10.wrapping_sub(x11 as u64)); }
		}
	}
	if ((x11) != (0u32)) {
		x14 = x6;
		loop {
			let t84 = iota(x14);
			let t85 = splat(256u32);
			let t86: R<1> = R([vcltq_u32(t84[0], t85[0])]);
			if !all(&t86) { break; }
			let t87 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let t88: R<1> = R(core::array::from_fn(|r| vldw_u8((t87 as *const u8).add(8 * r))));
			let t89 = splat(32u32);
			let t90: R<1> = R([vcleq_u32(t88[0], t89[0])]);
			if any(&t90) {
				let t91 = i4fcc8480e509d425(l, lid0, t90, x0, t84);
				let t92 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t90) {
					stjf_u8(t91, |j| (t92 as *mut u8).add(j));
				} else {
					stj_u8(t90, t91, |j| (t92 as *mut u8).add(j) as *mut u8);
				}
			}
			x14 = x14.wrapping_add(x7);
		}
		let mut t93 = live;
		loop {
			let t94 = iota(x14);
			let t95 = splat(256u32);
			let t96: R<1> = R([vcltq_u32(t94[0], t95[0])]);
			t93 = R([vandq_u32(t93[0], t96[0])]);
			if !any(&t93) { break; }
			let t97 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
			let mut t98: R<1>;
			if all(&t93) {
				t98 = R(core::array::from_fn(|r| vldw_u8((t97 as *const u8).add(8 * r))));
			} else {
				let t99 = ix_on(t93, t94);
				t98 = ld_u8(x0.wrapping_add(80usize) as *const u8, t99, 1);
			}
			let t100 = splat(32u32);
			let t101: R<1> = R([vcleq_u32(t98[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(t93[0], t101[0])]);
			if any(&t102) {
				let t103 = i4fcc8480e509d425(l, lid0, t102, x0, t94);
				let t104 = (x0.wrapping_add(80usize) as *const u8).add((x14 as usize) * 1);
				if all(&t102) {
					stjf_u8(t103, |j| (t104 as *mut u8).add(j));
				} else {
					stj_u8(t102, t103, |j| (t104 as *mut u8).add(j) as *mut u8);
				}
			}
			let t105: R<1> = R([vandq_u32(t93[0], live[0])]);
			x14 = x14.wrapping_add(x7);
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
}

/// `order_passes_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f9b210202529861(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i0164eb24be01000b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0164eb24be01000b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_first2`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ff73be4a28cb66a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((x1) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i2d5f358bde0636ff(l, lid0, live, x0, x1, 0u32, x2, 1u32, x3);
	res = i76542f9f7af866e6(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	return res;
}

/// `ukl_max`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ffe33dbef75b232(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x1[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x0[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20286234fd402273(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = ia093cc804de6ba16(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = if32cc50cc3789836(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rr_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2089b3824962714d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	res = ib2f6efcb1cdc0801(l, lid0, live, t1, t2, x1);
	return res;
}

/// `sk_add_shared`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20aac5d7a28eb9b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = i29557fe04999b2a7(l, lid0, live, x2);
	ia246852991200223(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i53125de833df590d(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		ib34ee0e574e03d83(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5: R<1> = R([vshlq_n_u32::<2>(t4[0])]);
	let t6: R<1> = R([vshrq_n_u32::<30>(t4[0])]);
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i71bb1b75f391f696(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z1);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20c3911fd564d54f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = R([vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[1])))))]);
	return res;
}

/// `ukl_tg_barrier`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20df2760bcb5ce2d(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20fdf11b68c7cc01(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: *const u8) -> R<1> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t1: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t2 = splat(t1 as u32);
	let t3 = splat((t1 >> 32) as u32);
	let t4: R<1> = R([veorq_u32(x0[0], t2[0])]);
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = R([t7[0]]);
	return res;
}

/// `ch_view_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21085499b6ed55be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < 7u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 16];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x0, x3);
				let t7: u64 = t6 as u64;
				t4[j] = t7 as u32;
				t4[8 + j] = (t7 >> 32) as u32;
			}
			t2 = core::mem::transmute::<[u32; 16], R<2>>(t4);
		} else {
			let t8 = i33c18fc931fb820f(l, lid0, t0, x0, x3);
			t2 = splat64(t8 as u64);
		}
		let t9 = ne64(t2, splat64(0i64 as u64));
		let t10: R<1> = R([vandq_u32(t0[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12: R<2>;
			let t13 = bits(&t10);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 16];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x0, x3);
					let t17: u64 = t16 as u64;
					t14[j] = t17 as u32;
					t14[8 + j] = (t17 >> 32) as u32;
				}
				t12 = core::mem::transmute::<[u32; 16], R<2>>(t14);
			} else {
				let t18 = i33c18fc931fb820f(l, lid0, t10, x0, x3);
				t12 = splat64(t18 as u64);
			}
			let t19 = eq64(t12, x1);
			t11 = R([vbslq_u32(t10[0], t19[0], t11[0])]);
		}
		let t20: R<1> = R([vandq_u32(t0[0], t11[0])]);
		let mut t21: R<1> = t11;
		if any(&t20) {
			let t22: R<1>;
			let t23 = bits(&t20);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = ic77ae4622f2e0427(l, lid0, splat(u32::MAX), x3);
					t24[j] = t26;
				}
				t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				let t27 = ic77ae4622f2e0427(l, lid0, t20, x3);
				t22 = splat(t27);
			}
			let t28: R<1> = R([vceqq_u32(t22[0], x2[0])]);
			t21 = R([vbslq_u32(t20[0], t28[0], t21[0])]);
		}
		let t29: R<1> = R([vandq_u32(t0[0], t21[0])]);
		{
			let t30 = splat(x3);
			res = R([vbslq_u32(t29[0], t30[0], res[0])]);
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		let t31: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t32 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t33 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t33[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_encplan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i210c3c697e56b993(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `runs_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21437ad219764e5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(608usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_rowsout_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i217e1d1c8978b586(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i7c09ffffac381731(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			ibb4f2519bfcb78cc(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = id7d19b2a821f1be8(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i23e93c3d74f3aeb5(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 40);
		let t37 = idb0608be361c9111(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i5bed1daace9e24c3(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = id7d19b2a821f1be8(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i265f59f45d26ca83(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i218fe4c6db533ea3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i2db03d963e1b1a89(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = ie66e47c31f67939d(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = ie6dfbb56dc12d7be(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_digests_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21d2b84271414bae(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `house_adds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i21f048931a297385(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x6);
		let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		x7 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4: R<1> = R([vandq_u32(t0[0], x7[0])]);
			let mut t5: R<1> = x7;
			if any(&t4) {
				let t6: R<2>;
				let t7 = bits(&t4);
				if t7.count_ones() <= 2 {
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x6, x8);
						let t11: u64 = t10 as u64;
						t8[j] = t11 as u32;
						t8[8 + j] = (t11 >> 32) as u32;
					}
					t6 = core::mem::transmute::<[u32; 16], R<2>>(t8);
				} else {
					let t12 = i9289edb44abadcb5(l, lid0, t4, x1, x6, x8);
					t6 = splat64(t12 as u64);
				}
				let t13: R<2>;
				let t14 = bits(&t4);
				if t14.count_ones() <= 2 {
					let mut t15 = [0u32; 16];
					let mut t16 = t14;
					while t16 != 0 {
						let j = t16.trailing_zeros() as usize;
						t16 &= t16 - 1;
						let t17 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x8);
						let t18: u64 = t17 as u64;
						t15[j] = t18 as u32;
						t15[8 + j] = (t18 >> 32) as u32;
					}
					t13 = core::mem::transmute::<[u32; 16], R<2>>(t15);
				} else {
					t13 = i762bee3b00dd7ed0(l, lid0, t4, x1, x5, x8);
				}
				let t19 = eq64(t6, t13);
				t5 = R([vbslq_u32(t4[0], t19[0], t5[0])]);
			}
			x7 = t5;
			let t20 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t21: R<1> = R([vandq_u32(t0[0], x7[0])]);
		{
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		let t23: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat(if x9 < x3 { u32::MAX } else { 0 });
			t25 = R([vandq_u32(t25[0], t26[0])]);
			if !any(&t25) { break; }
			let t27: R<1>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x9);
					t29[j] = t31 as u32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t29);
			} else {
				let t32 = i831f1dd950df02ec(l, lid0, t25, x2, x9);
				t27 = splat(t32 as u32);
			}
			let t33 = splat(0i32 as u32);
			x10 = R([vcgtq_s32(vreinterpretq_s32_u32(t27[0]), vreinterpretq_s32_u32(t33[0]))]);
			x11 = 0u32;
			loop {
				if !(x11 < 4u32) { break; }
				let t34: R<1> = R([vandq_u32(t25[0], x10[0])]);
				let mut t35: R<1> = x10;
				if any(&t34) {
					let t36: R<2>;
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x9, x11);
							let t41: u64 = t40 as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = core::mem::transmute::<[u32; 16], R<2>>(t38);
					} else {
						let t42 = i4f183bad7316eb74(l, lid0, t34, x2, x9, x11);
						t36 = splat64(t42 as u64);
					}
					let t43: R<2>;
					let t44 = bits(&t34);
					if t44.count_ones() <= 2 {
						let mut t45 = [0u32; 16];
						let mut t46 = t44;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x11);
							let t48: u64 = t47 as u64;
							t45[j] = t48 as u32;
							t45[8 + j] = (t48 >> 32) as u32;
						}
						t43 = core::mem::transmute::<[u32; 16], R<2>>(t45);
					} else {
						t43 = i762bee3b00dd7ed0(l, lid0, t34, x1, x5, x11);
					}
					let t49 = eq64(t36, t43);
					t35 = R([vbslq_u32(t34[0], t49[0], t35[0])]);
				}
				x10 = t35;
				let t50 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t25[0], x10[0])]);
			{
				let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
			let t53: R<1> = R([vandq_u32(t25[0], live[0])]);
			let t54 = x9;
			x9 = x9.wrapping_add(1u32);
			t25 = R([vandq_u32(t25[0], live[0])]);
		}
		if any(&live) {
			if ((x4) == (4294967295u32)) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t55[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t56: R<2>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), 0u32);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t56 = i762bee3b00dd7ed0(l, lid0, live, x1, x5, 0u32);
				}
				let t62 = i9fc2c45a841c1df3(l, lid0, live, arg0, x4, 0u32, t56);
				x13 = i8fb7ca1be2b8b898(l, lid0, live, t62.as_ptr() as *const u8, 0u32);
				let mut t63 = live;
				loop {
					let t64 = splat(4294967295u32);
					let t65: R<1> = R([vcneq_u32(x13[0], t64[0])]);
					t63 = R([vandq_u32(t63[0], t65[0])]);
					if !any(&t63) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t66: R<1> = R([vandq_u32(t63[0], x14[0])]);
						let mut t67: R<1> = x14;
						if any(&t66) {
							let t68 = splat64(arg0 as usize as u64);
							let t69 = splat(x4);
							let t70 = splat(x15);
							let t71 = i726eb9c947aab882(l, lid0, t66, t68, t69, x13, t70);
							let t72: R<2>;
							let t73 = bits(&t66);
							if t73.count_ones() <= 2 {
								let mut t74 = [0u32; 16];
								let mut t75 = t73;
								while t75 != 0 {
									let j = t75.trailing_zeros() as usize;
									t75 &= t75 - 1;
									let t76 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t77: u64 = t76 as u64;
									t74[j] = t77 as u32;
									t74[8 + j] = (t77 >> 32) as u32;
								}
								t72 = core::mem::transmute::<[u32; 16], R<2>>(t74);
							} else {
								t72 = i762bee3b00dd7ed0(l, lid0, t66, x1, x5, x15);
							}
							let t78 = eq64(t71, t72);
							t67 = R([vbslq_u32(t66[0], t78[0], t67[0])]);
						}
						x14 = t67;
						let t79 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t80: R<1> = R([vandq_u32(t63[0], x14[0])]);
					{
						let t81 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t80[0], t81[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
					let t82: R<1> = R([vandq_u32(t63[0], live[0])]);
					x13 = i8fb7ca1be2b8b898(l, lid0, t82, t62.as_ptr() as *const u8, 0u32);
					t63 = R([vandq_u32(t63[0], live[0])]);
				}
				if any(&live) {
					let t83 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t83[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `clif_bloom_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2254014b8aca3c04(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x25, mut x28, mut x29] = [Z1; 18];
	let [mut x4, mut x5, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	let t1 = splat64(0u64);
	x4 = t1;
	x5 = t1;
	x6 = t0;
	x3 = x1;
	x4 = x2;
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x7 = lda_u32(t5, live);
	x5 = cat_w(lo(x7), Z1);
	let t6 = eq64(x5, splat64(0u64));
	x8 = R([vshrq_n_u32::<31>(t6[0])]);
	let t7 = splat(0i32 as u32);
	let t8: R<1> = R([vcneq_u32(x8[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		x9 = 1u32;
		x10 = x9;
		let t10 = splat(x10);
		x6 = R([vbslq_u32(t9[0], t10[0], x6[0])]);
	}
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = shr64(x4, 32u64 as u32);
		x11 = R([t12[0]]);
		let t13: R<1> = R([x5[0]]);
		let t14 = splat(18446744073709551615u64 as u32);
		x12 = R([vaddq_u32(t13[0], t14[0])]);
		x13 = R([vandq_u32(x11[0], x12[0])]);
		let t15: R<1> = R([x3[0]]);
		let t16 = x0 + cat_w(t15, Z1);
		x14 = lda_u32(t16, t11);
		x15 = x14;
		x16 = R([vaddq_u32(x3[0], t0[0])]);
		let t17 = splat(18446744073709551608u64 as u32);
		x17 = R([vandq_u32(x16[0], t17[0])]);
		let t18 = splat(8u32);
		x18 = R([vmulq_u32(x15[0], t18[0])]);
		x19 = R([vaddq_u32(x17[0], x18[0])]);
		let t19: R<1>;
		if ((3u32) < (32u32)) {
			t19 = R([vshlq_u32(x13[0], vdupq_n_s32((3u32 & 31) as i32))]);
		} else {
			t19 = t0;
		}
		x20 = t19;
		x21 = R([vaddq_u32(x19[0], x20[0])]);
		let t20: R<1> = R([x21[0]]);
		let t21 = x0 + cat_w(t20, Z1);
		x22 = lda_u64(t21, t11);
		let t22: R<2>;
		let t23 = bits(&t11);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t26 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let mut t27 = [0u32; 16];
			let mut t28 = t23;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i1338ada4d665977c(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], (t26[8 + j] as u64) << 32 | t26[j] as u64);
				let t30: u64 = t29;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t22 = i4a2018214846db0e(l, lid0, t11, x0, x3, x4);
		}
		x23 = t22;
		x24 = x22 & x23;
		let t31 = eq64(x24, x23);
		x25 = R([vshrq_n_u32::<31>(t31[0])]);
		x26 = 1u32;
		x27 = 0u32;
		let t32: R<1> = R([vcneq_u32(x25[0], t7[0])]);
		let mut t33 = Z1;
		let t34: R<1> = R([vandq_u32(t11[0], t32[0])]);
		let t35: R<1> = R([vbicq_u32(t11[0], t32[0])]);
		{
			let t36 = splat(x26);
			t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
		}
		{
			let t37 = splat(x27);
			t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
		}
		x28 = t33;
		x29 = x28;
		x6 = R([vbslq_u32(t11[0], x29[0], x6[0])]);
	}
	res = x6;
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22e1dc45614ecf98(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 4u32);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = splat(24u32);
	let t5: R<1> = R([vmulq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	x3 = t3 + cat_w(t6, Z1);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i9b1c3f4b861184ea(l, lid0, live, x3, t8, 8u32);
	let t10: R<1> = R([t9[0]]);
	x4 = x3 + cat_w(t10, Z1);
	let t11 = addrs_w(x4, live);
	x5 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t12 = splat(4095u32);
	x6 = R([vandq_u32(x1[0], t12[0])]);
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	if any(&t18) {
		let t19 = splat(64u32);
		let t20: R<1> = R([vmulq_u32(x5[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<2>, [u32; 16]>(t22);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t23 = i2cab3e7538638aa3(l, lid0, t18, t22, x6);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t18[0], t23[r], res[r])));
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32: R<1> = R([vmulq_u32(t31[0], x5[0])]);
		let t33 = splat(64u32);
		let t34: R<1> = R([vmulq_u32(t32[0], t33[0])]);
		let t35: R<1> = R([t34[0]]);
		let t36 = x4 + cat_w(t35, Z1);
		let t37: R<2>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t36);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[8 + j] = (t44 >> 32) as u32;
			}
			t37 = core::mem::transmute::<[u32; 16], R<2>>(t41);
		} else {
			t37 = i2cab3e7538638aa3(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45: R<1> = R([vmulq_u32(t31[0], x5[0])]);
		let t46: R<1> = R([vaddq_u32(t45[0], t16[0])]);
		let t47: R<1> = R([vmulq_u32(t46[0], t33[0])]);
		let t48: R<1> = R([t47[0]]);
		let t49 = x4 + cat_w(t48, Z1);
		let t50: R<2>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = core::mem::transmute::<R<2>, [u32; 16]>(t49);
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t54 = [0u32; 16];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[8 + j] = (t57 >> 32) as u32;
			}
			t50 = core::mem::transmute::<[u32; 16], R<2>>(t54);
		} else {
			t50 = i2cab3e7538638aa3(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<1> = R([t60[0]]);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t63[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22f95238e75bc11b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 304);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 304);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 304);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 304);
		let t15: R<1>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t12);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iae1f517d99912b43(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t15 = i3f17f166ad8bc938(l, lid0, t6, t12, t14);
		}
		t4 = R([vbslq_u32(t6[0], t15[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232915115eac4db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 40u32);
	let t1 = icf82ceb38bc2948b(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 4u32);
	x5 = i5a8e63d4f8652547(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = icf82ceb38bc2948b(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `src_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233d0d84a711d64c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = i218fe4c6db533ea3(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i218fe4c6db533ea3(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t8[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t8[0], t9[0])]);
			{
				let t13 = splat((-1i32) as u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = R([vbslq_u32(t12[0], t14[0], t10[0])]);
			}
			res = R([vbslq_u32(t8[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2359ab7ea0ed9f54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23c98e95319e4c9a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i40203ab05b57a920(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = i0482d33391214f16(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_field_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23cab893f6e9a37b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_n_u32::<6>(x3[0])]);
	let t1: R<1> = R([vshrq_n_u32::<26>(x3[0])]);
	x4 = cat_w(t0, t1);
	let t2 = x4 + splat64(64u64);
	let t3 = ge64(x0, t2);
	let t4: R<1> = R([x1[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	let t6 = ge64(x4, t5);
	let t7: R<1> = R([vorrq_u32(t3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t8[0], t9[r], res[r])));
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ge64(x0, x4);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = x0 - x4;
			let t15: R<1> = R([t14[0]]);
			let t16: R<1> = R([t15[0]]);
			let t17 = shlv64(x2, t16);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], t11[r])));
		}
		{
			let t18 = x4 - x0;
			let t19: R<1> = R([t18[0]]);
			let t20: R<1> = R([t19[0]]);
			let t21 = shrv64(x2, t20);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t21[r], t11[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_t_mask`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d466352d98c3fc(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23de7ee9987d4a24(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t0, 80);
	let t2: R<1> = R([vceqzq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = ix_on(live, x0i);
		let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 80);
		x2 = R([vsubq_u32(x1[0], t6[0])]);
		let t7 = ix_on(live, x0i);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = i2af5ae17bf97d19d(l, lid0, live, t8, x2);
		}
		let t16: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t17: R<1> = t9;
		if any(&t16) {
			let t18 = ix_on(t16, x0i);
			let t19 = ld_u64(x0b as *const u8, t18, 80);
			let t20: R<1>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t24 = [0u32; 8];
				let mut t25 = t21;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
					t24[j] = t26 as u32;
				}
				t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t20 = i04388703f7e34912(l, lid0, t16, t19, x2);
			}
			let t27 = splat(0i32 as u32);
			let t28: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t20[0]), vreinterpretq_s32_u32(t27[0]))]);
			t17 = R([vbslq_u32(t16[0], t28[0], t17[0])]);
		}
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_ixhash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23e93c3d74f3aeb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 304);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 304);
	let t7: R<1> = R([vcgeq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10: R<1>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3af3ceb5f3563f73(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(304)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = i3723ed3da87e0b22(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = R([vbslq_u32(t8[0], t10[0], t9[0])]);
	}
	let mut t16 = Z2;
	let t17: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t19 = splat64(0u64);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 304);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..1 { vst1q_u32(t22x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(8 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<1> = R([vld1q_u32(t22x.as_ptr().add(0))]);
		let t24: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(304))]);
		let t25: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(304))]);
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t30: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(304))]);
		let t34: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(304))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = i876ecb3c03ba5434(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t43[r], t16[r])));
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
	let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([t50[0]]);
	let t52 = t46 + cat_w(t51, Z1);
	sta_u64(t52, live, t16);
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23fa898e87babca6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i063dfadfd87d1465(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `probe_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2432eb5b09be58e9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z1; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 184);
	x2 = i46ba30499d95dd4a(l, lid0, live, t2, x1);
	let t3 = addrs_w(x2, live);
	let t4 = x2 + splat64(432u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(432u64 as u64 as usize));
	x3 = t4;
	let t6 = addrs_w(x3, live);
	x4 = 0u32;
	let t7 = x3 + splat64(24u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let mut t9 = live;
	loop {
		let t10 = splat(x4);
		let t11: R<1> = R([vcltq_u32(t10[0], x5[0])]);
		t9 = R([vandq_u32(t9[0], t11[0])]);
		if !any(&t9) { break; }
		let mut t12 = Z1;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t13 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t14: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
		let t15 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		let t17 = x3 + splat64(x6 as u64);
		let t18: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6 as u64) as u64 as usize));
		let t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
		let t20 = splat(16u32);
		let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
		let t22 = Z1;
		let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t24, 184);
		let t26: R<1> = R([vceqq_u32(x7[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t23[0], t26[0])]);
		let t28 = ne64(x8, splat64(0u64));
		x9 = R([vandq_u32(t27[0], t28[0])]);
		x10 = 0u32;
		let mut t29 = t9;
		loop {
			let t30 = splat(x10);
			let t31: R<1> = R([vcltq_u32(t30[0], x7[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], x9[0])]);
			t29 = R([vandq_u32(t29[0], t32[0])]);
			if !any(&t29) { break; }
			let t33 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t34: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t35 = ldj_u8(|j| (t34[j] as *const u8) as *const u8);
			let t36: R<1>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), x10);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
				let t42: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
				let t43 = cat_w(lo(t41), lo(t42));
				let t44 = splat64(x0b as usize as u64) + t43;
				let t45 = cat_w(lo(t44), hi(t44));
				let t46 = splat(x10);
				t36 = i046cb95311d890c8(l, lid0, t29, t45, t46);
			}
			let t47: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			x9 = R([vbslq_u32(t29[0], t47[0], x9[0])]);
			let t48: R<1> = R([vandq_u32(t29[0], live[0])]);
			let t49 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t50: R<1> = R([vmvnq_u32(x9[0])]);
		let t51: R<1> = R([vandq_u32(t9[0], t50[0])]);
		if any(&t51) {
			t12 = R([vorrq_u32(t12[0], t51[0])]);
		}
		let t52: R<1> = R([vbicq_u32(vandq_u32(t9[0], live[0]), t12[0])]);
		if any(&t52) {
			let t53: R<2>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let mut t55 = [0u32; 16];
				let mut t56 = t54;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
					let t58: u64 = t57 as u64;
					t55[j] = t58 as u32;
					t55[8 + j] = (t58 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 16], R<2>>(t55);
			} else {
				let t59: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
				let t60: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
				let t61 = cat_w(lo(t59), lo(t60));
				let t62 = splat64(x0b as usize as u64) + t61;
				let t63 = cat_w(lo(t62), hi(t62));
				t53 = i0482d33391214f16(l, lid0, t52, t63, 0u32);
			}
			x11 = t53;
			let t64 = ix_on(t52, t0);
			let t65 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t64, 184);
			let t66 = splat(1u32);
			let t67: R<1> = R([vcgtq_u32(t65[0], t66[0])]);
			let t68: R<1> = R([vandq_u32(t52[0], t67[0])]);
			if any(&t68) {
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t69 = t68;
				loop {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t70, 184);
					let t72 = splat(x13);
					let t73: R<1> = R([vcltq_u32(t72[0], t71[0])]);
					t69 = R([vandq_u32(t69[0], t73[0])]);
					if !any(&t69) { break; }
					let t74: R<2>;
					let t75 = bits(&t69);
					if t75.count_ones() <= 2 {
						let mut t76 = [0u32; 16];
						let mut t77 = t75;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), x13);
							let t79: u64 = t78 as u64;
							t76[j] = t79 as u32;
							t76[8 + j] = (t79 >> 32) as u32;
						}
						t74 = core::mem::transmute::<[u32; 16], R<2>>(t76);
					} else {
						let t80: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
						let t81: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = splat64(x0b as usize as u64) + t82;
						let t84 = cat_w(lo(t83), hi(t83));
						t74 = i0482d33391214f16(l, lid0, t69, t84, x13);
					}
					let t85: R<2>;
					let t86 = bits(&t69);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
						let mut t89 = [0u32; 16];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t87[8 + j] as u64) << 32 | t87[j] as u64, (t88[8 + j] as u64) << 32 | t88[j] as u64);
							let t92: u64 = t91;
							t89[j] = t92 as u32;
							t89[8 + j] = (t92 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 16], R<2>>(t89);
					} else {
						let t93 = splat64(0u64);
						t85 = i9746db4fcee249a6(l, lid0, t69, t93, 0u32, x12, t74);
					}
					x12 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t85[r], x12[r])));
					let t94: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t95 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t96: R<2>;
				let t97 = bits(&t68);
				if t97.count_ones() <= 2 {
					let t98 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let mut t99 = [0u32; 16];
					let mut t100 = t97;
					while t100 != 0 {
						let j = t100.trailing_zeros() as usize;
						t100 &= t100 - 1;
						let t101 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t98[8 + j] as u64) << 32 | t98[j] as u64, 24301u64);
						let t102: u64 = t101;
						t99[j] = t102 as u32;
						t99[8 + j] = (t102 >> 32) as u32;
					}
					t96 = core::mem::transmute::<[u32; 16], R<2>>(t99);
				} else {
					let t103 = splat64(0u64);
					let t104 = splat64(24301u64);
					t96 = i9746db4fcee249a6(l, lid0, t68, t103, 0u32, x12, t104);
				}
				x11 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t96[r], x11[r])));
			}
			let t105: R<1> = R([x8[0]]);
			let t106: R<2>;
			let t107 = bits(&t52);
			if t107.count_ones() <= 2 {
				let t108 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t109 = [0u32; 16];
				let mut t110 = t107;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111 = i18bd3816eefd2f18(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t108[8 + j] as u64) << 32 | t108[j] as u64);
					let t112: u64 = t111;
					t109[j] = t112 as u32;
					t109[8 + j] = (t112 >> 32) as u32;
				}
				t106 = core::mem::transmute::<[u32; 16], R<2>>(t109);
			} else {
				t106 = i524dbc1ccc23b93c(l, lid0, t52, 0u64 as u64 as usize as *const u8, 0u32, x11);
			}
			let t113: R<1>;
			let t114 = bits(&t52);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(t105);
				let t117 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i345e5da101564836(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], (t117[8 + j] as u64) << 32 | t117[j] as u64);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 8], R<1>>(t118);
			} else {
				t113 = i2254014b8aca3c04(l, lid0, t52, x2, t105, t106);
			}
			let t121: R<1> = R([vceqq_u32(t113[0], t22[0])]);
			let t122: R<1> = R([vandq_u32(t52[0], t121[0])]);
			{
				let t123 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t122[0], t123[0], res[0])]);
				live = R([vbicq_u32(live[0], t122[0])]);
			}
		}
		let t124: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t125 = x4;
		x4 = x4.wrapping_add(1u32);
		t9 = R([vandq_u32(t9[0], live[0])]);
	}
	if any(&live) {
		let t126 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t126[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_encwords_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i243a1f4b6fc1b4c6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `merge_digests_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i244d2bae1d31eb6b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i8b662b382ae4324c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8b662b382ae4324c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `chains_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24afc18116c8df93(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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

/// `merge_enc_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24b80505c00dbf45(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = ibc991c97bc83e3d8(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i0ba94041b361603c(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24d8650e711916c6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 304);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 304);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 304);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = ifad101811cae441f(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 304);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 304);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7a883994139c7412(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			t22 = i5d27fc58b0be2896(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e2a540df547c1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = idbd574e8f70b9cd0(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i69b7e33750a67faf(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `chains_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i255b5a5d90186534(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(448u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t12 = cat_w(lo(t11), Z1);
		let t13 = i33e515bd44c9eac0(l, lid0, live, arg5, 10u32, t12);
		let t14: R<1> = R([vmvnq_u32(t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = ib596f4aa5a019139(l, lid0, live, arg0, arg2);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ief9ecf93b7b367b9(l, lid0, live, t16.as_ptr(), t17, x10);
		}
	}
}

/// `merge_ranges_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25e5c6ff6b5b54ef(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `anti_rows_anti_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26324582dd0d01a8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i44488d204bb03775(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `phase_bloom_clear`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i265f59f45d26ca83(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t4, 304);
	let t6 = i5bed1daace9e24c3(l, lid0, live, t5);
	let t7 = iota(x3);
	let t8 = i738952f6d3377b6b(l, lid0, live, x1, t2, t6, t7);
	let t9 = splat64(0u64);
	let t10 = words1(t8);
	stj_u64(live, t9, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a8d1968575724a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a900c89fcabc81(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		res = i4ea0ba58beddf592(l, lid0, live, x1);
		return res;
	}
	let t11 = i802454d4e888592b(l, lid0, live, x1);
	let t12 = x0 + splat64(392u64);
	let t13 = lda_u64(t12, live);
	let t14 = x0 + t13;
	let t15 = splat(2u32);
	let t16: R<1> = R([vceqq_u32(x2[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		let t20 = splat(4u32);
		t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
	}
	{
		let t21 = splat(4u32);
		t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
	}
	let t22: R<1> = R([t17[0]]);
	let t23 = t14 + cat_w(t22, Z1);
	let t24 = lda_u32(t23, live);
	res = R([vaddq_u32(t11[0], t24[0])]);
	return res;
}

/// `i128_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26eb9fbcfa37d8df(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = x0;
	x1_8 = sar64(x0, 63i64 as u32);
	let mut t0 = [[0u8; 16]; 8];
	let t1 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(x1_8);
	for j in 0..8 { (t0[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t1[8 + j] as u64) << 32 | t1[j] as u64); (t0[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ch_next_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i272c73b78eed0b26(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let [mut x6, mut x10] = [Z1; 2];
	let [mut x7, mut x8, mut x11, mut x12] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = splat(4294967295u32);
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	let t2 = i2d5f358bde0636ff(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x10 = i76542f9f7af866e6(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4: R<1> = R([vcneq_u32(x10[0], t0[0])]);
		t3 = R([vandq_u32(t3[0], t4[0])]);
		if !any(&t3) { break; }
		let mut t5 = Z1;
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a0);
		let t8 = splat(2u32);
		x11 = ie66e47c31f67939d(l, lid0, t3, t6, t7, x10, t8);
		let t9 = splat(3u32);
		x12 = ie66e47c31f67939d(l, lid0, t3, t6, t7, x10, t9);
		let t10: R<1> = R([vmvnq_u32(x3[0])]);
		let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
		let mut t12: R<1> = t10;
		if any(&t11) {
			let t13: R<1>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let mut t19 = [0u32; 8];
				let mut t20 = t14;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as i64, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64);
					t19[j] = if t21 { u32::MAX } else { 0 };
				}
				t13 = core::mem::transmute::<[u32; 8], R<1>>(t19);
			} else {
				t13 = i5a57ff17ddeab67d(l, lid0, t11, x4, x5, x11, x12);
			}
			let t22: R<1> = R([vmvnq_u32(t13[0])]);
			t12 = R([vbslq_u32(t11[0], t22[0], t12[0])]);
		}
		let t23: R<1> = R([vandq_u32(t3[0], t12[0])]);
		if any(&t23) {
			t5 = R([vorrq_u32(t5[0], t23[0])]);
		}
		let t24: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t5[0])]);
		if any(&t24) {
			let t25: R<1> = R([vceqq_u32(x6[0], t0[0])]);
			let t26: R<1> = R([vbicq_u32(t24[0], t25[0])]);
			let mut t27: R<1> = t25;
			if any(&t26) {
				let t28: R<1>;
				let t29 = bits(&t26);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
					let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
					let mut t34 = [0u32; 8];
					let mut t35 = t29;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64, ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64, ((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
						t34[j] = if t36 { u32::MAX } else { 0 };
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t34);
				} else {
					t28 = i5a57ff17ddeab67d(l, lid0, t26, x11, x12, x7, x8);
				}
				t27 = R([vbslq_u32(t26[0], t28[0], t27[0])]);
			}
			let t37: R<1> = R([vandq_u32(t24[0], t27[0])]);
			{
				x6 = R([vbslq_u32(t37[0], x10[0], x6[0])]);
				x7 = R(core::array::from_fn(|r| vbslq_u32(t37[0], x11[r], x7[r])));
				x8 = R(core::array::from_fn(|r| vbslq_u32(t37[0], x12[r], x8[r])));
			}
		}
		let t38: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t39 = i76542f9f7af866e6(l, lid0, t38, t2.as_ptr() as *const u8, 0u32);
		x10 = R([vbslq_u32(t38[0], t39[0], x10[0])]);
	}
	res = x6;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i278d7c4ee0d6a800(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id22197b571ecb72b(l, lid0, live, x0, x1, x2);
	let t1 = i89cb8ce54b744ad9(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i279add497438af22(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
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
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = i832571e07e236597(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atoms_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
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

/// `ch_sk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28f2cc2fe7408237(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(2u32);
	res = ie66e47c31f67939d(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i293ef0e0d0148e6a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i2db03d963e1b1a89(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = i726eb9c947aab882(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i40203ab05b57a920(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_rho`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29557fe04999b2a7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z1;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				t7[8 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs2(t7);
				let mut t8 = words1(x2);
				t8[j] = x2_j as u32;
				x2 = regs1(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = R([vsubq_u32(x2[0], t1[0])]);
	}
	let t12 = splat(1u32);
	res = R([vaddq_u32(x2[0], t12[0])]);
	return res;
}


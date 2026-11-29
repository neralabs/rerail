//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
pub(super) unsafe fn id9682077d8bb9511(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x7 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i4f33b62979af996e(l, lid0, live, t1, x1);
	let t3 = x0 + splat64(8u64);
	let t4: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t5 = words4(t3);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = x0 + splat64(84u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(84u64 as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t10, 64);
	let t12 = x0 + splat64(88u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(88u64 as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t14, 64);
	let t16 = x0 + splat64(104u64);
	let t17: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
	let t20 = x0 + splat64(108u64);
	let t21: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = x0 + splat64(96u64);
	let t23: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = live & t29;
	{
		live = live & !t30;
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64((t2.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t31, 64);
		let t33 = t32 + splat64(0u64);
		let t34 = lda_u8(t33, live);
		let t35 = x0 + splat64(92u64);
		let t36: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = live & t38;
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				let t43 = clt_r(x3, x4);
				t42 = t42 & t43;
				if !any(&t42) { break; }
				let t44 = x3 + x4;
				x5 = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1))));
				let t45 = x0 + splat64(92u64);
				let t46: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = id9d844eb7b4a947c(l, lid0, t42, t2.as_ptr() as *const u8, 0u32, x5, t47);
				let t49 = x0 + splat64(72u64);
				let t50: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = t42 & t52;
				{
					let t54 = splat(1u32);
					let t55 = x5 + t54;
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = t42 & !t52;
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = x0 + splat64(96u64);
			let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
			let t59 = Z2;
			sta_u32(t57, t39, t59);
			let t60 = x0 + splat64(104u64);
			let t61: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
			sta_u32(t60, t39, x3);
			live = live & !t39;
		}
		if any(&live) {
			let t62 = x0 + splat64(92u64);
			let t63: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(92u64 as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = i44bfea0578488668(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = live & t66;
			{
				live = live & !t67;
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = x0 + splat64(72u64);
				let t73: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i06d6c318889a1118(l, lid0, live, t71, 0u64, t75, t74);
				x7 = i37c083f6b0f441a1(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = x0 + splat64(96u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(96u64 as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = x0 + splat64(100u64);
				let t81: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(100u64 as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, 32u64 as u32);
				let t83: R<2> = lo(t82);
				let t84 = x0 + splat64(104u64);
				let t85: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = x0 + splat64(104u64);
				let t87: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(104u64 as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: R<2> = lo(x7);
				let t90 = t88 + t89;
				let t91 = x0 + splat64(108u64);
				let t92: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(108u64 as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn id9bfec23755621fc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1 as *const u64).read_unaligned() as u32);
	res = ia3e80698c8502d14(l, lid0, live, t0, t1);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn id9d844eb7b4a947c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i10bbd5460fca6469(l, lid0, live, t4, x1, x2);
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn ida1ed1fd870236e8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = if71d5b67cf53d272(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `row_before`.
pub(super) unsafe fn ida835d5b0b8d287c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t2, 4160);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t6, 4160);
		let t8 = t7 + splat64(x4 as u64);
		x5 = lda_u8(t8, t0);
		x6 = i18c3fdac4e196ee9(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = ifc2a40900fa1a2f6(l, lid0, t0, x2, x3, x5);
		let t9 = ne64(x6, x7);
		let t10 = t0 & t9;
		{
			let t11 = lt64s(x6, x7);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t0 & live;
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `atom_is`.
pub(super) unsafe fn ida85493b9fd3e9a8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2b: *const u8, x2i: u32) -> R<2> {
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
		let t16 = i1a4b3ee8b4ce57d1(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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

/// `cache_slots_at`.
pub(super) unsafe fn idaceecb81b4f4f0d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(360u64);
	let t1 = lda_u64(t0, live);
	let t2: R<2> = lo(t1);
	let t3 = splat(32u32);
	res = t2 + t3;
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn idb1e545a137c34cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: R<4>) -> R<4> {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [Z4; 6];
	let mut live = k;
	let mut res = Z4;
	x3 = 0u64;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	x6 = shr64(x4, 32u64 as u32);
	x7 = lo(x6);
	let t0 = splat(18446744072069020081u64 as u32);
	x8 = x7 * t0;
	x9 = x5 ^ x8;
	x10 = R(core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x11 = x9 ^ x10;
	let t1 = splat(18446744071661406827u64 as u32);
	x12 = x11 * t1;
	x13 = R(core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))));
	x14 = x12 ^ x13;
	let t2 = splat(18446744072681074229u64 as u32);
	x15 = x14 * t2;
	x16 = R(core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x17 = x15 ^ x16;
	let t3 = splat(668265263u32);
	x18 = x17 * t3;
	x19 = R(core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	x20 = x18 ^ x19;
	x21 = cat_w(lo(x17), Z2);
	x22 = cat_w(lo(x20), Z2);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `k0_item`.
pub(super) unsafe fn idb5890cf94efa19e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: &mut R<2>) -> R<2> {
	let mut x9 = Z2;
	let [mut x6, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = ia3e80698c8502d14(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = id9bfec23755621fc(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia3e80698c8502d14(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = i42e747b7a081e899(l, lid0, live, x7);
	let t7 = ia4bb37e588b9217d(l, lid0, live, x9);
	let t8 = i3f99d7c884144aec(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = t9 * t8;
	let t11 = t7 + t10;
	let t12 = splat(2u32);
	let t13 = t12 * x3;
	let t14 = Z2;
	let t15 = t13 + t14;
	let t16 = splat(4u32);
	let t17 = t16 * t15;
	let t18 = t11 + t17;
	let t19: R<2> = lo(t18);
	let t20 = x6 + cat_w(t19, Z2);
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t22 = i276c53702ee3d741(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t23 = words2(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t24 = ic5c2c3e00dec9560(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t25 = iota(x4i);
	let t26 = words2(t25);
	stj_u64(live, t24, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t26[j] as usize * 200));
	let t27 = x6 + splat64(384u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(384u64 as u64 as usize));
	let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t30 = cat_w(lo(t29), Z2);
	let t31 = words2(t25);
	stj_u64(live, t30, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t31[j] as usize * 200));
	let t32 = x6 + splat64(388u64);
	let t33: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(388u64 as u64 as usize));
	let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
	let t35 = cat_w(lo(t34), Z2);
	let t36 = words2(t25);
	stj_u64(live, t35, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t36[j] as usize * 200));
	let t37 = x6 + splat64(392u64);
	let t38: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(392u64 as u64 as usize));
	let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
	let t40 = cat_w(lo(t39), Z2);
	let t41 = words2(t25);
	stj_u64(live, t40, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t41[j] as usize * 200));
	let t42 = ia4bb37e588b9217d(l, lid0, live, x9);
	let t43 = i3f99d7c884144aec(l, lid0, live, x6, x9);
	let t44 = t9 * t43;
	let t45 = t42 + t44;
	let t46 = t12 * x3;
	let t47 = splat(1u32);
	let t48 = t46 + t47;
	let t49 = t16 * t48;
	let t50 = t45 + t49;
	let t51: R<2> = lo(t50);
	let t52 = x6 + cat_w(t51, Z2);
	res = lda_u32(t52, live);
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn idbe217dbef8306de(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [Z2; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [Z4; 17];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = x0 + splat64(x5.wrapping_add(144u64));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = x10 + splat64(8u64);
				let t10 = x0 + t9;
				x17 = lda_u32(t10, live);
				let t11 = x10 + splat64(144u64);
				let t12 = x0 + t11;
				x13 = lda_u64(t12, live);
				let t13 = clt_r(x6, x17);
				x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t13[r])));
				let t14 = ne64(x13, splat64(0u64));
				x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
				let t15 = x18 & x19;
				x20 = R(core::array::from_fn(|r| vandq_u32(t15[r], vdupq_n_u32(255))));
				let t16 = cne_r(x20, t4);
				let t17 = t16 & live;
				if any(&t17) {
					let t18 = x10 + splat64(4u64);
					let t19 = x0 + t18;
					x21 = lda_u32(t19, live);
					let t20 = splat(64u32);
					x22 = x21 & t20;
					let t21 = cne_r(x22, t0);
					let mut t22 = Z4;
					let t23 = live & t21;
					let t24 = live & !t21;
					{
						let t25 = splat64(x8);
						t22 = bsl_w(t23, t25, t22);
					}
					{
						t22 = bsl_w(t24, x10, t22);
					}
					x23 = t22;
					x24 = x23 + x13;
					let t26 = x10 + splat64(152u64);
					let t27 = x0 + t26;
					x25 = lda_u64(t27, live);
					let t28 = x10 + splat64(160u64);
					let t29 = x0 + t28;
					x26 = lda_u32(t29, live);
					let t30 = ne64(x25, splat64(0u64));
					x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r])));
					let t31 = clt_r(x6, x26);
					x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r])));
					let t32 = x27 & x28;
					x29 = R(core::array::from_fn(|r| vandq_u32(t32[r], vdupq_n_u32(255))));
					x30 = x10 + x25;
					let t33 = cne_r(x29, t4);
					let mut t34 = Z4;
					let t35 = live & t33;
					let t36 = live & !t33;
					{
						t34 = bsl_w(t35, x30, t34);
					}
					{
						t34 = bsl_w(t36, x24, t34);
					}
					x31 = t34;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = x6 - x12;
		x36 = x11 + splat64(40u64);
		x37 = ia2cf3bede5999061(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t37 = x0 + splat64(x5.wrapping_add(8u64));
		x39 = lda_u32(t37, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u64);
		let t38 = splat64(x41);
		x42 = ia2cf3bede5999061(l, lid0, live, x0, t38, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `consolidate_sort_items_n`.
pub(super) unsafe fn idbf3fcce705fbf1c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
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
	res = i6d7f5b7bf05b9d0c(l, lid0, live, t0.as_ptr() as *const u8, 0u32, t7.as_ptr() as *const u8, 0u32, x5);
	return res;
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn idbf8738cf8b071c9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ia3e80698c8502d14(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iabc79fb61febd41e(l, lid0, live, t23, t25, t30);
		let t32 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = live & t33;
		if any(&t34) {
			i3e40bf3158f0d977(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
			i312b641da760580a(l, lid0, t34, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
		}
		let t35 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = t37 * t38;
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any(&t41) {
			let t42 = if095d4b4a46fb21a(l, lid0, t41, t10.as_ptr() as *const u8, 0u32, x12);
			i01e13a854b6b4d74(l, lid0, t41, x12, t31.as_ptr() as *const u8, 0u32, t42.as_ptr() as *const u8, 0u32, x9);
		}
	}
}

/// `sk_add`.
pub(super) unsafe fn idbf95779b93dbe2b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u64) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x7] = [Z2; 2];
	let [mut x3, mut x9] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i7073a4a70e5df7c9(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = ifdc090c5cd4618af(l, lid0, live, x3);
	let t0 = x0 + splat64(80u64);
	let t1: R<2> = lo(x4);
	let t2 = t0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(x5);
	let t5 = cgt_r(t4, t3);
	let t6 = t5 & live;
	if any(&t6) {
		let t7 = x0 + splat64(80u64);
		let t8: R<2> = lo(x4);
		let t9 = t7 + cat_w(t8, Z2);
		let t10 = splat((x5 as u8) as u32);
		sta_u8(t9, live, t10);
	}
	let t11 = x0 + splat64(8u64);
	let t12 = lda_u64(t11, live);
	let t13 = eq64(t12, splat64(3u64));
	let t14 = t13 & live;
	if any(&t14) {
		let t15 = x0 + splat64(51536u64);
		let t16 = if539e22d375b85b3(l, lid0, live, x4, x5);
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t16[r])));
		let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t16[r])));
		let t19 = cat_w(t17, t18);
		let t20 = t15 + t19;
		let t21 = lda_u32(t20, live);
		let t22 = splat(x2 as u32);
		let t23 = t21 + t22;
		sta_u32(t20, live, t23);
	}
	let t24 = splat64((x2 as i64) as u64);
	i09af2ee84df78b3d(l, lid0, live, x0, x3, t24);
	let t25 = addrs_w(x0, live);
	let t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27 = t26 + splat64(x2);
	sta_u64(x0, live, t27);
	let t28 = x0 + splat64(8u64);
	let t29: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
	let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
	let t31 = eq64(t30, splat64(2u64));
	let t32 = t31 & live;
	if any(&t32) {
		let t33 = i8079b74d2a6c14ac(l, lid0, live, x0, x1, x2);
		if t33 {
			return;
		}
		iebaad2b65e66b48b(l, lid0, live, x0);
		x6 = 0u32;
		loop {
			let t34 = x0 + splat64(48u64);
			let t35: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(48u64 as u64 as usize));
			let t36 = ldj_u64(|j| (t35[j] as *const u8) as *const u8);
			let t37 = lt64(splat64(x6 as u64), t36);
			let t38 = t37 & live;
			if !any(&t38) { break; }
			let t39 = x0 + splat64(18768u64);
			let t40: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t41 = t39 + splat64((x6 as u64).wrapping_mul(16u64));
			let t42: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t43 = t41 + splat64(0u64.wrapping_mul(8u64));
			let t44: [usize; 8] = core::array::from_fn(|j| t42[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
			let t46 = ne64(t45, splat64((-1i64) as u64));
			let t47 = x0 + splat64(18768u64);
			let t48: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t49 = t47 + splat64((x6 as u64).wrapping_mul(16u64));
			let t50: [usize; 8] = core::array::from_fn(|j| t48[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t51 = t49 + splat64(1u64.wrapping_mul(8u64));
			let t52: [usize; 8] = core::array::from_fn(|j| t50[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
			let t54 = lt64s(splat64(0i64 as u64), t53);
			let t55 = t46 & t54;
			let t56 = t55 & live;
			if any(&t56) {
				let t57 = x0 + splat64(18768u64);
				let t58: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t59 = t57 + splat64((x6 as u64).wrapping_mul(16u64));
				let t60: [usize; 8] = core::array::from_fn(|j| t58[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t61 = t59 + splat64(0u64.wrapping_mul(8u64));
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t63 = ldj_u64(|j| (t62[j] as *const u8) as *const u8);
				let t64 = x0 + splat64(18768u64);
				let t65: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t66 = t64 + splat64((x6 as u64).wrapping_mul(16u64));
				let t67: [usize; 8] = core::array::from_fn(|j| t65[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t68 = t66 + splat64(1u64.wrapping_mul(8u64));
				let t69: [usize; 8] = core::array::from_fn(|j| t67[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
				ic309f8fa924bf7e3(l, lid0, live, x0, t63, t70);
			}
			let t71 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t72 = splat64(x2);
		ic309f8fa924bf7e3(l, lid0, live, x0, x1, t72);
		i55c2d1c8e6dd5500(l, lid0, live, x0);
	} else {
		let t73 = x0 + splat64(8u64);
		let t74: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
		let t75 = ldj_u64(|j| (t74[j] as *const u8) as *const u8);
		let t76 = eq64(t75, splat64(1u64));
		let t77 = t76 & live;
		if any(&t77) {
			let t78 = i65de056d35d1b65a(l, lid0, live, x0, x1, x2);
			if t78 {
				return;
			}
			let t79 = ica40f2af5d38ade3(l, lid0, live, x1);
			let t80 = x0 + splat64(32u64);
			let t81: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(32u64 as u64 as usize));
			let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
			let t83 = lt64(t82, splat64(1024u64));
			x7 = t79 & t83;
			let t84 = x7 & live;
			if any(&t84) {
				i588d315592b8772c(l, lid0, live, x0);
			} else {
				iebaad2b65e66b48b(l, lid0, live, x0);
			}
			x8 = 0u32;
			't85: loop {
				if !(x8 < 4096u32) { break; }
				't86: {
					let t87 = x0 + splat64(2384u64);
					let t88: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(2384u64 as u64 as usize));
					let t89 = t87 + splat64((x8 as u64).wrapping_mul(4u64));
					let t90: [usize; 8] = core::array::from_fn(|j| t88[j].wrapping_add((x8 as u64).wrapping_mul(4u64) as u64 as usize));
					let t91 = ldj_u32(|j| (t90[j] as *const u8) as *const u8);
					x9 = cat_w(lo(t91), Z2);
					let t92 = eq64(x9, splat64(0u64));
					let t93 = t92 & live;
					if any(&t93) {
						break 't86;
					}
					let t94 = x7 & live;
					if any(&t94) {
						let t95 = x0 + splat64(24u64);
						let t96: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t97 = ldj_u64(|j| (t96[j] as *const u8) as *const u8);
						let t98 = t97 + splat64((x8 as i64) as u64);
						i255d4ad9ce79d6e5(l, lid0, live, x0, t98, x9);
					} else {
						let t99 = x0 + splat64(24u64);
						let t100: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t101 = ldj_u64(|j| (t100[j] as *const u8) as *const u8);
						let t102 = t101 + splat64((x8 as i64) as u64);
						ic309f8fa924bf7e3(l, lid0, live, x0, t102, x9);
					}
				}
				let t103 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t104 = x7 & live;
			if any(&t104) {
				let t105 = i8079b74d2a6c14ac(l, lid0, live, x0, x1, x2);
			} else {
				let t106 = splat64(x2);
				ic309f8fa924bf7e3(l, lid0, live, x0, x1, t106);
				i55c2d1c8e6dd5500(l, lid0, live, x0);
			}
		} else {
			let t107 = x0 + splat64(8u64);
			let t108: [usize; 8] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
			let t109 = ldj_u64(|j| (t108[j] as *const u8) as *const u8);
			let t110 = eq64(t109, splat64(0u64));
			let t111 = t110 & live;
			if any(&t111) {
				let t112 = i6e10d30a7cca2746(l, lid0, live, x0, x1, x2 as i64);
				let t113 = !t112;
				let t114 = t113 & live;
				if any(&t114) {
					ic6a70b2ea5d95cec(l, lid0, live, x0, x1, x2);
				}
			}
		}
	}
}

/// `clif_f16_start`.
pub(super) unsafe fn idc23aef69e5e1122(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1e49b4bcc768fa57(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn idc6431decb3ebffd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z2);
	res = ia2cf3bede5999061(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `src_get`.
pub(super) unsafe fn ide5574e1d2661e82(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t8 = i7a3a43562ca1a88c(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = Z4;
		let t10 = live & x4;
		let t11 = live & !x4;
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t14, 40);
			let t16 = i9d21ad827c5e558c(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = i0caef8937fbe1bc5(l, lid0, t11, t8.as_ptr() as *const u8, 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = live & !live;
	}
	res
}

/// `sk_label_remove`.
pub(super) unsafe fn idea3bad5f7343790(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, mut x2: R<4>) {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = t1 & live;
	if any(&t2) {
		return;
	}
	x3 = i1faac4a8ce5bb07b(l, lid0, live, x0, x1);
	let t3 = x0 + splat64(18768u64);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = t7 + splat64(1u64.wrapping_mul(8u64));
	x4 = lda_u64(t8, live);
	let t9 = lt64(x2, x4);
	let mut t10 = Z4;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = x0 + splat64(18768u64);
	let t14: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t15: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t16 = cat_w(t14, t15);
	let t17 = t13 + t16;
	let t18 = t17 + splat64(0u64.wrapping_mul(8u64));
	let t19 = lda_u64(t18, live);
	let t20 = ne64(t19, x1);
	let t21 = eq64(x2, splat64(0u64));
	let t22 = t20 | t21;
	let t23 = t22 & live;
	if any(&t23) {
		return;
	}
	let t24 = x0 + splat64(64u64);
	let t25 = lda_u64(t24, live);
	let t26 = splat64(2u64) * x4;
	let t27 = t26 * x2;
	let t28 = x2 * x2;
	let t29 = t27 - t28;
	let t30 = t25 - t29;
	sta_u64(t24, live, t30);
	let t31 = x0 + splat64(18768u64);
	let t32: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r])));
	let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r])));
	let t34 = cat_w(t32, t33);
	let t35 = t31 + t34;
	let t36 = t35 + splat64(1u64.wrapping_mul(8u64));
	let t37 = lda_u64(t36, live);
	let t38 = t37 - x2;
	sta_u64(t36, live, t38);
	let t39 = eq64(x4, x2);
	let t40 = t39 & live;
	if any(&t40) {
		let t41 = x0 + splat64(72u64);
		let t42 = lda_u64(t41, live);
		let t43 = t42;
		let t44 = t42 + splat64(1u64);
		sta_u64(t41, live, t44);
	}
}

/// `doc_of`.
pub(super) unsafe fn idec3918503443a98(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 8] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = i85bc70d2d1fc67db(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = i85bc70d2d1fc67db(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = i4c8fadfa41542ed9(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn idf03d44ef30a2abf(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ia6aabbb579ac1698(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn idfa5fe08ab7cbfeb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iaf4f384d9e8f5e36(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn idfe89e68de9b5423(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x14: u64 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let [mut x4, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z4; 26];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + x4;
	x7 = lda_u32(t1, live);
	x8 = cat_w(lo(x5), Z2);
	x9 = cat_w(lo(x6), Z2);
	let t2: R<2> = lo(x8);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<2> = lo(t4);
	x10 = shrv64(x9, t5);
	x11 = x10 + splat64(1u64);
	let t6 = i0cfeab65699c236e(l, lid0, live, x11);
	x12 = cat_w(lo(t6), Z2);
	x13 = splat64(63u64) - x12;
	x14 = 1u64;
	let t7: R<2> = lo(x13);
	let t8 = t7 & t3;
	let t9: R<2> = lo(t8);
	x15 = shlv64(splat64(x14), t9);
	x16 = x15 + splat64(18446744073709551615u64);
	let t10: R<2> = lo(x8);
	let t11 = t10 & t3;
	let t12: R<2> = lo(t11);
	x17 = shlv64(x16, t12);
	x18 = x9 - x17;
	x19 = x8 + x13;
	x20 = x19 + splat64(18446744073709551614u64);
	let t13: R<2> = lo(x20);
	let t14 = t13 & t3;
	let t15: R<2> = lo(t14);
	x21 = shrv64(x18, t15);
	x22 = shl64(x13, 2u64 as u32);
	x23 = x22 + x21;
	let t16: R<2> = lo(x20);
	let t17 = t16 & t3;
	let t18: R<2> = lo(t17);
	x24 = shlv64(splat64(x14), t18);
	x25 = x24 + splat64(18446744073709551615u64);
	x26 = x18 & x25;
	x27 = shl64(x23, 3u64 as u32);
	x28 = x4 + x27;
	let t19 = x28 + splat64(8u64);
	let t20 = x0 + t19;
	x29 = lda_u64(t20, live);
	x30 = x4 + x29;
	x31 = cat_w(lo(x7), Z2);
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `phase_segments`.
pub(super) unsafe fn ie004701db6246789(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	let t7 = splat(12u32);
	x3 = i7b686d80dd133358(l, lid0, live, t2, t7, t4, t6);
	let t8 = Z2;
	let t9 = cgt_r(x2, t8);
	let t10 = live & t9;
	let mut t11: R<2> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14 = splat(1u32);
		let t15 = x2 - t14;
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = x3 + t17;
		let t19: R<2> = lo(t18);
		let t20 = t13 + cat_w(t19, Z2);
		let t21 = lda_u32(t20, t10);
		let t22 = ix_on(t10, t0);
		let t23 = ld_u64(x1b as *const u8, t22, 64);
		let t24 = t16 * x2;
		let t25 = x3 + t24;
		let t26: R<2> = lo(t25);
		let t27 = t23 + cat_w(t26, Z2);
		let t28 = lda_u32(t27, t10);
		let t29 = i4106dc9d961d69ff(l, lid0, t10, x0b, x0i, t21, t28);
		let t30 = splat(0i32 as u32);
		let t31 = ceq_r(t29, t30);
		t11 = bsl_r(t10, t31, t11);
	}
	let t32 = live & t11;
	if any(&t32) {
		let t33 = ix_on(t32, t0);
		let t34 = ld_u64(x1b as *const u8, t33, 64);
		let t35 = ix_on(t32, t0);
		let t36 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t35, 64);
		let t37 = splat(4u32);
		let t38 = t37 * x2;
		let t39 = t36 + t38;
		let t40: R<2> = lo(t39);
		let t41 = t34 + cat_w(t40, Z2);
		let t42 = splat(0i32 as u32);
		sta_u32(t41, t32, t42);
		live = live & !t32;
	}
	if any(&live) {
		let t43 = splat(0i32 as u32);
		x4 = t43;
		x5 = x2;
		let mut t44 = live;
		loop {
			let t45 = iota(x0i);
			let t46 = ix_on(t44, t45);
			let t47 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t46, 40);
			let t48 = clt_r(x5, t47);
			let t49 = t44 & t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51 = ceq_r(x5, x2);
				let t52 = t49 & !t51;
				let mut t53: R<2> = t51;
				if any(&t52) {
					let t54 = ix_on(t52, t0);
					let t55 = ld_u64(x1b as *const u8, t54, 64);
					let t56 = splat(4u32);
					let t57 = t56 * x5;
					let t58 = x3 + t57;
					let t59: R<2> = lo(t58);
					let t60 = t55 + cat_w(t59, Z2);
					let t61 = lda_u32(t60, t52);
					let t62 = ix_on(t52, t0);
					let t63 = ld_u64(x1b as *const u8, t62, 64);
					let t64 = t56 * x2;
					let t65 = x3 + t64;
					let t66: R<2> = lo(t65);
					let t67 = t63 + cat_w(t66, Z2);
					let t68 = lda_u32(t67, t52);
					let t69 = i4106dc9d961d69ff(l, lid0, t52, x0b, x0i, t61, t68);
					let t70 = ceq_r(t69, t43);
					t53 = bsl_r(t52, t70, t53);
				}
				t50 = bsl_r(t49, t53, t50);
			}
			t44 = t44 & t50;
			if !any(&t44) { break; }
			let t71 = ix_on(t44, t0);
			let t72 = ld_u64(x1b as *const u8, t71, 64);
			let t73 = splat(4u32);
			let t74 = t73 * x5;
			let t75 = x3 + t74;
			let t76: R<2> = lo(t75);
			let t77 = t72 + cat_w(t76, Z2);
			let t78 = lda_u32(t77, t44);
			let t79 = i629a90672565ec23(l, lid0, t44, x0b, x0i, t78);
			let t80 = x4 + t79;
			x4 = bsl_r(t44, t80, x4);
			let t81 = t44 & live;
			let t82 = splat(1u32);
			let t83 = x5 + t82;
			let t84 = x5;
			x5 = t83;
		}
		let t85 = splat((-1i32) as u32);
		let t86: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t85[r]))));
		let t87 = splat(1i32 as u32);
		let t88: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r]))));
		let t89 = t86 | t88;
		let t90 = live & t89;
		if any(&t90) {
			i146bee5e3689b34e(l, lid0, t90, x1b, x1i, 1u32);
		}
		let t91 = splat((-1i32) as u32);
		let t92: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t91[r]))));
		let mut t93 = Z2;
		let t94 = live & t92;
		let t95 = live & !t92;
		{
			let t96 = splat((-1i32) as u32);
			t93 = bsl_r(t94, t96, t93);
		}
		{
			let t97: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r]))));
			let mut t98 = Z2;
			let t99 = t95 & t97;
			let t100 = t95 & !t97;
			{
				t98 = bsl_r(t99, t87, t98);
			}
			{
				t98 = bsl_r(t100, x4, t98);
			}
			t93 = bsl_r(t95, t98, t93);
		}
		let t101 = ix_on(live, t0);
		let t102 = ld_u64(x1b as *const u8, t101, 64);
		let t103 = ix_on(live, t0);
		let t104 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t103, 64);
		let t105 = splat(4u32);
		let t106 = t105 * x2;
		let t107 = t104 + t106;
		let t108: R<2> = lo(t107);
		let t109 = t102 + cat_w(t108, Z2);
		sta_u32(t109, live, t93);
	}
}

/// `work_of`.
pub(super) unsafe fn ie013b1464237841f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [Z2; 14];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = splat(552u32);
	let t1 = ibcacd1d7ecc3da61(l, lid0, live, t0);
	let t2: R<2> = lo(t1);
	x2_0 = x0 + cat_w(t2, Z2);
	let t3 = addrs_w(x2_0, live);
	x2_8 = x1;
	let t4 = splat(64u32);
	let t5 = x1 + t4;
	let t6 = splat(1u32);
	let t7 = t5 - t6;
	x2_12 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat(4u32);
	let t9 = t8 * x1;
	let t10 = x3 + t9;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = t8 * x1;
	let t12 = x3 + t11;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = t8 * x1;
	let t14 = x3 + t13;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = x2_12 + t6;
	let t16 = t8 * t15;
	let t17 = x3 + t16;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = x2_12 + t6;
	let t19 = t8 * t18;
	let t20 = x3 + t19;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = t8 * x1;
	let t22 = x3 + t21;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = t8 * x1;
	let t24 = x3 + t23;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = t8 * x1;
	let t26 = x3 + t25;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = x1 + t6;
	let t28 = t8 * t27;
	let t29 = x3 + t28;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = t8 * x1;
	let t31 = x3 + t30;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t31);
	x2_56 = x3;
	let mut t32 = [[0u8; 64]; 8];
	let t33 = words4(x2_0);
	let t34 = words2(x2_8);
	let t35 = words2(x2_12);
	let t36 = words2(x2_16);
	let t37 = words2(x2_20);
	let t38 = words2(x2_24);
	let t39 = words2(x2_28);
	let t40 = words2(x2_32);
	let t41 = words2(x2_36);
	let t42 = words2(x2_40);
	let t43 = words2(x2_44);
	let t44 = words2(x2_48);
	let t45 = words2(x2_52);
	let t46 = words2(x2_56);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t46[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `side_b`.
pub(super) unsafe fn ie0aca342e0e9e438(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ie0c6a0de968867c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = if02d94e405c39a60(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = idfa5fe08ab7cbfeb(l, lid0, live, x0, &mut (*x1), x2);
	res = t0 + t1;
	return res;
}

/// `intern_hash_items_n`.
#[inline]
pub(super) unsafe fn ie12f471b23ce339e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	res = ib4d4ea5f521330a7(l, lid0, live, t2);
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn ie1fd2eecdfea9726(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ib0540f915d7f7f09(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `refused`.
pub(super) unsafe fn ie237a1a96c1a4737(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = lda_u32(t3, live);
	let t5 = Z2;
	res = cne_r(t4, t5);
	return res;
}

/// `merge_ranges_items_inner`.
pub(super) unsafe fn ie2a6332ffefdc69e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = if5c83d832ef742cb(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_term`.
pub(super) unsafe fn ie3885433fd892d83(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x6 = [[0u8; 24]; 8];
	let mut x7 = [[0u8; 24]; 8];
	let mut x8 = [[0u8; 24]; 8];
	let mut x9 = [[0u8; 16]; 8];
	let mut x4 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i3cf1675c2f2643a6(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		loop {
			let t9 = words2(t8);
			for j in 0..8 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t10, 200);
			let t12 = iota(0u32);
			let t13 = words2(t12);
			stj_u64(t8, t11, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t13[j] as usize * 24));
			let t14 = cat_w(lo(x2), Z2);
			let t15 = words2(t12);
			stj_u64(t8, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 24));
			let t16 = i0507a62c8f65f5b6(l, lid0, t8, x0b, x0i, x2);
			let t17 = words2(t12);
			stj_u64(t8, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 24));
			let t18: R<2> = R(core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(24))));
			let t19: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(24))));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = splat64((x6.as_mut_ptr() as *const u8) as usize as u64) + t20;
			let t22 = cat_w(lo(t21), hi(t21));
			i3838b31b60c40d3d(l, lid0, t8, x1b, x1i, 3u32, t22);
			if !(0i32 != 0) { break; }
		}
	}
	let t23 = live & !t7;
	if any(&t23) {
		let t24 = splat(46u32);
		let t25 = ceq_r(x4, t24);
		let t26 = t23 & t25;
		if any(&t26) {
			let t27 = i0ac4c53e50909020(l, lid0, t26, x0b, x0i, x2);
			let t28 = Z2;
			let t29 = ceq_r(t27, t28);
			let t30 = t26 & t29;
			if any(&t30) {
				let mut t31 = t30;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t31, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					res = bsl_r(t31, t28, res);
					live = live & !t31;
					t31 = t31 & live;
					if any(&t31) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t31 = t31 & t32;
					}
					if !any(&t31) { break; }
				}
			}
			let t33 = t26 & live;
			if any(&t33) {
				loop {
					let t34 = words2(t33);
					for j in 0..8 { if t34[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t35 = ix_on(t33, t0);
					let t36 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t35, 200);
					let t37 = iota(0u32);
					let t38 = words2(t37);
					stj_u64(t33, t36, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t38[j] as usize * 24));
					let t39 = cat_w(lo(x2), Z2);
					let t40 = words2(t37);
					stj_u64(t33, t39, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t40[j] as usize * 24));
					let t41 = i0ac4c53e50909020(l, lid0, t33, x0b, x0i, x2);
					let t42 = cat_w(lo(t41), Z2);
					let t43 = words2(t37);
					stj_u64(t33, t42, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t43[j] as usize * 24));
					let t44: R<2> = R(core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(24))));
					let t45: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(24))));
					let t46 = cat_w(lo(t44), lo(t45));
					let t47 = splat64((x7.as_mut_ptr() as *const u8) as usize as u64) + t46;
					let t48 = cat_w(lo(t47), hi(t47));
					i3838b31b60c40d3d(l, lid0, t33, x1b, x1i, 4u32, t48);
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t49 = t23 & !t25;
		if any(&t49) {
			let t50 = splat(44u32);
			let t51 = ceq_r(x4, t50);
			let t52 = t49 & t51;
			if any(&t52) {
				let t53 = i48c031a92e1f9709(l, lid0, t52, x0b, x0i, x2, &mut x5);
				let t54 = !t53;
				let t55 = t52 & t54;
				if any(&t55) {
					let mut t56 = t55;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t56, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t57 = splat(1u32);
						res = bsl_r(t56, t57, res);
						live = live & !t56;
						t56 = t56 & live;
						if any(&t56) {
							let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t56 = t56 & t58;
						}
						if !any(&t56) { break; }
					}
				}
				let t59 = t52 & live;
				if any(&t59) {
					loop {
						let t60 = words2(t59);
						for j in 0..8 { if t60[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t61 = ix_on(t59, t0);
						let t62 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t61, 200);
						let t63 = iota(0u32);
						let t64 = words2(t63);
						stj_u64(t59, t62, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t64[j] as usize * 24));
						let t65 = cat_w(lo(x2), Z2);
						let t66 = words2(t63);
						stj_u64(t59, t65, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t66[j] as usize * 24));
						let t67 = words2(t63);
						stj_u64(t59, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t67[j] as usize * 24));
						let t68: R<2> = R(core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(24))));
						let t69: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(24))));
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t70;
						let t72 = cat_w(lo(t71), hi(t71));
						i3838b31b60c40d3d(l, lid0, t59, x1b, x1i, 5u32, t72);
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t73 = t49 & !t51;
			if any(&t73) {
				let t74 = splat(43u32);
				let t75 = ceq_r(x4, t74);
				let t76 = t73 & t75;
				if any(&t76) {
					loop {
						let t77 = words2(t76);
						for j in 0..8 { if t77[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t78 = ix_on(t76, t0);
						let t79 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t78, 200);
						let t80 = iota(0u32);
						let t81 = words2(t80);
						stj_u64(t76, t79, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 16));
						let t82 = cat_w(lo(x2), Z2);
						let t83 = words2(t80);
						stj_u64(t76, t82, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t83[j] as usize * 16));
						let t84: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t80[r])));
						let t85: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t80[r])));
						let t86 = cat_w(t84, t85);
						let t87 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t86;
						let t88 = cat_w(lo(t87), hi(t87));
						i3838b31b60c40d3d(l, lid0, t76, x1b, x1i, 6u32, t88);
						if !(0i32 != 0) { break; }
					}
				}
				let t89 = t73 & !t75;
				if any(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t90, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t91 = splat(2u32);
						res = bsl_r(t90, t91, res);
						live = live & !t90;
						t90 = t90 & live;
						if any(&t90) {
							let t92 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t90 = t90 & t92;
						}
						if !any(&t90) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t93 = splat(4294967295u32);
		res = bsl_r(live, t93, res);
		live = live & !live;
	}
	res
}

/// `rr_text`.
pub(super) unsafe fn ie3d34ad9004e7a4a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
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
	x2_8 = idc23aef69e5e1122(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = id314c0e54fa6ac4c(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rr_text`.
pub(super) unsafe fn ie3eb962c523d67e0(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> [[u8; 24]; 8] {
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
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i8fdee2341814ff6e(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = i8770a32d51f0f9df(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 8];
	let t6 = words4(x2_0);
	let t7 = words2(x2_8);
	let t8 = words2(x2_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `k0_pass_stmts_items_n`.
pub(super) unsafe fn ie4fb86333cd7a6d1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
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
	x10 = Z2;
	x11 = 0u32;
	loop {
		let t7 = splat(x11);
		let t8 = clt_r(t7, x9);
		let t9 = t8 & live;
		if !any(&t9) { break; }
		let t10 = x6 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64);
		let t11: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		x10 = x10 + t12;
		let t13 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t14 = splat(4u32);
	let t15 = t14 * x9;
	let t16 = splat(400u32);
	let t17 = t16 + t15;
	let t18: R<2> = lo(t17);
	let t19 = x6 + cat_w(t18, Z2);
	sta_u32(t19, live, x10);
	res = x9;
	return res;
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn ie54d930e748092a1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = ie237a1a96c1a4737(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `semi_key`.
pub(super) unsafe fn ie56b6818bac1131f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: &mut R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 1i32 != 0;
	let t1 = id35598b4dabde025(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = id35598b4dabde025(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `consolidate_ranges_inner`.
pub(super) unsafe fn ie6b4711bc34a4fc8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ia3e80698c8502d14(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iabc79fb61febd41e(l, lid0, live, t23, t25, t30);
		let t32 = i44320737b8ba6a8a(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t33 = t32 + t1;
		let t34 = clt_r(x9, t33);
		let t35 = live & t34;
		if any(&t35) {
			let t36 = i44320737b8ba6a8a(l, lid0, t35, t10.as_ptr() as *const u8, 0u32);
			let t37 = ic98630a5463dc2aa(l, lid0, t35, x12, t36);
			i25d0fbc36e59ad03(l, lid0, t35, x12, t31.as_ptr() as *const u8, 0u32, t37.as_ptr() as *const u8, 0u32, x9);
		}
		let t38 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t39 = ix_on(live, t14);
		let t40 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t39, 184);
		let t41 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t42 = t40 * t41;
		let t43 = clt_r(x9, t42);
		let t44 = live & t43;
		if any(&t44) {
			let t45 = if095d4b4a46fb21a(l, lid0, t44, t10.as_ptr() as *const u8, 0u32, x12);
			let t46 = ix_on(t44, t14);
			let t47 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t46, 64);
			let t48 = ix_on(t44, t14);
			let t49 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t48, 40);
			let t50 = ix_on(t44, t14);
			let t51 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t50, 40);
			let t52 = splat(32u32);
			let t53 = i7b686d80dd133358(l, lid0, t44, t47, t52, t49, t51);
			i4f0a289306c4fa31(l, lid0, t44, x12, t31.as_ptr() as *const u8, 0u32, t45.as_ptr() as *const u8, 0u32, t53, x9);
		}
	}
}

/// `sk_few_remove`.
pub(super) unsafe fn ie6c97e72967b7c24(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(16u64);
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let mut t4 = Z2;
		let t5 = x0 + splat64(1360u64);
		let t6 = t5 + splat64((x3 as u64).wrapping_mul(16u64));
		let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
		let t8 = lda_u64(t7, t0);
		let t9 = ne64(t8, x1);
		let t10 = t9 & t0;
		if any(&t10) {
			t4 = t4 | t0;
		}
		let t11: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r])));
		if any(&t11) {
			let t12 = x0 + splat64(1360u64);
			let t13 = t12 + splat64((x3 as u64).wrapping_mul(16u64));
			let t14 = t13 + splat64(1u64.wrapping_mul(8u64));
			let t15 = lda_u64(t14, t0);
			let t16 = ge64s(splat64(0i64 as u64), t15);
			let t17 = t16 & t0;
			if any(&t17) {
				let t18 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t0, t18, res);
				live = live & !t0;
			}
			let t19: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t4[r])));
			if any(&t19) {
				let t20 = x0 + splat64(1360u64);
				let t21 = t20 + splat64((x3 as u64).wrapping_mul(16u64));
				let t22 = t21 + splat64(1u64.wrapping_mul(8u64));
				let t23 = lda_u64(t22, t0);
				let t24 = t23 - x2;
				let t25 = lt64s(splat64(0i64 as u64), t24);
				let mut t26 = Z4;
				let t27 = t0 & t25;
				let t28 = t0 & !t25;
				{
					let t29 = x0 + splat64(1360u64);
					let t30 = t29 + splat64((x3 as u64).wrapping_mul(16u64));
					let t31 = t30 + splat64(1u64.wrapping_mul(8u64));
					let t32 = lda_u64(t31, t27);
					let t33 = t32 - x2;
					t26 = bsl_w(t27, t33, t26);
				}
				{
					let t34 = splat64(0i64 as u64);
					t26 = bsl_w(t28, t34, t26);
				}
				let t35 = x0 + splat64(1360u64);
				let t36 = t35 + splat64((x3 as u64).wrapping_mul(16u64));
				let t37 = t36 + splat64(1u64.wrapping_mul(8u64));
				sta_u64(t37, t0, t26);
				let t38 = x0 + splat64(1360u64);
				let t39 = t38 + splat64((x3 as u64).wrapping_mul(16u64));
				let t40 = t39 + splat64(1u64.wrapping_mul(8u64));
				let t41 = lda_u64(t40, t0);
				res = bsl_w(t0, t41, res);
				live = live & !t0;
			}
		}
		let t42 = t0 & live;
		let t43 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t44 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t44, res);
		return res;
	}
	res
}

/// `own_live`.
pub(super) unsafe fn ie739b13277d0e272(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = i1636b42110b2ebbe(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = i4f33b62979af996e(l, lid0, t0, x0, x6);
		let t3 = i37dea12652217340(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `own_row`.
pub(super) unsafe fn ie764c9f3de28f882(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z2; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5 = ceq_r(t2, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 64);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, live);
		let t12 = Z2;
		let t13 = ceq_r(t11, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t15, 64);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t17, 64);
				let t19 = clt_r(x3, t18);
				t16 = t16 & t19;
				if !any(&t16) { break; }
				let t20 = i2a2a89aeba44e73b(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21 = t16 & t20;
				{
					res = bsl_r(t21, x3, res);
					live = live & !t21;
				}
				let t22 = t16 & live;
				let t23 = splat(1u32);
				let t24 = x3 + t23;
				let t25 = x3;
				x3 = t24;
				t16 = t16 & live;
			}
			let t26 = t14 & live;
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = bsl_r(t26, t27, res);
				live = live & !t26;
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 64);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 64);
			let t32 = splat(112u32);
			let t33 = i1c43e472eaa43ec5(l, lid0, live, t31, t32, 8u32);
			let t34: R<2> = lo(t33);
			x4 = t29 + cat_w(t34, Z2);
			let t35 = addrs_w(x4, live);
			let t36 = x4 + splat64(0u64);
			let t37: [usize; 8] = core::array::from_fn(|j| t35[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
			let t38 = x4 + splat64(4u64);
			let t39: [usize; 8] = core::array::from_fn(|j| t35[j].wrapping_add(4u64 as u64 as usize));
			let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
			let t41 = cne_r(t40, t12);
			let t42 = live & t41;
			if any(&t42) {
				let t43 = x4 + splat64(8u64);
				let t44: [usize; 8] = core::array::from_fn(|j| t35[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t44[j] as *const u8) as *const u8);
				x7 = i3d1ce76389f87e89(l, lid0, t42, x0b, x0i, x2, x6);
				let t45 = ix_on(t42, t0);
				x8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t45, 64);
				let t46 = ix_on(t42, t0);
				x9 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t46, 64);
				let mut t47 = t42;
				loop {
					let t48 = clt_r(x8, x9);
					t47 = t47 & t48;
					if !any(&t47) { break; }
					let t49 = x8 + x9;
					x10 = R(core::array::from_fn(|r| vshlq_u32(t49[r], vdupq_n_s32(-1))));
					let t50 = id9d844eb7b4a947c(l, lid0, t47, x1b, x1i, x10, x6);
					let t51 = lt64s(t50, x7);
					let t52 = t47 & t51;
					{
						let t53 = splat(1u32);
						let t54 = x10 + t53;
						x8 = bsl_r(t52, t54, x8);
					}
					let t55 = t47 & !t51;
					{
						x9 = bsl_r(t55, x10, x9);
					}
				}
				let mut t56 = t42;
				loop {
					let t57 = ix_on(t56, t0);
					let t58 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t57, 64);
					let t59 = clt_r(x8, t58);
					let t60 = t56 & t59;
					let mut t61: R<2> = t59;
					if any(&t60) {
						let t62 = id9d844eb7b4a947c(l, lid0, t60, x1b, x1i, x8, x6);
						let t63 = eq64(t62, x7);
						t61 = bsl_r(t60, t63, t61);
					}
					t56 = t56 & t61;
					if !any(&t56) { break; }
					let t64 = i2a2a89aeba44e73b(l, lid0, t56, x0b, x0i, x1b, x1i, x8, x2);
					let t65 = t56 & t64;
					{
						res = bsl_r(t65, x8, res);
						live = live & !t65;
					}
					let t66 = t56 & live;
					let t67 = splat(1u32);
					let t68 = x8 + t67;
					let t69 = x8;
					x8 = t68;
					t56 = t56 & live;
				}
				let t70 = t42 & live;
				if any(&t70) {
					let t71 = splat(4294967295u32);
					res = bsl_r(t70, t71, res);
					live = live & !t70;
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t72 = live;
				loop {
					let t73 = splat(x12);
					let t74 = clt_r(t73, x5);
					t72 = t72 & t74;
					if !any(&t72) { break; }
					let t75 = ix_on(t72, t0);
					let t76 = ld_u64(x1b as *const u8, t75, 64);
					let t77 = x4 + splat64(8u64);
					let t78: [usize; 8] = core::array::from_fn(|j| t35[j].wrapping_add(8u64 as u64 as usize));
					let t79 = t77 + splat64(2u32.wrapping_mul(x12) as u64);
					let t80: [usize; 8] = core::array::from_fn(|j| t78[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t81 = ldj_u16(|j| (t80[j] as *const u8) as *const u8);
					let t82 = i3d1ce76389f87e89(l, lid0, t72, x0b, x0i, x2, t81);
					let t83 = i06d6c318889a1118(l, lid0, t72, t76, 0u64, x11, t82);
					x11 = bsl_w(t72, t83, x11);
					let t84 = t72 & live;
					let t85 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t86 = ix_on(live, t0);
				let t87 = ld_u64(x1b as *const u8, t86, 64);
				x13 = i37c083f6b0f441a1(l, lid0, live, t87, 0u64, t12, x11);
				x14 = 0u32;
				let mut t88 = live;
				loop {
					let t89: R<2> = lo(x13);
					let t90 = splat(x14);
					let t91 = clt_r(t90, t89);
					t88 = t88 & t91;
					if !any(&t88) { break; }
					let t92 = ix_on(t88, t0);
					let t93 = ld_u64(x1b as *const u8, t92, 64);
					let t94 = shr64(x13, 32u64 as u32);
					let t95: R<2> = lo(t94);
					let t96 = splat(x14);
					let t97 = t95 + t96;
					x15 = i404005bbc0bf0ff4(l, lid0, t88, t93, 0u64, t12, t97);
					let t98 = i2a2a89aeba44e73b(l, lid0, t88, x0b, x0i, x1b, x1i, x15, x2);
					let t99 = t88 & t98;
					{
						res = bsl_r(t99, x15, res);
						live = live & !t99;
					}
					let t100 = t88 & live;
					let t101 = x14;
					x14 = x14.wrapping_add(1u32);
					t88 = t88 & live;
				}
				if any(&live) {
					let t102 = splat(4294967295u32);
					res = bsl_r(live, t102, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `kill_place`.
pub(super) unsafe fn ie790b9add3f96f2a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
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
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37 = i242d02716d9b09dc(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = t29 & t37;
				{
					let t39 = splat(1u32);
					let t40 = x15 + t39;
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = t29 & !t37;
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = x13 - x12;
			let t43 = x10 + t42;
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = t17 & live;
		let t45 = x12 + x4;
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `clif_f16_parent`.
pub(super) unsafe fn ie7df8d3feecc8bf2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i3dac1e2607d806a3(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2> = lo(x3);
		let t4 = i3dac1e2607d806a3(l, lid0, t0, x0, x1, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `rows_init`.
pub(super) unsafe fn ie8dbfec99de2da5c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut [R<2>; 16], x4: R<2>, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = (*x3)[t3] & t4;
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z2;
		let t9 = t7 + t8;
		let t10: R<2> = lo(t9);
		let t11 = x0 + cat_w(t10, Z2);
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*x3)[t12], t13);
		let mut t15 = Z2;
		let t16 = live & t14;
		let t17 = live & !t14;
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = x2 + t20;
		let t22 = splat(4u32);
		let t23 = t21 + t22;
		let t24: R<2> = lo(t23);
		let t25 = x0 + cat_w(t24, Z2);
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = x1 + t27;
	let t29: R<2> = lo(t28);
	let t30 = x0 + cat_w(t29, Z2);
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = x1 + t32;
	let t34: R<2> = lo(t33);
	let t35 = x0 + cat_w(t34, Z2);
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = x1 + t36;
	i50b1cfffbbf9ec63(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `consolidate_xpasses_more`.
pub(super) unsafe fn ie8e0a1c6127c5a04(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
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
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i64061235876550ca(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = iec7ee5e1367fbc14(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = i57cae44a7d4446b8(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i85c279888c4e1613(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = t21 * t22;
	let t24 = splat(32u32);
	x10 = iec7ee5e1367fbc14(l, lid0, live, t18, t24, t23);
	res = x9 | x10;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ie9711a7bc2548ad6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	icb5db07f631dced2(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i10bbd5460fca6469(l, lid0, live, t4, x1, x2);
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ie9863a6d6cb49d5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64);
	res = lda_u32(t0, live);
	return res;
}

/// `span_len`.
pub(super) unsafe fn ie9d32d32f2cbad6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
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

/// `src_written`.
pub(super) unsafe fn iea21b6f9ce57c579(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x2 = 0u32;
	loop {
		let t0 = iota(x0i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
		let t3 = t2 + splat64(24u64);
		let t4 = lda_u32(t3, live);
		let t5 = splat(x2);
		let t6 = clt_r(t5, t4);
		let t7 = t6 & live;
		if !any(&t7) { break; }
		let t8 = live & x1;
		let mut t9: R<2> = x1;
		if any(&t8) {
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 40);
			let t12 = ie9863a6d6cb49d5e(l, lid0, t8, t11, x2);
			let t13 = splat(8u32);
			let t14 = ceq_r(t12, t13);
			t9 = bsl_r(t8, t14, t9);
		}
		x1 = t9;
		let t15 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t16 = iota(x0i);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 40);
	let t19 = t18 + splat64(12u64);
	let t20 = lda_u32(t19, live);
	let t21 = Z2;
	let t22 = ceq_r(t20, t21);
	let t23 = x1 & t22;
	let t24 = ix_on(live, t16);
	let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 40);
	let t26 = t25 + splat64(8u64);
	let t27 = lda_u32(t26, live);
	let t28 = ceq_r(t27, t21);
	let t29 = t23 & t28;
	let t30 = live & t29;
	let mut t31: R<2> = t29;
	if any(&t30) {
		let t32 = i44320737b8ba6a8a(l, lid0, t30, x0b, x0i);
		let t33 = splat(16u32);
		let t34 = cle_r(t32, t33);
		t31 = bsl_r(t30, t34, t31);
	}
	res = t31;
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
pub(super) unsafe fn iea504be7be73463c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn iea78971b3326b1b8(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat(1u32);
	let t2 = t0 + t1;
	let t3 = splat(24u32);
	res = t3 * t2;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn ieb155301f9059575(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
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
}

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn ieb2fbe90f840c672(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26 = [[0u8; 24]; 8];
	let mut x27 = [[0u8; 24]; 8];
	let mut x28 = [[0u8; 24]; 8];
	let mut x34 = [[0u8; 64]; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x35: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x29, mut x30, mut x33, mut x31_0, mut x31_4] = [Z2; 9];
	let [mut x16, mut x17, mut x18, mut x22, mut x23, mut x32] = [Z4; 6];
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
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x18, splat(u32::MAX));
	x19 = x15_0 as u32;
	x20 = t0;
	x21 = ibac6f3f262721009(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t25 = splat64(0u64);
	x23 = t25;
	x24 = 0u32;
	loop {
		let t26 = splat(x24);
		let t27 = clt_r(t26, x21);
		if !any(&t27) { break; }
		x25 = x9.wrapping_add(x24);
		let t28 = iota(x25);
		let t29 = clt_r(t28, x21);
		let mut t30: R<2> = t29;
		if any(&t29) {
			let t31 = i3a9a1e2bf6fa96be(l, lid0, t29, x16, t28);
			let t32 = splat(0i32 as u32);
			let t33: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t32[r]))));
			t30 = bsl_r(t29, t33, t30);
		}
		x29 = t30;
		x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x29) {
			let t34 = id5d871cc9919e1a7(l, lid0, x29, arg0, x19, x16, t28, x15_12, x26.as_mut_ptr() as *const u8, 0u32);
			x30 = bsl_r(x29, t34, x30);
			let t35 = id5d871cc9919e1a7(l, lid0, x29, arg0, x19, x16, t28, x15_16, x27.as_mut_ptr() as *const u8, 0u32);
			let t36 = t35 & x30;
			x30 = bsl_r(x29, t36, x30);
			let t37 = id5d871cc9919e1a7(l, lid0, x29, arg0, x19, x16, t28, x15_20, x28.as_mut_ptr() as *const u8, 0u32);
			let t38 = t37 & x30;
			x30 = bsl_r(x29, t38, x30);
		}
		let mut t39 = Z2;
		let t40 = !x30;
		{
			let t41 = splat(1u32);
			t39 = bsl_r(x30, t41, t39);
		}
		{
			t39 = bsl_r(t40, t0, t39);
		}
		let t42 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t39, x9, x10, arg8);
		let t43 = iota(0u32);
		x31_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t43, 8);
		x31_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t43, 8);
		let t44 = !x30;
		let t45 = x29 & t44;
		let mut t46 = Z4;
		let t47 = !t45;
		{
			let t48 = cat_w(lo(t28), Z2);
			t46 = bsl_w(t45, t48, t46);
		}
		{
			let t49 = splat64(9223372036854775807u64);
			t46 = bsl_w(t47, t49, t46);
		}
		x32 = i0dea0a9cf780e39b(l, lid0, 1u32, t46, x9, x10, arg8);
		let t50 = lt64(x32, x22);
		let mut t51 = Z4;
		let t52 = !t50;
		{
			t51 = bsl_w(t50, x32, t51);
		}
		{
			t51 = bsl_w(t52, x22, t51);
		}
		x22 = t51;
		let mut t53 = Z4;
		let t54 = !x30;
		if any(&x30) {
			let t55 = ix_on(x30, t43);
			let t56 = ld_u64((x28.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t55, 24);
			let t57 = splat(8u32);
			let (mut t58xl, mut t58xh, mut t58yl, mut t58yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
			vst1q_u32(t58xl.as_mut_ptr().add(0), t56[0]); vst1q_u32(t58xh.as_mut_ptr().add(0), t56[2]); vst1q_u32(t58yl.as_mut_ptr().add(0), t57[0]); vst1q_u32(t58yh.as_mut_ptr().add(0), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(4), t56[1]); vst1q_u32(t58xh.as_mut_ptr().add(4), t56[3]); vst1q_u32(t58yl.as_mut_ptr().add(4), t57[1]); vst1q_u32(t58yh.as_mut_ptr().add(4), Z);
			for j in 0..8 { let q = (((t58xh[j] as u64) << 32 | t58xl[j] as u64) as u64).checked_div(((t58yh[j] as u64) << 32 | t58yl[j] as u64) as u64).unwrap_or(0) as u64; t58xl[j] = q as u32; t58xh[j] = (q >> 32) as u32; }
			let t59: R<2> = R([vld1q_u32(t58xl.as_ptr().add(0)), vld1q_u32(t58xl.as_ptr().add(4))]);
			let t60: R<2> = R([vld1q_u32(t58xh.as_ptr().add(0)), vld1q_u32(t58xh.as_ptr().add(4))]);
			let t61 = cat_w(t59, t60);
			t53 = bsl_w(x30, t61, t53);
		}
		{
			t53 = bsl_w(t54, t25, t53);
		}
		let t62 = i0dea0a9cf780e39b(l, lid0, 0u32, t53, x9, x10, arg8);
		x23 = x23 + t62;
		if any(&x30) {
			x33 = x20 + x31_0;
			let t63 = words2(x30);
			for j in 0..8 { if t63[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t64 = splat(x15_8);
			let t65 = i1c5ec8f209decd30(l, lid0, x30, x16, t28, t64);
			let t66 = words2(t43);
			stj_u64(x30, t65, |j| ((x34.as_mut_ptr() as *const u8) as *mut u8).add(t66[j] as usize * 64));
			let t67 = ix_on(x30, t43);
			let t68 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t67, 24);
			let t69 = cat_w(lo(t68), Z2);
			let t70 = words2(t43);
			stj_u64(x30, t69, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t70[j] as usize * 64));
			let t71 = ix_on(x30, t43);
			let t72 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t71, 24);
			let t73 = cat_w(lo(t72), Z2);
			let t74 = words2(t43);
			stj_u64(x30, t73, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t74[j] as usize * 64));
			let t75 = ix_on(x30, t43);
			let t76 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t75, 24);
			let t77 = cat_w(lo(t76), Z2);
			let t78 = words2(t43);
			stj_u64(x30, t77, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t78[j] as usize * 64));
			let t79 = ix_on(x30, t43);
			let t80 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t79, 24);
			let t81 = words2(t43);
			stj_u64(x30, t80, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t81[j] as usize * 64));
			let t82 = ix_on(x30, t43);
			let t83 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t82, 24);
			let t84 = words2(t43);
			stj_u64(x30, t83, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t84[j] as usize * 64));
			let t85 = ix_on(x30, t43);
			let t86 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t85, 24);
			let t87 = words2(t43);
			stj_u64(x30, t86, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t87[j] as usize * 64));
			let t88 = ix_on(x30, t43);
			let t89 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t88, 24);
			let t90 = words2(t43);
			stj_u64(x30, t89, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t90[j] as usize * 64));
			x35 = 0u32;
			loop {
				if !(x35 < 8u32) { break; }
				let t91 = ix_on(x30, t43);
				let t92 = ld_u64((x34.as_mut_ptr() as *const u8).wrapping_add((x35 as u64).wrapping_mul(8u64) as usize) as *const u8, t91, 64);
				let t93 = splat(8u32);
				let t94 = t93 * x33;
				let t95 = splat(x35);
				let t96 = t94 + t95;
				let t97 = t93 * t96;
				let t98 = splat(352u32);
				let t99 = t98 + t97;
				let t100: R<2> = lo(t99);
				let t101 = x17 + cat_w(t100, Z2);
				sta_u64(t101, x30, t92);
				let t102 = x35;
				x35 = x35.wrapping_add(1u32);
			}
			let t103 = splat(3u32);
			let t104 = t103 * x33;
			let t105 = ix_on(x30, t43);
			let t106 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t105, 24);
			let t107: R<2> = lo(t106);
			let t108 = shl64(cat_w(t107, Z2), 32u64 as u32);
			let t109 = ix_on(x30, t43);
			let t110 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t109, 24);
			let t111 = t108 | t110;
			i616b75bd3178b45a(l, lid0, x30, x18, t104, t111);
			let t112 = t103 * x33;
			let t113 = splat(1u32);
			let t114 = t112 + t113;
			let t115 = ix_on(x30, t43);
			let t116 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t115, 24);
			let t117: R<2> = lo(t116);
			let t118 = shl64(cat_w(t117, Z2), 32u64 as u32);
			let t119 = ix_on(x30, t43);
			let t120 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t119, 24);
			let t121 = t118 | t120;
			i616b75bd3178b45a(l, lid0, x30, x18, t114, t121);
			let t122 = t103 * x33;
			let t123 = splat(2u32);
			let t124 = t122 + t123;
			let t125 = ix_on(x30, t43);
			let t126 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t125, 24);
			let t127: R<2> = lo(t126);
			let t128 = shl64(cat_w(t127, Z2), 32u64 as u32);
			let t129 = t128 | splat64(320u64);
			i616b75bd3178b45a(l, lid0, x30, x18, t124, t129);
		}
		x20 = x20 + x31_4;
		x24 = x24.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		return;
	} else {
		let t130 = iota(x9);
		let t131 = cne_r(t130, t0);
		let t132 = live & t131;
		{
			live = live & !t132;
		}
		if any(&live) {
			let t133 = ne64(x22, splat64(9223372036854775807u64));
			let t134 = x17 + splat64(336u64);
			let t135: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
			let t136 = ldj_u64(|j| (t135[j] as *const u8) as *const u8);
			let t137 = eq64(t136, splat64((9223372036854775808u64 as i64) as u64));
			let t138 = t133 & t137;
			let t139 = live & t138;
			{
				let t140: R<2> = lo(x22);
				let t141 = splat(x15_8);
				let t142 = i1c5ec8f209decd30(l, lid0, t139, x16, t140, t141);
				let t143 = x17 + splat64(336u64);
				let t144: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
				sta_u64(t143, t139, t142);
			}
			i3500d2cc56df605c(l, lid0, live, x17, x20);
			let t145 = x17 + splat64(344u64);
			let t146: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t145, live, x23);
			let t147 = splat(3u32);
			let t148 = t147 * x20;
			let t149 = i72d0159f770232ab(l, lid0, live, x18, t148);
		}
	}
}

/// `shape_ix_key`.
pub(super) unsafe fn ieb7c7d5648b11926(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7 = t1 & live;
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `sk_ranks_begin`.
pub(super) unsafe fn iebaad2b65e66b48b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		let t0 = x0 + splat64(51536u64);
		let t1 = t0 + splat64((x1 as u64).wrapping_mul(4u64));
		let t2 = Z2;
		sta_u32(t1, live, t2);
		let t3 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `rr_text`.
pub(super) unsafe fn iebcc70526bc6c21e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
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
	x2_8 = i5cbfd4dd5ab2cbab(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i86b8ac80dceb2f6e(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `delta_sort_again`.
pub(super) unsafe fn iec7ee5e1367fbc14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	x3 = lda_u32(t1, live);
	let t2 = cge_r(x3, x2);
	let t3 = t2 & live;
	if any(&t3) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t4 = splat(16u32);
	let t5 = t4 * x3;
	let t6: R<2> = lo(x1);
	let t7 = x0 + cat_w(t6, Z2);
	sta_u32(t7, live, t5);
	let t8 = splat(4u32);
	let t9 = x1 + t8;
	let t10: R<2> = lo(t9);
	let t11 = x0 + cat_w(t10, Z2);
	let t12 = lda_u32(t11, live);
	let t13 = splat(1u32);
	let t14 = t12 ^ t13;
	sta_u32(t11, live, t14);
	let t15 = t4 * x3;
	res = clt_r(t15, x2);
	return res;
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn ied1a1717c6a5b3c8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}


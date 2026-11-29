//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_kind`.
#[inline]
pub(super) unsafe fn id0fda6ac88ec5cb5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0d21aa6378918d48(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn id16265330270b2d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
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
	x2_8 = id421588afdbe737e(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = ief8c10e3a5df0f8b(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn id24ad362ddeee67f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = ie75edc22f2c4ec81(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `consolidate_open_items_n`.
#[inline]
pub(super) unsafe fn id299990b2b7877f5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ord_place_pass`.
pub(super) unsafe fn id2babfc815a59ccf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic33f2daa860d4a89(l, lid0, live, x1, x2, x4, x5);
	x9 = ie1e68006c5577d2c(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t1 = x8 + t0;
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x3 as *const u8, t2, 1);
	let t4 = ix_on(live, x2);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = i6ba8263e414c41e7(l, lid0, live, x0b, x0i, x3, x8, x6, t5, x7);
	let t7 = splat(4u32);
	let t8 = t7 * t6;
	let t9 = x9 + t8;
	let t10 = words2(t9);
	stj_u32(live, t3, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
}

/// `ukl_sg_shuffle`.
pub(super) unsafe fn id32fa7f0a36c2bff(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(7u32);
	let t1 = x1 & t0;
	let t2 = bits(&live);
	let t3 = words2(x0);
	let t4 = words2(t1);
	let mut t5 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some(t4[j] as usize & 7) { Some(s) if (t2 >> s) & 1 != 0 => t3[s], Some(_) if !false => 0, _ => 0 }; t5[j] = v; }
	res = regs2(t5);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn id421588afdbe737e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia179677e1ebaf64a(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `r64`.
#[inline]
pub(super) unsafe fn id485d043f084d5f2(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(63u32) & (!63u32);
	return res;
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn id4c3d2ecaeb09115(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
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
		let t11 = i9bfa8d0cce30756f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = ic7a7950f2e7b8bd6(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		x14 = i87c56e5e4d20cdae(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, t23);
		let t24 = splat(x14);
		let t25 = clt_r(t0, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27 = id589ca3b593926d4(l, lid0, t26, t13.as_ptr());
			let t28: R<2>;
			let t29 = bits(&t26);
			if t29.count_ones() <= 2 {
				let mut t30 = [0u32; 8];
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i09079509f58307b1(l, lid0, splat(u32::MAX), t13.as_ptr());
					t30[j] = t32;
				}
				t28 = regs2(t30);
			} else {
				let t33 = i09079509f58307b1(l, lid0, t26, t13.as_ptr());
				t28 = splat(t33);
			}
			let t34 = bits(&t26);
			if t34.count_ones() <= 2 {
				let t35 = words2(t28);
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i61293251d7a0c423(l, lid0, t27.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t35[j], x9.wrapping_add(j as u32));
				}
			} else {
				i147b1cfd5e92e517(l, lid0, t26, t27.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t28, x9);
			}
		}
		let t37 = live & !t25;
		if any(&t37) {
			let t38 = i226ea8f45de36e2d(l, lid0, t37, t11.as_ptr(), x12);
			let t39 = ibceab667c14e2703(l, lid0, t37, t22.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32);
			let t40 = ix_on(t37, t16);
			let t41 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t40, 40);
			let t42 = ix_on(t37, t16);
			let t43 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t42, 40);
			let t44 = ix_on(t37, t16);
			let t45 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t44, 40);
			let t46 = i7f1f214cc5ebc00d(l, lid0, t37, t11.as_ptr());
			let t47 = ix_on(t37, t16);
			let t48 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t47, 184);
			let t49: R<2>;
			let t50 = bits(&t37);
			if t50.count_ones() <= 2 {
				let mut t51 = [0u32; 8];
				let mut t52 = t50;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t13.as_ptr());
					t51[j] = t53;
				}
				t49 = regs2(t51);
			} else {
				let t54 = i5530df9743aa1ba0(l, lid0, t37, t13.as_ptr());
				t49 = splat(t54);
			}
			let t55 = t48 * t49;
			let t56 = bits(&t37);
			if t56.count_ones() <= 2 {
				let t57 = words4(t41);
				let t58 = words2(t43);
				let t59 = words2(t45);
				let t60 = words2(t55);
				let mut t61 = t56;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					i0c8ec131a868d86a(l, lid0, t62, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], t59[j], t60[j], x9.wrapping_sub(x14).wrapping_add(j as u32));
				}
			} else {
				i5ef142f42601890e(l, lid0, t37, t39.as_ptr() as *const u8, 0u32, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, t41, t43, t45, t55, x9.wrapping_sub(x14));
			}
		}
	}
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn id4dc394187a5c3ac(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<2> = R(core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z)));
	let t1 = vmaxvq_u32(vmaxq_u32(t0[0], t0[1]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn id4ed996bcf8583a1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t1 & t5;
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x2 + t8;
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words2(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words2(x4);
					t16[j] = x4_j as u32;
					x4 = regs2(t16);
				}
				break;
			}
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21 = cne_r(t19, t20);
			let t22 = t17 & t21;
			t10 = t10 & t22;
			if !any(&t10) { break; }
			let t23 = t10 & live;
			let t24 = x4;
			x4 = x4 - t23;
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = Z2;
		let t27 = t7 & t25;
		let t28 = t7 & !t25;
		{
			let t29 = x4 + t8;
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = live & !t6;
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31: R<2>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = words2(x2);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = regs2(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = ia06205cb649db67e(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = bsl_r(t30, t31, x5);
		x4 = bsl_r(t30, t31, x4);
		let t38 = splat(4294967295u32);
		let t39 = ceq_r(x4, t38);
		let t40 = t30 & t39;
		{
			res = bsl_r(t40, t38, res);
			live = live & !t40;
		}
	}
	if any(&live) {
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x3);
			let t44 = words2(x4);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = regs2(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i3e28a35b8784092f(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t49 = splat(4294967295u32);
		let t50 = ceq_r(x6, t49);
		let t51 = live & t50;
		{
			res = bsl_r(t51, t49, res);
			live = live & !t51;
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53 = cge_r(x6, t52);
			let t54 = splat(56320u32);
			let t55 = clt_r(x6, t54);
			let t56 = t53 & t55;
			let t57 = splat(1u32);
			let t58 = x5 + t57;
			let t59 = clt_r(t58, t0);
			let t60 = t56 & t59;
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64 = ceq_r(t62, t63);
			let t65 = t60 & t64;
			let t66 = x5 + t57;
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70 = ceq_r(t68, t69);
			let t71 = t65 & t70;
			let t72 = live & t71;
			if any(&t72) {
				let t73 = splat(2u32);
				let t74 = x5 + t73;
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words2(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = regs2(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = ia06205cb649db67e(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82 = ceq_r(x7, t49);
				let mut t83 = Z2;
				let t84 = t72 & t82;
				let t85 = t72 & !t82;
				{
					t83 = bsl_r(t84, t49, t83);
				}
				if any(&t85) {
					let t86 = x5 + t73;
					let t87: R<2>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = words2(t86);
						let t90 = words2(x7);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i3e28a35b8784092f(l, lid0, t85, t94, t86, x7);
					}
					t83 = bsl_r(t85, t87, t83);
				}
				x8 = t83;
				let t95 = cge_r(x8, t54);
				let t96 = splat(57344u32);
				let t97 = clt_r(x8, t96);
				let t98 = t95 & t97;
				let t99 = t72 & t98;
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t99, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t100 = x6 - t52;
					let t101: R<2> = R(core::array::from_fn(|r| vshlq_u32(t100[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t102 = splat(65536u32);
					let t103 = t102 + t101;
					let t104 = x8 - t54;
					let t105 = t103 + t104;
					res = bsl_r(t99, t105, res);
					live = live & !t99;
				}
			}
			if any(&live) {
				let t106: R<2>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = words2(x6);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = regs2(t109);
				} else {
					t106 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t112 = Z2;
				let t113 = live & t106;
				let t114 = live & !t106;
				{
					t112 = bsl_r(t113, x6, t112);
				}
				{
					t112 = bsl_r(t114, t49, t112);
				}
				res = bsl_r(live, t112, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `atom_hash`.
pub(super) unsafe fn id5848830e09731fe(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i06ea902436709e22(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo(t15);
			let t20: R<2> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words4(x1);
					let t30 = words4(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = regs4(t31);
				} else {
					t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t35 = t10 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = x6 - t35;
		}
	}
	let t38: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t39 = cne_r(t38, t3);
	let t40 = live & t39;
	{
		let t41: R<4>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = words4(x1);
			let t44 = words4(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = regs4(t45);
		} else {
			t41 = i0a4e63736ece0b4f(l, lid0, t40, x1, x2);
		}
		x1 = bsl_w(t40, t41, x1);
	}
	let t49 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t49);
	return res;
}

/// `kctx`.
pub(super) unsafe fn id589ca3b593926d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = a0;
	x1_8 = a1;
	x1_12 = a2;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn id5a932b1465afc85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn id5bdcfecad002ffa(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	let t0 = ib40b25588eacba54(l, lid0, x0, x1);
	res = t0 as i64;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn id5db5c6602de181a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 != 0u64;
	if t0 {
		t0 = (x2 as *const u32).read_unaligned() == 4294967295u32;
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(320usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `consolidate_ranges_inner`.
pub(super) unsafe fn id5fe558f218c7846(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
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
		let t11 = i9bfa8d0cce30756f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = ic7a7950f2e7b8bd6(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i20fd5c7dce12d036(l, lid0, live, t11.as_ptr());
		let t24 = splat(t23.wrapping_add(8u32));
		let t25 = clt_r(t0, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27: R<2>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t11.as_ptr());
					t29[j] = t31;
				}
				t27 = regs2(t29);
			} else {
				let t32 = i20fd5c7dce12d036(l, lid0, t26, t11.as_ptr());
				t27 = splat(t32);
			}
			let t33 = ifa6d6f3a507d01a4(l, lid0, t26, x12, t27);
			let t34 = bits(&t26);
			if t34.count_ones() <= 2 {
				let mut t35 = t34;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t37: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
					i135d85f188c0fbce(l, lid0, x12, t36, t37, x9.wrapping_add(j as u32));
				}
			} else {
				ibd7c8792564298a6(l, lid0, t26, x12, t22.as_ptr() as *const u8, 0u32, t33.as_ptr() as *const u8, 0u32, x9);
			}
		}
		let t38 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t39 = ix_on(live, t16);
		let t40 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t39, 184);
		let t41 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t42 = splat(t41);
		let t43 = t40 * t42;
		let t44 = clt_r(t0, t43);
		let t45 = live & t44;
		if any(&t45) {
			let t46 = i226ea8f45de36e2d(l, lid0, t45, t11.as_ptr(), x12);
			let t47 = ix_on(t45, t16);
			let t48 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t47, 40);
			let t49 = ix_on(t45, t16);
			let t50 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t49, 40);
			let t51: R<2>;
			let t52 = bits(&t45);
			if t52.count_ones() <= 2 {
				let t53 = words2(t48);
				let t54 = words2(t50);
				let mut t55 = [0u32; 8];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = ice860f928a9372d0(l, lid0, splat(u32::MAX), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = regs2(t55);
			} else {
				let t58 = splat(32u32);
				t51 = ic33f2daa860d4a89(l, lid0, t45, (t13.as_ptr() as *const *const u8).read_unaligned(), t58, t48, t50);
			}
			let t59 = bits(&t45);
			if t59.count_ones() <= 2 {
				let t60 = words2(t51);
				let mut t61 = t59;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t63: *const u8 = ((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i98fea18c9e2fadc5(l, lid0, x12, t62, t63, t60[j], x9.wrapping_add(j as u32));
				}
			} else {
				i171e4f3dc609f26b(l, lid0, t45, x12, t22.as_ptr() as *const u8, 0u32, t46.as_ptr() as *const u8, 0u32, t51, x9);
			}
		}
	}
}

/// `by_pos`.
pub(super) unsafe fn id6f083b0c7552939(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 128);
	let t3 = t2 + x1;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
	let t6 = iota(x2);
	let t7 = t5 + t6;
	res = id086ce154af1df8a(l, lid0, live, x0b, x0i, t3, t7);
	return res;
}

/// `ord_a0`.
pub(super) unsafe fn id76e30b9d388995e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t1, 128);
	let t3 = i8704a1b264fb0c73(l, lid0, live, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32))));
	let t5 = Z2;
	let t6 = ceq_r(t4, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `rr_sym_text`.
pub(super) unsafe fn id872255d7cbe1861(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64(x0b as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = i353a211a8494d5a8(l, lid0, live, t7, x1);
	let t9 = t2 + t8;
	res = lda_u32(t9, live);
	return res;
}

/// `ix_ordered`.
#[inline]
pub(super) unsafe fn id89867702cc00b69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i3e218a46fd516bc2(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn id973073ac2c852b3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = if6b6dc002e9bc4d7(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = if6b6dc002e9bc4d7(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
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

/// `state_get`.
#[inline]
pub(super) unsafe fn id98a4e286225a25e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ieb0ea6dc7ec25aab(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i31095331b5f94de9(l, lid0, live, t1, t0);
	res = ic8df2838450cd9c1(l, lid0, live, t2.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `sk_ranks_made`.
pub(super) unsafe fn id9b348ae9f6c19a0(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = splat(u32::MAX);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = i5d28c4e465bf9bf8(l, lid0, x0, x1);
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(t0);
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn idaa212e91c5ad156(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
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
		let t11 = i9bfa8d0cce30756f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = ic7a7950f2e7b8bd6(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		x14 = i87c56e5e4d20cdae(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, t23);
		let t24 = splat(x14);
		let t25 = clt_r(t0, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27 = id589ca3b593926d4(l, lid0, t26, t13.as_ptr());
			let t28: R<2>;
			let t29 = bits(&t26);
			if t29.count_ones() <= 2 {
				let mut t30 = [0u32; 8];
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i09079509f58307b1(l, lid0, splat(u32::MAX), t13.as_ptr());
					t30[j] = t32;
				}
				t28 = regs2(t30);
			} else {
				let t33 = i09079509f58307b1(l, lid0, t26, t13.as_ptr());
				t28 = splat(t33);
			}
			let t34 = bits(&t26);
			if t34.count_ones() <= 2 {
				let t35 = words2(t28);
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i61293251d7a0c423(l, lid0, t27.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t35[j], x9.wrapping_add(j as u32));
				}
			} else {
				i147b1cfd5e92e517(l, lid0, t26, t27.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t28, x9);
			}
		}
		let t37 = live & !t25;
		if any(&t37) {
			let t38 = i226ea8f45de36e2d(l, lid0, t37, t11.as_ptr(), x12);
			let t39 = ibceab667c14e2703(l, lid0, t37, t22.as_ptr() as *const u8, 0u32, t38.as_ptr() as *const u8, 0u32);
			let t40 = ix_on(t37, t16);
			let t41 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t40, 40);
			let t42 = ix_on(t37, t16);
			let t43 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t42, 40);
			let t44 = ix_on(t37, t16);
			let t45 = ld_u32((t22.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t44, 40);
			let t46 = i7f1f214cc5ebc00d(l, lid0, t37, t11.as_ptr());
			let t47 = ix_on(t37, t16);
			let t48 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t47, 184);
			let t49: R<2>;
			let t50 = bits(&t37);
			if t50.count_ones() <= 2 {
				let mut t51 = [0u32; 8];
				let mut t52 = t50;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t13.as_ptr());
					t51[j] = t53;
				}
				t49 = regs2(t51);
			} else {
				let t54 = i5530df9743aa1ba0(l, lid0, t37, t13.as_ptr());
				t49 = splat(t54);
			}
			let t55 = t48 * t49;
			let t56 = bits(&t37);
			if t56.count_ones() <= 2 {
				let t57 = words4(t41);
				let t58 = words2(t43);
				let t59 = words2(t45);
				let t60 = words2(t55);
				let mut t61 = t56;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					i0c8ec131a868d86a(l, lid0, t62, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], t59[j], t60[j], x9.wrapping_sub(x14).wrapping_add(j as u32));
				}
			} else {
				i5ef142f42601890e(l, lid0, t37, t39.as_ptr() as *const u8, 0u32, (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, t41, t43, t45, t55, x9.wrapping_sub(x14));
			}
		}
	}
}

/// `cache_commit_commit_items_inner`.
pub(super) unsafe fn idaa8a61c4c72a99d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i66b001245f125e5d(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i66b001245f125e5d(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `src_rank`.
pub(super) unsafe fn idb54b429c2ab54a3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = splat(x1);
	let t5 = clt_r(t3, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = x3 + t2;
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(x1);
		t6 = bsl_r(t8, t10, t6);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12 = clt_r(x6, x4);
		t11 = t11 & t12;
		if !any(&t11) { break; }
		let t13 = cne_r(x6, t0);
		let t14 = t11 & t13;
		let mut t15: R<2> = t13;
		if any(&t14) {
			let t16 = ib5904fa9d63cb363(l, lid0, t14, x0, x6, t0);
			t15 = bsl_r(t14, t16, t15);
		}
		let mut t17 = Z2;
		let t18 = t11 & t15;
		let t19 = t11 & !t15;
		{
			let t20 = splat(1u32);
			t17 = bsl_r(t18, t20, t17);
		}
		{
			let t21 = Z2;
			t17 = bsl_r(t19, t21, t17);
		}
		let t22 = x5 + t17;
		x5 = bsl_r(t11, t22, x5);
		let t23 = t11 & live;
		let t24 = splat(1u32);
		let t25 = x6 + t24;
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn idba3517b20a6818b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words2(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7 = clt_r(x0, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t10 = splat(192u32);
			let t11 = t10 | t9;
			let t12 = splat(63u32);
			let t13 = x0 & t12;
			let t14 = t0 | t13;
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(t14[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t16 = t11 | t15;
			let t17 = iota(x1i);
			let t18 = words2(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = bsl_r(t8, t19, res);
			live = live & !t8;
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21 = clt_r(x0, t20);
			let t22 = live & t21;
			if any(&t22) {
				let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t24 = splat(224u32);
				let t25 = t24 | t23;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t27 = splat(63u32);
				let t28 = t26 & t27;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t31 = t25 | t30;
				let t32 = x0 & t27;
				let t33 = t0 | t32;
				let t34: R<2> = R(core::array::from_fn(|r| vshlq_u32(t33[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t35 = t31 | t34;
				let t36 = iota(x1i);
				let t37 = words2(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = bsl_r(t22, t38, res);
				live = live & !t22;
			}
			if any(&live) {
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t40 = splat(240u32);
				let t41 = t40 | t39;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t43 = splat(63u32);
				let t44 = t42 & t43;
				let t45 = t0 | t44;
				let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t47 = t41 | t46;
				let t48: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t49 = t48 & t43;
				let t50 = t0 | t49;
				let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(t50[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t52 = t47 | t51;
				let t53 = x0 & t43;
				let t54 = t0 | t53;
				let t55: R<2> = R(core::array::from_fn(|r| vshlq_u32(t54[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t56 = t52 | t55;
				let t57 = iota(x1i);
				let t58 = words2(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = bsl_r(live, t59, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `phase_ixopen`.
pub(super) unsafe fn idbb3fdf5164e3a2d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b as *const u8, t2, 200);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let mut t6 = Z2;
		let t7: R<2>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i3e218a46fd516bc2(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x3);
				t9[j] = t11;
			}
			t7 = regs2(t9);
		} else {
			let t12 = splat(x3);
			t7 = ic37c384237ff6536(l, lid0, t0, x0, x1b, x1i, t12);
		}
		x4 = t7;
		let t13 = ix_on(t0, t1);
		x5 = ld_u32(x1b.wrapping_add(4u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t13, 200);
		let t14 = Z2;
		let t15 = x4 + t14;
		let t16 = words2(t15);
		stj_u32(t0, x5, |j| (x0 as *mut u8).add(t16[j] as usize * 1));
		x6 = 0u32;
		loop {
			let t17 = splat(x6);
			let t18 = clt_r(t17, x5);
			let t19 = t18 & t0;
			if !any(&t19) { break; }
			let t20 = ix_on(t0, t1);
			let t21 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t20, 200);
			let t22: R<2> = R(core::array::from_fn(|r| vandq_u32(t21[r], vdupq_n_u32(65535))));
			let t23 = words2(x4);
			stj_u16(t0, t22, |j| (x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u8).add(t23[j] as usize * 1));
			let t24 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t25 = splat(1u32);
		let t26 = ceq_r(x5, t25);
		let t27 = ix_on(t0, t1);
		let t28 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t27, 200);
		let t29 = splat(32u32);
		let t30 = t28 + t29;
		let t31 = ix_on(t0, t30);
		let t32 = ld_u32(x0 as *const u8, t31, 1);
		let t33 = ceq_r(t32, t25);
		let t34 = t26 & t33;
		let t35 = ix_on(t0, t1);
		let t36 = ld_u32(x1b.wrapping_add(184u64 as usize) as *const u8, t35, 200);
		let t37 = ix_on(t0, t36);
		let t38 = ld_u16(x0.wrapping_add(16u64 as usize) as *const u8, t37, 1);
		let t39 = ix_on(t0, t1);
		let t40 = ld_u32(x1b.wrapping_add(24u64 as usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t39, 200);
		let t41 = ceq_r(t38, t40);
		let t42 = t34 & t41;
		let t43 = t42 & t0;
		if any(&t43) {
			let t44 = splat(4u32);
			let t45 = x4 + t44;
			let t46 = words2(t45);
			stj_u32(t0, t25, |j| (x0 as *mut u8).add(t46[j] as usize * 1));
			t6 = t6 | t0;
		}
		let t47: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
		if any(&t47) {
			let t48 = ix_on(t0, t1);
			let t49 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t48, 200);
			let t50 = t49 + t25;
			let t51 = splat(4u32);
			let t52 = t51 * t50;
			let t53 = splat(8u32);
			x7 = i2678f59479c394d5(l, lid0, t0, arg5, 1u32, t52, t53);
			let t54 = ix_on(t0, t1);
			let t55 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t54, 200);
			let t56 = cgt_r(t55, t25);
			let mut t57 = Z2;
			let t58 = t0 & t56;
			let t59 = t0 & !t56;
			if any(&t58) {
				let t60 = ix_on(t58, t1);
				let t61 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t60, 200);
				t57 = bsl_r(t58, t61, t57);
			}
			{
				t57 = bsl_r(t59, t25, t57);
			}
			let t62 = t53 * t57;
			x8 = i2678f59479c394d5(l, lid0, t0, arg5, 1u32, t62, t53);
			let t63 = splat(4294967295u32);
			let t64 = ceq_r(x7, t63);
			let t65 = ceq_r(x8, t63);
			let t66 = t64 | t65;
			let t67 = t0 & t66;
			{
				live = live & !t67;
			}
			let t68: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r])));
			if any(&t68) {
				let t69 = ix_on(t68, t1);
				let t70 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t69, 200);
				let t71 = t70 - t25;
				let t72 = splat(24u32);
				let t73 = x4 + t72;
				let t74 = cat_w(lo(t71), Z2);
				let t75 = words2(t73);
				stj_u64(t68, t74, |j| (x0 as *mut u8).add(t75[j] as usize * 1));
				let t76 = x4 + t29;
				let t77 = ix_on(t68, t1);
				let t78 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t77, 200);
				let t79 = t78 + t25;
				let t80 = bits(&t68);
				if t80.count_ones() <= 2 {
					let t81 = words2(t76);
					let t82 = words2(x7);
					let t83 = words2(t79);
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t81[j], t82[j], t83[j], 4u32);
					}
				} else {
					i56bee6919b727b41(l, lid0, t68, x0, t76, x7, t79, 4u32);
				}
				let t85 = splat(40u32);
				let t86 = x4 + t85;
				let t87 = ix_on(t68, t1);
				let t88 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t87, 200);
				let t89 = bits(&t68);
				if t89.count_ones() <= 2 {
					let t90 = words2(t86);
					let t91 = words2(x8);
					let t92 = words2(t88);
					let mut t93 = t89;
					while t93 != 0 {
						let j = t93.trailing_zeros() as usize;
						t93 &= t93 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t90[j], t91[j], t92[j], 4u32);
					}
				} else {
					i56bee6919b727b41(l, lid0, t68, x0, t86, x8, t88, 4u32);
				}
				let t94 = splat(48u32);
				let t95 = x4 + t94;
				let t96 = ix_on(t68, t1);
				let t97 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t96, 200);
				let t98 = t51 * t97;
				let t99 = x8 + t98;
				let t100 = ix_on(t68, t1);
				let t101 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t100, 200);
				let t102 = bits(&t68);
				if t102.count_ones() <= 2 {
					let t103 = words2(t95);
					let t104 = words2(t99);
					let t105 = words2(t101);
					let mut t106 = t102;
					while t106 != 0 {
						let j = t106.trailing_zeros() as usize;
						t106 &= t106 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t103[j], t104[j], t105[j], 4u32);
					}
				} else {
					i56bee6919b727b41(l, lid0, t68, x0, t95, t99, t101, 4u32);
				}
			}
		}
		let t107 = t0 & live;
		let t108 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `order_passes_inner`.
pub(super) unsafe fn idc7eccce47452209(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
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
		let t11 = icacfdae0c7844a51(l, lid0, live, arg0, arg1, arg2);
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = iota(0u32);
		let t13 = ix_on(live, t12);
		let t14 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t13, 128);
		let t15 = id76e30b9d388995e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t16 = i6f3daec9ceb0a251(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t17 = ix_on(live, t12);
		let t18 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t17, 128);
		id2babfc815a59ccf(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x11, t14, x11, t15, t16, t18, x9);
	}
}

/// `part_of`.
pub(super) unsafe fn idce96c5f0085008d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	let t0: R<4>;
	if ((x3) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(4u32);
		let t2 = t1 * x2;
		let t3 = splat(a2);
		let t4 = t3 + t2;
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = ia16befa367a57072(l, lid0, live, x0, t6, t7);
	}
	res = t0;
	return res;
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn idd9ce5a0f8a612a9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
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
		let t11 = i9bfa8d0cce30756f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia6023b791ea6df9c(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u32((t15.as_ptr() as *const u8) as *const u8, t17, 184);
		let t19 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = ic7a7950f2e7b8bd6(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t21);
		let t23 = i09079509f58307b1(l, lid0, live, t13.as_ptr());
		let t24 = splat(t23);
		let t25 = clt_r(t0, t24);
		let t26 = live & t25;
		if any(&t26) {
			ieb5b6f1280b5b3e2(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x9);
			i6c226b2d8b400967(l, lid0, t26, t11.as_ptr(), t13.as_ptr(), x9);
		}
		let t27 = i7f1f214cc5ebc00d(l, lid0, live, t11.as_ptr());
		let t28 = ix_on(live, t16);
		let t29 = ld_u32((t27.as_ptr() as *const u8) as *const u8, t28, 184);
		let t30 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t31 = splat(t30);
		let t32 = t29 * t31;
		let t33 = clt_r(t0, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = i226ea8f45de36e2d(l, lid0, t34, t11.as_ptr(), x12);
			let t36 = bits(&t34);
			if t36.count_ones() <= 2 {
				let mut t37 = t36;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t39: *const u8 = ((t35.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i67dc64ff8a09da86(l, lid0, x12, t38, t39, x9.wrapping_add(j as u32));
				}
			} else {
				i0589f2752982113b(l, lid0, t34, x12, t22.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x9);
			}
		}
	}
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn ide5e1d913d2b8874(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut live = splat(u32::MAX);
	x11 = ia633b00d1c38c00e(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i9bfa8d0cce30756f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = ia6023b791ea6df9c(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i1a8c7119dcc409c5(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t20 = iota(0u32);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t23 = splat(t22);
	let t24 = t21 * t23;
	let t25 = ic7a7950f2e7b8bd6(l, lid0, splat(u32::MAX), t18, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), t24);
	let t26 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t27 = ia3bee945b9f52320(l, lid0, splat(u32::MAX), x17, t26);
	i785c9de747eb7d2c(l, lid0, x17, t25.as_ptr() as *const u8, 0u32, t27.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `square_map_inner`.
pub(super) unsafe fn ideacd40812d6731f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u64 = 0;
	let mut x13 = Z4;
	let mut live = splat(u32::MAX);
	x7 = ia633b00d1c38c00e(l, lid0, arg5, x3, gid0 >> 3);
	if ((x7) == (4294967295u32)) {
		return;
	}
	x8 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x7);
	arg1 = arg1.wrapping_add(((x7.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x7.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x9 = gid0.wrapping_sub(x8.wrapping_mul(8u32));
	let t0 = iota(x9);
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
		x10 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = (x10.wrapping_add(328usize) as *const u64).read_unaligned();
		(x11.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x12)));
		(x11.wrapping_add(328usize) as *mut u64).write_unaligned(x12);
		let t11 = (x10.wrapping_add(336usize) as *const u8).add((x9 as usize) * 8);
		let mut t12: R<4>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			let t14 = vld2q_u32((t11 as *const u32).add(8));
			t12 = R([t13.0, t14.0, t13.1, t14.1]);
		} else {
			let t15 = ix_on(live, t0);
			t12 = ld_u64(x10.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x13 = t12;
		let t16 = x13 * x13;
		let t17 = t16 * x13;
		let t18 = (x11.wrapping_add(336usize) as *const u8).add((x9 as usize) * 8);
		if all(&live) {
			vst2q_u32((t18 as *mut u32).add(0), uint32x4x2_t(t17[0], t17[2]));
			vst2q_u32((t18 as *mut u32).add(8), uint32x4x2_t(t17[1], t17[3]));
		} else {
			stj_u64(live, t17, |j| (t18 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `desc_row`.
pub(super) unsafe fn idfa1a83c27d7ed48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `delta_sort_items`.
pub(super) unsafe fn idfd8465b50a0553e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = clt_r(t1, x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x2, t3);
	}
	{
		let t6 = Z2;
		t3 = bsl_r(t5, t6, t3);
	}
	res = t3;
	return res;
}

/// `text_next`.
pub(super) unsafe fn idfd99ab8a85b85a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = live & t1;
	{
		let t3 = Z2;
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t5 = splat(1u32);
		let t6 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[r])));
		let t11 = live & t10;
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = Z2;
				let t20 = t16 & t18;
				let t21 = t16 & !t18;
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = Z2;
					let t26 = t21 & t24;
					let t27 = t21 & !t24;
					{
						let t28 = splat(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
				let t34 = t32 & t33;
				t30 = t30 & t34;
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t36 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t40 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t39;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t41 = t30 & live;
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = live & !t11;
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
			let t44 = live & t43;
			if any(&t44) {
				let t45 = iccbc0c3bac0a0114(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = live & !t44;
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r])));
				let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r])));
				let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r])));
				let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r])));
				let t54: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r])));
				let t55: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r])));
				let t56 = t55;
				't57: {
					let t58: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z))));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = iccbc0c3bac0a0114(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = live & !t58;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1)))));
					if any(&t61) {
						let t62 = iccbc0c3bac0a0114(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = live & !t61;
					}
					let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2)))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = iccbc0c3bac0a0114(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = live & !t63;
					}
					let t66: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3)))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = iccbc0c3bac0a0114(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = live & !t66;
					}
					let t69: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4)))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = iccbc0c3bac0a0114(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = live & !t69;
					}
					let t72: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5)))));
					if any(&t72) {
						let t73 = id4ed996bcf8583a1(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = Z2;
						let t77 = t72 & t75;
						let t78 = t72 & !t75;
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = iccbc0c3bac0a0114(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = live & !t72;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6)))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t82 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t5;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t83 = iccbc0c3bac0a0114(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = live & !t80;
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn ie00bdf17a9f084ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ib08d0af99551e023(l, lid0, live, x0, x1, 0u32, x2);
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

/// `docs_seal`.
#[inline]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `layer_of`.
pub(super) unsafe fn ie0c5becee6064d7d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [Z2; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	x2 = i3d841357b9cedabc(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = x2 + splat64(336u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = x2 + t3;
	let t4 = addrs_w(x3_0, live);
	let t5 = x2 + splat64(344u64);
	let t6: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = x2 + t7;
	let t8 = addrs_w(x3_8, live);
	let t9 = x2 + splat64(352u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = x2 + t11;
	let t12 = addrs_w(x3_16, live);
	x3_32 = ied1a1717c6a5b3c8(l, lid0, live, x3_0);
	x3_36 = i4a899bcd0288cc4e(l, lid0, live, x3_0);
	let t13 = x3_0 + splat64(4u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(4u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = t15 & t16;
	let t18 = Z2;
	let t19 = cne_r(t17, t18);
	let mut t20 = Z2;
	let t21 = live & t19;
	let t22 = live & !t19;
	{
		let t23 = x3_0 + splat64(208u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t4[j].wrapping_add(208u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = x2 + splat64(424u64);
	let t28: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = x2 + splat64(428u64);
	let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(428u64 as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = x2 + splat64(424u64);
	let t32: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(424u64 as u64 as usize));
	let t33 = t31 + splat64(48u64);
	let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i2f5f39f1efc582e8(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 8];
	let t38 = words4(x3_0);
	let t39 = words4(x3_8);
	let t40 = words4(x3_16);
	let t41 = words4(x3_24);
	let t42 = words2(x3_32);
	let t43 = words2(x3_36);
	let t44 = words2(x3_40);
	let t45 = words2(x3_44);
	let t46 = words2(x3_48);
	let t47 = words4(x3_56);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned(((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `span_at`.
#[inline]
pub(super) unsafe fn ie0ed307f4b175115(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `sk_remove`.
pub(super) unsafe fn ie136fc8d648c7ee3(l: &Launch, lid0: u32, x0: *const u8, x1: i64, mut x2: u64) {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u64;
	if ((x2) < ((x0 as *const u64).read_unaligned())) {
		t0 = x2;
	} else {
		t0 = (x0 as *const u64).read_unaligned();
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i33e34eaa1a1483fc(l, lid0, x1);
	x4 = ice03a72b28ec18cf(l, lid0, x3);
	x5 = i9f76e8cbf8a50e6e(l, lid0, x3);
	i697d14353e975b6e(l, lid0, x0, x3, (x2 as i64).wrapping_neg());
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_sub(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		i269308cac66017eb(l, lid0, x0, x1, x2);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			i08c8ad9d8ed35100(l, lid0, x0, x1, x2);
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t1 = icb45023667d25c88(l, lid0, x0, x1, x2 as i64);
				if ((t1) != (0i64)) {
					return;
				}
				x6 = 0u32;
				loop {
					if !(x6 < 256u32) { break; }
					(x0.wrapping_add(80usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(0u8);
					let t2 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				x7 = 0u32;
				't3: loop {
					if !((x7 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
					't4: {
						if (((x0.wrapping_add(1360usize).wrapping_add((((x7) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
							break 't4;
						}
						let t5: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						x8 = i33e34eaa1a1483fc(l, lid0, t5);
						x9 = ice03a72b28ec18cf(l, lid0, x8);
						x10 = i9f76e8cbf8a50e6e(l, lid0, x8);
						if ((x10) > ((((x0.wrapping_add(80usize).wrapping_add(((x9) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
							(x0.wrapping_add(80usize).wrapping_add((x9 as u64) as usize) as *mut u8).write_unaligned(x10 as u8);
						}
					}
					let t6 = x7;
					x7 = x7.wrapping_add(1u32);
				}
			} else {
				x11 = i05a9df7d1e493be2(l, lid0, x4, x5);
				let t7: u32;
				if (((x0.wrapping_add(51536usize).wrapping_add((((x11) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (((x2) as u32))) {
					t7 = (x0.wrapping_add(51536usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_sub(x2 as u32);
				} else {
					t7 = 0u32;
				}
				(x0.wrapping_add(51536usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t7);
				let t8: u32;
				if ((x5) < (32u32)) {
					t8 = x5;
				} else {
					t8 = 32u32;
				}
				x12 = t8;
				let mut t9: bool = (x0.wrapping_add(51536usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
				if t9 {
					t9 = x12 >= ((x0.wrapping_add(80usize).wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32);
				}
				if t9 {
					let t10 = i5d28c4e465bf9bf8(l, lid0, x0, x4);
					(x0.wrapping_add(80usize).wrapping_add((x4 as u64) as usize) as *mut u8).write_unaligned(t10);
				}
			}
		}
	}
}

/// `delta_sort_to`.
pub(super) unsafe fn ie1e68006c5577d2c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2 = ix_on(live, t1);
	let t3 = ld_u32(x0 as *const u8, t2, 1);
	let t4 = Z2;
	let t5 = cne_r(t3, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		t6 = bsl_r(t7, x2, t6);
	}
	{
		t6 = bsl_r(t8, x3, t6);
	}
	res = t6;
	return res;
}

/// `sk_decode_cleared`.
pub(super) unsafe fn ie2964a73f2033dd8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut x4 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x4 = i9dce188163b4339d(l, lid0, x0, x1, x2, x3, 1i32 != 0);
	let t0 = !x4;
	if any(&t0) {
		iea1a89895a6ffe6b(l, lid0, x0);
	}
	res = x4;
	return res;
}

/// `cache_index_room`.
pub(super) unsafe fn ie2d6c786589e560b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i27e58c64bb71e7c3(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ie34c4b48ba7d2636(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i38c0e33d6ec6cb7e(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(x2.wrapping_add(1u32));
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `phase_place`.
pub(super) unsafe fn ie3c425f962c7e440(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z2; 11];
	let mut live = splat(u32::MAX);
	x7 = splat(((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
	x8 = splat(((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(32usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t0 = iota(x4.wrapping_add(x9));
		let t1 = splat(64u32);
		let t2 = clt_r(t0, t1);
		let t3 = iota(x10);
		let t4 = splat(a0);
		let t5 = clt_r(t3, t4);
		let t6 = t2 & t5;
		let mut t7 = Z2;
		let t8 = !t6;
		if any(&t6) {
			let t9: R<2>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t6) {
				let t10 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned()) as usize) * 1);
				t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(4 * r))));
			} else {
				let mut t11 = Z2;
				if ((x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t6) {
					let t12 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned()) as usize) * 1);
					let t13 = (4u32 as usize) * 1;
					t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
				} else {
					let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t15 = ix_on(t6, t14);
					t11 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t15, 1);
				}
				t9 = t11;
			}
			t7 = bsl_r(t6, t9, t7);
		}
		{
			let t16 = splat(0i32 as u32);
			t7 = bsl_r(t8, t16, t7);
		}
		x11 = t7;
		let t17 = splat(0i32 as u32);
		let t18 = cne_r(x11, t17);
		let mut t19 = Z2;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			t19 = bsl_r(t18, t21, t19);
		}
		{
			let t22 = Z2;
			t19 = bsl_r(t20, t22, t19);
		}
		let t23 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t19, x4, x5, arg8);
		let t24 = iota(0u32);
		x12_0 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 8);
		x12_4 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(4) as *const u8, t24, 8);
		let t25: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t17[r]))));
		let mut t26 = Z2;
		let t27 = !t25;
		{
			let t28 = splat(1u32);
			t26 = bsl_r(t25, t28, t26);
		}
		{
			let t29 = Z2;
			t26 = bsl_r(t27, t29, t26);
		}
		let t30 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t26, x4, x5, arg8);
		x13_0 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t24, 8);
		x13_4 = ld_u32((t30.as_ptr() as *const u8).wrapping_add(4) as *const u8, t24, 8);
		let t31 = cne_r(x11, t17);
		if any(&t31) {
			x14 = x7 + x12_0;
			x15 = x8 + x13_0;
			let t32: R<2>;
			let t33 = bits(&t31);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 8];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ice860f928a9372d0(l, lid0, splat(u32::MAX), (x1 as *const *const u8).read_unaligned(), 12u32, (x1.wrapping_add(16usize) as *const u32).read_unaligned(), (x1.wrapping_add(20usize) as *const u32).read_unaligned());
					t34[j] = t36;
				}
				t32 = regs2(t34);
			} else {
				let t37 = ice860f928a9372d0(l, lid0, t31, (x1 as *const *const u8).read_unaligned(), 12u32, (x1.wrapping_add(16usize) as *const u32).read_unaligned(), (x1.wrapping_add(20usize) as *const u32).read_unaligned());
				t32 = splat(t37);
			}
			let t38: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t39 = t32 + t38;
			let t40 = ix_on(t31, t39);
			x16 = ld_u32((x1 as *const *const u8).read_unaligned() as *const u8, t40, 1);
			let t41 = splat(4u32);
			let t42 = t41 * x14;
			let t43 = splat((x1.wrapping_add(36usize) as *const u32).read_unaligned());
			let t44 = t43 + t42;
			let t45 = words2(t44);
			stj_u32(t31, x16, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t45[j] as usize * 1));
			let t46: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t17[r]))));
			let mut t47 = Z2;
			let t48 = t31 & t46;
			let t49 = t31 & !t46;
			{
				let t50 = splat(1u32);
				t47 = bsl_r(t48, t50, t47);
			}
			{
				let t51 = splat(4294967295u32);
				t47 = bsl_r(t49, t51, t47);
			}
			let t52 = t41 * x14;
			let t53 = splat((x1.wrapping_add(40usize) as *const u32).read_unaligned());
			let t54 = t53 + t52;
			let t55 = words2(t54);
			stj_u32(t31, t47, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t55[j] as usize * 1));
			let t56 = t41 * x14;
			let t57 = splat((x1.wrapping_add(48usize) as *const u32).read_unaligned());
			let t58 = t57 + t56;
			let t59 = words2(t58);
			stj_u32(t31, x15, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t59[j] as usize * 1));
			let t60: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t17[r]))));
			let t61 = t31 & t60;
			if any(&t61) {
				x17 = 0u32;
				let t62: R<2>;
				let t63 = bits(&t61);
				if t63.count_ones() <= 2 {
					let mut t64 = [0u32; 8];
					let mut t65 = t63;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), x0);
						t64[j] = t66;
					}
					t62 = regs2(t64);
				} else {
					let t67 = i20fd5c7dce12d036(l, lid0, t61, x0);
					t62 = splat(t67);
				}
				x18 = t62;
				let mut t68 = t61;
				loop {
					let t69 = splat(x17);
					let t70 = clt_r(t69, x18);
					t68 = t68 & t70;
					if !any(&t68) { break; }
					let t71: R<2>;
					let t72 = bits(&t68);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 8];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x2);
							t73[j] = t75;
						}
						t71 = regs2(t73);
					} else {
						let t76 = ib9507f17ac7b4be4(l, lid0, t68, x2);
						t71 = splat(t76);
					}
					let t77 = splat(x17);
					let t78 = i28b9e0c48563b379(l, lid0, t68, x0, x16, t77);
					i7d0293e834d4c8ec(l, lid0, t68, x2, t71, x15, x17, t78);
					let t79 = t68 & live;
					let t80 = x17;
					x17 = x17.wrapping_add(1u32);
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `clif_rel_get`.
pub(super) unsafe fn ie413faa5756cd566(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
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
		x37 = iaf619494a0055a53(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t37 = x0 + splat64(x5.wrapping_add(8u64));
		x39 = lda_u32(t37, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u64);
		let t38 = splat64(x41);
		x42 = iaf619494a0055a53(l, lid0, live, x0, t38, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ie4386a93116305cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z2; 4];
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
		let t3 = splat64(x0 as usize as u64);
		let t4 = ie0c5becee6064d7d(l, lid0, t0, t3, x3);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		x4_32 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(32) as *const u8, t6, 64);
		let t7 = ix_on(t0, t5);
		x4_36 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(36) as *const u8, t7, 64);
		let t8 = ix_on(t0, t5);
		x4_40 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(40) as *const u8, t8, 64);
		let t9 = cge_r(x2, x4_32);
		let t10 = t9 & t0;
		if any(&t10) {
			let t11 = clt_r(x2, x4_36);
			let mut t12 = Z2;
			let t13 = t0 & t11;
			let t14 = t0 & !t11;
			{
				t12 = bsl_r(t13, x3, t12);
			}
			{
				t12 = bsl_r(t14, t1, t12);
			}
			res = bsl_r(t0, t12, res);
			live = live & !t0;
		}
		let t15 = t0 & live;
		if any(&t15) {
			x3 = x4_40;
		}
		let t16 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t17 = splat(4294967295u32);
		res = bsl_r(live, t17, res);
		return res;
	}
	res
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn ie49802bce6f98b47(l: &Launch, lid0: u32, x0: R<4>) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = x0 + splat64(332u64);
	res = lda_u32(t0, splat(u32::MAX));
	return res;
}

/// `row_is`.
pub(super) unsafe fn ie4e5ba937683f75c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	x5 = i20fd5c7dce12d036(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(x4);
		let t3 = i6a44a765417b48fe(l, lid0, t0, x1, x2, t2);
		let t4 = splat(x4);
		let t5 = ia16befa367a57072(l, lid0, t0, x0, x3, t4);
		let t6 = ne64(t3, t5);
		let t7 = t0 & t6;
		{
			let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn ie52acf6e7c61c098(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t5: R<2>;
					let t6 = bits(&live);
					let mut t7 = [0u32; 8];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t7[j] = if t9 { u32::MAX } else { 0 };
					}
					t5 = regs2(t7);
					t4 = !t5;
				}
				x10 = t4;
				let t10 = x10 & live;
				if any(&t10) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t11 = Z2;
				let t12 = live & x10;
				let t13 = live & !x10;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let mut t16 = [0u32; 8];
						let mut t17 = t15;
						while t17 != 0 {
							let j = t17.trailing_zeros() as usize;
							t17 &= t17 - 1;
							let t18: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t19: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t20: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22 = i908a5c4fb0c7d99d(l, lid0, splat(u32::MAX), arg0, t18, t19, x3, t20, t21);
							t16[j] = t22;
						}
						t14 = regs2(t16);
					} else {
						let t23: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t24: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t25: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27 = i908a5c4fb0c7d99d(l, lid0, t12, arg0, t23, t24, x3, t25, t26);
						t14 = splat(t27);
					}
					t11 = bsl_r(t12, t14, t11);
				}
				{
					t11 = bsl_r(t13, t1, t11);
				}
				let t28 = bits(&live);
				let t29 = words2(t11);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t29[j]);
				}
				let t31 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t32 = bits(&live);
			let mut t33 = t32;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}


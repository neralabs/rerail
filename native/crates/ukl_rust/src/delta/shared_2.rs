//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `cand_id`.
pub(super) unsafe fn i133367126ecd6967(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, mut x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [Z2; 5];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat_n(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(a2);
		let t4 = t3 + x2;
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t5 = splat_n(a1.wrapping_sub(a2));
		x2 = x2 - t5;
		x3 = splat_n(a3);
		let mut t6 = live;
		loop {
			let t7 = splat_n(a4);
			let t8 = cne_r(x3, t7);
			let t9 = splat_n(4294967295u32);
			let t10 = cne_r(x3, t9);
			let t11 = t8 & t10;
			t6 = t6 & t11;
			if !any_n(&t6) { break; }
			let t12 = splat64_n(arg0 as usize as u64);
			let t13 = ia468854036d71917(l, lid0, t6, t12, x3);
			let t14 = iota_n(0u32);
			let t15 = ix_on_n(t6, t14);
			x4_16 = ld_u64_n((t13.as_ptr() as *const u8).wrapping_add(16) as *const u8, t15, 64);
			let t16 = addrs_w_n(x4_16, t6);
			let t17 = ix_on_n(t6, t14);
			x4_40 = ld_u32_n((t13.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
			x5 = if7e9a9d8c599d6f9(l, lid0, t6, x4_16);
			let t18 = i4a26c4572c0c3451(l, lid0, t6, x4_16);
			x6 = t18 - x5;
			let t19 = clt_r(x2, x6);
			let t20 = t6 & t19;
			if any_n(&t20) {
				let t21 = x5 + x2;
				let t22 = splat_n(1u32);
				let t23 = ic3c3d5bf3f123ba8(l, lid0, t20, x4_16, t21, t22);
				x7 = lo_n(t23);
				let t24 = splat_n(a2);
				let t25 = clt_r(x7, t24);
				let mut t26 = Z2;
				let t27 = t20 & t25;
				let t28 = t20 & !t25;
				{
					t26 = bsl_r(t27, x7, t26);
				}
				{
					t26 = bsl_r(t28, t9, t26);
				}
				res = bsl_r(t20, t26, res);
				live = live & !t20;
			}
			let t29 = t6 & live;
			if any_n(&t29) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t30 = t6 & live;
			t6 = t6 & live;
		}
		if any_n(&live) {
			let t31 = splat_n(4294967295u32);
			res = bsl_r(live, t31, res);
			live = live & !live;
		}
	}
	res
}

/// `side_a`.
pub(super) unsafe fn i1342fd8d5b74d6d7(l: &Launch, lid0: u32, k: R<8>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i1348b056dcf720ef(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i4f1180b8dbf5e2c0(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i450e5b1b51665da9(l, lid0, live, x0, &mut (*x1), x2);
	res = t0 + t1;
	return res;
}

/// `delta_wide`.
#[inline]
pub(super) unsafe fn i138283625c5ea9fe(l: &Launch, lid0: u32, k: R<8>, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = arg5.wrapping_add((a0.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i13b4b0d4a16ee8e3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [Z8; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z16; 54];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = Z8;
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), Z8);
	x22 = cat_w(lo(x6), Z8);
	let t2: R<8> = lo(x21);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<8> = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = x23 + splat64(1u64);
	let t6 = ia50f8f01f1558ab1(l, lid0, live, x24);
	x25 = cat_w(lo(t6), Z8);
	x26 = splat64(63u64) - x25;
	x27 = 1u64;
	let t7: R<8> = lo(x26);
	let t8 = t7 & t3;
	let t9: R<8> = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = x28 + splat64(18446744073709551615u64);
	let t10: R<8> = lo(x21);
	let t11 = t10 & t3;
	let t12: R<8> = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = x22 - x30;
	x32 = x21 + x26;
	x33 = x32 + splat64(18446744073709551614u64);
	let t13: R<8> = lo(x33);
	let t14 = t13 & t3;
	let t15: R<8> = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t16: R<8> = lo(x33);
	let t17 = t16 & t3;
	let t18: R<8> = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = x37 + splat64(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64(x36, 3u64 as u32);
	x40 = x4 + x39;
	let t19 = x40 + splat64(8u64);
	let t20 = x0 + t19;
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = lo(x8) & t21;
	x41 = cat_w(lo(t22), Z8);
	let t23 = ne64(x41, splat64(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r])));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = t25 & live;
	if any(&t26) {
		x43 = x8 & splat64(18446744073709551614u64);
		x44 = x4 + x43;
		x45 = lo(x7);
		x46 = ie6286eaa0235c1af(l, lid0, live, x0, x44, x45);
		x47 = x46;
		x9 = x47;
	} else {
		let t27 = x0 + x4;
		x48 = lda_u32(t27, live);
		x10 = i4c99a37042755def(l, lid0, live, x0, x4, x5, x6);
		let t28 = splat(4u32);
		let t29 = ceq_r(x48, t28);
		x49 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r])));
		let t30 = cne_r(x49, t24);
		let t31 = t30 & live;
		if any(&t31) {
			let t32 = x0 + x10;
			x12 = lda_u32(t32, live);
			x13 = cat_w(lo(x12), Z8);
			let t33 = x4 + splat64(4u64);
			let t34 = x0 + t33;
			x14 = lda_u32(t34, live);
			let t35 = ceq_r(x14, t1);
			x50 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r])));
			let t36 = cne_r(x50, t24);
			let t37 = t36 & live;
			if any(&t37) {
				x51 = x13;
				x15 = x51;
			} else {
				let t38 = splat(18446744071562067968u64 as u32);
				let t39 = ceq_r(x14, t38);
				x52 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r])));
				let t40 = cne_r(x52, t24);
				let t41 = t40 & live;
				if any(&t41) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = x4 + x56;
					let t42 = x0 + x17;
					x57 = lda_u32(t42, live);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					't43: loop {
						if !(1i32 != 0) { break; }
						't44: {
							let t45 = clt_r(x18, x19);
							x61 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r])));
							let t46 = cne_r(x61, t24);
							let t47 = t46 & live;
							if any(&t47) {
								x62 = x19 - x18;
								x63 = R(core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
								x64 = x18 + x63;
								x65 = cat_w(lo(x64), Z8);
								x66 = shl64(x65, 3u64 as u32);
								x67 = x17 + x66;
								let t48 = x67 + splat64(8u64);
								let t49 = x0 + t48;
								x68 = lda_u32(t49, live);
								let t50 = cle_r(x68, x6);
								x69 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r])));
								x70 = x64 + t21;
								let t51 = cne_r(x69, t24);
								let mut t52 = Z8;
								let t53 = live & t51;
								let t54 = live & !t51;
								{
									t52 = bsl_r(t53, x70, t52);
								}
								{
									t52 = bsl_r(t54, x18, t52);
								}
								x71 = t52;
								let t55 = cne_r(x69, t24);
								let mut t56 = Z8;
								let t57 = live & t55;
								let t58 = live & !t55;
								{
									t56 = bsl_r(t57, x19, t56);
								}
								{
									t56 = bsl_r(t58, x64, t56);
								}
								x72 = t56;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't44;
							} else {
								x75 = x18;
								x20 = x75;
								break 't43;
							}
						}
					}
					x76 = cat_w(lo(x20), Z8);
					x77 = shl64(x76, 3u64 as u32);
					x78 = x17 + x77;
					let t59 = x78 + splat64(4u64);
					let t60 = x0 + t59;
					x79 = lda_u32(t60, live);
					x80 = cat_w(lo(x79), Z8);
					x81 = shl64(x80, 32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t61 = x0 + x10;
			x86 = lda_u64(t61, live);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `layer_part`.
pub(super) unsafe fn i13ddd3bb119ed685(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 64);
	x2 = if7e9a9d8c599d6f9(l, lid0, live, t2);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 64);
	x3 = i4a26c4572c0c3451(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any_n(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on_n(t5, t0);
		let t9 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = Z2;
		let t11 = ic3c3d5bf3f123ba8(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s_n(t11, x1);
		let t13 = t5 & t12;
		{
			let t14 = splat_n(1u32);
			let t15 = x5 + t14;
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = t5 & !t12;
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = live & t17;
	let mut t19: R<2> = t17;
	if any_n(&t18) {
		let t20 = ix_on_n(t18, t0);
		let t21 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 64);
		let t22 = Z2;
		let t23 = ic3c3d5bf3f123ba8(l, lid0, t18, t21, x2, t22);
		let t24 = eq64_n(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = Z2;
	let t26 = live & t19;
	let t27 = live & !t19;
	{
		t25 = bsl_r(t26, x2, t25);
	}
	{
		let t28 = splat_n(4294967295u32);
		t25 = bsl_r(t27, t28, t25);
	}
	res = t25;
	return res;
}

/// `src_of`.
pub(super) unsafe fn i1412dc82e41ce654(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z8; 2];
	let [mut x4_8, mut x4_16] = [Z16; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t2 = n32(live, 0);
		let t3 = if any_n(&t2) { ifa34a76351e5b729(l, lid0, t2, n64(t0, 0), n32(t1, 0)) } else { Z4 };
		let t4 = n32(live, 1);
		let t5 = if any_n(&t4) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t4, n64(t0, 1), n32(t1, 1)) } else { Z4 };
		let t6 = n32(live, 2);
		let t7 = if any_n(&t6) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t6, n64(t0, 2), n32(t1, 2)) } else { Z4 };
		let t8 = n32(live, 3);
		let t9 = if any_n(&t8) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t8, n64(t0, 3), n32(t1, 3)) } else { Z4 };
		x4_8 = j64([t3, t5, t7, t9]);
		let t10 = addrs_w(x4_8, live);
		let t11 = x4_8 + splat64(344u64);
		let t12: [usize; 32] = core::array::from_fn(|j| t10[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t11;
		let t13 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i112ab5d1cad8a56e(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t14 = [[0u8; 40]; 32];
		let t15 = words16(x4_8);
		let t16 = words16(x4_16);
		let t17 = words8(x4_36);
		for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t14[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t16[32 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t14[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t14[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t14[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t17[j]); }
		for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t18 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat(x5_0);
	let t21 = n32(live, 0);
	let t22 = if any_n(&t21) { ifa34a76351e5b729(l, lid0, t21, n64(t19, 0), n32(t20, 0)) } else { Z4 };
	let t23 = n32(live, 1);
	let t24 = if any_n(&t23) { ifa34a76351e5b729(l, lid0.wrapping_add(8u32), t23, n64(t19, 1), n32(t20, 1)) } else { Z4 };
	let t25 = n32(live, 2);
	let t26 = if any_n(&t25) { ifa34a76351e5b729(l, lid0.wrapping_add(16u32), t25, n64(t19, 2), n32(t20, 2)) } else { Z4 };
	let t27 = n32(live, 3);
	let t28 = if any_n(&t27) { ifa34a76351e5b729(l, lid0.wrapping_add(24u32), t27, n64(t19, 3), n32(t20, 3)) } else { Z4 };
	let t29 = j64([t22, t24, t26, t28]);
	x4_16 = t29 + splat64(424u64);
	let t30 = addrs_w(x4_16, live);
	x4_36 = Z8;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t31 = splat64(arg0 as usize as u64);
		let t32 = i33174a2a31ccf5ee(l, lid0, live, t31, x6);
		let t33 = iota(0u32);
		let t34 = ix_on(live, t33);
		let t35 = ld_u32((t32.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 64);
		let t36 = ix_on(live, t33);
		let t37 = ld_u32((t32.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t36, 64);
		let t38 = t35 - t37;
		let t39 = ic464e8e9a76a3c88(l, lid0, live, t32.as_ptr() as *const u8, 0u32);
		let t40 = t38 + t39;
		x4_36 = x4_36 + t40;
		let t41 = ix_on(live, t33);
		x6 = ld_u32((t32.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t41, 64);
		let t42 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t43 = [[0u8; 40]; 32];
	let t44 = words16(x4_8);
	let t45 = words16(x4_16);
	let t46 = words8(x4_36);
	for j in 0..32 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t43[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t44[32 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t45[32 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t43[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t43[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t43[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t46[j]); }
	for j in 0..32 { { res[j] = (((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `merge_count_inner`.
pub(super) unsafe fn i14840f851656140b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [Z8; 8];
	let [mut x17, mut x16_0] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(arg0 as usize as u64);
	let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		let t26 = splat(64u32);
		let t27 = x13 * t26;
		let t28 = splat(x20);
		let t29 = t27 + t28;
		let t30 = iota(x9);
		x21 = t29 + t30;
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = t33 & t31;
		let mut t35 = Z8;
		let t36 = !t34;
		{
			let t37 = splat(4u32);
			let t38 = t37 * x21;
			let t39 = x16_24 + t38;
			let t40: R<8> = lo(t39);
			let t41 = x16_0 + cat_w(t40, Z8);
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(0i32 as u32);
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(0i32 as u32);
		let t45 = cne_r(x22, t44);
		let mut t46 = Z8;
		let t47 = !t45;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i72356638ef934b81(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = x18.wrapping_add(t49);
		let t50: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r]))));
		let mut t51 = Z8;
		let t52 = !t50;
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i72356638ef934b81(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = x19.wrapping_add(t54);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = live & t56;
		{
			let t58 = splat(4u32);
			let t59 = t58 * x13;
			let t60 = x16_28 + t59;
			let t61: R<8> = lo(t60);
			let t62 = x16_0 + cat_w(t61, Z8);
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = t58 * x13;
			let t65 = x16_32 + t64;
			let t66: R<8> = lo(t65);
			let t67 = x16_0 + cat_w(t66, Z8);
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `clif_rows_get`.
pub(super) unsafe fn i14bfea601b9fee85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let [mut x4, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	x4 = splat64_n(0u64);
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64_n(8u64);
	let t2 = x0 + t1;
	let t3 = addrs_w_n(t2, live);
	x7 = ldj_u32_n(|j| (t3[j] as *const u8) as *const u8);
	x8 = i7dcf4d531fbced04(l, lid0, live, x0, x4, x6);
	x9 = id5d0cf894de320fd(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn i14dcb7a8e787edf1(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = i30393d867bff4f74(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn i14e07975d5946ac1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = splat_n(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 5;
	x8 = i1b2fe8e3d5842aa6(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat_n(32u32);
	let t2 = x7 * t1;
	let t3 = iota_n(gid0);
	x9 = t3 - t2;
	let t4 = splat_n((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any_n(&t6) {
		let t8 = i5fa2641f06b4ba65(l, lid0, t6, arg5);
		let t9 = splat_n(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any_n(&live) {
		let t10 = i417f14f1afed0af9(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64_n(arg0 as usize as u64);
		let t12 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifa34a76351e5b729(l, lid0, live, t11, t12);
		let t14 = iota_n(0u32);
		let t15 = ix_on_n(live, t14);
		let t16 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i64d2ff7dbcea1198(l, lid0, live, t13, t16);
		let t18 = splat64_n(arg0 as usize as u64);
		let t19 = splat_n((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifa34a76351e5b729(l, lid0, live, t18, t19);
		let t20 = addrs_w_n(x12, live);
		let t21 = splat64_n(arg0 as usize as u64);
		let t22 = splat_n((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifa34a76351e5b729(l, lid0, live, t21, t22);
		let t24 = ix_on_n(live, t14);
		let t25 = ld_u32_n((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = id058d267485aff29(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on_n(live, t14);
		let t28 = ld_u32_n((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = if378b687cd2e3c0b(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iec4d307925780fa8(l, lid0, live, t23, t25, t30);
		let t32 = ix_on_n(live, t14);
		let t33 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = i664ac232a0ea22b6(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t35 = splat_n(24u32);
		x14 = ie9ed637b859ec314(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = live & t36;
		if any_n(&t37) {
			let t38 = ic58ec1d10c6dd736(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			let t39 = ix_on_n(t37, t14);
			let t40 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on_n(t37, t14);
			let t42 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on_n(t37, t14);
			let t44 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = ix_on_n(t37, t14);
			let t46 = ld_u32_n((t17.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t45, 64);
			let t47 = i664ac232a0ea22b6(l, lid0, t37, t17.as_ptr() as *const u8, 0u32);
			i6f8a915f5dd1c2d1(l, lid0, t37, t38.as_ptr() as *const u8, 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = live & !t36;
		if any_n(&t48) {
			let t49 = ic54027f278cd81cb(l, lid0, t48, t10.as_ptr() as *const u8, 0u32, x12);
			let t50 = i8cc825221030d972(l, lid0, t48, t31.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32);
			let t51 = ix_on_n(t48, t14);
			let t52 = ld_u64_n((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on_n(t48, t14);
			let t54 = ld_u64_n((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on_n(t48, t14);
			let t56 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 40);
			let t57 = ix_on_n(t48, t14);
			let t58 = ld_u32_n((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 40);
			let t59 = id058d267485aff29(l, lid0, t48, t10.as_ptr() as *const u8, 0u32);
			let t60 = ix_on_n(t48, t14);
			let t61 = ld_u32_n((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = if378b687cd2e3c0b(l, lid0, t48, t17.as_ptr() as *const u8, 0u32);
			let t63 = t61 * t62;
			let t64 = x9 - x14;
			i6a937f494cf012cd(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `desc_row`.
pub(super) unsafe fn i14f33d75c3ffbad5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = addrs_w_n(x0, live);
	x2 = ldj_u64_n(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64_n(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w_n(x3, live);
	let t4 = splat64_n(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		let t5 = lt64_n(x4, x5);
		let t6 = t5 & live;
		if !any_n(&t6) { break; }
		let t7 = x4 + x5;
		let t8 = splat_n(2u32);
		let (mut t9xl, mut t9xh, mut t9yl, mut t9yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t9xl.as_mut_ptr().add(0), t7[0]); vst1q_u32(t9xh.as_mut_ptr().add(0), t7[2]); vst1q_u32(t9yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t9yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(4), t7[1]); vst1q_u32(t9xh.as_mut_ptr().add(4), t7[3]); vst1q_u32(t9yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t9yh.as_mut_ptr().add(4), Z);
		for j in 0..8 { let q = (((t9xh[j] as u64) << 32 | t9xl[j] as u64) as u64).checked_div(((t9yh[j] as u64) << 32 | t9yl[j] as u64) as u64).unwrap_or(0) as u64; t9xl[j] = q as u32; t9xh[j] = (q >> 32) as u32; }
		let t10: R<2> = R([vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4))]);
		let t11: R<2> = R([vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4))]);
		x6 = cat_w_n(t10, t11);
		let t12 = x6 * splat64_n(32u64);
		let t13 = x3 + t12;
		let t14 = addrs_w_n(t13, live);
		let t15 = ldj_u32_n(|j| (t14[j] as *const u8) as *const u8);
		let t16 = clt_r(t15, x1);
		let t17 = t16 & live;
		if any_n(&t17) {
			x4 = x6 + splat64_n(1u64);
		} else {
			x5 = x6;
		}
	}
	let t18 = lt64_n(x4, x2);
	let t19 = x4 * splat64_n(32u64);
	let t20 = x3 + t19;
	let t21 = addrs_w_n(t20, live);
	let t22 = ldj_u32_n(|j| (t21[j] as *const u8) as *const u8);
	let t23 = ceq_r(t22, x1);
	let t24 = t18 & t23;
	let mut t25 = Z4;
	let t26 = live & t24;
	let t27 = live & !t24;
	{
		let t28 = x4 * splat64_n(32u64);
		let t29 = x3 + t28;
		t25 = bsl_w_n(t26, t29, t25);
	}
	{
		t25 = bsl_w_n(t27, t4, t25);
	}
	res = t25;
	return res;
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i15206524237ec63b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4)), vld1q_u32(t2.as_ptr().add(8)), vld1q_u32(t2.as_ptr().add(12)), vld1q_u32(t2.as_ptr().add(16)), vld1q_u32(t2.as_ptr().add(20)), vld1q_u32(t2.as_ptr().add(24)), vld1q_u32(t2.as_ptr().add(28))]);
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn i15bf83ef4d78a47e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let mut x9 = [[0u8; 48]; 8];
	let [mut x8, mut x10] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i6fbd07311e2316ee(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat_n(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any_n(&t0) {
			let t4 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any_n(&t0) { break; }
	}
	if any_n(&live) {
		loop {
			let t5 = words2(live);
			for j in 0..8 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota_n(x0i);
			let t7 = ix_on_n(live, t6);
			let t8 = ld_u64_n(x0b.wrapping_add(168u64 as usize) as *const u8, t7, 200);
			let t9 = iota_n(0u32);
			let t10 = words2(t9);
			stj_u64_n(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w_n(lo_n(x2), Z2);
			let t12 = words2(t9);
			stj_u64_n(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words2(t9);
			stj_u64_n(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64_n(((-1i32) as i64) as u64);
			let t15 = words2(t9);
			stj_u64_n(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words2(t9);
			stj_u64_n(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words2(t9);
			stj_u64_n(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48))));
			let t19: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48))));
			let t20 = cat_w_n(lo_n(t18), lo_n(t19));
			let t21 = splat64_n((x9.as_mut_ptr() as *const u8) as usize as u64) + t20;
			let t22 = cat_w_n(lo_n(t21), hi_n(t21));
			iddf877c58dfc0a21(l, lid0, live, x1b, x1i, 1u32, t22);
			if !(0i32 != 0) { break; }
		}
		let t23 = iota_n(x0i);
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(200))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(200))));
		let t26 = cat_w_n(lo_n(t24), lo_n(t25));
		let t27 = splat64_n(x0b as usize as u64) + t26;
		let t28 = cat_w_n(lo_n(t27), hi_n(t27));
		x10 = if2ba0d206ce747d8(l, lid0, live, t28, x5, 30u32);
		let t29 = splat_n(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let mut t31 = Z2;
		let t32 = live & t30;
		let t33 = live & !t30;
		{
			t31 = bsl_r(t32, t29, t31);
		}
		if any_n(&t33) {
			let t34 = ide2a07724719abb0(l, lid0, t33, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t31 = bsl_r(t33, t34, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `state_end`.
pub(super) unsafe fn i1608a8c6d9e8461e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any_n(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64_n(arg0 as usize as u64);
		let t2 = splat_n(x1);
		let t3 = iaf29fa530fc3ee75(l, lid0, live, t1, t2);
		let t4 = iota_n(0u32);
		let t5 = ix_on_n(live, t4);
		let t6 = ld_u32_n((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 64);
		let t7 = (bits_n(&live).trailing_zeros() as usize).min(7);
		let t8 = words2(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `merge_segments_items_n`.
pub(super) unsafe fn i16103b4daae2b3ff(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	res = x6_36;
	return res;
}

/// `merge_pscan_items_inner`.
pub(super) unsafe fn i1625fbe83b9632ca(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = ibd318c5885695941(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_get`.
pub(super) unsafe fn i162f34c22ea212ec(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i933f3ac571183a37(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	let t5 = n32(live, 0);
	let t6 = if any_n(&t5) { ic3c3d5bf3f123ba8(l, lid0, t5, n64(t4, 0), n32(x1, 0), n32(x2, 0)) } else { Z4 };
	let t7 = n32(live, 1);
	let t8 = if any_n(&t7) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(8u32), t7, n64(t4, 1), n32(x1, 1), n32(x2, 1)) } else { Z4 };
	let t9 = n32(live, 2);
	let t10 = if any_n(&t9) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(16u32), t9, n64(t4, 2), n32(x1, 2), n32(x2, 2)) } else { Z4 };
	let t11 = n32(live, 3);
	let t12 = if any_n(&t11) { ic3c3d5bf3f123ba8(l, lid0.wrapping_add(24u32), t11, n64(t4, 3), n32(x1, 3), n32(x2, 3)) } else { Z4 };
	res = j64([t6, t8, t10, t12]);
	return res;
}

/// `phase_pscan`.
pub(super) unsafe fn i1654ce327daaf6c1(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: R<16>, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [Z8; 5];
	let mut live = splat(u32::MAX);
	x6 = i52a33c8f4bf24118(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = Z8;
	x7 = t0;
	x8 = 0u32;
	loop {
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !any(&t2) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = Z8;
		let t6 = !t4;
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t10, 64);
			let t12: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t13 = t11 + t12;
			let t14: R<8> = lo(t13);
			let t15 = t9 + cat_w(t14, Z8);
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = t19 & t20;
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
				let t27 = x7 + x11_0;
				let t28 = splat(4u32);
				let t29 = t28 * t27;
				let t30 = t26 + t29;
				let t31: R<8> = lo(t30);
				let t32 = t24 + cat_w(t31, Z8);
				sta_u32(t32, t21, t3);
			}
			let t33 = x7 + x11_0;
			let t34 = t33 + x10;
			let t35 = splat(1u32);
			let t36 = t34 - t35;
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 64);
			let t42: R<8> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t43 = t41 + t42;
			let t44: R<8> = lo(t43);
			let t45 = t39 + cat_w(t44, Z8);
			sta_u32(t45, t19, t36);
		}
		x7 = x7 + x11_4;
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		let t46 = iota(x2);
		let t47 = cne_r(t46, t0);
		let t48 = live & t47;
		{
			live = live & !t48;
		}
		if any(&live) {
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = ix_on(live, t49);
			let t53 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t52, 64);
			let t54 = splat(4u32);
			let t55 = t54 * x7;
			let t56 = t53 + t55;
			let t57: R<8> = lo(t56);
			let t58 = t51 + cat_w(t57, Z8);
			sta_u32(t58, live, x6);
			let t59 = ix_on(live, t49);
			let t60 = ld_u64(x0b as *const u8, t59, 64);
			let t61 = t60 + splat64(20u64);
			sta_u32(t61, live, x7);
			let t62 = ia7b2768d9569428b(l, lid0, live, x1);
			let t63 = n32(live, 0);
			let t64 = if any_n(&t63) { iaab5c49f3c4d3deb(l, lid0, t63, n64(x1, 0), arg5, 1u32, n32(t62, 0), n32(x7, 0)) } else { Z2 };
			let t65 = n32(live, 1);
			let t66 = if any_n(&t65) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(8u32), t65, n64(x1, 1), arg5, 1u32, n32(t62, 1), n32(x7, 1)) } else { Z2 };
			let t67 = n32(live, 2);
			let t68 = if any_n(&t67) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(16u32), t67, n64(x1, 2), arg5, 1u32, n32(t62, 2), n32(x7, 2)) } else { Z2 };
			let t69 = n32(live, 3);
			let t70 = if any_n(&t69) { iaab5c49f3c4d3deb(l, lid0.wrapping_add(24u32), t69, n64(x1, 3), arg5, 1u32, n32(t62, 3), n32(x7, 3)) } else { Z2 };
			let t71 = j32([t64, t66, t68, t70]);
		}
	}
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn i165b518729c8f046(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t19 = splat(24u32);
		let t20 = ia844d1631f17b13c(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t27 = t25 * t26;
		let t28 = splat(32u32);
		let t29 = ia844d1631f17b13c(l, lid0, t14, t22, t28, t27);
		let t30 = t20 + t29;
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `ukl_ld_window`.
pub(super) unsafe fn i16e1c8cdb69e1692(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		let t1 = addrs_w_n(t0, live);
		res = ldj_u64_n(|j| (t1[j] as *const u8) as *const u8);
		return res;
	}
	if ((x2) == (4u32)) {
		let t2 = x0 + x1;
		let t3 = addrs_w_n(t2, live);
		let t4 = ldj_u32_n(|j| (t3[j] as *const u8) as *const u8);
		res = cat_w_n(lo_n(t4), Z2);
		return res;
	}
	if ((x2) == (2u32)) {
		let t5 = x0 + x1;
		let t6 = addrs_w_n(t5, live);
		let t7 = ldj_u16_n(|j| (t6[j] as *const u8) as *const u8);
		res = cat_w_n(lo_n(t7), Z2);
		return res;
	}
	if ((x2) == (1u32)) {
		let t8 = x0 + x1;
		let t9 = addrs_w_n(t8, live);
		let t10 = ldj_u8_n(|j| (t9[j] as *const u8) as *const u8);
		res = cat_w_n(lo_n(t10), Z2);
		return res;
	}
	let t11 = x0 + x1;
	let t12 = x0 + x1;
	let t13 = splat_n(7u32);
	let t14 = lo_n(t12) & t13;
	let t15: R<2> = lo_n(t14);
	x3 = t11 - cat_w_n(t15, Z2);
	let t16 = addrs_w_n(x3, live);
	let t17 = x0 + x1;
	let t18 = lo_n(t17) & t13;
	let t19 = splat_n(8u32);
	x4 = t18 * t19;
	let t20 = ldj_u64_n(|j| (t16[j] as *const u8) as *const u8);
	let t21: R<2> = lo_n(x4);
	x5 = shrv64_n(t20, t21);
	let t22 = Z2;
	let t23 = cne_r(x4, t22);
	let t24 = splat_n(x2.wrapping_mul(8u32));
	let t25 = x4 + t24;
	let t26 = splat_n(64u32);
	let t27 = cgt_r(t25, t26);
	let t28 = t23 & t27;
	let mut t29 = Z4;
	let t30 = live & t28;
	let t31 = live & !t28;
	{
		let t32 = x3 + splat64_n(1u64.wrapping_mul(8u64));
		let t33: [usize; 8] = core::array::from_fn(|j| t16[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t34 = ldj_u64_n(|j| (t33[j] as *const u8) as *const u8);
		let t35 = t26 - x4;
		let t36: R<2> = lo_n(t35);
		let t37 = shlv64_n(t34, t36);
		let t38 = x5 | t37;
		t29 = bsl_w_n(t30, t38, t29);
	}
	{
		t29 = bsl_w_n(t31, x5, t29);
	}
	res = t29;
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
pub(super) unsafe fn i17f6d0e8ae24033d(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>, x2: &mut R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i8e3e002bb8e55d99(l, lid0, live, x0, x1);
	let t0 = splat(31u32);
	let t1 = i8576257fb07856a1(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
	res = x3;
	return res;
}

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i18264efa02b95c6b(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i1921db462f009ac9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	iee2129524f52c3fd(l, lid0, live, t2, 1u32);
	let t3 = ix_on_n(live, t0);
	let t4 = ld_u64_n(x0b as *const u8, t3, 64);
	res = ic3c3d5bf3f123ba8(l, lid0, live, t4, x1, x2);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i1962cd5b0546f09d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = i1b0cbfa1564e6a71(l, lid0, live, x0, x1, x3);
	let t0 = splat_n(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo_n(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any_n(&live) {
		let t5 = i520104b3bed38d0f(l, lid0, live, x0, x1, 1u32);
		let t6 = splat_n(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any_n(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i2a9c15b9e860e4ec(l, lid0, t8, x0, x1, 2u32, t9);
			let t11 = splat_n(1023u32);
			let t12 = x5 & t11;
			x7 = ia7613f733d9c5a8f(l, lid0, t8, x0, x1, t10, t12, 8u32);
			let t13 = splat_n(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<2> = lo_n(t15);
			let t17 = shrv64_n(splat64_n(!0u64), t16);
			x8 = t17 & splat64_n(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64_n(9187201950435737471u64);
			let t19 = t18 + splat64_n(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64_n(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64_n(t22, splat64_n(0u64));
			let t24 = t8 & t23;
			if any_n(&t24) {
				let t25 = x7 & splat64_n(71777214294589695u64);
				let t26 = shr64_n(x7, 8u64 as u32);
				let t27 = t26 & splat64_n(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w_n(t24, t28, x7);
				let t29 = x7 & splat64_n(281470681808895u64);
				let t30 = shr64_n(x7, 16u64 as u32);
				let t31 = t30 & splat64_n(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w_n(t24, t32, x7);
				let t33 = splat_n(4294967295u32);
				let t34 = lo_n(x7) & t33;
				let t35 = shr64_n(x7, 32u64 as u32);
				let t36 = cat_w_n(t34, Z2) + t35;
				x7 = bsl_w_n(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<2> = lo_n(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any_n(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any_n(&t39) { break; }
				let t41 = ic4a71c728c8a0bee(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w_n(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<2> = lo_n(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `blob_find`.
pub(super) unsafe fn i197fcba9540b6273(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: &mut [R<4>; 4], x3: &mut [R<2>; 6]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = if12dd258eb9f1f5e(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota_n(0u32);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
	let t5 = cat_w_n(lo_n(t3), lo_n(t4));
	let t6 = splat64_n((t1.as_ptr() as *const u8) as usize as u64) + t5;
	let t7 = cat_w_n(lo_n(t6), hi_n(t6));
	x5 = i33183f364c123fd5(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		let t9 = splat_n(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = t8 & t10;
		if !any_n(&t8) { break; }
		let mut t11 = Z2;
		x6 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			let t13: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t12 = t12 & t13;
			if !any_n(&t12) { break; }
			let t14 = splat64_n(arg0 as usize as u64);
			let t15 = splat_n(x1);
			let t16 = splat_n(x7);
			let t17 = idfcb48ff7d8e4552(l, lid0, t12, t14, t15, x5, t16);
			let t18 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t19 = eq64_n(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = t12 & live;
			let t21 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t22 = !x6;
		let t23 = t8 & t22;
		if any_n(&t23) {
			t11 = t11 | t23;
		}
		let t24: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r])));
		if any_n(&t24) {
			let t25 = splat64_n(arg0 as usize as u64);
			let t26 = splat_n(x1);
			let t27 = splat_n(4u32);
			let t28 = idfcb48ff7d8e4552(l, lid0, t24, t25, t26, x5, t27);
			let t29: R<2> = lo_n(t28);
			(*x3)[0] = bsl_r(t24, t29, (*x3)[0]);
			let t30 = splat64_n(arg0 as usize as u64);
			let t31 = splat_n(x1);
			let t32 = splat_n(5u32);
			let t33 = idfcb48ff7d8e4552(l, lid0, t24, t30, t31, x5, t32);
			(*((*x3).as_mut_ptr().add(2) as *mut R<4>)) = bsl_w_n(t24, t33, *((*x3).as_mut_ptr().add(2) as *mut R<4>));
			let t34 = splat64_n(arg0 as usize as u64);
			let t35 = splat_n(x1);
			let t36 = splat_n(6u32);
			let t37 = idfcb48ff7d8e4552(l, lid0, t24, t34, t35, x5, t36);
			(*((*x3).as_mut_ptr().add(4) as *mut R<4>)) = bsl_w_n(t24, t37, *((*x3).as_mut_ptr().add(4) as *mut R<4>));
			let t38 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t24, t38, res);
			live = live & !t24;
		}
		let t39 = t8 & live;
		let t40: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112))));
		let t41: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112))));
		let t42 = cat_w_n(lo_n(t40), lo_n(t41));
		let t43 = splat64_n((t1.as_ptr() as *const u8) as usize as u64) + t42;
		let t44 = cat_w_n(lo_n(t43), hi_n(t43));
		let t45 = i33183f364c123fd5(l, lid0, t39, t44);
		x5 = bsl_r(t39, t45, x5);
		t8 = t8 & live;
	}
	if any_n(&live) {
		let t46 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `rr_sym_value`.
pub(super) unsafe fn i19b4597adb756812(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t5 = cat_w_n(lo_n(t3), lo_n(t4));
	let t6 = splat64_n(x0b as usize as u64) + t5;
	let t7 = cat_w_n(lo_n(t6), hi_n(t6));
	let t8 = ib58998512709c447(l, lid0, live, t7, x1);
	let t9 = t8 + splat64_n(4u64);
	let t10 = t2 + t9;
	let t11 = addrs_w_n(t10, live);
	res = ldj_u32_n(|j| (t11[j] as *const u8) as *const u8);
	return res;
}

/// `k0_is_statement`.
pub(super) unsafe fn i19d57182bb0b1155(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = Z2;
	let t1 = cne_r(x1, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any_n(&t2) {
		let t4 = x0 + splat64_n(8u64);
		let t5 = addrs_w_n(t4, t2);
		let t6 = ldj_u64_n(|j| (t5[j] as *const u8) as *const u8);
		let t7 = x0 + splat64_n(32u64);
		let t8 = i0846c9302feaf3df(l, lid0, t2, t6, t7, x1);
		let t9 = ceq_r(t8, t0);
		t3 = bsl_r(t2, t9, t3);
	}
	let t10 = live & t3;
	let mut t11: R<2> = t3;
	if any_n(&t10) {
		let t12 = i7ddc2bb75016c3ba(l, lid0, t10, x0, x1);
		t11 = bsl_r(t10, t12, t11);
	}
	res = t11;
	return res;
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn i19d67aab424610e9(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any_n(&live) { return res; }
	let t0: R<2> = R(core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z)));
	let t1 = vmaxvq_u32(vmaxq_u32(t0[0], t0[1]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `own_live`.
pub(super) unsafe fn i1a6fa2efc1429daf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x5 = ibb7092969b331dbe(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any_n(&t0) { break; }
		let t2 = iaf29fa530fc3ee75(l, lid0, t0, x0, x6);
		let t3 = ia12724bd97b04020(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = t0 & t3;
		{
			let t5 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		if any_n(&t6) {
			let t7 = iota_n(0u32);
			let t8 = ix_on_n(t6, t7);
			x6 = ld_u32_n((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = t0 & live;
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t10 = splat_n(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `ukl_stc_u32`.
pub(super) unsafe fn i1acec1bcf7b43948(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = x0 + x1;
	let t1 = splat_n(7u32);
	let t2 = lo_n(t0) & t1;
	let t3 = splat_n(3u32);
	let t4 = t2 & t3;
	let t5 = Z2;
	let t6 = ceq_r(t4, t5);
	let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[r])));
	let t8 = live & t7;
	{
		let t9: R<2> = lo_n(x2);
		let t10 = x0 + x1;
		sta_u32_n(t10, t8, t9);
	}
	let t11 = live & !t7;
	{
		ieb7f078299bf7eb1(l, lid0, t11, x0, x1, x2, 32u32);
	}
}

/// `consolidate_xpasses_more`.
pub(super) unsafe fn i1af1bc616ffec9dc(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [Z8; 2];
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i52a33c8f4bf24118(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = id97c268fb67d6501(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = i4beaff460365082e(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = if641a39680684fdd(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = t21 * t22;
	let t24 = splat(32u32);
	x10 = id97c268fb67d6501(l, lid0, live, t18, t24, t23);
	res = x9 | x10;
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn i1b0cbfa1564e6a71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = i520104b3bed38d0f(l, lid0, live, x0, x1, 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i2a9c15b9e860e4ec(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat_n(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = ia7613f733d9c5a8f(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = ifa9cf8877dd303da(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `delta_instance`.
pub(super) unsafe fn i1b2fe8e3d5842aa6(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32, x3: &mut R<2>) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut live = splat_n(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i6f3c502abd002b5b(l, lid0, splat_n(u32::MAX), arg5, x1);
	x4 = t0.wrapping_add(3u64.wrapping_mul(4u64) as usize);
	if ((x2) >= ((x4.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x5 = 0u32;
	loop {
		if !((x4.wrapping_add((x5.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() <= x2) { break; }
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t2 = splat_n((x4.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = t2;
	res = x5;
	return res;
}

/// `by_cols`.
pub(super) unsafe fn i1be564b96e8c1777(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota_n(x0i);
		let t2 = ix_on_n(t0, t1);
		let t3 = ld_u32_n(x0b.wrapping_add(80u64 as usize) as *const u8, t2, 128);
		let t4 = splat_n(x3);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any_n(&t0) { break; }
		let t6 = ix_on_n(t0, t1);
		let t7 = ld_u32_n(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t6, 128);
		x4 = ia8f1d18899634944(l, lid0, t0, x0b, x0i, x1, t7);
		let t8 = ix_on_n(t0, t1);
		let t9 = ld_u32_n(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 128);
		x5 = ia8f1d18899634944(l, lid0, t0, x0b, x0i, x2, t9);
		let t10 = ne64_n(x4, x5);
		let t11 = t0 & t10;
		{
			let t12 = lt64s_n(x4, x5);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t0 & live;
		let t14 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any_n(&live) {
		let t15 = clt_r(x1, x2);
		res = bsl_r(live, t15, res);
		live = live & !live;
	}
	res
}

/// `sk_add`.
pub(super) unsafe fn i1c04ad5caa32c3e5(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u64) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x7] = [Z8; 2];
	let [mut x3, mut x9] = [Z16; 2];
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ie470f66fecb60874(l, lid0, live, x1);
	x4 = i26b8899bbd894cbb(l, lid0, live, x3);
	x5 = icdecb7ce71921e31(l, lid0, live, x3);
	let t0 = x0 + splat64(80u64);
	let t1: R<8> = lo(x4);
	let t2 = t0 + cat_w(t1, Z8);
	let t3 = lda_u8(t2, live);
	let t4 = splat(x5);
	let t5 = cgt_r(t4, t3);
	let t6 = t5 & live;
	if any(&t6) {
		let t7 = x0 + splat64(80u64);
		let t8: R<8> = lo(x4);
		let t9 = t7 + cat_w(t8, Z8);
		let t10 = splat((x5 as u8) as u32);
		sta_u8(t9, live, t10);
	}
	let t11 = x0 + splat64(8u64);
	let t12 = lda_u64(t11, live);
	let t13 = eq64(t12, splat64(3u64));
	let t14 = t13 & live;
	if any(&t14) {
		let t15 = x0 + splat64(51536u64);
		let t16 = iddba0acdbad5ec7f(l, lid0, live, x4, x5);
		let t17: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t16[r])));
		let t18: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t16[r])));
		let t19 = cat_w(t17, t18);
		let t20 = t15 + t19;
		let t21 = lda_u32(t20, live);
		let t22 = splat(x2 as u32);
		let t23 = t21 + t22;
		sta_u32(t20, live, t23);
	}
	let t24 = splat64((x2 as i64) as u64);
	i363ca48f3b8439de(l, lid0, live, x0, x3, t24);
	let t25 = addrs_w(x0, live);
	let t26 = ldj_u64(|j| (t25[j] as *const u8) as *const u8);
	let t27 = t26 + splat64(x2);
	sta_u64(x0, live, t27);
	let t28 = x0 + splat64(8u64);
	let t29: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
	let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
	let t31 = eq64(t30, splat64(2u64));
	let t32 = t31 & live;
	if any(&t32) {
		let t33 = iea88410a21df8653(l, lid0, live, x0, x1, x2);
		if t33 {
			return;
		}
		i0413707e344e4ec6(l, lid0, live, x0);
		x6 = 0u32;
		loop {
			let t34 = x0 + splat64(48u64);
			let t35: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(48u64 as u64 as usize));
			let t36 = ldj_u64(|j| (t35[j] as *const u8) as *const u8);
			let t37 = lt64(splat64(x6 as u64), t36);
			let t38 = t37 & live;
			if !any(&t38) { break; }
			let t39 = x0 + splat64(18768u64);
			let t40: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t41 = t39 + splat64((x6 as u64).wrapping_mul(16u64));
			let t42: [usize; 32] = core::array::from_fn(|j| t40[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t43 = t41 + splat64(0u64.wrapping_mul(8u64));
			let t44: [usize; 32] = core::array::from_fn(|j| t42[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t45 = ldj_u64(|j| (t44[j] as *const u8) as *const u8);
			let t46 = ne64(t45, splat64((-1i64) as u64));
			let t47 = x0 + splat64(18768u64);
			let t48: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
			let t49 = t47 + splat64((x6 as u64).wrapping_mul(16u64));
			let t50: [usize; 32] = core::array::from_fn(|j| t48[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
			let t51 = t49 + splat64(1u64.wrapping_mul(8u64));
			let t52: [usize; 32] = core::array::from_fn(|j| t50[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
			let t54 = lt64s(splat64(0i64 as u64), t53);
			let t55 = t46 & t54;
			let t56 = t55 & live;
			if any(&t56) {
				let t57 = x0 + splat64(18768u64);
				let t58: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t59 = t57 + splat64((x6 as u64).wrapping_mul(16u64));
				let t60: [usize; 32] = core::array::from_fn(|j| t58[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t61 = t59 + splat64(0u64.wrapping_mul(8u64));
				let t62: [usize; 32] = core::array::from_fn(|j| t60[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t63 = ldj_u64(|j| (t62[j] as *const u8) as *const u8);
				let t64 = x0 + splat64(18768u64);
				let t65: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(18768u64 as u64 as usize));
				let t66 = t64 + splat64((x6 as u64).wrapping_mul(16u64));
				let t67: [usize; 32] = core::array::from_fn(|j| t65[j].wrapping_add((x6 as u64).wrapping_mul(16u64) as u64 as usize));
				let t68 = t66 + splat64(1u64.wrapping_mul(8u64));
				let t69: [usize; 32] = core::array::from_fn(|j| t67[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
				i8e891b5dd652c2e4(l, lid0, live, x0, t63, t70);
			}
			let t71 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let t72 = splat64(x2);
		i8e891b5dd652c2e4(l, lid0, live, x0, x1, t72);
		id9d1d6a7dbdbe4aa(l, lid0, live, x0);
	} else {
		let t73 = x0 + splat64(8u64);
		let t74: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
		let t75 = ldj_u64(|j| (t74[j] as *const u8) as *const u8);
		let t76 = eq64(t75, splat64(1u64));
		let t77 = t76 & live;
		if any(&t77) {
			let t78 = i24eb667f32a55013(l, lid0, live, x0, x1, x2);
			if t78 {
				return;
			}
			let t79 = i49c910f5b3ad1f9e(l, lid0, live, x1);
			let t80 = x0 + splat64(32u64);
			let t81: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(32u64 as u64 as usize));
			let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
			let t83 = lt64(t82, splat64(1024u64));
			x7 = t79 & t83;
			let t84 = x7 & live;
			if any(&t84) {
				i03b0e80c1ba447e1(l, lid0, live, x0);
			} else {
				i0413707e344e4ec6(l, lid0, live, x0);
			}
			x8 = 0u32;
			't85: loop {
				if !(x8 < 4096u32) { break; }
				't86: {
					let t87 = x0 + splat64(2384u64);
					let t88: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(2384u64 as u64 as usize));
					let t89 = t87 + splat64((x8 as u64).wrapping_mul(4u64));
					let t90: [usize; 32] = core::array::from_fn(|j| t88[j].wrapping_add((x8 as u64).wrapping_mul(4u64) as u64 as usize));
					let t91 = ldj_u32(|j| (t90[j] as *const u8) as *const u8);
					x9 = cat_w(lo(t91), Z8);
					let t92 = eq64(x9, splat64(0u64));
					let t93 = t92 & live;
					if any(&t93) {
						break 't86;
					}
					let t94 = x7 & live;
					if any(&t94) {
						let t95 = x0 + splat64(24u64);
						let t96: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t97 = ldj_u64(|j| (t96[j] as *const u8) as *const u8);
						let t98 = t97 + splat64((x8 as i64) as u64);
						i76d9df8845de5692(l, lid0, live, x0, t98, x9);
					} else {
						let t99 = x0 + splat64(24u64);
						let t100: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(24u64 as u64 as usize));
						let t101 = ldj_u64(|j| (t100[j] as *const u8) as *const u8);
						let t102 = t101 + splat64((x8 as i64) as u64);
						i8e891b5dd652c2e4(l, lid0, live, x0, t102, x9);
					}
				}
				let t103 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let t104 = x7 & live;
			if any(&t104) {
				let t105 = iea88410a21df8653(l, lid0, live, x0, x1, x2);
			} else {
				let t106 = splat64(x2);
				i8e891b5dd652c2e4(l, lid0, live, x0, x1, t106);
				id9d1d6a7dbdbe4aa(l, lid0, live, x0);
			}
		} else {
			let t107 = x0 + splat64(8u64);
			let t108: [usize; 32] = core::array::from_fn(|j| t25[j].wrapping_add(8u64 as u64 as usize));
			let t109 = ldj_u64(|j| (t108[j] as *const u8) as *const u8);
			let t110 = eq64(t109, splat64(0u64));
			let t111 = t110 & live;
			if any(&t111) {
				let t112 = i3aec422fb0d8957c(l, lid0, live, x0, x1, x2 as i64);
				let t113 = !t112;
				let t114 = t113 & live;
				if any(&t114) {
					icb8a892a71324a9e(l, lid0, live, x0, x1, x2);
				}
			}
		}
	}
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i1c1a5e04cf61b78a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota_n(x0i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u64_n(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64_n(8u64);
	let t4 = Z2;
	let t5 = splat_n(x1);
	let t6 = ia7080a1bb49e3735(l, lid0, live, t3, t4, t5);
}

/// `layer_kills`.
pub(super) unsafe fn i1c37f4e3faea9d89(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x3 = i13ddd3bb119ed685(l, lid0, live, x0b, x0i, x1);
	let t0 = splat_n(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		let t4 = iota_n(x0i);
		let t5 = ix_on_n(live, t4);
		let t6 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = if7e9a9d8c599d6f9(l, lid0, live, t6);
		let t8 = ix_on_n(live, t4);
		let t9 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat_n(5u32);
		let t11 = ic3c3d5bf3f123ba8(l, lid0, live, t9, x3, t10);
		let t12: R<2> = lo_n(t11);
		x4 = t7 + t12;
		let t13 = ix_on_n(live, t4);
		let t14 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat_n(3u32);
		let t16 = ic3c3d5bf3f123ba8(l, lid0, live, t14, x3, t15);
		x5 = lo_n(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any_n(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on_n(t17, t4);
			let t21 = ld_u64_n(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			i210ee14c8ba62c80(l, lid0, t17, t21, 1u32);
			let t22 = ix_on_n(t17, t4);
			let t23 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat_n(1u32);
			let t25 = ic3c3d5bf3f123ba8(l, lid0, t17, t23, x8, t24);
			let t26: R<2> = lo_n(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<2> = t32;
		if any_n(&t33) {
			let t35 = ix_on_n(t33, t4);
			let t36 = ld_u64_n(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat_n(1u32);
			let t38 = ic3c3d5bf3f123ba8(l, lid0, t33, t36, x6, t37);
			let t39: R<2> = lo_n(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i1cee105e20ee723a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i1d015bc82023249c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	x4 = i2e498b993849e592(l, lid0, live, x0);
	let t0 = Z2;
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		let t3 = splat_n(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any_n(&live) {
		x5 = i7b205f68b77f993c(l, lid0, live, x0);
		let t4 = i003ac92f097a3bac(l, lid0, live, x1, x2, x3);
		let t5 = splat_n(1u32);
		let t6 = x4 - t5;
		x6 = t4 & t6;
		let mut t7 = live;
		loop {
			let t8 = splat_n(if true { u32::MAX } else { 0 });
			t7 = t7 & t8;
			if !any_n(&t7) { break; }
			let t9 = splat_n(4u32);
			let t10 = t9 * x6;
			let t11 = x5 + t10;
			let t12: R<2> = lo_n(t11);
			let t13 = x0 + cat_w_n(t12, Z2);
			let t14 = addrs_w_n(t13, t7);
			x7 = ldj_u32_n(|j| (t14[j] as *const u8) as *const u8);
			let t15 = ceq_r(x7, t0);
			let t16 = t7 & t15;
			{
				let t17 = splat_n(4294967295u32);
				res = bsl_r(t16, t17, res);
				live = live & !t16;
			}
			let t18 = t7 & live;
			if any_n(&t18) {
				let t19 = i728ae5126f3c5327(l, lid0, t18, x0, x7, x1, x2, x3);
				let t20 = t18 & t19;
				{
					res = bsl_r(t20, x7, res);
					live = live & !t20;
				}
			}
			let t21 = t7 & live;
			let t22 = x6 + t5;
			let t23 = x4 - t5;
			x6 = t22 & t23;
			t7 = t7 & live;
		}
	}
	res
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i1d47310ff8bf585e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any_n(&live) { return; }
	let t0 = splat_n(8u32);
	let t1 = t0 * x1;
	let t2 = splat_n(336u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo_n(t3);
	let t5 = x0 + cat_w_n(t4, Z2);
	sta_u64_n(t5, live, x2);
}

/// `merge_xpasses_items_n`.
pub(super) unsafe fn i1ddf57e430045a42(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = i52a33c8f4bf24118(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t19 = splat(24u32);
		let t20 = ia844d1631f17b13c(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t27 = t25 * t26;
		let t28 = splat(32u32);
		let t29 = ia844d1631f17b13c(l, lid0, t14, t22, t28, t27);
		let t30 = t20 + t29;
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `ix_of`.
pub(super) unsafe fn i1defd55ba1c63eef(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>) -> [[u8; 200]; 32] {
	let mut x2 = [[0u8; 200]; 32];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = i4beaff460365082e(l, lid0, live, x0b, x0i);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i634b67ef59769b9f(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words8(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = i9dc62015e99a40eb(l, lid0, live, x1, t6);
	let t8 = words8(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = t10 + t11;
	let t13: R<8> = lo(t12);
	let t14 = x1 + cat_w(t13, Z8);
	let t15 = lda_u32(t14, live);
	let t16 = words8(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words8(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	loop {
		let t19 = ix_on(live, t3);
		let t20 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t19, 200);
		let t21 = ix_on(live, t3);
		let t22 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t21, 200);
		let t23 = clt_r(t20, t22);
		let t24 = t23 & live;
		if !any(&t24) { break; }
		let t25 = ix_on(live, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words8(t3);
		stj_u32(live, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `src_get`.
pub(super) unsafe fn i1dfec45e4bd6daf8(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<16> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z8; 2];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = n32(t4, 0);
		let t8 = if any_n(&t7) { i64ca4bf1e36de82e(l, lid0, t7, n64(t6, 0), n32(x1, 0), n32(x2, 0)) } else { Z4 };
		let t9 = n32(t4, 1);
		let t10 = if any_n(&t9) { i64ca4bf1e36de82e(l, lid0.wrapping_add(8u32), t9, n64(t6, 1), n32(x1, 1), n32(x2, 1)) } else { Z4 };
		let t11 = n32(t4, 2);
		let t12 = if any_n(&t11) { i64ca4bf1e36de82e(l, lid0.wrapping_add(16u32), t11, n64(t6, 2), n32(x1, 2), n32(x2, 2)) } else { Z4 };
		let t13 = n32(t4, 3);
		let t14 = if any_n(&t13) { i64ca4bf1e36de82e(l, lid0.wrapping_add(24u32), t13, n64(t6, 3), n32(x1, 3), n32(x2, 3)) } else { Z4 };
		let t15 = j64([t8, t10, t12, t14]);
		res = bsl_w(t4, t15, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = ic54c3f27ca3c0b1a(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z16;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 40);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 40);
			let t24 = n32(t18, 0);
			let t25 = if any_n(&t24) { ie6d83da4ca3fb487(l, lid0, t24, n64(t21, 0), n32(t23, 0), n32(x3, 0), n32(x2, 0)) } else { Z4 };
			let t26 = n32(t18, 1);
			let t27 = if any_n(&t26) { ie6d83da4ca3fb487(l, lid0.wrapping_add(8u32), t26, n64(t21, 1), n32(t23, 1), n32(x3, 1), n32(x2, 1)) } else { Z4 };
			let t28 = n32(t18, 2);
			let t29 = if any_n(&t28) { ie6d83da4ca3fb487(l, lid0.wrapping_add(16u32), t28, n64(t21, 2), n32(t23, 2), n32(x3, 2), n32(x2, 2)) } else { Z4 };
			let t30 = n32(t18, 3);
			let t31 = if any_n(&t30) { ie6d83da4ca3fb487(l, lid0.wrapping_add(24u32), t30, n64(t21, 3), n32(t23, 3), n32(x3, 3), n32(x2, 3)) } else { Z4 };
			let t32 = j64([t25, t27, t29, t31]);
			t17 = bsl_w(t18, t32, t17);
		}
		if any(&t19) {
			let t33 = i162f34c22ea212ec(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t33, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `sk_vput`.
pub(super) unsafe fn i1e46a96656f28df3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64_n(x2, splat64_n(128u64));
		t0 = t0 & t1;
		if !any_n(&t0) { break; }
		let t2 = x2 | splat64_n(128u64);
		let t3: R<2> = lo_n(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6: R<2> = lo_n(t5);
		let t7 = x0 + cat_w_n(t6, Z2);
		sta_u8_n(t7, t0, t4);
		let t8 = t0 & live;
		let t9 = shr64_n(x2, 7u64 as u32);
		x2 = bsl_w_n(t8, t9, x2);
	}
	let t10: R<2> = lo_n(x2);
	let t11: R<2> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t12 = splat_n(1u32);
	let t13 = x1 + t12;
	let t14 = x1;
	x1 = t13;
	let t15: R<2> = lo_n(t14);
	let t16 = x0 + cat_w_n(t15, Z2);
	sta_u8_n(t16, live, t11);
	res = x1;
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i1ea98e98ed24dfbd(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: u64, x2: R<16>) -> R<16> {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z8; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [Z16; 6];
	let mut live = k;
	let mut res = Z16;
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
	x21 = cat_w(lo(x17), Z8);
	x22 = cat_w(lo(x20), Z8);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i1f08edbabc1272e0(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn i2094f969ae46e035(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t1 = x1 + t0;
	let t2 = splat_n(2u32);
	let t3 = t1 - t2;
	let t4: R<2> = lo_n(t3);
	res = shlv64_n(splat64_n(1u64), t4);
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i20d9acc1c15a60b4(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u64) -> R<8> {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	x2 = 0u64;
	x2 = x1;
	x3 = x2.wrapping_add(40u64);
	x4 = ibbff54ff115a0baf(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i20da87fa50dd27d7(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: &mut R<8>, x2: &mut R<8>) -> R<8> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z8;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t11: R<8> = lo(t8);
		let t12 = t7 + cat_w(t11, Z8);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<8> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z8;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z8;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z8;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t49: R<8> = lo(t47);
				let t50 = t46 + cat_w(t49, Z8);
				let t51 = lda_u8(t50, t38);
				let t52: R<8> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<8>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = i55193ebbd98c819e(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t65: R<8> = lo(t63);
				let t66 = t62 + cat_w(t65, Z8);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<8> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i55193ebbd98c819e(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = i55193ebbd98c819e(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i55193ebbd98c819e(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i55193ebbd98c819e(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i55193ebbd98c819e(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = i5d76fd241053ccd0(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z8;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i55193ebbd98c819e(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<8> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
						let t101 = i55193ebbd98c819e(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i210ee14c8ba62c80(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64_n(x0, splat64_n(0u64));
	let t1 = live & t0;
	{
		let t2 = splat_n(x1);
		let t3 = i92252c99fc7a4757(l, lid0, t1, x0, t2);
	}
}

/// `sk_sign`.
pub(super) unsafe fn i2283e16197af4ab3(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(1u32);
	let t1 = lo(x0) & t0;
	let t2 = eq64(cat_w(t1, Z8), splat64(0u64));
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(1i32 as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat((-1i32) as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i22b455d85a3bd4a2(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = if528e33c089893b0(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `change_rows_change_inner`.
pub(super) unsafe fn i23579f7be9ca9123(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [Z8; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(0u64);
	i3449e96f1db73b5d(l, lid0, arg0, arg2, 0i32 != 0, t18, t21, t22, x9, x10, arg8, arg8_x7);
}

/// `sw_of`.
pub(super) unsafe fn i23ab1fbdaf8fc6fa(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) -> [[u8; 40]; 32] {
	let mut x3_36: u32 = 0;
	let [mut x4, mut x5, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [Z8; 9];
	let mut x3_0 = Z16;
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = addrs_w(x3_0, live);
	let t1 = splat(320u32);
	let t2 = ie4f5d4d282b5e53d(l, lid0, live, t1);
	let t3 = splat(4194304u32);
	x4 = t2 + t3;
	let t4 = splat(64u32);
	let t5 = x1 + t4;
	let t6 = splat(1u32);
	let t7 = t5 - t6;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6))));
	x3_8 = x4;
	let t8 = splat(8u32);
	let t9 = t8 * x1;
	let t10 = x4 + t9;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t10);
	x3_12 = x4;
	let t11 = x5 + t6;
	let t12 = t8 * t11;
	let t13 = x4 + t12;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t13);
	x3_16 = x4;
	let t14 = ib8fa665a5a6f0b4e(l, lid0, live, x1);
	let t15 = splat(16u32);
	let t16 = t15 * t14;
	let t17 = x4 + t16;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t17);
	x3_20 = x4;
	let t18 = t8 * x2;
	let t19 = x4 + t18;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t19);
	x3_24 = x4;
	let t20 = splat(4u32);
	let t21 = t20 * x2;
	let t22 = x4 + t21;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t22);
	x3_28 = x4;
	let t23 = t20 * x2;
	let t24 = x4 + t23;
	x4 = ie4f5d4d282b5e53d(l, lid0, live, t24);
	x3_32 = x4;
	let mut t25 = [[0u8; 40]; 32];
	let t26 = words16(x3_0);
	let t27 = words8(x3_8);
	let t28 = words8(x3_12);
	let t29 = words8(x3_16);
	let t30 = words8(x3_20);
	let t31 = words8(x3_24);
	let t32 = words8(x3_28);
	let t33 = words8(x3_32);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t30[j]); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `layer_part_rows`.
pub(super) unsafe fn i242bcff34b70044f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> [[u8; 8]; 8] {
	let [mut x3, mut x2_0, mut x2_4] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any_n(&live) { return res; }
	let t0 = Z2;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = iota_n(x0i);
	let t2 = ix_on_n(live, t1);
	x2_0 = ld_u32_n(x0b.wrapping_add(32u64 as usize) as *const u8, t2, 4160);
	let t3 = ix_on_n(live, t1);
	x2_4 = ld_u32_n(x0b.wrapping_add(36u64 as usize) as *const u8, t3, 4160);
	let t4 = ix_on_n(live, t1);
	let t5 = ld_u32_n(x0b.wrapping_add(48u64 as usize) as *const u8, t4, 4160);
	let t6 = splat_n(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = t7 & live;
	if any_n(&t8) {
		let mut t9 = [[0u8; 8]; 8];
		let t10 = words2(x2_0);
		let t11 = words2(x2_4);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		for j in 0..8 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = i4067a6a477ffb86d(l, lid0, live, x0b, x0i, x1);
	let t12 = ceq_r(x3, t6);
	let t13 = live & t12;
	if any_n(&t13) {
		x2_4 = bsl_r(t13, x2_0, x2_4);
		let mut t14 = [[0u8; 8]; 8];
		let t15 = words2(x2_0);
		let t16 = words2(x2_4);
		for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t15[j]); (t14[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t16[j]); }
		let t17 = words2(t13);
		for j in 0..8 { if t17[j] != 0 { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !t13;
	}
	if any_n(&live) {
		let t18 = ix_on_n(live, t1);
		let t19 = ld_u32_n(x0b.wrapping_add(32u64 as usize) as *const u8, t18, 4160);
		let t20 = ix_on_n(live, t1);
		let t21 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22 = splat_n(4u32);
		let t23 = ic3c3d5bf3f123ba8(l, lid0, live, t21, x3, t22);
		let t24: R<2> = lo_n(t23);
		x2_0 = t19 + t24;
		let t25 = ix_on_n(live, t1);
		let t26 = ld_u64_n(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 4160);
		let t27 = splat_n(2u32);
		let t28 = ic3c3d5bf3f123ba8(l, lid0, live, t26, x3, t27);
		let t29: R<2> = lo_n(t28);
		x2_4 = x2_0 + t29;
		let mut t30 = [[0u8; 8]; 8];
		let t31 = words2(x2_0);
		let t32 = words2(x2_4);
		for j in 0..8 { (t30[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t31[j]); (t30[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t32[j]); }
		let t33 = words2(live);
		for j in 0..8 { if t33[j] != 0 { res[j] = (((t30.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `phase_sketch`.
pub(super) unsafe fn i24af1159cbc081bc(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<16>, x3: R<8>, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x21] = [Z8; 9];
	let [mut x9, mut x10] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = x2 + splat64((383u32 & (!63u32)) as u64);
	let t1 = splat(84352u32);
	let t2 = x3 * t1;
	let t3: R<8> = lo(t2);
	x9 = t0 + cat_w(t3, Z8);
	let t4 = addrs_w(x9, splat(u32::MAX));
	let t5 = splat64(0u64);
	x10 = t5;
	let t6 = addrs_w(x10, splat(u32::MAX));
	let t7 = splat(4294967295u32);
	x11 = t7;
	let t8 = Z8;
	x12 = t8;
	let t9 = iota(x0i);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
	let t11 = cne_r(t10, t7);
	if any(&t11) {
		let t12 = ld_u64(x0b as *const u8, t9, 40);
		let t13 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
		x10 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t12, t13);
		let t14 = addrs_w(x10, splat(u32::MAX));
		let t15 = x10 + splat64(336u64);
		let t16: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(336u64 as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		x13 = lo(t17);
		let t18 = splat(216u32);
		let t19 = x13 + t18;
		x14 = iffbd4ad78b670a46(l, lid0, splat(u32::MAX), x10, t19, 1u32);
		let t20 = x13 + t18;
		let t21 = i90a94aa711c726c2(l, lid0, splat(u32::MAX), x10, t20);
		let t22 = splat(8u32);
		let t23 = t22 * x3;
		let t24 = cgt_r(t21, t23);
		let mut t25: R<8> = t24;
		if any(&t24) {
			let t26 = t22 * x3;
			let t27 = x14 + t26;
			let t28 = i90a94aa711c726c2(l, lid0, t24, x10, t27);
			let t29 = cgt_r(t28, t8);
			t25 = bsl_r(t24, t29, t25);
		}
		if any(&t25) {
			let t30 = t22 * x3;
			let t31 = x14 + t30;
			x11 = iffbd4ad78b670a46(l, lid0, splat(u32::MAX), x10, t31, 1u32);
			let t32 = t22 * x3;
			let t33 = x14 + t32;
			let t34 = i90a94aa711c726c2(l, lid0, splat(u32::MAX), x10, t33);
			x12 = x11 + t34;
		}
	}
	let t35 = cne_r(x11, t7);
	if any(&t35) {
		i3b6795fd19491958(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x15 = i634b67ef59769b9f(l, lid0, splat(u32::MAX), x1);
	x16 = i8c5794eed8137f93(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t36 = iota(x4);
		let t37 = ceq_r(t36, t8);
		let t38 = live & t37;
		if any(&t38) {
			ie4ca7f581dc0d771(l, lid0, t38, x9);
			let t39 = cne_r(x11, t7);
			let t40 = t38 & t39;
			let mut t41: R<8> = t39;
			if any(&t40) {
				let t42 = i4e04494994549947(l, lid0, t40, x9, x10, x11, x12);
				let t43 = !t42;
				t41 = bsl_r(t40, t43, t41);
			}
			let t44 = t41 & t38;
			if any(&t44) {
				ie4ca7f581dc0d771(l, lid0, t38, x9);
			}
			x17 = 0u32;
			x18 = i9dc62015e99a40eb(l, lid0, t38, x1, x15);
			loop {
				let t45 = splat(x17);
				let t46 = clt_r(t45, x18);
				let t47 = t46 & t38;
				if !any(&t47) { break; }
				let t48 = splat(x17);
				let t49 = id625b229c6ec5a59(l, lid0, t38, x1, x15, t48, x3);
				i1c04ad5caa32c3e5(l, lid0, t38, x9, t49, 1u64);
				let t50 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x19 = 0u32;
			x20 = i9dc62015e99a40eb(l, lid0, t38, x1, x16);
			loop {
				let t51 = splat(x19);
				let t52 = clt_r(t51, x20);
				let t53 = t52 & t38;
				if !any(&t53) { break; }
				let t54 = ix_on(t38, t9);
				let t55 = ld_u64(x0b as *const u8, t54, 40);
				let t56 = ix_on(t38, t9);
				let t57 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 40);
				let t58 = splat(x19);
				let t59 = splat(1u32);
				let t60 = id625b229c6ec5a59(l, lid0, t38, x1, x16, t58, t59);
				let t61: R<8> = lo(t60);
				let t62 = if997e35f7f32224f(l, lid0, t38, t55, t57, t61, x3);
				i4e9b8e7145a242db(l, lid0, t38, x9, t62, 1u64);
				let t63 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x21 = if5094dfc6c3d9105(l, lid0, x9, t5, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t64 = iota(x4);
		let t65 = ceq_r(t64, t8);
		let t66 = live & t65;
		{
			let t67 = splat(8u32);
			let t68 = n32(t66, 0);
			let t69 = if any_n(&t68) { ice3c2905909b07c4(l, lid0, t68, arg5, 1u32, n32(x21, 0), n32(t67, 0)) } else { Z2 };
			let t70 = n32(t66, 1);
			let t71 = if any_n(&t70) { ice3c2905909b07c4(l, lid0.wrapping_add(8u32), t70, arg5, 1u32, n32(x21, 1), n32(t67, 1)) } else { Z2 };
			let t72 = n32(t66, 2);
			let t73 = if any_n(&t72) { ice3c2905909b07c4(l, lid0.wrapping_add(16u32), t72, arg5, 1u32, n32(x21, 2), n32(t67, 2)) } else { Z2 };
			let t74 = n32(t66, 3);
			let t75 = if any_n(&t74) { ice3c2905909b07c4(l, lid0.wrapping_add(24u32), t74, arg5, 1u32, n32(x21, 3), n32(t67, 3)) } else { Z2 };
			let t76 = j32([t69, t71, t73, t75]);
			let t77 = bits(&t66);
			if t77 != 0 {
			    let j = 31 - t77.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t76)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t78 = if5094dfc6c3d9105(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t79 = iota(x4);
		let t80 = ceq_r(t79, t8);
		let t81 = live & t80;
		{
			let t82 = splat(216u32);
			let t83 = x15 + t82;
			let t84 = iffbd4ad78b670a46(l, lid0, t81, x1, t83, 1u32);
			let t85 = splat(8u32);
			let t86 = t85 * x3;
			let t87 = t84 + t86;
			let t88 = splat(x22);
			i0bd272bbcaad3414(l, lid0, t81, x1, t87, t88, x21, 1u32);
		}
	}
}

/// `sk_page_add`.
pub(super) unsafe fn i24eb667f32a55013(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u64) -> bool {
	let mut x3 = Z8;
	let mut x4 = Z16;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = ia1ba9a3817b3abe4(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = 0i32 != 0;
		return res;
	}
	let t3 = x0 + splat64(2384u64);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), Z8);
	let t9 = eq64(x4, splat64(0u64));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = x0 + splat64(32u64);
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = t12 + splat64(1u64);
		sta_u64(t11, live, t14);
	}
	let t15 = x0 + splat64(40u64);
	let t16 = lda_u64(t15, live);
	let t17 = splat64(2u64) * x4;
	let t18 = t17 * splat64(x2);
	let t19 = t18 + splat64(x2.wrapping_mul(x2));
	let t20 = t16 + t19;
	sta_u64(t15, live, t20);
	let t21 = x0 + splat64(2384u64);
	let t22: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t23: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t24 = cat_w(t22, t23);
	let t25 = t21 + t24;
	let t26 = lda_u32(t25, live);
	let t27 = splat(x2 as u32);
	let t28 = t26 + t27;
	sta_u32(t25, live, t28);
	res = 1i32 != 0;
	return res;
}

/// `consolidate_open_items_inner`.
pub(super) unsafe fn i250932e2138815f9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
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
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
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
					let t11 = n32(live, 0);
					let t12 = if any_n(&t11) { Some(id299990b2b7877f5(l, lid0, t11, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t13 = n32(live, 1);
					let t14 = if any_n(&t13) { Some(id299990b2b7877f5(l, lid0.wrapping_add(8u32), t13, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t15 = n32(live, 2);
					let t16 = if any_n(&t15) { Some(id299990b2b7877f5(l, lid0.wrapping_add(16u32), t15, arg0, t7, t8, x3, t9, t10)) } else { None };
					let t17 = n32(live, 3);
					let t18 = if any_n(&t17) { Some(id299990b2b7877f5(l, lid0.wrapping_add(24u32), t17, arg0, t7, t8, x3, t9, t10)) } else { None };
					t6 = t12.or(t14).or(t16).or(t18).unwrap();
				} else {
					t6 = 0u32;
				}
				let t19 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t19);
				let t20 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `cache_order`.
pub(super) unsafe fn i255fc98e43811115(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2b: *const u8, x2i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any_n(&live) { return res; }
	let t0 = iota_n(x2i);
	let t1 = ix_on_n(live, t0);
	let t2 = ld_u32_n(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat_n(x1);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r])));
	let t6 = cat_w_n(t4, t5);
	let t7 = splat64_n(x2b.wrapping_add(64u64 as usize) as usize as u64) + t6;
	let t8 = cat_w_n(lo_n(t7), hi_n(t7));
	res = ia2f458e1108eda79(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `clif_rows_col`.
pub(super) unsafe fn i2611d476ee2d1e54(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<16> {
	let [mut x4, mut x5] = [Z8; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z16; 9];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = Z8;
	x3 = x1;
	x4 = x2;
	let t0 = x3 + splat64(24u64);
	let t1 = x0 + t0;
	x5 = lda_u32(t1, live);
	x6 = sx64(x5);
	x7 = x3 + splat64(24u64);
	x8 = x7 & splat64(18446744073709551608u64);
	x9 = x6 * splat64(8u64);
	x10 = x8 + x9;
	x11 = cat_w(lo(x4), Z8);
	x12 = x11 * splat64(776u64);
	x13 = x10 + x12;
	res = x13;
	return res;
}


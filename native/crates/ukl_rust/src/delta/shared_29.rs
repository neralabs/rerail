//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_source_count_items_inner`.
pub(super) unsafe fn i8b06bfc0dab4d922(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5e985ed3fe41e709(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e985ed3fe41e709(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_reads_none`.
pub(super) unsafe fn i8b09ae887d7f6382(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i655228825d41843c(l, lid0, live, x0, 26u32);
	let t1 = eq64(x1, t0);
	let t2 = live & !t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<4>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let mut t7 = [0u32; 16];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, 27u32);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t4 = regs4(t7);
		} else {
			t4 = i655228825d41843c(l, lid0, t2, x0, 27u32);
		}
		let t11 = eq64(x1, t4);
		t3 = bsl_r(t2, t11, t3);
	}
	res = t3;
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i8b0e142c3b13ecea(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x5 = ((x0 as u64) ^ (x1 as u64).wrapping_shl(40u64 as u32)).wrapping_mul(11400714819323198485u64);
	x5 = x5 ^ x3.wrapping_mul(14029467366897019727u64);
	x5 = x5 ^ x5.wrapping_shr(29u64 as u32);
	res = x5.wrapping_shr(32u64 as u32) as u32;
	return res;
}

/// `intern_scan_items_inner`.
pub(super) unsafe fn i8b128791e3b0804f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i57ef14194d3e33ab(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i57ef14194d3e33ab(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_string`.
pub(super) unsafe fn i8b1390ab02990557(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i6f522408235fa469(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = icd83627117990083(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = words4(t33);
		let t35 = words2(live);
		for j in 0..8 { if t35[j] != 0 { ((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 8];
		let t43 = words4(x4_0);
		let t44 = words2(x4_8);
		let t45 = words2(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<2>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i3e3c10c3adce7187(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = regs2(t48);
		} else {
			t46 = i51fcfb813d3d8df5(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `order_rank_inner`.
pub(super) unsafe fn i8b34e331075a00c2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i8bdebdaeceff3e6f(l, lid0, live, t11.as_ptr());
		let t13 = i66a2dcf97008e82b(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(t12);
		let t17 = t16 + t15;
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()));
		let t19 = words2(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `wv_step`.
pub(super) unsafe fn i8b4ab68150035ed2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i5360d3009e6c665d(l, lid0, live, x0, x1);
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

/// `ord_a0`.
pub(super) unsafe fn i8bdebdaeceff3e6f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i81a1ec6efbb41758(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `wv_xhash`.
pub(super) unsafe fn i8bf91f42e7810445(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x11 = Z2;
	let mut x13 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x11 = t0 ^ x10;
	x12 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x12);
		let t3 = clt_r(t2, x9);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = splat(x12);
		x13 = i83f63a50e0510c0c(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t4);
		let t5: R<2> = lo(x13);
		let t6 = x11 ^ t5;
		let t7 = splat(2246822519u32);
		let t8 = t6 * t7;
		x11 = bsl_r(t1, t8, x11);
		let t9 = shr64(x13, 32u64 as u32);
		let t10: R<2> = lo(t9);
		let t11 = x11 ^ t10;
		let t12 = splat(3266489917u32);
		let t13 = t11 * t12;
		x11 = bsl_r(t1, t13, x11);
		let t14 = t1 & live;
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x11 ^ t16;
	return res;
}

/// `fx_capped`.
pub(super) unsafe fn i8c247c23cc22bd14(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t1, 120);
	let t3 = splat(4u32);
	let t4 = ceq_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 120);
	let t7 = splat(1u32);
	let t8 = ceq_r(t6, t7);
	res = t4 & t8;
	return res;
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn i8c3dee87bf7742df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	res = ie34c4b48ba7d2636(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	return res;
}

/// `uglycl_gate_run_items_n`.
#[inline]
pub(super) unsafe fn i8c42ab8d187c551f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn i8c4b0bf47ab15e17(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 40u32);
	let t1 = x3 * t0;
	let t2 = i81d4b4ae07135b6b(l, lid0, live, x0, x1, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = i81d4b4ae07135b6b(l, lid0, live, x0, x1, x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `probe_within`.
#[inline]
pub(super) unsafe fn i8c62707096ea8a73(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: i64, x3: i64) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(184usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(192usize) as *mut i64).write_unaligned(x2);
	(x0.wrapping_add(200usize) as *mut i64).write_unaligned(x3);
}

/// `pcol_whole`.
pub(super) unsafe fn i8c6329187d1b822f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = ib2eedb7de6deb8a6(l, lid0, live, t1, x1);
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
			t10 = ib2eedb7de6deb8a6(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = bsl_w(t6, t18, t4);
	}
	res = t4;
	return res;
}

/// `wave_gate_pick_items_n`.
pub(super) unsafe fn i8cc4a3385e38cb12(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: bool = false;
	let mut x9: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = (x2 as *const u32).read_unaligned();
	let mut t0: bool = (x6.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		t0 = (x6.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
	}
	x8 = t0;
	let mut t1: bool = x7 == 3u32;
	if !t1 {
		let mut t2: bool = x7 == 4u32;
		if t2 {
			t2 = (x6.wrapping_add(364usize) as *const u32).read_unaligned() != 0u32;
		}
		t1 = t2;
	}
	x9 = t1;
	let mut t3: bool = x8;
	if t3 {
		t3 = x9;
	}
	let t4: u32;
	if t3 {
		t4 = id97af64fc56f8a79(l, lid0, live, x6);
	} else {
		t4 = 0u32;
	}
	res = t4;
	return res;
}

/// `wv_settled`.
pub(super) unsafe fn i8cede7595aeba7d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i4e5e03d51a50f3d7(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x5 == 4294967295u32;
	if !t1 {
		t1 = x5.checked_div(8u32).unwrap_or(0) != x3;
	}
	if t1 {
		res = 4294967295u32;
		return res;
	}
	let t2: i32;
	if ((x4) == (4u32)) {
		let mut t3: bool = x6 == 5u32;
		if !t3 {
			t3 = x6 == 6u32;
		}
		let mut t4: bool = t3;
		if !t4 {
			t4 = x6 == 7u32;
		}
		t2 = t4 as i32;
	} else {
		let mut t5: bool = x4 == 3u32;
		if t5 {
			t5 = x6 == 0u32;
		}
		let mut t6: bool = t5;
		if t6 {
			t6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t6 as i32;
	}
	x7 = t2 != 0;
	let t7: u32;
	if x7 {
		t7 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t7 = 4294967295u32;
	}
	res = t7;
	return res;
}

/// `ow_hash`.
pub(super) unsafe fn i8cf93e21ccf202ec(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(2611923443488327891u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 312);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = i0ba7b4dab29edcfb(l, lid0, t0, x0b, x0i, x1, t7);
		let t9: R<4>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let t11 = words4(t5);
			let t12 = words4(x4);
			let t13 = words4(t8);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 0u32, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = regs4(t14);
		} else {
			t9 = icc0936314fd6ce59(l, lid0, t0, t5, 0u32, x4, t8);
		}
		x4 = bsl_w(t0, t9, x4);
		let t18 = t0 & live;
		let t19 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `consolidate_digests_items_inner`.
pub(super) unsafe fn i8d2c973021e3bdc6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1b7e3059078c7ced(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1b7e3059078c7ced(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_part_rows`.
pub(super) unsafe fn i8d6c53234519eecb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> [[u8; 8]; 8] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
    let a3: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x2_0, mut x2_4] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = splat(a0);
	x2_0 = t1;
	x2_4 = splat(a1);
	let mut t2: bool = a2 == 4294967295u32;
	if !t2 {
		t2 = a3;
	}
	if t2 {
		let mut t3 = [[0u8; 8]; 8];
		let t4 = words2(x2_0);
		let t5 = words2(x2_4);
		for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t4[j]); (t3[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t5[j]); }
		for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & t7;
	if any(&t8) {
		x2_4 = bsl_r(t8, x2_0, x2_4);
		let mut t9 = [[0u8; 8]; 8];
		let t10 = words2(x2_0);
		let t11 = words2(x2_4);
		for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		let t12 = words2(t8);
		for j in 0..8 { if t12[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !t8;
	}
	if any(&live) {
		let t13: R<4>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = words2(x3);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a4, t15[j], 4u32);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
				t16[8 + j] = vgetq_lane_u32::<0>(t18[2]);
			}
			t13 = regs4(t16);
		} else {
			let t19 = splat64(a4 as usize as u64);
			let t20 = splat(4u32);
			t13 = iafb2cfadabd7f763(l, lid0, live, t19, x3, t20);
		}
		let t21: R<2> = lo(t13);
		x2_0 = t1 + t21;
		let t22: R<4>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = words2(x3);
			let mut t25 = [0u32; 16];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a4, t24[j], 2u32);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
				t25[8 + j] = vgetq_lane_u32::<0>(t27[2]);
			}
			t22 = regs4(t25);
		} else {
			let t28 = splat64(a4 as usize as u64);
			let t29 = splat(2u32);
			t22 = iafb2cfadabd7f763(l, lid0, live, t28, x3, t29);
		}
		let t30: R<2> = lo(t22);
		x2_4 = x2_0 + t30;
		let mut t31 = [[0u8; 8]; 8];
		let t32 = words2(x2_0);
		let t33 = words2(x2_4);
		for j in 0..8 { (t31[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t32[j]); (t31[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t33[j]); }
		let t34 = words2(live);
		for j in 0..8 { if t34[j] != 0 { res[j] = (((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `k0_pass_docs_items_inner`.
pub(super) unsafe fn i8d6ce934d88d7a2e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i260430ce61f49ef4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i260430ce61f49ef4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_remove_rows`.
pub(super) unsafe fn i8da33265fb4a7f70(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i2a7d88ba22bba310(l, lid0, live, x3, x4, x8, 1u32);
		let t1: R<2> = lo(t0);
		let t2 = splat64(x1 as usize as u64);
		let t3 = splat(x2);
		let t4 = splat(x5);
		let t5 = iae61a24e5c3a5235(l, lid0, live, t2, t3, t1, t4);
		ie6e0bcc41fc15828(l, lid0, live, x0, t5, 1u64);
		let t6 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `wn_needs`.
pub(super) unsafe fn i8da385484c37a99a(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = x1;
	let t0 = iddb77c66202fc943(l, lid0, splat(u32::MAX), x0);
	if t0 {
		x10 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 44u32);
		x11 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 48u32);
		let t1 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 0u32);
		let mut t2: bool = x1 > t1;
		if !t2 {
			let t3 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 8u32);
			let t4 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 4u32);
			t2 = 2u32.wrapping_mul(t3.wrapping_add(x2)) > t4;
		}
		let mut t5: bool = t2;
		if !t5 {
			let t6 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 20u32);
			let t7 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 16u32);
			t5 = 2u32.wrapping_mul(t6.wrapping_add(x3)) > t7;
		}
		let mut t8: bool = t5;
		if !t8 {
			let t9 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 40u32);
			t8 = x10.wrapping_add(x4) > t9;
		}
		let mut t10: bool = t8;
		if !t10 {
			let t11: u32;
			if ((x11) > (x4)) {
				t11 = x11;
			} else {
				t11 = x4;
			}
			t10 = x10.wrapping_sub(x11) > t11;
		}
		x12 = t10;
		if !(x12) {
			res = 0i32 != 0;
			return res;
		}
		x6 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 12u32);
		x7 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 24u32);
		x8 = x11;
		let t12 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 0u32);
		if ((t12) > (x9)) {
			x9 = i100028daf032426a(l, lid0, splat(u32::MAX), x0, 0u32);
		}
	}
	(x5 as *mut u32).write_unaligned(x9);
	let t13 = ie17c5245cd2672f2(l, lid0, splat(u32::MAX), 4u32.wrapping_mul(x6.wrapping_add(x2)));
	(x5.wrapping_add(4usize) as *mut u32).write_unaligned(t13);
	let t14 = ie17c5245cd2672f2(l, lid0, splat(u32::MAX), 4u32.wrapping_mul(x7.wrapping_add(x3)));
	(x5.wrapping_add(8usize) as *mut u32).write_unaligned(t14);
	let t15: u32;
	if (((2u32).wrapping_mul((x8).wrapping_add(x4))) > (1024u32)) {
		t15 = 2u32.wrapping_mul(x8.wrapping_add(x4));
	} else {
		t15 = 1024u32;
	}
	(x5.wrapping_add(12usize) as *mut u32).write_unaligned(t15);
	res = 1i32 != 0;
	return res;
}

/// `wv_flips`.
pub(super) unsafe fn i8e05d5cb68fcc2c9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: i32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = i263e13c2604cb973(l, lid0, live, t2, x1);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 120);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t8);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = iac98e9ce7091c25a(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 120);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t18);
			let t23 = words2(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = ic767d752fad3cf5e(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = ic767d752fad3cf5e(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33 = ceq_r(t32, x3);
			t31 = bsl_r(t30, t33, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `reach`.
pub(super) unsafe fn i8e0c80718530827d(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) <= ((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))) {
		res = 1i32 != 0;
		return res;
	}
	let t0: u32;
	if ((x2) > (4294967295u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x2 as u32;
	}
	let t1 = i59d2daca6a742d06(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t0);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `wave_head_settle_items_n`.
#[inline]
pub(super) unsafe fn i8e130cc70f0c6372(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `clif_bloom_hash`.
pub(super) unsafe fn i8e2182a05471c889(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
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
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u32;
	x6 = x4.wrapping_shr(32u64 as u32) as u32;
	x7 = x6;
	x8 = x7.wrapping_mul(18446744072069020081u64 as u32);
	x9 = x5 ^ x8;
	x10 = x9.wrapping_shr(16u32 as u32);
	x11 = x9 ^ x10;
	x12 = x11.wrapping_mul(18446744071661406827u64 as u32);
	x13 = x12.wrapping_shr(13u32 as u32);
	x14 = x12 ^ x13;
	x15 = x14.wrapping_mul(18446744072681074229u64 as u32);
	x16 = x15.wrapping_shr(16u32 as u32);
	x17 = x15 ^ x16;
	x18 = x17.wrapping_mul(668265263u32);
	x19 = x18.wrapping_shr(15u32 as u32);
	x20 = x18 ^ x19;
	x21 = x17 as u64;
	x22 = x20 as u64;
	x23 = x22.wrapping_shl(32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `kill_rank`.
pub(super) unsafe fn i8e4fe1c72b7f27c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14: R<2>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = words2(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = regs2(t17);
			} else {
				t14 = i242d02716d9b09dc(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t20 = Z2;
		let t21 = t9 & t13;
		let t22 = t9 & !t13;
		{
			let t23 = splat(1u32);
			t20 = bsl_r(t21, t23, t20);
		}
		{
			let t24 = Z2;
			t20 = bsl_r(t22, t24, t20);
		}
		let t25 = x5 + t20;
		x5 = bsl_r(t9, t25, x5);
		let t26 = t9 & live;
		let t27 = splat(1u32);
		let t28 = x6 + t27;
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `drop_parts_header_items_n`.
#[inline]
pub(super) unsafe fn i8e80a719c2a1b05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `delta_unfold`.
#[inline]
pub(super) unsafe fn i8e87dac208265c16(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i1e5b5188ef48fa5e(l, lid0, t1, t2, t3);
	}
}

/// `k0_args`.
pub(super) unsafe fn i8e88928ebc58f560(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = splat(0i32 as u32);
	x8 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x5);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let mut t3 = Z2;
		let t4 = i316d2a12fcf9c57d(l, lid0, t0, &mut (*x0), x8);
		let t5 = !t4;
		let t6 = t0 & t5;
		if any(&t6) {
			t3 = t3 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r])));
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = sx64(x4);
			let t10 = x7;
			x7 = x7 - t7;
			let t11 = sx64(t10);
			let t12 = cat_w(lo(x2), Z2);
			let t13 = cat_w(lo(x8), Z2);
			i291dc1c62342b9aa(l, lid0, t7, x1b, x1i, 2u32, (*x0)[22], t12, t8, t9, t11, t13);
			let mut t14 = t7;
			loop {
				x9 = i31473e0e80c748a9(l, lid0, t14, &mut (*x0), x1b, x1i, x8, &mut (*x6));
				let t15 = cne_r(x9, t1);
				let t16 = t14 & t15;
				{
					res = bsl_r(t16, x9, res);
					live = live & !t16;
				}
				t14 = t14 & live;
				if any(&t14) {
					let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t14 = t14 & t17;
				}
				if !any(&t14) { break; }
			}
		}
		let t18 = t0 & live;
		let t19 = i9c7fe64791786153(l, lid0, t18, &mut (*x0), x5, x8);
		x8 = bsl_r(t18, t19, x8);
		t0 = t0 & live;
	}
	if any(&live) {
		let t20 = splat(4294967295u32);
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `wave_seed_seed_items_inner`.
pub(super) unsafe fn i8ea6e839294b037a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i481dec7e8c2d03a2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i481dec7e8c2d03a2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_put`.
pub(super) unsafe fn i8ea6fdb270f5556f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32, arg5: *const u8) -> R<2> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	(x0.wrapping_add((x2.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(a0);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(a1);
	(x0.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(a2);
	(x0.wrapping_add((x2.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(a3);
	(x0.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(a4);
	(x0.wrapping_add((x2.wrapping_add(16u32).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(a5);
	(x0.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut i64).write_unaligned(a6);
	(x0.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(a7);
	i44cba45c1a449cc7(l, lid0, live, x0, x2.wrapping_add(48u32), 0u32, 0u32, 8u32);
	i44cba45c1a449cc7(l, lid0, live, x0, x2.wrapping_add(56u32), 0u32, 0u32, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x11, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x11);
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, x2.wrapping_add(48u32), t5[j], x9, 8u32);
			}
		} else {
			let t7 = splat(x2.wrapping_add(48u32));
			let t8 = splat(x9);
			i56bee6919b727b41(l, lid0, live, x0, t7, x11, t8, 8u32);
		}
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let mut t10 = t9;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, x2, x9, 0u32, x4, x5, x6, x7);
			}
		} else {
			i4e0b5e16c8068612(l, lid0, live, x1, x2, x9, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t11, res);
			live = live & !live;
		}
		if any(&live) {
			let t12 = splat(8u32.wrapping_mul(x9));
			let t13 = x11 + t12;
			let t14 = bits(&live);
			if t14.count_ones() <= 2 {
				let t15 = words2(t13);
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, x2.wrapping_add(56u32), t15[j], x10, 8u32);
				}
			} else {
				let t17 = splat(x2.wrapping_add(56u32));
				let t18 = splat(x10);
				i56bee6919b727b41(l, lid0, live, x0, t17, t13, t18, 8u32);
			}
			let t19 = bits(&live);
			if t19.count_ones() <= 2 {
				let mut t20 = t19;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, x2, x10, 1u32, x4, x5, x6, x7);
				}
			} else {
				i4e0b5e16c8068612(l, lid0, live, x1, x2, x10, 1u32, x4, x5, x6, x7);
			}
			let t21 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t21, res);
			live = live & !live;
		}
	}
	res
}

/// `claim`.
pub(super) unsafe fn i8eac44cf4742a1ab(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3 = x5 + t2;
		let t4 = splat(1u32);
		let t5 = t3 - t4;
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = t5 & t6;
		let t7: R<2> = lo(x6);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z2);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i232d6db3e563b71e(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = splat(x2);
			let t16 = x6 + t15;
			let t17 = splat64(x4 as usize as u64);
			x7 = ife9d57c6dc79fc4e(l, lid0, t14, t17, x5, t16);
			let t18 = ceq_r(x7, x5);
			let t19 = t14 & t18;
			{
				res = bsl_r(t19, x6, res);
				live = live & !t19;
			}
			let t20 = t14 & live;
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `layer_entries`.
pub(super) unsafe fn i8eb4362199b4fe16(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `change_rows_change_items_inner`.
pub(super) unsafe fn i8ec929c5516278a0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3beb80533c0f0d14(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3beb80533c0f0d14(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_head_write_inner`.
pub(super) unsafe fn i8ecfab5de3e7f159(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x27: [R<2>; 6] = [Z2; 6];
	let mut x41 = [[0u8; 208]; 8];
	let mut x63 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x50: u32 = 0;
	let mut x55: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x67: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x42, mut x43, mut x44, mut x51, mut x56, mut x60, mut x61, mut x62, mut x65] = [Z2; 23];
	let [mut x32, mut x33, mut x37, mut x40, mut x45, mut x46, mut x47, mut x49, mut x52, mut x53, mut x54, mut x57, mut x64, mut x66] = [Z4; 14];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x17[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = splat(6u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = i6c3538c2df6a1f50(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = i64a8b1a91d7758ef(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ieff45cb2eb5b3c2b(l, lid0, live, x21);
			let t20 = !t19;
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z2;
				let t24 = i3440cf059c1b5924(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = iff65a2ae1240dfca(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = x17 & t29;
				let t30 = splat64(x11 as usize as u64);
				x24 = icbe997ebadc373c4(l, lid0, live, t30, x22);
				let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ibd9704073a446717(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36 = t35 + x21;
				let t37 = splat64(x14 as usize as u64);
				x26 = i8012ae76150c141c(l, lid0, live, t37, t36);
				let t38 = i967fdf03d8304e3e(l, lid0, live, x11, x22);
				let t39 = live & t38;
				if any(&t39) {
					let t40 = t34.as_ptr();
					x28 = i40f09f01317e2427(l, lid0, t39, arg0, x11, x12, x13, x14, t40, x15, x16, t0, x18, x19, &mut x27);
					let t41 = splat(4294967295u32);
					let t42 = ceq_r(x28, t41);
					let t43 = t39 & t42;
					{
						live = live & !t43;
					}
					let t44 = t39 & live;
					if any(&t44) {
						let t45 = x27[1];
						let t46 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
						let t47 = i134d6677b6fd3570(l, lid0, t44, x16, x28, t45, t46, &mut x29, &mut x32, &mut x30, &mut x33, &mut x31);
						let t48: R<2>;
						let t49 = bits(&t44);
						if t49.count_ones() <= 2 {
							let t50 = words2(x28);
							let mut t51 = [0u32; 8];
							let mut t52 = t49;
							while t52 != 0 {
								let j = t52.trailing_zeros() as usize;
								t52 &= t52 - 1;
								let t53 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t50[j]);
								t51[j] = t53;
							}
							t48 = regs2(t51);
						} else {
							t48 = i5b5f1786a106057f(l, lid0, t44, x16, x28);
						}
						let t54 = splat(9u32);
						let t55 = x27[1] + t54;
						let t56 = splat(8u32);
						let t57 = t56 * t55;
						let t58 = t48 + t57;
						let t59 = ix_on(t44, t58);
						let t60 = ld_u64(x16 as *const u8, t59, 1);
						x34 = lo(t60);
						let t61: R<2>;
						let t62 = bits(&t44);
						if t62.count_ones() <= 2 {
							let t63 = words2(x28);
							let mut t64 = [0u32; 8];
							let mut t65 = t62;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t63[j]);
								t64[j] = t66;
							}
							t61 = regs2(t64);
						} else {
							t61 = i5b5f1786a106057f(l, lid0, t44, x16, x28);
						}
						x35 = t61;
						let t67: R<2>;
						let t68 = bits(&t44);
						if t68.count_ones() <= 2 {
							let t69 = words2(x28);
							let mut t70 = [0u32; 8];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t69[j]);
								t70[j] = t72;
							}
							t67 = regs2(t70);
						} else {
							t67 = i5b5f1786a106057f(l, lid0, t44, x16, x28);
						}
						let t73 = splat(10u32);
						let t74 = x27[1] + t73;
						let t75 = t56 * t74;
						let t76 = t67 + t75;
						let t77 = ix_on(t44, t76);
						let t78 = ld_u64(x16 as *const u8, t77, 1);
						x36 = lo(t78);
						let t79 = cne_r(x34, t29);
						let t80 = x29 | x30;
						let t81 = t79 & t80;
						let t82 = t44 & t81;
						if any(&t82) {
							let t83 = splat(5u32);
							let t84 = t83 + x27[4];
							let t85 = ix_on(t82, t84);
							let t86 = arg1 as *const u32;
							let mut t87 = Z2;
							let t88 = words2(t85);
							t87 = ldj_u32(|j| t86.add(t88[j] as usize) as *const u8);
							let t89: R<4>;
							let t90 = bits(&t82);
							if t90.count_ones() <= 2 {
								let t91 = words2(t87);
								let mut t92 = [0u32; 16];
								let mut t93 = t90;
								while t93 != 0 {
									let j = t93.trailing_zeros() as usize;
									t93 &= t93 - 1;
									let t94 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t91[j]);
									let t95: u64 = t94 as usize as u64;
									t92[j] = t95 as u32;
									t92[8 + j] = (t95 >> 32) as u32;
								}
								t89 = regs4(t92);
							} else {
								let t96 = splat64(arg0 as usize as u64);
								t89 = i09ae6b003498f218(l, lid0, t82, t96, t87);
							}
							x37 = t89;
							let t97 = addrs_w(x37, t82);
							x38 = 0u32;
							loop {
								if !(x38 < 2u32) { break; }
								let mut t98 = Z2;
								let t99: R<2>;
								if ((x38) == (0u32)) {
									t99 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x29[r])));
								} else {
									t99 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x30[r])));
								}
								let t100 = tst_r(t99, t99);
								let t101 = !t100;
								let t102 = t82 & t101;
								if any(&t102) {
									t98 = t98 | t102;
								}
								let t103: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t82[r], live[r]), t98[r])));
								if any(&t103) {
									x39 = 0u32;
									let mut t104 = t103;
									loop {
										let t105 = splat(x39);
										let t106 = clt_r(t105, x27[1]);
										t104 = t104 & t106;
										if !any(&t104) { break; }
										let t107 = splat(8u32.wrapping_mul(x39));
										let t108 = x35 + t107;
										let t109 = ix_on(t104, t108);
										let t110 = ld_u64(x16 as *const u8, t109, 1);
										let t111 = bits(&t104);
										if t111.count_ones() <= 2 {
											let t112 = words4(x37);
											let t113 = words2(x34);
											let t114 = words4(t110);
											let mut t115 = t111;
											while t115 != 0 {
												let j = t115.trailing_zeros() as usize;
												t115 &= t115 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t113[j], x39, ((t114[8 + j] as u64) << 32 | t114[j] as u64) as i64);
											}
										} else {
											let t116 = splat(x39);
											i7c9459bd73b0d288(l, lid0, t104, x37, x34, t116, t110);
										}
										let t117 = t104 & live;
										let t118 = x39;
										x39 = x39.wrapping_add(1u32);
									}
									let t119: R<4>;
									if ((x38) == (0u32)) {
										t119 = x32;
									} else {
										t119 = x33;
									}
									let t120 = bits(&t103);
									if t120.count_ones() <= 2 {
										let t121 = words4(x37);
										let t122 = words2(x34);
										let t123 = words2(x27[1]);
										let t124 = words4(t119);
										let mut t125 = t120;
										while t125 != 0 {
											let j = t125.trailing_zeros() as usize;
											t125 &= t125 - 1;
											ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], t123[j], ((t124[8 + j] as u64) << 32 | t124[j] as u64) as i64);
										}
									} else {
										i7c9459bd73b0d288(l, lid0, t103, x37, x34, x27[1], t119);
									}
									let t126: i32;
									if ((x38) == (0u32)) {
										t126 = -1i32;
									} else {
										t126 = 1i32;
									}
									let t127 = splat(t126 as u32);
									ibb48788fdacf9211(l, lid0, t103, x37, x34, t127);
									let t128 = x34;
									x34 = x34 - t103;
								}
								let t129 = x38;
								x38 = x38.wrapping_add(1u32);
							}
						}
						let t130 = cne_r(x36, t29);
						let t131 = x31 & t130;
						let t132 = t44 & t131;
						if any(&t132) {
							let t133: R<4>;
							let t134 = bits(&t132);
							if t134.count_ones() <= 2 {
								let mut t135 = [0u32; 16];
								let mut t136 = t134;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t138: u64 = t137 as usize as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t133 = regs4(t135);
							} else {
								let t139 = if760e5411abc21d8(l, lid0, t132, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t133 = splat64(t139 as usize as u64);
							}
							x40 = t133;
							let t140 = addrs_w(x40, t132);
							let t141: R<2>;
							let t142 = bits(&t132);
							if t142.count_ones() <= 2 {
								let t143 = words2(x27[3]);
								let mut t144 = [0u32; 8];
								let mut t145 = t142;
								while t145 != 0 {
									let j = t145.trailing_zeros() as usize;
									t145 &= t145 - 1;
									let t146 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t143[j], 2u32);
									t144[j] = t146;
								}
								t141 = regs2(t144);
							} else {
								let t147 = splat64(x14 as usize as u64);
								t141 = iac98e9ce7091c25a(l, lid0, t132, t147, x27[3], 2u32);
							}
							let t148 = i4f7da1564dd5b663(l, lid0, t132, arg0, t141, x16, x35, x27[1]);
							let t149 = words2(t132);
							for j in 0..8 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t150 = t56 * x36;
							let t151 = t150 + t23;
							let t152 = splat(4u32);
							let t153 = t152 * t151;
							let t154 = splat(480u32);
							let t155 = t154 + t153;
							let t156: R<2> = lo(t155);
							let t157 = x40 + cat_w(t156, Z2);
							sta_u32(t157, t132, x27[3]);
							let t158 = i4e5e18e2fe9aab18(l, lid0, t132, x41.as_mut_ptr() as *const u8, 0u32);
							let t159 = t56 * x36;
							let t160 = splat(1u32);
							let t161 = t159 + t160;
							let t162 = t152 * t161;
							let t163 = t154 + t162;
							let t164: R<2> = lo(t163);
							let t165 = x40 + cat_w(t164, Z2);
							sta_u32(t165, t132, t158);
							let t166 = t56 * x36;
							let t167 = splat(2u32);
							let t168 = t166 + t167;
							let t169 = t152 * t168;
							let t170 = t154 + t169;
							let t171: R<2> = lo(t170);
							let t172 = x40 + cat_w(t171, Z2);
							sta_u32(t172, t132, t23);
							let t173 = t56 * x36;
							let t174 = t173 + t12;
							let t175 = t152 * t174;
							let t176 = t154 + t175;
							let t177: R<2> = lo(t176);
							let t178 = x40 + cat_w(t177, Z2);
							sta_u32(t178, t132, t29);
							let t179 = t56 * x36;
							let t180 = t179 + t152;
							let t181 = t152 * t180;
							let t182 = t154 + t181;
							let t183: R<2> = lo(t182);
							let t184 = x40 + cat_w(t183, Z2);
							sta_u32(t184, t132, t23);
							let t185 = t56 * x36;
							let t186 = splat(5u32);
							let t187 = t185 + t186;
							let t188 = t152 * t187;
							let t189 = t154 + t188;
							let t190: R<2> = lo(t189);
							let t191 = x40 + cat_w(t190, Z2);
							sta_u32(t191, t132, t56);
							let t192 = t56 * x36;
							let t193 = t192 + t16;
							let t194 = t152 * t193;
							let t195 = t154 + t194;
							let t196: R<2> = lo(t195);
							let t197 = x40 + cat_w(t196, Z2);
							sta_u32(t197, t132, t23);
							let t198 = t56 * x36;
							let t199 = splat(7u32);
							let t200 = t198 + t199;
							let t201 = t152 * t200;
							let t202 = t154 + t201;
							let t203: R<2> = lo(t202);
							let t204 = x40 + cat_w(t203, Z2);
							sta_u32(t204, t132, t23);
						}
						live = live & !t44;
					}
				}
				if any(&live) {
					let t205 = ib8b2640ec058dfff(l, lid0, live, x11, x22);
					let t206 = live & t205;
					if any(&t206) {
						x42 = if348ca37e2f3e3ec(l, lid0, t206, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
						let t207 = splat(1u32);
						x43 = x24 - t207;
						let t208 = splat(4294967295u32);
						let t209 = ceq_r(x42, t208);
						let t210 = ceq_r(x23, t29);
						let t211 = t209 | t210;
						let t212 = splat(268435454u32);
						let t213 = ceq_r(x23, t212);
						let t214 = t211 | t213;
						let t215 = t206 & t214;
						{
							live = live & !t215;
						}
						let t216 = t206 & live;
						if any(&t216) {
							let t217: R<2>;
							let t218 = bits(&t216);
							if t218.count_ones() <= 2 {
								let t219 = words2(x42);
								let mut t220 = [0u32; 8];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x16, t219[j]);
									t220[j] = t222;
								}
								t217 = regs2(t220);
							} else {
								t217 = i398b978bd722342d(l, lid0, t216, x16, x42);
							}
							x44 = t217;
							let t223 = splat(8u32);
							let t224 = t223 * x43;
							let t225 = x44 + t224;
							let t226 = ix_on(t216, t225);
							x45 = ld_u64(x16 as *const u8, t226, 1);
							let t227: R<4>;
							let t228 = bits(&t216);
							if t228.count_ones() <= 2 {
								let t229 = words2(x42);
								let mut t230 = [0u32; 16];
								let mut t231 = t228;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = ib6414780d23e81f7(l, lid0, splat(u32::MAX), x16, t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[8 + j] = (t233 >> 32) as u32;
								}
								t227 = regs4(t230);
							} else {
								t227 = i116a03d3368ed976(l, lid0, t216, x16, x42);
							}
							x46 = x45 + t227;
							let t234 = splat(5u32);
							let t235 = t234 + x21;
							let t236 = ix_on(t216, t235);
							let t237 = arg1 as *const u32;
							let mut t238 = Z2;
							let t239 = words2(t236);
							t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
							let t240: R<4>;
							let t241 = bits(&t216);
							if t241.count_ones() <= 2 {
								let t242 = words2(t238);
								let mut t243 = [0u32; 16];
								let mut t244 = t241;
								while t244 != 0 {
									let j = t244.trailing_zeros() as usize;
									t244 &= t244 - 1;
									let t245 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t242[j]);
									let t246: u64 = t245 as usize as u64;
									t243[j] = t246 as u32;
									t243[8 + j] = (t246 >> 32) as u32;
								}
								t240 = regs4(t243);
							} else {
								let t247 = splat64(arg0 as usize as u64);
								t240 = i09ae6b003498f218(l, lid0, t216, t247, t238);
							}
							x47 = t240;
							let t248 = addrs_w(x47, t216);
							x48 = 0u32;
							loop {
								if !(x48 < 2u32) { break; }
								let mut t249 = Z2;
								let t250: R<4>;
								if ((x48) == (0u32)) {
									t250 = x45;
								} else {
									t250 = x46;
								}
								x49 = t250;
								let t251 = eq64(x49, splat64(0i64 as u64));
								let t252 = t216 & t251;
								if any(&t252) {
									t249 = t249 | t252;
								}
								let t253: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t216[r], live[r]), t249[r])));
								if any(&t253) {
									x50 = 0u32;
									let mut t254 = t253;
									loop {
										let t255 = splat(x50);
										let t256 = clt_r(t255, x43);
										t254 = t254 & t256;
										if !any(&t254) { break; }
										let t257 = splat(8u32.wrapping_mul(x50));
										let t258 = x44 + t257;
										let t259 = ix_on(t254, t258);
										let t260 = ld_u64(x16 as *const u8, t259, 1);
										let t261 = bits(&t254);
										if t261.count_ones() <= 2 {
											let t262 = words4(x47);
											let t263 = words2(x23);
											let t264 = words4(t260);
											let mut t265 = t261;
											while t265 != 0 {
												let j = t265.trailing_zeros() as usize;
												t265 &= t265 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t262[8 + j] as u64) << 32 | t262[j] as u64) as usize as *const u8, t263[j], x50, ((t264[8 + j] as u64) << 32 | t264[j] as u64) as i64);
											}
										} else {
											let t266 = splat(x50);
											i7c9459bd73b0d288(l, lid0, t254, x47, x23, t266, t260);
										}
										let t267 = t254 & live;
										let t268 = x50;
										x50 = x50.wrapping_add(1u32);
									}
									let t269 = bits(&t253);
									if t269.count_ones() <= 2 {
										let t270 = words4(x47);
										let t271 = words2(x23);
										let t272 = words2(x43);
										let t273 = words4(x49);
										let mut t274 = t269;
										while t274 != 0 {
											let j = t274.trailing_zeros() as usize;
											t274 &= t274 - 1;
											ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t270[8 + j] as u64) << 32 | t270[j] as u64) as usize as *const u8, t271[j], t272[j], ((t273[8 + j] as u64) << 32 | t273[j] as u64) as i64);
										}
									} else {
										i7c9459bd73b0d288(l, lid0, t253, x47, x23, x43, x49);
									}
									let t275: i32;
									if ((x48) == (0u32)) {
										t275 = -1i32;
									} else {
										t275 = 1i32;
									}
									let t276 = splat(t275 as u32);
									ibb48788fdacf9211(l, lid0, t253, x47, x23, t276);
									let t277 = x23;
									x23 = x23 - t253;
								}
								let t278 = x48;
								x48 = x48.wrapping_add(1u32);
							}
							live = live & !t216;
						}
					}
					if any(&live) {
						let t279 = i455e74f9c43bc077(l, lid0, live, x11, x14, x15, t0, x18);
						let t280 = splat(4294967295u32);
						let t281 = cne_r(t279, t280);
						let t282 = live & t281;
						if any(&t282) {
							x51 = ibdf06bcf656ee879(l, lid0, t282, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
							let t283 = ceq_r(x51, t280);
							let t284 = t282 & t283;
							{
								live = live & !t284;
							}
							let t285 = t282 & live;
							if any(&t285) {
								let t286 = splat(4u32);
								let t287 = t286 * x51;
								let t288 = splat(2u32);
								let t289 = t287 + t288;
								let t290 = t286 * t289;
								let t291 = splat(384u32);
								let t292 = t291 + t290;
								let t293 = ix_on(t285, t292);
								let t294 = ld_u32(x16 as *const u8, t293, 1);
								x52 = cat_w(lo(t294), Z2);
								let t295 = t286 * x51;
								let t296 = splat(1u32);
								let t297 = t295 + t296;
								let t298 = t286 * t297;
								let t299 = t291 + t298;
								let t300 = ix_on(t285, t299);
								let t301 = ld_u32(x16 as *const u8, t300, 1);
								let t302 = sx64(t301);
								x53 = x52 + t302;
								let t303 = cne_r(x23, t29);
								let t304 = splat(268435454u32);
								let t305 = cne_r(x23, t304);
								let t306 = t303 & t305;
								let t307 = t285 & t306;
								if any(&t307) {
									let t308 = splat(5u32);
									let t309 = t308 + x21;
									let t310 = ix_on(t307, t309);
									let t311 = arg1 as *const u32;
									let mut t312 = Z2;
									let t313 = words2(t310);
									t312 = ldj_u32(|j| t311.add(t313[j] as usize) as *const u8);
									let t314: R<4>;
									let t315 = bits(&t307);
									if t315.count_ones() <= 2 {
										let t316 = words2(t312);
										let mut t317 = [0u32; 16];
										let mut t318 = t315;
										while t318 != 0 {
											let j = t318.trailing_zeros() as usize;
											t318 &= t318 - 1;
											let t319 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t316[j]);
											let t320: u64 = t319 as usize as u64;
											t317[j] = t320 as u32;
											t317[8 + j] = (t320 >> 32) as u32;
										}
										t314 = regs4(t317);
									} else {
										let t321 = splat64(arg0 as usize as u64);
										t314 = i09ae6b003498f218(l, lid0, t307, t321, t312);
									}
									x54 = t314;
									let t322 = addrs_w(x54, t307);
									x55 = 0u32;
									let mut t323 = t307;
									loop {
										let t324 = splat(x55);
										let t325 = clt_r(t324, x24);
										t323 = t323 & t325;
										if !any(&t323) { break; }
										let t326 = splat(x55);
										let t327 = i0d175a8d0f7e2f69(l, lid0, t323, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t326);
										let t328 = bits(&t323);
										if t328.count_ones() <= 2 {
											let t329 = words4(x54);
											let t330 = words2(x23);
											let t331 = words4(t327);
											let mut t332 = t328;
											while t332 != 0 {
												let j = t332.trailing_zeros() as usize;
												t332 &= t332 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8, t330[j], x55, ((t331[8 + j] as u64) << 32 | t331[j] as u64) as i64);
											}
										} else {
											let t333 = splat(x55);
											i7c9459bd73b0d288(l, lid0, t323, x54, x23, t333, t327);
										}
										let t334 = t323 & live;
										let t335 = x55;
										x55 = x55.wrapping_add(1u32);
									}
									let t336 = t307 & x26;
									if any(&t336) {
										let t337 = i7fa18e168355310d(l, lid0, t336, arg0, x11, x14, t34.as_ptr(), x15, x10);
										let t338 = bits(&t336);
										if t338.count_ones() <= 2 {
											let t339 = words4(x54);
											let t340 = words2(x23);
											let t341 = words2(x24);
											let t342 = words4(t337);
											let mut t343 = t338;
											while t343 != 0 {
												let j = t343.trailing_zeros() as usize;
												t343 &= t343 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t339[8 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j], t341[j], ((t342[8 + j] as u64) << 32 | t342[j] as u64) as i64);
											}
										} else {
											i7c9459bd73b0d288(l, lid0, t336, x54, x23, x24, t337);
										}
									}
									let t344 = eq64(x52, splat64(0i64 as u64));
									let mut t345 = Z2;
									let t346 = t307 & t344;
									let t347 = t307 & !t344;
									{
										let t348 = splat(1i32 as u32);
										t345 = bsl_r(t346, t348, t345);
									}
									{
										let t349 = splat((-1i32) as u32);
										t345 = bsl_r(t347, t349, t345);
									}
									ibb48788fdacf9211(l, lid0, t307, x54, x23, t345);
								}
								let t350 = t286 * x51;
								let t351 = t350 + t12;
								let t352 = t286 * t351;
								let t353 = t291 + t352;
								let t354 = ix_on(t285, t353);
								x56 = ld_u32(x16 as *const u8, t354, 1);
								let t355 = eq64(x52, x53);
								let t356 = ceq_r(x56, t29);
								let t357 = t355 | t356;
								let t358 = t285 & t357;
								{
									live = live & !t358;
								}
								let t359 = t285 & live;
								if any(&t359) {
									let t360: R<2>;
									let t361 = bits(&t359);
									if t361.count_ones() <= 2 {
										let mut t362 = [0u32; 8];
										let mut t363 = t361;
										while t363 != 0 {
											let j = t363.trailing_zeros() as usize;
											t363 &= t363 - 1;
											let t364 = ied187649d4a26a23(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
											t362[j] = vgetq_lane_u32::<0>(t364[0]);
										}
										t360 = regs2(t362);
									} else {
										t360 = i5a5e9421b525b481(l, lid0, t359, x11, x14, x15, x10, x18);
									}
									let t365 = splat(5u32);
									let t366 = t365 + t360;
									let t367 = ix_on(t359, t366);
									let t368 = arg1 as *const u32;
									let mut t369 = Z2;
									let t370 = words2(t367);
									t369 = ldj_u32(|j| t368.add(t370[j] as usize) as *const u8);
									let t371: R<4>;
									let t372 = bits(&t359);
									if t372.count_ones() <= 2 {
										let t373 = words2(t369);
										let mut t374 = [0u32; 16];
										let mut t375 = t372;
										while t375 != 0 {
											let j = t375.trailing_zeros() as usize;
											t375 &= t375 - 1;
											let t376 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t373[j]);
											let t377: u64 = t376 as usize as u64;
											t374[j] = t377 as u32;
											t374[8 + j] = (t377 >> 32) as u32;
										}
										t371 = regs4(t374);
									} else {
										let t378 = splat64(arg0 as usize as u64);
										t371 = i09ae6b003498f218(l, lid0, t359, t378, t369);
									}
									x57 = t371;
									let t379 = addrs_w(x57, t359);
									let t380 = lt64s(splat64(0i64 as u64), x52);
									let t381 = t359 & t380;
									if any(&t381) {
										x58 = 0u32;
										let mut t382 = t381;
										loop {
											let t383 = splat(x58);
											let t384 = clt_r(t383, x24);
											t382 = t382 & t384;
											if !any(&t382) { break; }
											let t385 = splat(x58);
											let t386 = i0d175a8d0f7e2f69(l, lid0, t382, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t385);
											let t387 = bits(&t382);
											if t387.count_ones() <= 2 {
												let t388 = words4(x57);
												let t389 = words2(x56);
												let t390 = words4(t386);
												let mut t391 = t387;
												while t391 != 0 {
													let j = t391.trailing_zeros() as usize;
													t391 &= t391 - 1;
													ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t388[8 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], x58, ((t390[8 + j] as u64) << 32 | t390[j] as u64) as i64);
												}
											} else {
												let t392 = splat(x58);
												i7c9459bd73b0d288(l, lid0, t382, x57, x56, t392, t386);
											}
											let t393 = t382 & live;
											let t394 = x58;
											x58 = x58.wrapping_add(1u32);
										}
										let t395 = bits(&t381);
										if t395.count_ones() <= 2 {
											let t396 = words4(x57);
											let t397 = words2(x56);
											let t398 = words2(x24);
											let t399 = words4(x52);
											let mut t400 = t395;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t396[8 + j] as u64) << 32 | t396[j] as u64) as usize as *const u8, t397[j], t398[j], ((t399[8 + j] as u64) << 32 | t399[j] as u64) as i64);
											}
										} else {
											i7c9459bd73b0d288(l, lid0, t381, x57, x56, x24, x52);
										}
										let t401 = splat((-1i32) as u32);
										ibb48788fdacf9211(l, lid0, t381, x57, x56, t401);
										let t402 = x56;
										x56 = x56 - t381;
									}
									let t403 = lt64s(splat64(0i64 as u64), x53);
									let t404 = t359 & t403;
									if any(&t404) {
										x59 = 0u32;
										let mut t405 = t404;
										loop {
											let t406 = splat(x59);
											let t407 = clt_r(t406, x24);
											t405 = t405 & t407;
											if !any(&t405) { break; }
											let t408 = splat(x59);
											let t409 = i0d175a8d0f7e2f69(l, lid0, t405, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t408);
											let t410 = bits(&t405);
											if t410.count_ones() <= 2 {
												let t411 = words4(x57);
												let t412 = words2(x56);
												let t413 = words4(t409);
												let mut t414 = t410;
												while t414 != 0 {
													let j = t414.trailing_zeros() as usize;
													t414 &= t414 - 1;
													ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j], x59, ((t413[8 + j] as u64) << 32 | t413[j] as u64) as i64);
												}
											} else {
												let t415 = splat(x59);
												i7c9459bd73b0d288(l, lid0, t405, x57, x56, t415, t409);
											}
											let t416 = t405 & live;
											let t417 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t418 = bits(&t404);
										if t418.count_ones() <= 2 {
											let t419 = words4(x57);
											let t420 = words2(x56);
											let t421 = words2(x24);
											let t422 = words4(x53);
											let mut t423 = t418;
											while t423 != 0 {
												let j = t423.trailing_zeros() as usize;
												t423 &= t423 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t419[8 + j] as u64) << 32 | t419[j] as u64) as usize as *const u8, t420[j], t421[j], ((t422[8 + j] as u64) << 32 | t422[j] as u64) as i64);
											}
										} else {
											i7c9459bd73b0d288(l, lid0, t404, x57, x56, x24, x53);
										}
										let t424 = splat(1i32 as u32);
										ibb48788fdacf9211(l, lid0, t404, x57, x56, t424);
									}
									live = live & !t359;
								}
							}
						}
						if any(&live) {
							let t425 = ceq_r(x23, t29);
							let t426 = live & t425;
							{
								live = live & !t426;
							}
							if any(&live) {
								let t427 = splat64(x15 as usize as u64);
								let t428 = splat(2u32);
								let t429 = i3440cf059c1b5924(l, lid0, live, t427, t0, t428);
								let t430 = ix_on(live, t429);
								x60 = ld_u32(x15 as *const u8, t430, 1);
								let t431 = ibd4cbb44d4f2d2e3(l, lid0, live, x11, x14, x15, t0, x18, x19);
								x61 = i4b3876089d034568(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t431, x18, x19);
								let t432 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
								x62 = x26 & t432;
								let t433 = live & x62;
								if any(&t433) {
									let t434 = i03431faa382ddd0a(l, lid0, t433, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x63.as_mut_ptr() as *const u8, 0u32);
								}
								let t435 = splat(0i32 as u32);
								let t436: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x60[r]), vreinterpretq_s32_u32(t435[r]))));
								let t437 = live & t436;
								if any(&t437) {
									let t438: R<4>;
									let t439 = bits(&t437);
									if t439.count_ones() <= 2 {
										let mut t440 = [0u32; 16];
										let mut t441 = t439;
										while t441 != 0 {
											let j = t441.trailing_zeros() as usize;
											t441 &= t441 - 1;
											let t442 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t443: u64 = t442 as usize as u64;
											t440[j] = t443 as u32;
											t440[8 + j] = (t443 >> 32) as u32;
										}
										t438 = regs4(t440);
									} else {
										let t444 = if760e5411abc21d8(l, lid0, t437, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										t438 = splat64(t444 as usize as u64);
									}
									x64 = t438;
									let t445 = addrs_w(x64, t437);
									x65 = i148f3f6f9b9f2cf3(l, lid0, t437, arg0, x14, x16, x61, x24, x20);
									let t446 = splat(8u32);
									let t447 = t446 * x23;
									let t448 = t447 + t23;
									let t449 = splat(4u32);
									let t450 = t449 * t448;
									let t451 = splat(480u32);
									let t452 = t451 + t450;
									let t453: R<2> = lo(t452);
									let t454 = x64 + cat_w(t453, Z2);
									sta_u32(t454, t437, x20);
									let t455 = t446 * x23;
									let t456 = splat(1u32);
									let t457 = t455 + t456;
									let t458 = t449 * t457;
									let t459 = t451 + t458;
									let t460: R<2> = lo(t459);
									let t461 = x64 + cat_w(t460, Z2);
									sta_u32(t461, t437, x65);
									let t462 = t446 * x23;
									let t463 = t462 + t428;
									let t464 = t449 * t463;
									let t465 = t451 + t464;
									let t466: R<2> = lo(t465);
									let t467 = x64 + cat_w(t466, Z2);
									sta_u32(t467, t437, t23);
									let t468 = t446 * x23;
									let t469 = t468 + t12;
									let t470 = t449 * t469;
									let t471 = t451 + t470;
									let t472: R<2> = lo(t471);
									let t473 = x64 + cat_w(t472, Z2);
									sta_u32(t473, t437, t29);
									let mut t474 = Z2;
									let t475 = t437 & x62;
									let t476 = t437 & !x62;
									if any(&t475) {
										let t477: R<2>;
										let t478 = bits(&t475);
										if t478.count_ones() <= 2 {
											let t479 = words2(x20);
											let mut t480 = [0u32; 8];
											let mut t481 = t478;
											while t481 != 0 {
												let j = t481.trailing_zeros() as usize;
												t481 &= t481 - 1;
												let t482 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t479[j], 2u32);
												t480[j] = t482;
											}
											t477 = regs2(t480);
										} else {
											let t483 = splat64(x14 as usize as u64);
											t477 = iac98e9ce7091c25a(l, lid0, t475, t483, x20, 2u32);
										}
										let t484: R<2>;
										let t485 = bits(&t475);
										if t485.count_ones() <= 2 {
											let t486 = words2(x20);
											let mut t487 = [0u32; 8];
											let mut t488 = t485;
											while t488 != 0 {
												let j = t488.trailing_zeros() as usize;
												t488 &= t488 - 1;
												let t489 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t486[j], 1u32);
												t487[j] = t489;
											}
											t484 = regs2(t487);
										} else {
											let t490 = splat64(x14 as usize as u64);
											t484 = iac98e9ce7091c25a(l, lid0, t475, t490, x20, 1u32);
										}
										let t491 = t484 - t456;
										let t492 = splat64(arg0 as usize as u64);
										let t493 = ia4c7ba2e38eb0621(l, lid0, t475, t492, t477, x65, t491);
										let t494: R<2> = lo(t493);
										t474 = bsl_r(t475, t494, t474);
									}
									{
										t474 = bsl_r(t476, t23, t474);
									}
									let t495 = t446 * x23;
									let t496 = t495 + t449;
									let t497 = t449 * t496;
									let t498 = t451 + t497;
									let t499: R<2> = lo(t498);
									let t500 = x64 + cat_w(t499, Z2);
									sta_u32(t500, t437, t474);
									let mut t501 = Z2;
									let t502 = t437 & x62;
									let t503 = t437 & !x62;
									{
										t501 = bsl_r(t502, t456, t501);
									}
									{
										t501 = bsl_r(t503, t23, t501);
									}
									let t504 = t446 * x23;
									let t505 = splat(5u32);
									let t506 = t504 + t505;
									let t507 = t449 * t506;
									let t508 = t451 + t507;
									let t509: R<2> = lo(t508);
									let t510 = x64 + cat_w(t509, Z2);
									sta_u32(t510, t437, t501);
									let t511 = t446 * x23;
									let t512 = t511 + t16;
									let t513 = t449 * t512;
									let t514 = t451 + t513;
									let t515: R<2> = lo(t514);
									let t516 = x64 + cat_w(t515, Z2);
									sta_u32(t516, t437, t23);
									let t517 = t446 * x23;
									let t518 = splat(7u32);
									let t519 = t517 + t518;
									let t520 = t449 * t519;
									let t521 = t451 + t520;
									let t522: R<2> = lo(t521);
									let t523 = x64 + cat_w(t522, Z2);
									sta_u32(t523, t437, t23);
									let t524 = t437 & x62;
									if any(&t524) {
										let t525: R<4>;
										let t526 = bits(&t524);
										if t526.count_ones() <= 2 {
											let mut t527 = [0u32; 16];
											let mut t528 = t526;
											while t528 != 0 {
												let j = t528.trailing_zeros() as usize;
												t528 &= t528 - 1;
												let t529 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t530: u64 = t529 as usize as u64;
												t527[j] = t530 as u32;
												t527[8 + j] = (t530 >> 32) as u32;
											}
											t525 = regs4(t527);
										} else {
											let t531 = if760e5411abc21d8(l, lid0, t524, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t525 = splat64(t531 as usize as u64);
										}
										let t532: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vdupq_n_s32((28u32 & 31) as i32))));
										let t533 = splat(2147483648u32);
										let t534 = t533 | t532;
										let t535 = x23 + t456;
										let t536 = t534 | t535;
										let t537 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										ie9944fc805caf299(l, lid0, t524, arg0, x14, t34.as_ptr(), t525, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t537, t536);
									}
									live = live & !t437;
								}
								if any(&live) {
									let t538 = splat(5u32);
									let t539 = t538 + x21;
									let t540 = ix_on(live, t539);
									let t541 = arg1 as *const u32;
									let mut t542 = Z2;
									let t543 = words2(t540);
									t542 = ldj_u32(|j| t541.add(t543[j] as usize) as *const u8);
									let t544 = splat64(arg0 as usize as u64);
									x66 = i09ae6b003498f218(l, lid0, live, t544, t542);
									let t545 = addrs_w(x66, live);
									x67 = 0u32;
									let mut t546 = live;
									loop {
										let t547 = splat(x67);
										let t548 = clt_r(t547, x24);
										t546 = t546 & t548;
										if !any(&t546) { break; }
										let t549 = splat(x67);
										let t550 = i0d175a8d0f7e2f69(l, lid0, t546, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t549);
										let t551 = bits(&t546);
										if t551.count_ones() <= 2 {
											let t552 = words4(x66);
											let t553 = words2(x23);
											let t554 = words4(t550);
											let mut t555 = t551;
											while t555 != 0 {
												let j = t555.trailing_zeros() as usize;
												t555 &= t555 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t552[8 + j] as u64) << 32 | t552[j] as u64) as usize as *const u8, t553[j], x67, ((t554[8 + j] as u64) << 32 | t554[j] as u64) as i64);
											}
										} else {
											let t556 = splat(x67);
											i7c9459bd73b0d288(l, lid0, t546, x66, x23, t556, t550);
										}
										let t557 = t546 & live;
										let t558 = x67;
										x67 = x67.wrapping_add(1u32);
									}
									let t559 = live & x26;
									if any(&t559) {
										let t560 = splat(4u32);
										let t561 = t560 * x61;
										let t562 = t561 + t428;
										let t563 = t560 * t562;
										let t564 = splat(384u32);
										let t565 = t564 + t563;
										let t566 = ix_on(t559, t565);
										let t567 = ld_u32(x16 as *const u8, t566, 1);
										let t568 = t280 - t567;
										let t569 = bits(&t559);
										if t569.count_ones() <= 2 {
											let t570 = words4(x66);
											let t571 = words2(x23);
											let t572 = words2(x24);
											let t573 = words2(t568);
											let mut t574 = t569;
											while t574 != 0 {
												let j = t574.trailing_zeros() as usize;
												t574 &= t574 - 1;
												ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t570[8 + j] as u64) << 32 | t570[j] as u64) as usize as *const u8, t571[j], t572[j], ((t573[j] as usize).wrapping_mul(1) as u64) as i64);
											}
										} else {
											let t575 = cat_w(lo(t568), Z2);
											i7c9459bd73b0d288(l, lid0, t559, x66, x23, x24, t575);
										}
									}
									ibb48788fdacf9211(l, lid0, live, x66, x23, x60);
									let t576 = live & x62;
									if any(&t576) {
										let t577: R<4>;
										let t578 = bits(&t576);
										if t578.count_ones() <= 2 {
											let mut t579 = [0u32; 16];
											let mut t580 = t578;
											while t580 != 0 {
												let j = t580.trailing_zeros() as usize;
												t580 &= t580 - 1;
												let t581 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t582: u64 = t581 as usize as u64;
												t579[j] = t582 as u32;
												t579[8 + j] = (t582 >> 32) as u32;
											}
											t577 = regs4(t579);
										} else {
											let t583 = if760e5411abc21d8(l, lid0, t576, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t577 = splat64(t583 as usize as u64);
										}
										let t584 = i148f3f6f9b9f2cf3(l, lid0, t576, arg0, x14, x16, x61, x24, x20);
										let t585 = cne_r(t584, t280);
										let t586: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vdupq_n_s32((28u32 & 31) as i32))));
										let t587 = splat(1u32);
										let t588 = x23 + t587;
										let t589 = t586 | t588;
										ie9944fc805caf299(l, lid0, t576, arg0, x14, t34.as_ptr(), t577, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t585, t589);
									}
									let t590: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x60[r]), vreinterpretq_s32_u32(t435[r]))));
									let t591 = x62 & t590;
									let t592 = live & t591;
									{
										let t593: R<4>;
										let t594 = bits(&t592);
										if t594.count_ones() <= 2 {
											let mut t595 = [0u32; 16];
											let mut t596 = t594;
											while t596 != 0 {
												let j = t596.trailing_zeros() as usize;
												t596 &= t596 - 1;
												let t597 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t598: u64 = t597 as usize as u64;
												t595[j] = t598 as u32;
												t595[8 + j] = (t598 >> 32) as u32;
											}
											t593 = regs4(t595);
										} else {
											let t599 = if760e5411abc21d8(l, lid0, t592, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t593 = splat64(t599 as usize as u64);
										}
										let t600: R<4>;
										let t601 = bits(&t592);
										if t601.count_ones() <= 2 {
											let mut t602 = [0u32; 16];
											let mut t603 = t601;
											while t603 != 0 {
												let j = t603.trailing_zeros() as usize;
												t603 &= t603 - 1;
												let t604 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t605: u64 = t604 as usize as u64;
												t602[j] = t605 as u32;
												t602[8 + j] = (t605 >> 32) as u32;
											}
											t600 = regs4(t602);
										} else {
											let t606 = if760e5411abc21d8(l, lid0, t592, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t600 = splat64(t606 as usize as u64);
										}
										let t607 = t600 + splat64(360u64);
										let t608 = lda_u32(t607, t592);
										i2889758599c467db(l, lid0, t592, t593, t608, x21, x66, x23);
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `enc_choice`.
#[inline]
pub(super) unsafe fn i8ed4cd35410265be(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = i5818e9d9f297462b(l, lid0, live, x0, x1);
	let t1 = ib4940f469f105292(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i3e465b6921b1ab87(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `phase_ixoffs`.
pub(super) unsafe fn i8ed4fdab4c5b9d61(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(228usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0.wrapping_add(1u32)).unwrap_or(0);
	x6 = x4.checked_rem(a0.wrapping_add(1u32)).unwrap_or(0);
	x7 = i7742afe5b101574c(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = i484e05a42db164fa(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = 0u32;
	x9 = a1;
	loop {
		if !(x8 < x9) { break; }
		x10 = x8.wrapping_add(x9).checked_div(2u32).unwrap_or(0);
		x11 = (a2.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x5.wrapping_mul(a1).wrapping_add(x10))) as u64) as usize) as *const u32).read_unaligned();
		if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6)) {
			x8 = x10.wrapping_add(1u32);
		} else {
			x9 = x10;
		}
	}
	let t1 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(32u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(x8);
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `layer_kills`.
pub(super) unsafe fn ia3cf6bbf7dca794f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i56466bfb43af4237(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			let t17 = splat64(a1 as usize as u64);
			let t18 = splat(5u32);
			t10 = i70f3ea17705bc53e(l, lid0, live, t17, x3, t18);
		}
		let t19: R<2> = lo(t10);
		x4 = t4 + t19;
		let t20: R<4>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x3);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a1, t22[j], 3u32);
				let t26: u64 = t25 as u64;
				t23[j] = t26 as u32;
				t23[8 + j] = (t26 >> 32) as u32;
			}
			t20 = regs4(t23);
		} else {
			let t27 = splat64(a1 as usize as u64);
			let t28 = splat(3u32);
			t20 = i70f3ea17705bc53e(l, lid0, live, t27, x3, t28);
		}
		x5 = lo(t20);
		x6 = x4;
		x7 = x4 + x5;
		let mut t29 = live;
		loop {
			let t30 = clt_r(x6, x7);
			t29 = t29 & t30;
			if !any(&t29) { break; }
			let t31 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
			i15decf39bf45a7f9(l, lid0, t29, a2, 1u32);
			let t32: R<4>;
			let t33 = bits(&t29);
			if t33.count_ones() <= 2 {
				let t34 = words2(x8);
				let mut t35 = [0u32; 16];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a0, t34[j], 1u32);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t32 = regs4(t35);
			} else {
				let t39 = splat64(a0 as usize as u64);
				let t40 = splat(1u32);
				t32 = i70f3ea17705bc53e(l, lid0, t29, t39, x8, t40);
			}
			let t41: R<2> = lo(t32);
			let t42 = clt_r(t41, x2);
			let t43 = t29 & t42;
			{
				let t44 = splat(1u32);
				let t45 = x8 + t44;
				x6 = bsl_r(t43, t45, x6);
			}
			let t46 = t29 & !t42;
			{
				x7 = bsl_r(t46, x8, x7);
			}
		}
		let t47 = x4 + x5;
		let t48 = clt_r(x6, t47);
		let t49 = live & t48;
		let mut t50: R<2> = t48;
		if any(&t49) {
			let t51: R<4>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = words2(x6);
				let mut t54 = [0u32; 16];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i437f47d9818a894f(l, lid0, splat(u32::MAX), a0, t53[j], 1u32);
					let t57: u64 = t56 as u64;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t51 = regs4(t54);
			} else {
				let t58 = splat64(a0 as usize as u64);
				let t59 = splat(1u32);
				t51 = i70f3ea17705bc53e(l, lid0, t49, t58, x6, t59);
			}
			let t60: R<2> = lo(t51);
			let t61 = ceq_r(t60, x2);
			t50 = bsl_r(t49, t61, t50);
		}
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_column`.
pub(super) unsafe fn ia3ea3b873bcc775e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: u32, x4: R<2>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 40u32);
	let t1 = x4 * t0;
	let t2 = ie16b821807da19cd(l, lid0, live, x0, &mut (*x1), x2, 0u32);
	x5 = t1 + t2;
	if ((x3) == (0u32)) {
		res = x5;
		return res;
	}
	let t3 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	x6 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1024u32))));
	let t6 = ie16b821807da19cd(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t7 = x6 * t6;
	res = x5 + t7;
	return res;
}

/// `own_hash`.
pub(super) unsafe fn ia4014304c3745dd9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<4> {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5: R<4>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words2(x1);
			let t8 = words2(x2);
			let t9 = words2(t4);
			let mut t10 = [0u32; 16];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i5fe2aa3bcc5367a4(l, lid0, splat(u32::MAX), x0, t7[j], t8[j], t9[j]);
				let t13: u64 = t12 as u64;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t5 = regs4(t10);
		} else {
			t5 = i7413b03e2f5626f9(l, lid0, t0, x0, x1, x2, t4);
		}
		let t14 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x5)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t5)))));
		x5 = bsl_w(t0, t14, x5);
		let t15 = t0 & live;
		let t16 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `cache_slots_at`.
#[inline]
pub(super) unsafe fn ia472937c579aa773(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn ia48b4985d15e3109(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	res = 488u32.wrapping_add(((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(344usize) as *const u32).read_unaligned().wrapping_add(((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(348usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `clif_tape_end`.
pub(super) unsafe fn ia4a757122be2d3a9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3 = ceq_r(t1, t2);
	let t4 = t3 & live;
	if any(&t4) {
		res = ic38c77929f25f67b(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	res = ic8257b48e2376b7e(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn ia4ac07dfdbc72a06(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `order_passes_again_inner`.
pub(super) unsafe fn ia4b8ecbbcb976d91(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			x29 = 0u32;
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<2>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = regs2(t10);
						t7 = t8;
					}
					let t13 = t7 & live;
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							i1f8468974e8540cf(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<2>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = ibfa0f55ce7ef2ab1(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = regs2(t18);
					x32 = t16;
					let mut t25 = Z2;
					let t26 = live & x32;
					let t27 = live & !x32;
					{
						let t28 = splat(1u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						t25 = bsl_r(t27, t2, t25);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t25)[j]);
					}
					let t30 = x32 & live;
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z2;
					let t32 = live & x32;
					let t33 = live & !x32;
					if any(&t32) {
						let t34: R<2>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i9908b179fa46c113(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = regs2(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i9908b179fa46c113(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = bsl_r(t32, t34, t31);
					}
					{
						t31 = bsl_r(t33, t2, t31);
					}
					let t48 = bits(&live);
					let t49 = words2(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						i1f8468974e8540cf(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_tape_first_child`.
pub(super) unsafe fn ia528856104830f64(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words4(x2);
			let t10 = words2(x3);
			let mut t11 = [0u32; 8];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ia311b54f0082458d(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = regs2(t11);
		} else {
			t5 = icb157fc32cebf658(l, lid0, t4, x0, x1, x2, x3);
		}
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words4(x1);
			let t18 = words4(x2);
			let t19 = words2(x3);
			let mut t20 = [0u32; 8];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ie9a9dfeca4d97e52(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = regs2(t20);
		} else {
			t14 = ida8612da141aa901(l, lid0, live, x0, x1, x2, x3);
		}
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `k0_nodes`.
#[inline]
pub(super) unsafe fn ia56b5fefb5e57ff7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t0);
	res = (t1.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `layer_kills_n`.
#[inline]
pub(super) unsafe fn ia5ca4b6ff67040eb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3dc9be76120e6eac(l, lid0, live, a0);
	let t1 = i155e2e3d3c310fd2(l, lid0, live, a0);
	res = t0.wrapping_sub(t1);
	return res;
}

/// `rr_text`.
pub(super) unsafe fn ia5e1fb37fb17acf3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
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
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x2_8 = i8f89adfcd6355525(l, lid0, live, t6, t7, t11, x1);
	let t12 = x0 + splat64(8u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
	let t15 = x0 + splat64(32u64);
	let t16: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t17 = x0 + splat64(8u64);
	let t18: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	x2_12 = ia4a757122be2d3a9(l, lid0, live, t14, t15, t19, x1);
	x2_16 = 0i32 != 0;
	let mut t20 = [[0u8; 24]; 8];
	let t21 = words4(x2_0);
	let t22 = words2(x2_8);
	let t23 = words2(x2_12);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t20[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t20[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t20[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t20[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `work_of`.
pub(super) unsafe fn ia6023b791ea6df9c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id485d043f084d5f2(l, lid0, live, 552u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `text_next`.
pub(super) unsafe fn ia6171bf9a68eb3bc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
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
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = i1cec1fe8c32c9657(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `delta_stopped`.
#[inline]
pub(super) unsafe fn ia64281cdbdba3f28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `own_same`.
pub(super) unsafe fn ia66bafd1c5076b4a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8, x5: u32) -> bool {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x6 = 0u32;
	't0: loop {
		if !(x6 < x5) { break; }
		let t1 = i5fe2aa3bcc5367a4(l, lid0, live, x0, x1, x2, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t2 = i5fe2aa3bcc5367a4(l, lid0, live, x0, x1, x3, (x4.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		if ((t1) != (t2)) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ia6ab91aa32e2771b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i16ad45431343ae58(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `clif_tape_parent`.
pub(super) unsafe fn ia759d25b067ec077(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = ibe5ddeabef3e32cd(l, lid0, x0, x1, x2, x3);
		return res;
	}
	let t0 = i70d4e375ca46d6e0(l, lid0, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `src_cmp`.
pub(super) unsafe fn ia769f108a81fbedd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = ia3b1b984ff61bdd8(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t4, 208);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = i65e925e202d07878(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i65e925e202d07878(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = t0 & t7;
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				let t13 = splat((-1i32) as u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = live & !t8;
		}
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = bsl_r(live, t17, res);
		live = live & !live;
	}
	res
}

/// `row_is`.
pub(super) unsafe fn ia8000486794b2103(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	x5 = ia3b1b984ff61bdd8(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = i958257f6ada14a24(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i65e925e202d07878(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8 = t0 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		let t10 = t0 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `runs_set`.
#[inline]
pub(super) unsafe fn ia8276a87e970ddf6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i64) {
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		(x0.wrapping_add(x4.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *mut i64).write_unaligned(x3);
	} else {
		(x0.wrapping_add(x4.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x3 as i32);
	}
}

/// `clif_f17_end_stated`.
#[inline]
pub(super) unsafe fn ia83487d291fabe93(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i14eb3969e85831a7(l, lid0, live, x0, x1, x2, x3);
	let t1 = i3e8ca2562435ad1b(l, lid0, live, x0, x1, x2, x3);
	res = t0 + t1;
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn ia9526baa863f6ee2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i3f505f35f6f2e1c1(l, lid0, live, x0, x1, x2, 2u32, x3);
	res = t0 as u32;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn ia975eaf03ed686b6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 208);
	let t5 = t4 + splat64(8u64);
	let t6 = x1 - splat64(1u64);
	let t7 = t6 * splat64(32u64);
	x2 = t5 + t7;
	let t8 = addrs_w(x2, live);
	let t9 = eq64(x1, splat64(0u64));
	let t10 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t11 = splat(4294967295u32);
	let t12 = cne_r(t10, t11);
	let t13 = t9 | t12;
	let t14 = t13 & live;
	if any(&t14) {
		res = splat64(0u64);
		return res;
	}
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t15, 208);
	let t17 = t16 + splat64(0u64.wrapping_mul(4u64));
	let t18 = lda_u32(t17, live);
	let t19 = x2 + splat64(16u64);
	let t20: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
	let t21 = ldj_u64(|j| (t20[j] as *const u8) as *const u8);
	let t22 = shr64(t21, 32u64 as u32);
	let t23: R<2> = lo(t22);
	let t24 = ceq_r(t18, t23);
	let mut t25 = Z4;
	let t26 = live & t24;
	let t27 = live & !t24;
	if any(&t26) {
		let t28 = ix_on(t26, t0);
		let t29 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t28, 208);
		let t30 = ix_on(t26, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t30, 208);
		let t32 = t31 + splat64(1u64.wrapping_mul(4u64));
		let t33 = lda_u32(t32, t26);
		let t34: R<2> = lo(t33);
		let t35 = t29 - cat_w(t34, Z2);
		t25 = bsl_w(t26, t35, t25);
	}
	if any(&t27) {
		let t36 = ix_on(t27, t0);
		let t37 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t36, 208);
		let t38 = t37 + splat64(0u64.wrapping_mul(4u64));
		let t39 = lda_u32(t38, t27);
		let t40 = Z2;
		let t41 = ceq_r(t39, t40);
		let mut t42 = Z4;
		let t43 = t27 & t41;
		let t44 = t27 & !t41;
		{
			let t45 = splat64(0u64);
			t42 = bsl_w(t43, t45, t42);
		}
		if any(&t44) {
			let t46 = ix_on(t44, t0);
			let t47 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t46, 208);
			let t48 = t47 + splat64(2u64.wrapping_mul(4u64));
			let t49 = lda_u32(t48, t44);
			let t50 = x2 + splat64(16u64);
			let t51: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
			let t52 = ldj_u64(|j| (t51[j] as *const u8) as *const u8);
			let t53 = shr64(t52, 32u64 as u32);
			let t54: R<2> = lo(t53);
			let t55 = ceq_r(t49, t54);
			let mut t56 = Z4;
			let t57 = t44 & t55;
			let t58 = t44 & !t55;
			if any(&t57) {
				let t59 = ix_on(t57, t0);
				let t60 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t59, 208);
				let t61 = ix_on(t57, t0);
				let t62 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t61, 208);
				let t63 = t62 + splat64(3u64.wrapping_mul(4u64));
				let t64 = lda_u32(t63, t57);
				let t65: R<2> = lo(t64);
				let t66 = t60 - cat_w(t65, Z2);
				t56 = bsl_w(t57, t66, t56);
			}
			if any(&t58) {
				let t67 = ix_on(t58, t0);
				let t68 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t67, 208);
				let t69 = t68 + splat64(2u64.wrapping_mul(4u64));
				let t70 = lda_u32(t69, t58);
				let t71 = ceq_r(t70, t40);
				let mut t72 = Z4;
				let t73 = t58 & t71;
				let t74 = t58 & !t71;
				{
					let t75 = splat64(0u64);
					t72 = bsl_w(t73, t75, t72);
				}
				if any(&t74) {
					let t76 = ix_on(t74, t0);
					let t77 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t76, 208);
					let t78 = t77 + splat64(4u64.wrapping_mul(4u64));
					let t79 = lda_u32(t78, t74);
					let t80 = x2 + splat64(16u64);
					let t81: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
					let t82 = ldj_u64(|j| (t81[j] as *const u8) as *const u8);
					let t83 = shr64(t82, 32u64 as u32);
					let t84: R<2> = lo(t83);
					let t85 = ceq_r(t79, t84);
					let mut t86 = Z4;
					let t87 = t74 & t85;
					let t88 = t74 & !t85;
					if any(&t87) {
						let t89 = ix_on(t87, t0);
						let t90 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t89, 208);
						let t91 = ix_on(t87, t0);
						let t92 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t91, 208);
						let t93 = t92 + splat64(5u64.wrapping_mul(4u64));
						let t94 = lda_u32(t93, t87);
						let t95: R<2> = lo(t94);
						let t96 = t90 - cat_w(t95, Z2);
						t86 = bsl_w(t87, t96, t86);
					}
					if any(&t88) {
						let t97 = ix_on(t88, t0);
						let t98 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t97, 208);
						let t99 = t98 + splat64(4u64.wrapping_mul(4u64));
						let t100 = lda_u32(t99, t88);
						let t101 = ceq_r(t100, t40);
						let mut t102 = Z4;
						let t103 = t88 & t101;
						let t104 = t88 & !t101;
						{
							let t105 = splat64(0u64);
							t102 = bsl_w(t103, t105, t102);
						}
						if any(&t104) {
							let t106 = ix_on(t104, t0);
							let t107 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t106, 208);
							let t108 = t107 + splat64(6u64.wrapping_mul(4u64));
							let t109 = lda_u32(t108, t104);
							let t110 = x2 + splat64(16u64);
							let t111: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
							let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
							let t113 = shr64(t112, 32u64 as u32);
							let t114: R<2> = lo(t113);
							let t115 = ceq_r(t109, t114);
							let mut t116 = Z4;
							let t117 = t104 & t115;
							let t118 = t104 & !t115;
							if any(&t117) {
								let t119 = ix_on(t117, t0);
								let t120 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t119, 208);
								let t121 = ix_on(t117, t0);
								let t122 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t121, 208);
								let t123 = t122 + splat64(7u64.wrapping_mul(4u64));
								let t124 = lda_u32(t123, t117);
								let t125: R<2> = lo(t124);
								let t126 = t120 - cat_w(t125, Z2);
								t116 = bsl_w(t117, t126, t116);
							}
							if any(&t118) {
								let t127 = ix_on(t118, t0);
								let t128 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t127, 208);
								let t129 = t128 + splat64(6u64.wrapping_mul(4u64));
								let t130 = lda_u32(t129, t118);
								let t131 = ceq_r(t130, t40);
								let mut t132 = Z4;
								let t133 = t118 & t131;
								let t134 = t118 & !t131;
								{
									let t135 = splat64(0u64);
									t132 = bsl_w(t133, t135, t132);
								}
								if any(&t134) {
									let t136 = ix_on(t134, t0);
									let t137 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t136, 208);
									let t138 = t137 + splat64(8u64.wrapping_mul(4u64));
									let t139 = lda_u32(t138, t134);
									let t140 = x2 + splat64(16u64);
									let t141: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
									let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
									let t143 = shr64(t142, 32u64 as u32);
									let t144: R<2> = lo(t143);
									let t145 = ceq_r(t139, t144);
									let mut t146 = Z4;
									let t147 = t134 & t145;
									let t148 = t134 & !t145;
									if any(&t147) {
										let t149 = ix_on(t147, t0);
										let t150 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t149, 208);
										let t151 = ix_on(t147, t0);
										let t152 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t151, 208);
										let t153 = t152 + splat64(9u64.wrapping_mul(4u64));
										let t154 = lda_u32(t153, t147);
										let t155: R<2> = lo(t154);
										let t156 = t150 - cat_w(t155, Z2);
										t146 = bsl_w(t147, t156, t146);
									}
									if any(&t148) {
										let t157 = ix_on(t148, t0);
										let t158 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t157, 208);
										let t159 = t158 + splat64(8u64.wrapping_mul(4u64));
										let t160 = lda_u32(t159, t148);
										let t161 = ceq_r(t160, t40);
										let mut t162 = Z4;
										let t163 = t148 & t161;
										let t164 = t148 & !t161;
										{
											let t165 = splat64(0u64);
											t162 = bsl_w(t163, t165, t162);
										}
										if any(&t164) {
											let t166 = ix_on(t164, t0);
											let t167 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t166, 208);
											let t168 = t167 + splat64(10u64.wrapping_mul(4u64));
											let t169 = lda_u32(t168, t164);
											let t170 = x2 + splat64(16u64);
											let t171: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
											let t172 = ldj_u64(|j| (t171[j] as *const u8) as *const u8);
											let t173 = shr64(t172, 32u64 as u32);
											let t174: R<2> = lo(t173);
											let t175 = ceq_r(t169, t174);
											let mut t176 = Z4;
											let t177 = t164 & t175;
											let t178 = t164 & !t175;
											if any(&t177) {
												let t179 = ix_on(t177, t0);
												let t180 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t179, 208);
												let t181 = ix_on(t177, t0);
												let t182 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t181, 208);
												let t183 = t182 + splat64(11u64.wrapping_mul(4u64));
												let t184 = lda_u32(t183, t177);
												let t185: R<2> = lo(t184);
												let t186 = t180 - cat_w(t185, Z2);
												t176 = bsl_w(t177, t186, t176);
											}
											if any(&t178) {
												let t187 = ix_on(t178, t0);
												let t188 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t187, 208);
												let t189 = t188 + splat64(10u64.wrapping_mul(4u64));
												let t190 = lda_u32(t189, t178);
												let t191 = ceq_r(t190, t40);
												let mut t192 = Z4;
												let t193 = t178 & t191;
												let t194 = t178 & !t191;
												{
													let t195 = splat64(0u64);
													t192 = bsl_w(t193, t195, t192);
												}
												if any(&t194) {
													let t196 = ix_on(t194, t0);
													let t197 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t196, 208);
													let t198 = t197 + splat64(12u64.wrapping_mul(4u64));
													let t199 = lda_u32(t198, t194);
													let t200 = x2 + splat64(16u64);
													let t201: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
													let t202 = ldj_u64(|j| (t201[j] as *const u8) as *const u8);
													let t203 = shr64(t202, 32u64 as u32);
													let t204: R<2> = lo(t203);
													let t205 = ceq_r(t199, t204);
													let mut t206 = Z4;
													let t207 = t194 & t205;
													let t208 = t194 & !t205;
													if any(&t207) {
														let t209 = ix_on(t207, t0);
														let t210 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t209, 208);
														let t211 = ix_on(t207, t0);
														let t212 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t211, 208);
														let t213 = t212 + splat64(13u64.wrapping_mul(4u64));
														let t214 = lda_u32(t213, t207);
														let t215: R<2> = lo(t214);
														let t216 = t210 - cat_w(t215, Z2);
														t206 = bsl_w(t207, t216, t206);
													}
													if any(&t208) {
														let t217 = ix_on(t208, t0);
														let t218 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t217, 208);
														let t219 = t218 + splat64(12u64.wrapping_mul(4u64));
														let t220 = lda_u32(t219, t208);
														let t221 = ceq_r(t220, t40);
														let mut t222 = Z4;
														let t223 = t208 & t221;
														let t224 = t208 & !t221;
														{
															let t225 = splat64(0u64);
															t222 = bsl_w(t223, t225, t222);
														}
														if any(&t224) {
															let t226 = ix_on(t224, t0);
															let t227 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t226, 208);
															let t228 = t227 + splat64(14u64.wrapping_mul(4u64));
															let t229 = lda_u32(t228, t224);
															let t230 = x2 + splat64(16u64);
															let t231: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
															let t232 = ldj_u64(|j| (t231[j] as *const u8) as *const u8);
															let t233 = shr64(t232, 32u64 as u32);
															let t234: R<2> = lo(t233);
															let t235 = ceq_r(t229, t234);
															let mut t236 = Z4;
															let t237 = t224 & t235;
															let t238 = t224 & !t235;
															if any(&t237) {
																let t239 = ix_on(t237, t0);
																let t240 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t239, 208);
																let t241 = ix_on(t237, t0);
																let t242 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t241, 208);
																let t243 = t242 + splat64(15u64.wrapping_mul(4u64));
																let t244 = lda_u32(t243, t237);
																let t245: R<2> = lo(t244);
																let t246 = t240 - cat_w(t245, Z2);
																t236 = bsl_w(t237, t246, t236);
															}
															if any(&t238) {
																let t247 = ix_on(t238, t0);
																let t248 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t247, 208);
																let t249 = t248 + splat64(14u64.wrapping_mul(4u64));
																let t250 = lda_u32(t249, t238);
																let t251 = ceq_r(t250, t40);
																let mut t252 = Z4;
																let t253 = t238 & t251;
																let t254 = t238 & !t251;
																{
																	let t255 = splat64(0u64);
																	t252 = bsl_w(t253, t255, t252);
																}
																if any(&t254) {
																	let t256 = ix_on(t254, t0);
																	let t257 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t256, 208);
																	let t258 = t257 + splat64(16u64.wrapping_mul(4u64));
																	let t259 = lda_u32(t258, t254);
																	let t260 = x2 + splat64(16u64);
																	let t261: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																	let t262 = ldj_u64(|j| (t261[j] as *const u8) as *const u8);
																	let t263 = shr64(t262, 32u64 as u32);
																	let t264: R<2> = lo(t263);
																	let t265 = ceq_r(t259, t264);
																	let mut t266 = Z4;
																	let t267 = t254 & t265;
																	let t268 = t254 & !t265;
																	if any(&t267) {
																		let t269 = ix_on(t267, t0);
																		let t270 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t269, 208);
																		let t271 = ix_on(t267, t0);
																		let t272 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t271, 208);
																		let t273 = t272 + splat64(17u64.wrapping_mul(4u64));
																		let t274 = lda_u32(t273, t267);
																		let t275: R<2> = lo(t274);
																		let t276 = t270 - cat_w(t275, Z2);
																		t266 = bsl_w(t267, t276, t266);
																	}
																	if any(&t268) {
																		let t277 = ix_on(t268, t0);
																		let t278 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t277, 208);
																		let t279 = t278 + splat64(16u64.wrapping_mul(4u64));
																		let t280 = lda_u32(t279, t268);
																		let t281 = ceq_r(t280, t40);
																		let mut t282 = Z4;
																		let t283 = t268 & t281;
																		let t284 = t268 & !t281;
																		{
																			let t285 = splat64(0u64);
																			t282 = bsl_w(t283, t285, t282);
																		}
																		if any(&t284) {
																			let t286 = ix_on(t284, t0);
																			let t287 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t286, 208);
																			let t288 = t287 + splat64(18u64.wrapping_mul(4u64));
																			let t289 = lda_u32(t288, t284);
																			let t290 = x2 + splat64(16u64);
																			let t291: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																			let t292 = ldj_u64(|j| (t291[j] as *const u8) as *const u8);
																			let t293 = shr64(t292, 32u64 as u32);
																			let t294: R<2> = lo(t293);
																			let t295 = ceq_r(t289, t294);
																			let mut t296 = Z4;
																			let t297 = t284 & t295;
																			let t298 = t284 & !t295;
																			if any(&t297) {
																				let t299 = ix_on(t297, t0);
																				let t300 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t299, 208);
																				let t301 = ix_on(t297, t0);
																				let t302 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t301, 208);
																				let t303 = t302 + splat64(19u64.wrapping_mul(4u64));
																				let t304 = lda_u32(t303, t297);
																				let t305: R<2> = lo(t304);
																				let t306 = t300 - cat_w(t305, Z2);
																				t296 = bsl_w(t297, t306, t296);
																			}
																			if any(&t298) {
																				let t307 = ix_on(t298, t0);
																				let t308 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t307, 208);
																				let t309 = t308 + splat64(18u64.wrapping_mul(4u64));
																				let t310 = lda_u32(t309, t298);
																				let t311 = ceq_r(t310, t40);
																				let mut t312 = Z4;
																				let t313 = t298 & t311;
																				let t314 = t298 & !t311;
																				{
																					let t315 = splat64(0u64);
																					t312 = bsl_w(t313, t315, t312);
																				}
																				if any(&t314) {
																					let t316 = ix_on(t314, t0);
																					let t317 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t316, 208);
																					let t318 = t317 + splat64(20u64.wrapping_mul(4u64));
																					let t319 = lda_u32(t318, t314);
																					let t320 = x2 + splat64(16u64);
																					let t321: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																					let t322 = ldj_u64(|j| (t321[j] as *const u8) as *const u8);
																					let t323 = shr64(t322, 32u64 as u32);
																					let t324: R<2> = lo(t323);
																					let t325 = ceq_r(t319, t324);
																					let mut t326 = Z4;
																					let t327 = t314 & t325;
																					let t328 = t314 & !t325;
																					if any(&t327) {
																						let t329 = ix_on(t327, t0);
																						let t330 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t329, 208);
																						let t331 = ix_on(t327, t0);
																						let t332 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t331, 208);
																						let t333 = t332 + splat64(21u64.wrapping_mul(4u64));
																						let t334 = lda_u32(t333, t327);
																						let t335: R<2> = lo(t334);
																						let t336 = t330 - cat_w(t335, Z2);
																						t326 = bsl_w(t327, t336, t326);
																					}
																					if any(&t328) {
																						let t337 = ix_on(t328, t0);
																						let t338 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t337, 208);
																						let t339 = t338 + splat64(20u64.wrapping_mul(4u64));
																						let t340 = lda_u32(t339, t328);
																						let t341 = ceq_r(t340, t40);
																						let mut t342 = Z4;
																						let t343 = t328 & t341;
																						let t344 = t328 & !t341;
																						{
																							let t345 = splat64(0u64);
																							t342 = bsl_w(t343, t345, t342);
																						}
																						if any(&t344) {
																							let t346 = ix_on(t344, t0);
																							let t347 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t346, 208);
																							let t348 = t347 + splat64(22u64.wrapping_mul(4u64));
																							let t349 = lda_u32(t348, t344);
																							let t350 = x2 + splat64(16u64);
																							let t351: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																							let t352 = ldj_u64(|j| (t351[j] as *const u8) as *const u8);
																							let t353 = shr64(t352, 32u64 as u32);
																							let t354: R<2> = lo(t353);
																							let t355 = ceq_r(t349, t354);
																							let mut t356 = Z4;
																							let t357 = t344 & t355;
																							let t358 = t344 & !t355;
																							if any(&t357) {
																								let t359 = ix_on(t357, t0);
																								let t360 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t359, 208);
																								let t361 = ix_on(t357, t0);
																								let t362 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t361, 208);
																								let t363 = t362 + splat64(23u64.wrapping_mul(4u64));
																								let t364 = lda_u32(t363, t357);
																								let t365: R<2> = lo(t364);
																								let t366 = t360 - cat_w(t365, Z2);
																								t356 = bsl_w(t357, t366, t356);
																							}
																							if any(&t358) {
																								let t367 = ix_on(t358, t0);
																								let t368 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t367, 208);
																								let t369 = t368 + splat64(22u64.wrapping_mul(4u64));
																								let t370 = lda_u32(t369, t358);
																								let t371 = ceq_r(t370, t40);
																								let mut t372 = Z4;
																								let t373 = t358 & t371;
																								let t374 = t358 & !t371;
																								{
																									let t375 = splat64(0u64);
																									t372 = bsl_w(t373, t375, t372);
																								}
																								if any(&t374) {
																									let t376 = ix_on(t374, t0);
																									let t377 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t376, 208);
																									let t378 = t377 + splat64(24u64.wrapping_mul(4u64));
																									let t379 = lda_u32(t378, t374);
																									let t380 = x2 + splat64(16u64);
																									let t381: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																									let t382 = ldj_u64(|j| (t381[j] as *const u8) as *const u8);
																									let t383 = shr64(t382, 32u64 as u32);
																									let t384: R<2> = lo(t383);
																									let t385 = ceq_r(t379, t384);
																									let mut t386 = Z4;
																									let t387 = t374 & t385;
																									let t388 = t374 & !t385;
																									if any(&t387) {
																										let t389 = ix_on(t387, t0);
																										let t390 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t389, 208);
																										let t391 = ix_on(t387, t0);
																										let t392 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t391, 208);
																										let t393 = t392 + splat64(25u64.wrapping_mul(4u64));
																										let t394 = lda_u32(t393, t387);
																										let t395: R<2> = lo(t394);
																										let t396 = t390 - cat_w(t395, Z2);
																										t386 = bsl_w(t387, t396, t386);
																									}
																									if any(&t388) {
																										let t397 = ix_on(t388, t0);
																										let t398 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t397, 208);
																										let t399 = t398 + splat64(24u64.wrapping_mul(4u64));
																										let t400 = lda_u32(t399, t388);
																										let t401 = ceq_r(t400, t40);
																										let mut t402 = Z4;
																										let t403 = t388 & t401;
																										let t404 = t388 & !t401;
																										{
																											let t405 = splat64(0u64);
																											t402 = bsl_w(t403, t405, t402);
																										}
																										if any(&t404) {
																											let t406 = ix_on(t404, t0);
																											let t407 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t406, 208);
																											let t408 = t407 + splat64(26u64.wrapping_mul(4u64));
																											let t409 = lda_u32(t408, t404);
																											let t410 = x2 + splat64(16u64);
																											let t411: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																											let t412 = ldj_u64(|j| (t411[j] as *const u8) as *const u8);
																											let t413 = shr64(t412, 32u64 as u32);
																											let t414: R<2> = lo(t413);
																											let t415 = ceq_r(t409, t414);
																											let mut t416 = Z4;
																											let t417 = t404 & t415;
																											let t418 = t404 & !t415;
																											if any(&t417) {
																												let t419 = ix_on(t417, t0);
																												let t420 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t419, 208);
																												let t421 = ix_on(t417, t0);
																												let t422 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t421, 208);
																												let t423 = t422 + splat64(27u64.wrapping_mul(4u64));
																												let t424 = lda_u32(t423, t417);
																												let t425: R<2> = lo(t424);
																												let t426 = t420 - cat_w(t425, Z2);
																												t416 = bsl_w(t417, t426, t416);
																											}
																											if any(&t418) {
																												let t427 = ix_on(t418, t0);
																												let t428 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t427, 208);
																												let t429 = t428 + splat64(26u64.wrapping_mul(4u64));
																												let t430 = lda_u32(t429, t418);
																												let t431 = ceq_r(t430, t40);
																												let mut t432 = Z4;
																												let t433 = t418 & t431;
																												let t434 = t418 & !t431;
																												{
																													let t435 = splat64(0u64);
																													t432 = bsl_w(t433, t435, t432);
																												}
																												if any(&t434) {
																													let t436 = ix_on(t434, t0);
																													let t437 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t436, 208);
																													let t438 = t437 + splat64(28u64.wrapping_mul(4u64));
																													let t439 = lda_u32(t438, t434);
																													let t440 = x2 + splat64(16u64);
																													let t441: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																													let t442 = ldj_u64(|j| (t441[j] as *const u8) as *const u8);
																													let t443 = shr64(t442, 32u64 as u32);
																													let t444: R<2> = lo(t443);
																													let t445 = ceq_r(t439, t444);
																													let mut t446 = Z4;
																													let t447 = t434 & t445;
																													let t448 = t434 & !t445;
																													if any(&t447) {
																														let t449 = ix_on(t447, t0);
																														let t450 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t449, 208);
																														let t451 = ix_on(t447, t0);
																														let t452 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t451, 208);
																														let t453 = t452 + splat64(29u64.wrapping_mul(4u64));
																														let t454 = lda_u32(t453, t447);
																														let t455: R<2> = lo(t454);
																														let t456 = t450 - cat_w(t455, Z2);
																														t446 = bsl_w(t447, t456, t446);
																													}
																													if any(&t448) {
																														let t457 = ix_on(t448, t0);
																														let t458 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t457, 208);
																														let t459 = t458 + splat64(28u64.wrapping_mul(4u64));
																														let t460 = lda_u32(t459, t448);
																														let t461 = ceq_r(t460, t40);
																														let mut t462 = Z4;
																														let t463 = t448 & t461;
																														let t464 = t448 & !t461;
																														{
																															let t465 = splat64(0u64);
																															t462 = bsl_w(t463, t465, t462);
																														}
																														if any(&t464) {
																															let t466 = ix_on(t464, t0);
																															let t467 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t466, 208);
																															let t468 = t467 + splat64(30u64.wrapping_mul(4u64));
																															let t469 = lda_u32(t468, t464);
																															let t470 = x2 + splat64(16u64);
																															let t471: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																															let t472 = ldj_u64(|j| (t471[j] as *const u8) as *const u8);
																															let t473 = shr64(t472, 32u64 as u32);
																															let t474: R<2> = lo(t473);
																															let t475 = ceq_r(t469, t474);
																															let mut t476 = Z4;
																															let t477 = t464 & t475;
																															let t478 = t464 & !t475;
																															if any(&t477) {
																																let t479 = ix_on(t477, t0);
																																let t480 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t479, 208);
																																let t481 = ix_on(t477, t0);
																																let t482 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t481, 208);
																																let t483 = t482 + splat64(31u64.wrapping_mul(4u64));
																																let t484 = lda_u32(t483, t477);
																																let t485: R<2> = lo(t484);
																																let t486 = t480 - cat_w(t485, Z2);
																																t476 = bsl_w(t477, t486, t476);
																															}
																															if any(&t478) {
																																let t487 = ix_on(t478, t0);
																																let t488 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t487, 208);
																																let t489 = t488 + splat64(30u64.wrapping_mul(4u64));
																																let t490 = lda_u32(t489, t478);
																																let t491 = ceq_r(t490, t40);
																																let mut t492 = Z4;
																																let t493 = t478 & t491;
																																let t494 = t478 & !t491;
																																{
																																	let t495 = splat64(0u64);
																																	t492 = bsl_w(t493, t495, t492);
																																}
																																if any(&t494) {
																																	let t496 = ix_on(t494, t0);
																																	let t497 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t496, 208);
																																	let t498 = t497 + splat64(32u64.wrapping_mul(4u64));
																																	let t499 = lda_u32(t498, t494);
																																	let t500 = x2 + splat64(16u64);
																																	let t501: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																	let t502 = ldj_u64(|j| (t501[j] as *const u8) as *const u8);
																																	let t503 = shr64(t502, 32u64 as u32);
																																	let t504: R<2> = lo(t503);
																																	let t505 = ceq_r(t499, t504);
																																	let mut t506 = Z4;
																																	let t507 = t494 & t505;
																																	let t508 = t494 & !t505;
																																	if any(&t507) {
																																		let t509 = ix_on(t507, t0);
																																		let t510 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t509, 208);
																																		let t511 = ix_on(t507, t0);
																																		let t512 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t511, 208);
																																		let t513 = t512 + splat64(33u64.wrapping_mul(4u64));
																																		let t514 = lda_u32(t513, t507);
																																		let t515: R<2> = lo(t514);
																																		let t516 = t510 - cat_w(t515, Z2);
																																		t506 = bsl_w(t507, t516, t506);
																																	}
																																	if any(&t508) {
																																		let t517 = ix_on(t508, t0);
																																		let t518 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t517, 208);
																																		let t519 = t518 + splat64(32u64.wrapping_mul(4u64));
																																		let t520 = lda_u32(t519, t508);
																																		let t521 = ceq_r(t520, t40);
																																		let mut t522 = Z4;
																																		let t523 = t508 & t521;
																																		let t524 = t508 & !t521;
																																		{
																																			let t525 = splat64(0u64);
																																			t522 = bsl_w(t523, t525, t522);
																																		}
																																		if any(&t524) {
																																			let t526 = ix_on(t524, t0);
																																			let t527 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t526, 208);
																																			let t528 = t527 + splat64(34u64.wrapping_mul(4u64));
																																			let t529 = lda_u32(t528, t524);
																																			let t530 = x2 + splat64(16u64);
																																			let t531: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																			let t532 = ldj_u64(|j| (t531[j] as *const u8) as *const u8);
																																			let t533 = shr64(t532, 32u64 as u32);
																																			let t534: R<2> = lo(t533);
																																			let t535 = ceq_r(t529, t534);
																																			let mut t536 = Z4;
																																			let t537 = t524 & t535;
																																			let t538 = t524 & !t535;
																																			if any(&t537) {
																																				let t539 = ix_on(t537, t0);
																																				let t540 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t539, 208);
																																				let t541 = ix_on(t537, t0);
																																				let t542 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t541, 208);
																																				let t543 = t542 + splat64(35u64.wrapping_mul(4u64));
																																				let t544 = lda_u32(t543, t537);
																																				let t545: R<2> = lo(t544);
																																				let t546 = t540 - cat_w(t545, Z2);
																																				t536 = bsl_w(t537, t546, t536);
																																			}
																																			if any(&t538) {
																																				let t547 = ix_on(t538, t0);
																																				let t548 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t547, 208);
																																				let t549 = t548 + splat64(34u64.wrapping_mul(4u64));
																																				let t550 = lda_u32(t549, t538);
																																				let t551 = ceq_r(t550, t40);
																																				let mut t552 = Z4;
																																				let t553 = t538 & t551;
																																				let t554 = t538 & !t551;
																																				{
																																					let t555 = splat64(0u64);
																																					t552 = bsl_w(t553, t555, t552);
																																				}
																																				if any(&t554) {
																																					let t556 = ix_on(t554, t0);
																																					let t557 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t556, 208);
																																					let t558 = t557 + splat64(36u64.wrapping_mul(4u64));
																																					let t559 = lda_u32(t558, t554);
																																					let t560 = x2 + splat64(16u64);
																																					let t561: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																					let t562 = ldj_u64(|j| (t561[j] as *const u8) as *const u8);
																																					let t563 = shr64(t562, 32u64 as u32);
																																					let t564: R<2> = lo(t563);
																																					let t565 = ceq_r(t559, t564);
																																					let mut t566 = Z4;
																																					let t567 = t554 & t565;
																																					let t568 = t554 & !t565;
																																					if any(&t567) {
																																						let t569 = ix_on(t567, t0);
																																						let t570 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t569, 208);
																																						let t571 = ix_on(t567, t0);
																																						let t572 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t571, 208);
																																						let t573 = t572 + splat64(37u64.wrapping_mul(4u64));
																																						let t574 = lda_u32(t573, t567);
																																						let t575: R<2> = lo(t574);
																																						let t576 = t570 - cat_w(t575, Z2);
																																						t566 = bsl_w(t567, t576, t566);
																																					}
																																					if any(&t568) {
																																						let t577 = ix_on(t568, t0);
																																						let t578 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t577, 208);
																																						let t579 = t578 + splat64(36u64.wrapping_mul(4u64));
																																						let t580 = lda_u32(t579, t568);
																																						let t581 = ceq_r(t580, t40);
																																						let mut t582 = Z4;
																																						let t583 = t568 & t581;
																																						let t584 = t568 & !t581;
																																						{
																																							let t585 = splat64(0u64);
																																							t582 = bsl_w(t583, t585, t582);
																																						}
																																						if any(&t584) {
																																							let t586 = ix_on(t584, t0);
																																							let t587 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t586, 208);
																																							let t588 = t587 + splat64(38u64.wrapping_mul(4u64));
																																							let t589 = lda_u32(t588, t584);
																																							let t590 = x2 + splat64(16u64);
																																							let t591: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																							let t592 = ldj_u64(|j| (t591[j] as *const u8) as *const u8);
																																							let t593 = shr64(t592, 32u64 as u32);
																																							let t594: R<2> = lo(t593);
																																							let t595 = ceq_r(t589, t594);
																																							let mut t596 = Z4;
																																							let t597 = t584 & t595;
																																							let t598 = t584 & !t595;
																																							if any(&t597) {
																																								let t599 = ix_on(t597, t0);
																																								let t600 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t599, 208);
																																								let t601 = ix_on(t597, t0);
																																								let t602 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t601, 208);
																																								let t603 = t602 + splat64(39u64.wrapping_mul(4u64));
																																								let t604 = lda_u32(t603, t597);
																																								let t605: R<2> = lo(t604);
																																								let t606 = t600 - cat_w(t605, Z2);
																																								t596 = bsl_w(t597, t606, t596);
																																							}
																																							if any(&t598) {
																																								let t607 = ix_on(t598, t0);
																																								let t608 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t607, 208);
																																								let t609 = t608 + splat64(38u64.wrapping_mul(4u64));
																																								let t610 = lda_u32(t609, t598);
																																								let t611 = ceq_r(t610, t40);
																																								let mut t612 = Z4;
																																								let t613 = t598 & t611;
																																								let t614 = t598 & !t611;
																																								{
																																									let t615 = splat64(0u64);
																																									t612 = bsl_w(t613, t615, t612);
																																								}
																																								{
																																									let t616 = splat64(0u64);
																																									t612 = bsl_w(t614, t616, t612);
																																								}
																																								t596 = bsl_w(t598, t612, t596);
																																							}
																																							t582 = bsl_w(t584, t596, t582);
																																						}
																																						t566 = bsl_w(t568, t582, t566);
																																					}
																																					t552 = bsl_w(t554, t566, t552);
																																				}
																																				t536 = bsl_w(t538, t552, t536);
																																			}
																																			t522 = bsl_w(t524, t536, t522);
																																		}
																																		t506 = bsl_w(t508, t522, t506);
																																	}
																																	t492 = bsl_w(t494, t506, t492);
																																}
																																t476 = bsl_w(t478, t492, t476);
																															}
																															t462 = bsl_w(t464, t476, t462);
																														}
																														t446 = bsl_w(t448, t462, t446);
																													}
																													t432 = bsl_w(t434, t446, t432);
																												}
																												t416 = bsl_w(t418, t432, t416);
																											}
																											t402 = bsl_w(t404, t416, t402);
																										}
																										t386 = bsl_w(t388, t402, t386);
																									}
																									t372 = bsl_w(t374, t386, t372);
																								}
																								t356 = bsl_w(t358, t372, t356);
																							}
																							t342 = bsl_w(t344, t356, t342);
																						}
																						t326 = bsl_w(t328, t342, t326);
																					}
																					t312 = bsl_w(t314, t326, t312);
																				}
																				t296 = bsl_w(t298, t312, t296);
																			}
																			t282 = bsl_w(t284, t296, t282);
																		}
																		t266 = bsl_w(t268, t282, t266);
																	}
																	t252 = bsl_w(t254, t266, t252);
																}
																t236 = bsl_w(t238, t252, t236);
															}
															t222 = bsl_w(t224, t236, t222);
														}
														t206 = bsl_w(t208, t222, t206);
													}
													t192 = bsl_w(t194, t206, t192);
												}
												t176 = bsl_w(t178, t192, t176);
											}
											t162 = bsl_w(t164, t176, t162);
										}
										t146 = bsl_w(t148, t162, t146);
									}
									t132 = bsl_w(t134, t146, t132);
								}
								t116 = bsl_w(t118, t132, t116);
							}
							t102 = bsl_w(t104, t116, t102);
						}
						t86 = bsl_w(t88, t102, t86);
					}
					t72 = bsl_w(t74, t86, t72);
				}
				t56 = bsl_w(t58, t72, t56);
			}
			t42 = bsl_w(t44, t56, t42);
		}
		t25 = bsl_w(t27, t42, t25);
	}
	let t617 = x2 + splat64(16u64);
	let t618: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
	let t619 = ldj_u64(|j| (t618[j] as *const u8) as *const u8);
	let t620: R<2> = lo(t619);
	let t621: R<2> = lo(t620);
	let t622 = t25 + cat_w(t621, Z2);
	res = t622 + splat64(320u64);
	return res;
}

/// `room_add`.
pub(super) unsafe fn ia9e6a71d72176419(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: &mut [R<2>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i9555d3234c65c3ee(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		live = live & !t2;
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4 = x3 + t3;
		let t5 = ix_on(live, t4);
		x5 = ld_u32(x0 as *const u8, t5, 1);
		let mut t6 = live;
		loop {
			let t7 = splat(x4);
			let t8 = clt_r(t7, x5);
			let t9 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t10 = t8 & t9;
			t6 = t6 & t10;
			if !any(&t6) { break; }
			let t11 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = splat(32u32);
			let t13 = x3 + t12;
			let t14 = splat(4u32.wrapping_mul(x4));
			let t15 = t13 + t14;
			let t16 = ix_on(t6, t15);
			let t17 = ld_u32(x0 as *const u8, t16, 1);
			let t18 = (*x2)[t11] + t17;
			(*x2)[t11] = bsl_r(t6, t18, (*x2)[t11]);
			let t19 = t6 & live;
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `k0_pass_place_inner`.
pub(super) unsafe fn ia9fe54e3b8317b4a(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x33 = [[0u8; 200]; 8];
	let mut x41 = [[0u8; 136]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let [mut x34, mut x35, mut x36] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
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
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x35 = splat(4294967295u32);
		let t12 = t0.as_ptr();
		let t13 = x33.as_mut_ptr() as *const u8;
		x36 = i0252bf1f4fbf261f(l, lid0, live, t12, arg1, arg2, t1, t13, 0u32, &mut x34);
		x37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = i37de4d65f9a48ba9(l, lid0, live, t0.as_ptr(), arg2);
		x39 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x40 = i6416d751ff0676a5(l, lid0, live, x38);
		let t14 = words2(live);
		for j in 0..8 { if t14[j] != 0 { core::ptr::write_bytes(((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t15 = words2(live);
		for j in 0..8 { if t15[j] != 0 { core::ptr::write_bytes(((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t16 = Z2;
		let t17 = iota(0u32);
		let t18 = words2(t17);
		stj_u32(live, t16, |j| ((x41.as_mut_ptr() as *const u8) as *mut u8).add(t18[j] as usize * 136));
		let t19 = words2(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x41.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t20 = words2(t17);
		stj_u32(live, t16, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t20[j] as usize * 136));
		let t21 = words2(live);
		for j in 0..8 { if t21[j] != 0 { core::ptr::write_bytes(((x41.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t22 = splat64(0u64);
		let t23 = words2(t17);
		stj_u64(live, t22, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t25 = words2(t17);
		stj_u8(live, t24, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t25[j] as usize * 136));
		let t26 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t27 = words2(t17);
		stj_u32(live, t26, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t27[j] as usize * 136));
		x42 = 0u32;
		loop {
			if !(x42 < 8u32) { break; }
			let t28 = ia4ac07dfdbc72a06(l, lid0, live, x40);
			let t29: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t30 = (x37 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28) as usize) * 1);
				t29 = R(core::array::from_fn(|r| vld1q_u32((t30 as *const u32).add(4 * r))));
			} else {
				let mut t31 = Z2;
				if ((x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t32 = (x37 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28) as usize) * 1);
					let t33 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t31 = ldj_u32(|j| t32.add(j * t33) as *const u8);
				} else {
					let t34: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x42).wrapping_mul(4u32).wrapping_add(t28)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t35 = ix_on(live, t34);
					t31 = ld_u32(x37 as *const u8, t35, 1);
				}
				t29 = t31;
			}
			let t36 = words2(t17);
			stj_u32(live, t29, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x42 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t36[j] as usize * 136));
			let t37: u32 = (arg1.wrapping_add((4u32.wrapping_add(x42) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t38 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), t37);
			let t39 = splat64(t38 as usize as u64);
			let t40 = words2(t17);
			stj_u64(live, t39, |j| ((x41.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x42 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t40[j] as usize * 136));
			let t41 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		let t42 = x33.as_mut_ptr() as *const u8;
		let t43 = x41.as_mut_ptr() as *const u8;
		let t44 = i76e930b0e0246b26(l, lid0, live, t42, 0u32, t43, 0u32, x36, &mut x35);
	}
}

/// `consolidate_count_items_n`.
pub(super) unsafe fn iaa65bf060d3fc711(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4f1a74bb36d43f37(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_204);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `sk_remove_rows`.
pub(super) unsafe fn iab03c340548d6413(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i5fe2aa3bcc5367a4(l, lid0, live, x3, x4, x8, 1u32);
		let t1 = i8be3a7023a4d6f21(l, lid0, live, x1, x2, t0 as u32, x5);
		i9857aa3c08873ff0(l, lid0, live, x0, t1, 1u64);
		let t2 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `rel_own_len`.
#[inline]
pub(super) unsafe fn iab27b13fd62717fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(40u32).wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn iab52856e302240a6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i78ea4768429ec27a(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t6, 200);
		let t8 = sx64(x3);
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = words4(t7);
			let t11 = words2(x2);
			let t12 = words4(t8);
			let t13 = words4(x4);
			let t14 = words4(x7);
			let mut t15 = t9;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				i2184758160227e3e(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 1u32, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as i64, ((t11[j] as usize).wrapping_mul(1) as u64) as i64, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as i64, (-1i32) as i64, ((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64);
			}
		} else {
			let t16 = cat_w(lo(x2), Z2);
			ifba7792ff4535f2b(l, lid0, live, x1b, x1i, 1u32, t7, t16, t8, (-1i32) as i64, x4, x7);
		}
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(x5);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i88ed7cbc582e2161(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t19[j], 30u32);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
			}
			t17 = regs2(t20);
		} else {
			let t23: R<2> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(200))));
			let t24: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(200))));
			let t25 = cat_w(lo(t23), lo(t24));
			let t26 = splat64(x0b as usize as u64) + t25;
			let t27 = cat_w(lo(t26), hi(t26));
			t17 = icf90c48144062e11(l, lid0, live, t27, x5, 30u32);
		}
		x9 = t17;
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(x9, t28);
		let mut t30 = Z2;
		let t31 = live & t29;
		let t32 = live & !t29;
		{
			t30 = bsl_r(t31, t28, t30);
		}
		if any(&t32) {
			let t33 = i38044baaac66dd3a(l, lid0, t32, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t30 = bsl_r(t32, t33, t30);
		}
		res = bsl_r(live, t30, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn iab567949d7cf633f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i2df0dfb5482fd82d(l, lid0, live, x0, x1, x2, x3);
	let t1 = ia9526baa863f6ee2(l, lid0, live, x0, x1, x2, x3);
	res = t0.wrapping_add(t1);
	return res;
}

/// `killed_above`.
pub(super) unsafe fn iab5bd8893cec94c2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = ia3cf6bbf7dca794f(l, lid0, t0, x0.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x2, x3);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn iab8e74ec654f2011(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let [mut x42, mut x48, mut x49_0, mut x49_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = i37de4d65f9a48ba9(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x38);
	x41 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
	let t16 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
	let t17: u32;
	if ((x41) > (0u32)) {
		t17 = x41;
	} else {
		t17 = 1u32;
	}
	let t18 = i6da19d5d55f35905(l, lid0, splat(u32::MAX), arg5, 2u32, t16.wrapping_add(40u32.wrapping_mul(t17)) as u64);
	if !(t18) {
		return;
	}
	let t19 = Z2;
	x42 = t19;
	x43 = 0u32;
	loop {
		if !(x43 < x35) { break; }
		let t20 = splat((x37.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x43)) as u64) as usize) as *const u32).read_unaligned());
		x42 = x42 + t20;
		let t21 = x43;
		x43 = x43.wrapping_add(1u32);
	}
	let t22 = if13698059fe55bbc(l, lid0, t0.as_ptr(), x38, x39, x35);
	x45 = ia56b5fefb5e57ff7(l, lid0, t0.as_ptr(), x38, x35);
	x46 = 0u32;
	loop {
		if !(x46 < x45) { break; }
		x47 = x30.wrapping_add(x46);
		let t23 = iota(x47);
		let t24 = splat(x45);
		let t25 = clt_r(t23, t24);
		let mut t26: R<2> = t25;
		if any(&t25) {
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = ibae667037e8e1630(l, lid0, t22.as_ptr(), x47.wrapping_add(j as u32));
					t29[j] = vgetq_lane_u32::<0>(t31[0]);
				}
				t27 = regs2(t29);
			} else {
				t27 = ic658b885cd6f734d(l, lid0, t25, t22.as_ptr(), x47);
			}
			t26 = bsl_r(t25, t27, t26);
		}
		x48 = t26;
		let mut t32 = Z2;
		let t33 = !x48;
		{
			let t34 = splat(1u32);
			t32 = bsl_r(x48, t34, t32);
		}
		{
			t32 = bsl_r(t33, t19, t32);
		}
		let t35 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t32, x30, x31, shared);
		let t36 = iota(0u32);
		x49_0 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 8);
		x49_4 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(4) as *const u8, t36, 8);
		{
			let t37: R<2>;
			let t38 = bits(&x48);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
					t39[j] = t41;
				}
				t37 = regs2(t39);
			} else {
				let t42 = ia4ac07dfdbc72a06(l, lid0, x48, x40);
				t37 = splat(t42);
			}
			let t43: R<2>;
			let t44 = bits(&x48);
			if t44.count_ones() <= 2 {
				let mut t45 = [0u32; 8];
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
					t45[j] = t47;
				}
				t43 = regs2(t45);
			} else {
				let t48 = i1bb0b02f9dad0f9f(l, lid0, x48, x37, x40);
				t43 = splat(t48);
			}
			let t49 = splat(32u32);
			let t50 = t49 * t43;
			let t51 = t37 + t50;
			let t52 = x42 + x49_0;
			let t53 = splat(2u32);
			let t54 = t53 * t52;
			let t55 = t54 + t19;
			let t56 = splat(4u32);
			let t57 = t56 * t55;
			let t58 = t51 + t57;
			let t59 = splat(x35);
			let t60 = words2(t58);
			stj_u32(x48, t59, |j| (x37 as *mut u8).add(t60[j] as usize * 1));
			let t61: R<2>;
			let t62 = bits(&x48);
			if t62.count_ones() <= 2 {
				let mut t63 = [0u32; 8];
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
					t63[j] = t65;
				}
				t61 = regs2(t63);
			} else {
				let t66 = ia4ac07dfdbc72a06(l, lid0, x48, x40);
				t61 = splat(t66);
			}
			let t67: R<2>;
			let t68 = bits(&x48);
			if t68.count_ones() <= 2 {
				let mut t69 = [0u32; 8];
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
					t69[j] = t71;
				}
				t67 = regs2(t69);
			} else {
				let t72 = i1bb0b02f9dad0f9f(l, lid0, x48, x37, x40);
				t67 = splat(t72);
			}
			let t73 = t49 * t67;
			let t74 = t61 + t73;
			let t75 = x42 + x49_0;
			let t76 = t53 * t75;
			let t77 = splat(1u32);
			let t78 = t76 + t77;
			let t79 = t56 * t78;
			let t80 = t74 + t79;
			let t81 = words2(t80);
			stj_u32(x48, t23, |j| (x37 as *mut u8).add(t81[j] as usize * 1));
		}
		x42 = x42 + x49_4;
		x46 = x46.wrapping_add(x31);
	}
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn iabcbb5c19f21b8c7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i4f1a74bb36d43f37(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = ia6023b791ea6df9c(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i2c6ada84f6583d69(l, lid0, splat(u32::MAX), t16.as_ptr());
	let t21 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t22 = i53667d1c4fe1f209(l, lid0, splat(u32::MAX), t19, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t20.as_ptr() as *const u32).read_unaligned().wrapping_mul(t21));
	let t23 = ib8d61d524b324278(l, lid0, splat(u32::MAX), t16.as_ptr());
	let t24 = ie2154e8c23f0b53a(l, lid0, splat(u32::MAX), x39, t23);
	i7ee020312e73bc2e(l, lid0, x39, t22.as_ptr(), t24.as_ptr(), x35, x30, x31, shared_x28);
}

/// `src_place_pass`.
pub(super) unsafe fn iac0ec4c234534908(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t1 = x8 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x3 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = id215496282ac3211(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t4);
}


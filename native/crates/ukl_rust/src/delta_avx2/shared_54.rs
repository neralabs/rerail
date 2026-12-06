//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `uglycl_gate_run_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83c95d3af24c3f6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = ic9d4602055362e9e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9d4602055362e9e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_set_grid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if86a1b14a932516f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if887fe876c04e6f6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = icfec5b3b731b37b1(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `enc_for_reads`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8aece492cbed11c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: u32 = 0;
	let mut x4_20: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i99ba57168d0dc66d(l, lid0, live, x0, 32u32);
	x3 = i0ad452a6699a07a1(l, lid0, live, t0.as_ptr());
	let mut t1: bool = x3 >= 2u64;
	if t1 {
		t1 = (x1 as u64) <= x3;
	}
	if t1 {
		let t2 = if0995d2b912835fc(l, lid0, live, t0.as_ptr(), x1);
		x4_0 = (t2.as_ptr() as *const u32).read_unaligned();
		x4_4 = (t2.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
		x4_8 = (t2.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x4_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x4_20 = (t2.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x4_24 = (t2.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
		x4_28 = (t2.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
		x4_32 = (t2.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t2.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x4_44 = (t2.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t2.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t2.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		x4_56 = (t2.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
		x4_60 = (t2.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		if ((x4_0) == (5u32)) {
			let mut t3 = [0u8; 64];
			(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x4_16);
			(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20);
			(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
			return res;
		}
	}
	let t4 = i6a3b36628f030456(l, lid0, live, t0.as_ptr());
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `merge_pscan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8dd5adce0bfac78(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = i4a0d388e267783c3(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a0d388e267783c3(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_field_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if92f26b78b5905cb(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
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

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if952f107d699a13f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x55: u32 = 0;
	let mut x63: u32 = 0;
	let mut x76: u32 = 0;
	let mut x84: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x40, mut x42, mut x43, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x67, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x78, mut x79, mut x80, mut x81, mut x82, mut x83, mut x86, mut x87, mut x88, mut x89] = [Z1; 54];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x26, mut x29, mut x44, mut x45, mut x46, mut x47, mut x56, mut x69, mut x77, mut x85] = [Z2; 16];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(56))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(56))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = ie7488b0c3c2e3edd(l, lid0, live, x0, x1, x2, x3, t5);
	let t7: R<1> = R([vmvnq_u32(t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = Z1;
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		x9 = ld_u64((x8.as_mut_ptr() as *const u8) as *const u8, t10, 56);
		let t11 = ix_on(live, t0);
		x10 = ld_u64((x8.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t12 = ix_on(live, t0);
		x11 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t12, 56);
		let t13 = ix_on(live, t0);
		let t14 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t13, 56);
		let t15 = Z1;
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		let mut t18: R<1> = t16;
		if any(&t17) {
			let t19 = ic3c7275db1ca9f10(l, lid0, t17, x0, x1, x9, x10);
			t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
		}
		x12 = t18;
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 16];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = ia403867da220fcbc(l, lid0, x1, t24);
				let t26: u64 = t25 as u64;
				t22[j] = t26 as u32;
				t22[8 + j] = (t26 >> 32) as u32;
			}
			t20 = core::mem::transmute::<[u32; 16], R<2>>(t22);
		} else {
			t20 = i20b2405df04782f3(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t20;
		x14 = ife9ec0d63de61b63(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t32 = idf96ffcdaae2c774(l, lid0, x1, t31);
				t29[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			t27 = i3dae4396a8b52965(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t27;
		let t33: R<2>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 16];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t33 = core::mem::transmute::<[u32; 16], R<2>>(t35);
		} else {
			let t39 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
			t33 = splat64(t39 as u64);
		}
		x16 = t33;
		let t40: R<2>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 25u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[8 + j] = (t45 >> 32) as u32;
			}
			t40 = core::mem::transmute::<[u32; 16], R<2>>(t42);
		} else {
			let t46 = i33c18fc931fb820f(l, lid0, live, x1, 25u32);
			t40 = splat64(t46 as u64);
		}
		x17 = t40;
		let t47: R<2>;
		let t48 = bits(&live);
		if t48.count_ones() <= 2 {
			let mut t49 = [0u32; 16];
			let mut t50 = t48;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
				let t52: u64 = t51 as u64;
				t49[j] = t52 as u32;
				t49[8 + j] = (t52 >> 32) as u32;
			}
			t47 = core::mem::transmute::<[u32; 16], R<2>>(t49);
		} else {
			let t53 = i33c18fc931fb820f(l, lid0, live, x1, 27u32);
			t47 = splat64(t53 as u64);
		}
		x18 = t47;
		let t54 = splat(4294967295u32);
		x19 = t54;
		x20 = t15;
		x21 = 0u32;
		let mut t55 = live;
		loop {
			let t56 = splat(x21);
			let t57: R<1> = R([vcltq_u32(t56[0], x11[0])]);
			t55 = R([vandq_u32(t55[0], t57[0])]);
			if !any(&t55) { break; }
			let t58 = splat64(x1 as usize as u64);
			let t59 = splat(x21);
			let t60 = i57817d189d8b9da1(l, lid0, t55, x0, t58, x8.as_mut_ptr() as *const u8, 0u32, t59);
			let t61 = splat64(x1 as usize as u64);
			let t62 = i9aec6ffaeb57f43e(l, lid0, t55, x0, t61, x8.as_mut_ptr() as *const u8, 0u32, t60);
			let t63: R<1>;
			let t64 = bits(&t55);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<2>, [u32; 16]>(t62);
				let mut t66 = [0u32; 8];
				let mut t67 = t64;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t63 = core::mem::transmute::<[u32; 8], R<1>>(t66);
			} else {
				let t69 = splat64(x1 as usize as u64);
				t63 = idc24d06265ef9807(l, lid0, t55, t69, t62);
			}
			let t70: R<1> = R([vmvnq_u32(t63[0])]);
			let t71: R<1> = R([vandq_u32(t55[0], t70[0])]);
			if any(&t71) {
				let t72 = x20;
				x20 = R([vsubq_u32(x20[0], t71[0])]);
				let t73 = ix_on(t71, t0);
				let t74 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t73, 56);
				let t75: R<1> = R([vcgtq_u32(t74[0], t15[0])]);
				let t76 = ix_on(t71, t0);
				let t77 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t76, 56);
				let t78: R<1> = R([vceqq_u32(x20[0], t77[0])]);
				let t79: R<1> = R([vandq_u32(t75[0], t78[0])]);
				let t80: R<1> = R([vandq_u32(t71[0], t79[0])]);
				{
					let t81 = splat(x21);
					x19 = R([vbslq_u32(t80[0], t81[0], x19[0])]);
				}
			}
			let t82: R<1> = R([vandq_u32(t55[0], live[0])]);
			let t83 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t84 = ix_on(live, t0);
		let t85 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t84, 56);
		let t86: R<1> = R([vceqq_u32(t85[0], t15[0])]);
		let t87: R<1> = R([vmvnq_u32(x12[0])]);
		let t88: R<1> = R([vandq_u32(t86[0], t87[0])]);
		let t89 = ix_on(live, t0);
		let t90 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t89, 56);
		let t91 = splat(1u32);
		let t92: R<1> = R([vaddq_u32(x20[0], t91[0])]);
		let t93: R<1> = R([vceqq_u32(t90[0], t92[0])]);
		x22 = R([vandq_u32(t88[0], t93[0])]);
		let t94: R<1> = R([x9[0]]);
		let t95: R<1> = R([vaddq_u32(x4[0], t15[0])]);
		let t96 = words1(t95);
		stj_u32(live, t94, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
		let t97: R<1> = R([x10[0]]);
		let t98 = splat(4u32);
		let t99: R<1> = R([vaddq_u32(x4[0], t98[0])]);
		let t100 = words1(t99);
		stj_u32(live, t97, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<1> = R([x13[0]]);
		let t102 = splat(8u32);
		let t103: R<1> = R([vaddq_u32(x4[0], t102[0])]);
		let t104 = words1(t103);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t104[j] as usize * 1));
		let t105 = ida30069fe7bd5c1b(l, lid0, live, x0, x9);
		let t106 = splat(12u32);
		let t107: R<1> = R([vaddq_u32(x4[0], t106[0])]);
		let t108 = words1(t107);
		stj_u32(live, t105, |j| (x1 as *mut u8).add(t108[j] as usize * 1));
		let t109 = splat(16u32);
		let t110: R<1> = R([vaddq_u32(x4[0], t109[0])]);
		let t111 = words1(t110);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
		let t112 = ix_on(live, t0);
		let t113 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t112, 56);
		let t114: R<1> = R([vceqq_u32(t113[0], t91[0])]);
		let mut t115 = Z1;
		let t116: R<1> = R([vandq_u32(live[0], t114[0])]);
		let t117: R<1> = R([vbicq_u32(live[0], t114[0])]);
		{
			let t118 = splat(3u32);
			t115 = R([vbslq_u32(t116[0], t118[0], t115[0])]);
		}
		if any(&t117) {
			let t119 = ix_on(t117, t0);
			let t120 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t119, 56);
			let t121 = splat(2u32);
			let t122: R<1> = R([vceqq_u32(t120[0], t121[0])]);
			let mut t123 = Z1;
			let t124: R<1> = R([vandq_u32(t117[0], t122[0])]);
			let t125: R<1> = R([vbicq_u32(t117[0], t122[0])]);
			{
				t123 = R([vbslq_u32(t124[0], t98[0], t123[0])]);
			}
			{
				let mut t126 = Z1;
				let t127: R<1> = R([vandq_u32(t125[0], x12[0])]);
				let t128: R<1> = R([vbicq_u32(t125[0], x12[0])]);
				{
					t126 = R([vbslq_u32(t127[0], t15[0], t126[0])]);
				}
				{
					let mut t129 = Z1;
					let t130: R<1> = R([vandq_u32(t128[0], x22[0])]);
					let t131: R<1> = R([vbicq_u32(t128[0], x22[0])]);
					{
						t129 = R([vbslq_u32(t130[0], t121[0], t129[0])]);
					}
					{
						t129 = R([vbslq_u32(t131[0], t91[0], t129[0])]);
					}
					t126 = R([vbslq_u32(t128[0], t129[0], t126[0])]);
				}
				t123 = R([vbslq_u32(t125[0], t126[0], t123[0])]);
			}
			t115 = R([vbslq_u32(t117[0], t123[0], t115[0])]);
		}
		let t132 = splat(20u32);
		let t133: R<1> = R([vaddq_u32(x4[0], t132[0])]);
		let t134 = words1(t133);
		stj_u32(live, t115, |j| (x1 as *mut u8).add(t134[j] as usize * 1));
		let mut t135 = Z1;
		let t136: R<1> = R([vandq_u32(live[0], x22[0])]);
		let t137: R<1> = R([vbicq_u32(live[0], x22[0])]);
		{
			t135 = R([vbslq_u32(t136[0], t91[0], t135[0])]);
		}
		{
			t135 = R([vbslq_u32(t137[0], t15[0], t135[0])]);
		}
		let t138: R<1> = R([vaddq_u32(x11[0], t135[0])]);
		let t139 = splat(24u32);
		let t140: R<1> = R([vaddq_u32(x4[0], t139[0])]);
		let t141 = words1(t140);
		stj_u32(live, t138, |j| (x1 as *mut u8).add(t141[j] as usize * 1));
		let t142 = splat(28u32);
		let t143: R<1> = R([vaddq_u32(x4[0], t142[0])]);
		let t144 = words1(t143);
		stj_u32(live, t15, |j| (x1 as *mut u8).add(t144[j] as usize * 1));
		let t145 = splat(32u32);
		let t146: R<1> = R([vaddq_u32(x4[0], t145[0])]);
		let t147 = words1(t146);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t147[j] as usize * 1));
		let t148 = splat(36u32);
		let t149: R<1> = R([vaddq_u32(x4[0], t148[0])]);
		let t150 = words1(t149);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t150[j] as usize * 1));
		let t151 = splat(40u32);
		let t152: R<1> = R([vaddq_u32(x4[0], t151[0])]);
		let t153 = words1(t152);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t153[j] as usize * 1));
		let t154 = splat(44u32);
		let t155: R<1> = R([vaddq_u32(x4[0], t154[0])]);
		let t156 = words1(t155);
		stj_u32(live, t15, |j| (x1 as *mut u8).add(t156[j] as usize * 1));
		x23 = t106;
		x24 = t15;
		x25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x26 = splat64(0u64);
		let t157: R<1> = R([vandq_u32(live[0], x22[0])]);
		if any(&t157) {
			let t158: R<1> = R([vmulq_u32(t98[0], x23[0])]);
			let t159: R<1> = R([vaddq_u32(x4[0], t158[0])]);
			let t160 = splat(7u32);
			let t161 = words1(t159);
			stj_u32(t157, t160, |j| (x1 as *mut u8).add(t161[j] as usize * 1));
			let t162: R<1> = R([x13[0]]);
			let t163: R<1> = R([vaddq_u32(x23[0], t91[0])]);
			let t164: R<1> = R([vmulq_u32(t98[0], t163[0])]);
			let t165: R<1> = R([vaddq_u32(x4[0], t164[0])]);
			let t166 = words1(t165);
			stj_u32(t157, t162, |j| (x1 as *mut u8).add(t166[j] as usize * 1));
			let t167 = splat(2u32);
			let t168: R<1> = R([vaddq_u32(x23[0], t167[0])]);
			let t169: R<1> = R([vmulq_u32(t98[0], t168[0])]);
			let t170: R<1> = R([vaddq_u32(x4[0], t169[0])]);
			let t171 = words1(t170);
			stj_u32(t157, x14, |j| (x1 as *mut u8).add(t171[j] as usize * 1));
			let t172 = splat(3u32);
			let t173: R<1> = R([vaddq_u32(x23[0], t172[0])]);
			let t174: R<1> = R([vmulq_u32(t98[0], t173[0])]);
			let t175: R<1> = R([vaddq_u32(x4[0], t174[0])]);
			let t176 = splat(511u32);
			let t177 = words1(t175);
			stj_u32(t157, t176, |j| (x1 as *mut u8).add(t177[j] as usize * 1));
			let t178: R<1> = R([vaddq_u32(x23[0], t98[0])]);
			let t179: R<1> = R([vmulq_u32(t98[0], t178[0])]);
			let t180: R<1> = R([vaddq_u32(x4[0], t179[0])]);
			let t181 = words1(t180);
			stj_u32(t157, t54, |j| (x1 as *mut u8).add(t181[j] as usize * 1));
			let t182 = splat(5u32);
			let t183: R<1> = R([vaddq_u32(x23[0], t182[0])]);
			let t184: R<1> = R([vmulq_u32(t98[0], t183[0])]);
			let t185: R<1> = R([vaddq_u32(x4[0], t184[0])]);
			let t186 = words1(t185);
			stj_u32(t157, t54, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
			let t187 = splat(6u32);
			let t188: R<1> = R([vaddq_u32(x23[0], t187[0])]);
			let t189: R<1> = R([vmulq_u32(t98[0], t188[0])]);
			let t190: R<1> = R([vaddq_u32(x4[0], t189[0])]);
			let t191 = words1(t190);
			stj_u32(t157, t15, |j| (x1 as *mut u8).add(t191[j] as usize * 1));
			x27 = t15;
			x28 = 0u32;
			let mut t192 = t157;
			loop {
				let t193 = splat(x28);
				let t194: R<1> = R([vcltq_u32(t193[0], x14[0])]);
				t192 = R([vandq_u32(t192[0], t194[0])]);
				if !any(&t192) { break; }
				let t195 = x8.as_mut_ptr() as *const u8;
				x30 = i0bdb27d0700496bf(l, lid0, t192, x0, x1, t195, 0u32, x28, &mut x29);
				x31 = t15;
				let t196: R<1> = R([vaddq_u32(x23[0], t102[0])]);
				let t197 = splat(4u32.wrapping_mul(x28));
				x32 = R([vaddq_u32(t196[0], t197[0])]);
				let t198: R<1> = R([vmulq_u32(t98[0], x32[0])]);
				let t199: R<1> = R([vaddq_u32(x4[0], t198[0])]);
				let t200 = words1(t199);
				stj_u32(t192, t15, |j| (x1 as *mut u8).add(t200[j] as usize * 1));
				let t201: R<1> = R([vceqq_u32(x30[0], t91[0])]);
				let t202: R<1> = R([vandq_u32(t192[0], t201[0])]);
				if any(&t202) {
					let t203: R<1>;
					let t204 = bits(&t202);
					if t204.count_ones() <= 2 {
						let t205 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let t206 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
						let t207 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
						let mut t208 = [0u32; 8];
						let mut t209 = t204;
						while t209 != 0 {
							let j = t209.trailing_zeros() as usize;
							t209 &= t209 - 1;
							let t210 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t205[j], t206[j], ((t207[8 + j] as u64) << 32 | t207[j] as u64) as i64);
							t208[j] = t210;
						}
						t203 = core::mem::transmute::<[u32; 8], R<1>>(t208);
					} else {
						t203 = i942dc814623c258a(l, lid0, t202, x1, x4, x32, x29);
					}
					x33 = t203;
					let t211: R<1> = R([vcneq_u32(x33[0], t54[0])]);
					let t212: R<1> = R([vandq_u32(t202[0], t211[0])]);
					if any(&t212) {
						x30 = R([vbslq_u32(t212[0], t172[0], x30[0])]);
						let t213: R<1> = R([vaddq_u32(x33[0], t91[0])]);
						let t214: R<1> = R([vmulq_u32(t98[0], t213[0])]);
						let t215: R<1> = R([vaddq_u32(x4[0], t214[0])]);
						let t216 = ix_on(t212, t215);
						let t217 = ld_u32(x1 as *const u8, t216, 1);
						x31 = R([vbslq_u32(t212[0], t217[0], x31[0])]);
					}
					let t218: R<1> = R([vbicq_u32(t202[0], t211[0])]);
					{
						let t219: R<1>;
						let t220 = bits(&t218);
						if t220.count_ones() <= 2 {
							let mut t221 = [0u32; 8];
							let mut t222 = t220;
							while t222 != 0 {
								let j = t222.trailing_zeros() as usize;
								t222 &= t222 - 1;
								let t223 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
								t221[j] = t223;
							}
							t219 = core::mem::transmute::<[u32; 8], R<1>>(t221);
						} else {
							let t224 = ia74b283322bfa4b0(l, lid0, t218, 0u32, 254u32, x28);
							t219 = splat(t224);
						}
						x31 = R([vbslq_u32(t218[0], t219[0], x31[0])]);
					}
				}
				let t225: R<1> = R([vbicq_u32(t192[0], t201[0])]);
				if any(&t225) {
					let t226: R<1> = R([vceqq_u32(x30[0], t187[0])]);
					let t227: R<1> = R([vandq_u32(t225[0], t226[0])]);
					{
						res = R([vbslq_u32(t227[0], t187[0], res[0])]);
						live = R([vbicq_u32(live[0], t227[0])]);
					}
					let t228: R<1> = R([vbicq_u32(t225[0], t226[0])]);
					if any(&t228) {
						let t229: R<1> = R([vceqq_u32(x30[0], t15[0])]);
						let t230: R<1> = R([vandq_u32(t228[0], t229[0])]);
						{
							res = R([vbslq_u32(t230[0], t102[0], res[0])]);
							live = R([vbicq_u32(live[0], t230[0])]);
						}
					}
				}
				let t231: R<1> = R([vandq_u32(t192[0], live[0])]);
				if any(&t231) {
					let t232: R<1> = R([vceqq_u32(x30[0], t98[0])]);
					let t233: R<1> = R([vceqq_u32(x30[0], t182[0])]);
					let t234: R<1> = R([vorrq_u32(t232[0], t233[0])]);
					let t235: R<1> = R([vandq_u32(t231[0], t234[0])]);
					{
						let t236 = splat(1u32.wrapping_shl(x28 as u32));
						let t237: R<1> = R([vorrq_u32(x27[0], t236[0])]);
						x27 = R([vbslq_u32(t235[0], t237[0], x27[0])]);
					}
					let t238: R<1> = R([vmulq_u32(t98[0], x32[0])]);
					let t239: R<1> = R([vaddq_u32(x4[0], t238[0])]);
					let t240 = words1(t239);
					stj_u32(t231, x30, |j| (x1 as *mut u8).add(t240[j] as usize * 1));
					let t241: R<1> = R([vaddq_u32(x32[0], t91[0])]);
					let t242: R<1> = R([vmulq_u32(t98[0], t241[0])]);
					let t243: R<1> = R([vaddq_u32(x4[0], t242[0])]);
					let t244 = words1(t243);
					stj_u32(t231, x31, |j| (x1 as *mut u8).add(t244[j] as usize * 1));
					let t245: R<1> = R([x29[0]]);
					let t246: R<1> = R([vaddq_u32(x32[0], t167[0])]);
					let t247: R<1> = R([vmulq_u32(t98[0], t246[0])]);
					let t248: R<1> = R([vaddq_u32(x4[0], t247[0])]);
					let t249 = words1(t248);
					stj_u32(t231, t245, |j| (x1 as *mut u8).add(t249[j] as usize * 1));
					let t250 = shr64(x29, 32u64 as u32);
					let t251: R<1> = R([t250[0]]);
					let t252: R<1> = R([vaddq_u32(x32[0], t172[0])]);
					let t253: R<1> = R([vmulq_u32(t98[0], t252[0])]);
					let t254: R<1> = R([vaddq_u32(x4[0], t253[0])]);
					let t255 = words1(t254);
					stj_u32(t231, t251, |j| (x1 as *mut u8).add(t255[j] as usize * 1));
				}
				let t256: R<1> = R([vandq_u32(t192[0], live[0])]);
				let t257 = x28;
				x28 = x28.wrapping_add(1u32);
				t192 = R([vandq_u32(t192[0], live[0])]);
			}
			let t258: R<1> = R([vandq_u32(t157[0], live[0])]);
			if any(&t258) {
				let t259: R<1> = R([vaddq_u32(x23[0], t160[0])]);
				let t260: R<1> = R([vmulq_u32(t98[0], t259[0])]);
				let t261: R<1> = R([vaddq_u32(x4[0], t260[0])]);
				let t262 = words1(t261);
				stj_u32(t258, x27, |j| (x1 as *mut u8).add(t262[j] as usize * 1));
				let t263: R<1> = R([vmulq_u32(t98[0], x14[0])]);
				let t264: R<1> = R([vaddq_u32(t102[0], t263[0])]);
				let t265: R<1> = R([vaddq_u32(x23[0], t264[0])]);
				x23 = R([vbslq_u32(t258[0], t265[0], x23[0])]);
				x24 = R([vbslq_u32(t258[0], t91[0], x24[0])]);
				let t266 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x25 = R([vbslq_u32(t258[0], t266[0], x25[0])]);
			}
		}
		if any(&live) {
			x34 = 0u32;
			let mut t267 = live;
			loop {
				let t268 = splat(x34);
				let t269: R<1> = R([vcltq_u32(t268[0], x11[0])]);
				t267 = R([vandq_u32(t267[0], t269[0])]);
				if !any(&t267) { break; }
				let mut t270 = Z1;
				x35 = t54;
				let t271: R<1> = R([vcneq_u32(x19[0], t54[0])]);
				let t272: R<1> = R([vandq_u32(vdupq_n_u32(if x34 == 0u32 { u32::MAX } else { 0 }), t271[0])]);
				let t273: R<1> = R([vandq_u32(t267[0], t272[0])]);
				{
					x35 = R([vbslq_u32(t273[0], x19[0], x35[0])]);
				}
				let t274: R<1> = R([vbicq_u32(t267[0], t272[0])]);
				if any(&t274) {
					let t275: R<1> = R([vcneq_u32(x19[0], t54[0])]);
					let t276: R<1> = R([vorrq_u32(vdupq_n_u32(if x34 > 0u32 { u32::MAX } else { 0 }), t275[0])]);
					x36 = R([vorrq_u32(t276[0], x22[0])]);
					x37 = 0u32;
					let mut t277 = t274;
					loop {
						let t278 = splat(x37);
						let t279: R<1> = R([vcltq_u32(t278[0], x11[0])]);
						let t280: R<1> = R([vceqq_u32(x35[0], t54[0])]);
						let t281: R<1> = R([vandq_u32(t279[0], t280[0])]);
						let t282: R<1> = R([vandq_u32(t281[0], x36[0])]);
						t277 = R([vandq_u32(t277[0], t282[0])]);
						if !any(&t277) { break; }
						let t283 = shr64(x26, (x37 as u64) as u32);
						let t284: R<1> = R([vandq_u32(t283[0], t91[0])]);
						let t285 = eq64(cat_w(t284, Z1), splat64(0u64));
						let t286: R<1> = R([vandq_u32(t277[0], t285[0])]);
						let mut t287: R<1> = t285;
						if any(&t286) {
							let t288 = i56818892120fbb87(l, lid0, t286, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x23, x37, x12, x22, x13);
							t287 = R([vbslq_u32(t286[0], t288[0], t287[0])]);
						}
						let t289: R<1> = R([vandq_u32(t277[0], t287[0])]);
						{
							let t290 = splat(x37);
							x35 = R([vbslq_u32(t289[0], t290[0], x35[0])]);
						}
						let t291: R<1> = R([vandq_u32(t277[0], live[0])]);
						let t292 = x37;
						x37 = x37.wrapping_add(1u32);
					}
					let t293: R<1> = R([vceqq_u32(x35[0], t54[0])]);
					let t294: R<1> = R([vandq_u32(t274[0], t293[0])]);
					if any(&t294) {
						x38 = 0u32;
						let mut t295 = t294;
						loop {
							let t296 = splat(x38);
							let t297: R<1> = R([vcltq_u32(t296[0], x11[0])]);
							let t298: R<1> = R([vceqq_u32(x35[0], t54[0])]);
							let t299: R<1> = R([vandq_u32(t297[0], t298[0])]);
							t295 = R([vandq_u32(t295[0], t299[0])]);
							if !any(&t295) { break; }
							let t300 = shr64(x26, (x38 as u64) as u32);
							let t301: R<1> = R([vandq_u32(t300[0], t91[0])]);
							let t302 = eq64(cat_w(t301, Z1), splat64(0u64));
							let t303: R<1> = R([vandq_u32(t295[0], t302[0])]);
							let mut t304: R<1> = t302;
							if any(&t303) {
								let t305 = splat(x38);
								let t306 = i918ee2aacefb7bdd(l, lid0, t303, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t305, x26, x4, x23);
								let t307: R<1> = R([vmvnq_u32(t306[0])]);
								t304 = R([vbslq_u32(t303[0], t307[0], t304[0])]);
							}
							let t308: R<1> = R([vandq_u32(t295[0], t304[0])]);
							{
								let t309 = splat(x38);
								x35 = R([vbslq_u32(t308[0], t309[0], x35[0])]);
							}
							let t310: R<1> = R([vandq_u32(t295[0], live[0])]);
							let t311 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						x39 = 0u32;
						let mut t312 = t294;
						loop {
							let t313 = bits(&t312);
							if t313.count_ones() <= 2 {
								let mut t314 = t313;
								while t314 != 0 {
									let j = t314.trailing_zeros() as usize;
									t314 &= t314 - 1;
									let t315 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
									let mut x11_j: u32 = t315[j];
									let t316 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
									let mut x26_j: u64 = (t316[8 + j] as u64) << 32 | t316[j] as u64;
									let t317 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
									let mut x35_j: u32 = t317[j];
									let mut x39_j: u32 = x39;
									loop {
										let mut t318: bool = x39_j < x11_j;
										if t318 {
											t318 = x35_j == 4294967295u32;
										}
										if !t318 { break; }
										if (((((x26_j).wrapping_shr((((x39_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x35_j = x39_j;
										}
										let t319 = x39_j;
										x39_j = x39_j.wrapping_add(1u32);
									}
									let mut t320 = words1(x35);
									t320[j] = x35_j as u32;
									x35 = regs1(t320);
								}
								break;
							}
							let t321 = splat(x39);
							let t322: R<1> = R([vcltq_u32(t321[0], x11[0])]);
							let t323: R<1> = R([vceqq_u32(x35[0], t54[0])]);
							let t324: R<1> = R([vandq_u32(t322[0], t323[0])]);
							t312 = R([vandq_u32(t312[0], t324[0])]);
							if !any(&t312) { break; }
							let t325 = shr64(x26, (x39 as u64) as u32);
							let t326: R<1> = R([vandq_u32(t325[0], t91[0])]);
							let t327 = eq64(cat_w(t326, Z1), splat64(0u64));
							let t328: R<1> = R([vandq_u32(t312[0], t327[0])]);
							{
								let t329 = splat(x39);
								x35 = R([vbslq_u32(t328[0], t329[0], x35[0])]);
							}
							let t330: R<1> = R([vandq_u32(t312[0], live[0])]);
							let t331 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						let mut t332 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t332 = i9c603ae0b99450f9(l, lid0, t294, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x35);
						}
						let t333: R<1> = R([vandq_u32(t294[0], t332[0])]);
						if any(&t333) {
							x40 = t54;
							x41 = 0u32;
							let mut t334 = t333;
							loop {
								let t335: R<1> = R([vceqq_u32(x40[0], t54[0])]);
								let t336: R<1> = R([vandq_u32(vdupq_n_u32(if x41 < 64u32 { u32::MAX } else { 0 }), t335[0])]);
								t334 = R([vandq_u32(t334[0], t336[0])]);
								if !any(&t334) { break; }
								let t337 = splat(x41);
								let t338: R<1> = R([vaddq_u32(x6[0], t337[0])]);
								let t339 = ix_on(t334, t338);
								x42 = ld_u8(x5 as *const u8, t339, 1);
								let t340: R<1> = R([vcltq_u32(x42[0], x11[0])]);
								let t341: R<1> = R([x42[0]]);
								let t342 = shrv64(x26, t341);
								let t343: R<1> = R([vandq_u32(t342[0], t91[0])]);
								let t344 = eq64(cat_w(t343, Z1), splat64(0u64));
								let t345: R<1> = R([vandq_u32(t340[0], t344[0])]);
								let t346: R<1> = R([vandq_u32(t334[0], t345[0])]);
								let mut t347: R<1> = t345;
								if any(&t346) {
									let t348 = i9c603ae0b99450f9(l, lid0, t346, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x42);
									t347 = R([vbslq_u32(t346[0], t348[0], t347[0])]);
								}
								let t349: R<1> = R([vandq_u32(t334[0], t347[0])]);
								let mut t350: R<1> = t347;
								if any(&t349) {
									let t351 = i918ee2aacefb7bdd(l, lid0, t349, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x42, x26, x4, x23);
									let t352: R<1> = R([vmvnq_u32(t351[0])]);
									t350 = R([vbslq_u32(t349[0], t352[0], t350[0])]);
								}
								let t353: R<1> = R([vandq_u32(t334[0], t350[0])]);
								{
									x40 = R([vbslq_u32(t353[0], x42[0], x40[0])]);
								}
								let t354: R<1> = R([vandq_u32(t334[0], live[0])]);
								let t355 = x41;
								x41 = x41.wrapping_add(1u32);
							}
							let t356: R<1> = R([vcneq_u32(x40[0], t54[0])]);
							let t357: R<1> = R([vandq_u32(t333[0], t356[0])]);
							{
								x35 = R([vbslq_u32(t357[0], x40[0], x35[0])]);
							}
						}
					}
				}
				let t358: R<1> = R([x35[0]]);
				let t359 = shlv64(splat64(1u64), t358);
				let t360 = x26 | t359;
				x26 = R(core::array::from_fn(|r| vbslq_u32(t267[0], t360[r], x26[r])));
				let t361 = splat64(x1 as usize as u64);
				x43 = i57817d189d8b9da1(l, lid0, t267, x0, t361, x8.as_mut_ptr() as *const u8, 0u32, x35);
				let t362 = splat64(x1 as usize as u64);
				let t363 = x8.as_mut_ptr() as *const u8;
				i8cd572f379eaf597(l, lid0, t267, x0, t362, t363, 0u32, x43, &mut x44, &mut x45);
				let t364 = splat64(x1 as usize as u64);
				x46 = i9aec6ffaeb57f43e(l, lid0, t267, x0, t364, x8.as_mut_ptr() as *const u8, 0u32, x43);
				let t365 = splat64(x1 as usize as u64);
				x47 = i9aeec514110a5ca5(l, lid0, t267, x0, t365, x8.as_mut_ptr() as *const u8, 0u32, x43);
				let t366 = splat64(x1 as usize as u64);
				x48 = ie13352624d8024f1(l, lid0, t267, x0, t366, x8.as_mut_ptr() as *const u8, 0u32, x43);
				let t367 = eq64(x46, x18);
				let t368: R<1> = R([vandq_u32(t267[0], t367[0])]);
				if any(&t368) {
					x49 = x23;
					x50 = i35493cba2245b8f3(l, lid0, t368, x0, x1, x4, x23, x9, x10, x43, &mut x24, &mut x49);
					let t369: R<1> = R([vcneq_u32(x50[0], t15[0])]);
					let t370: R<1> = R([vandq_u32(t368[0], t369[0])]);
					{
						res = R([vbslq_u32(t370[0], x50[0], res[0])]);
						live = R([vbicq_u32(live[0], t370[0])]);
					}
					let t371: R<1> = R([vbicq_u32(vandq_u32(t368[0], live[0]), t270[0])]);
					if any(&t371) {
						x23 = R([vbslq_u32(t371[0], x49[0], x23[0])]);
						t270 = R([vorrq_u32(t270[0], t371[0])]);
					}
				}
				let t372: R<1> = R([vbicq_u32(vandq_u32(t267[0], live[0]), t270[0])]);
				if any(&t372) {
					let t373: R<1> = R([vcneq_u32(x19[0], t54[0])]);
					x51 = R([vandq_u32(vdupq_n_u32(if x34 == 0u32 { u32::MAX } else { 0 }), t373[0])]);
					let t374: R<1> = R([vceqq_u32(x19[0], t54[0])]);
					let t375 = eq64(x46, x16);
					let t376: R<1> = R([vorrq_u32(t374[0], t375[0])]);
					let mut t377 = Z1;
					let t378: R<1> = R([vandq_u32(t372[0], t376[0])]);
					let t379: R<1> = R([vbicq_u32(t372[0], t376[0])]);
					{
						t377 = R([vbslq_u32(t378[0], t15[0], t377[0])]);
					}
					{
						let mut t380 = Z1;
						let t381: R<1> = R([vandq_u32(t379[0], x51[0])]);
						let t382: R<1> = R([vbicq_u32(t379[0], x51[0])]);
						{
							let t383 = splat(2u32);
							t380 = R([vbslq_u32(t381[0], t383[0], t380[0])]);
						}
						{
							let t384: R<1> = R([vcltq_u32(x35[0], x19[0])]);
							let mut t385 = Z1;
							let t386: R<1> = R([vandq_u32(t382[0], t384[0])]);
							let t387: R<1> = R([vbicq_u32(t382[0], t384[0])]);
							{
								t385 = R([vbslq_u32(t386[0], t98[0], t385[0])]);
							}
							{
								let t388 = splat(3u32);
								t385 = R([vbslq_u32(t387[0], t388[0], t385[0])]);
							}
							t380 = R([vbslq_u32(t382[0], t385[0], t380[0])]);
						}
						t377 = R([vbslq_u32(t379[0], t380[0], t377[0])]);
					}
					x52 = t377;
					x53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x55 = 0u32;
					let mut t389 = t372;
					loop {
						let t390 = splat(x55);
						let t391: R<1> = R([vcltq_u32(t390[0], x48[0])]);
						t389 = R([vandq_u32(t389[0], t391[0])]);
						if !any(&t389) { break; }
						let t392 = splat64(x1 as usize as u64);
						let t393 = splat(x55);
						let t394 = x8.as_mut_ptr() as *const u8;
						x57 = i82bdfd4a23293c21(l, lid0, t389, x0, t392, t394, 0u32, x43, t393, &mut x56);
						let t395: R<1> = R([vceqq_u32(x57[0], t15[0])]);
						let t396: R<1> = R([vandq_u32(t389[0], t395[0])]);
						{
							res = R([vbslq_u32(t396[0], t102[0], res[0])]);
							live = R([vbicq_u32(live[0], t396[0])]);
						}
						let t397: R<1> = R([vandq_u32(t389[0], live[0])]);
						if any(&t397) {
							let t398: R<1> = R([vceqq_u32(x57[0], t91[0])]);
							let t399: R<1> = R([vandq_u32(t397[0], t398[0])]);
							let mut t400: R<1> = t398;
							if any(&t399) {
								let t401: R<1>;
								let t402 = bits(&t399);
								if t402.count_ones() <= 2 {
									let t403 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t404 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t405 = core::mem::transmute::<R<2>, [u32; 16]>(x56);
									let mut t406 = [0u32; 8];
									let mut t407 = t402;
									while t407 != 0 {
										let j = t407.trailing_zeros() as usize;
										t407 &= t407 - 1;
										let t408 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t403[j], t404[j], ((t405[8 + j] as u64) << 32 | t405[j] as u64) as i64);
										t406[j] = t408;
									}
									t401 = core::mem::transmute::<[u32; 8], R<1>>(t406);
								} else {
									t401 = i942dc814623c258a(l, lid0, t399, x1, x4, x23, x56);
								}
								let t409: R<1> = R([vceqq_u32(t401[0], t54[0])]);
								t400 = R([vbslq_u32(t399[0], t409[0], t400[0])]);
							}
							let t410: R<1> = R([vandq_u32(t397[0], t400[0])]);
							{
								let t411 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x53 = R([vbslq_u32(t410[0], t411[0], x53[0])]);
							}
							let t412 = splat(6u32);
							let t413: R<1> = R([vceqq_u32(x57[0], t412[0])]);
							let t414: R<1> = R([vandq_u32(t397[0], t413[0])]);
							{
								let t415 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = R([vbslq_u32(t414[0], t415[0], x54[0])]);
							}
						}
						let t416: R<1> = R([vandq_u32(t389[0], live[0])]);
						let t417 = x55;
						x55 = x55.wrapping_add(1u32);
						t389 = R([vandq_u32(t389[0], live[0])]);
					}
					let t418: R<1> = R([vbicq_u32(vandq_u32(t372[0], live[0]), t270[0])]);
					if any(&t418) {
						let t419 = eq64(x46, x16);
						let mut t420 = Z1;
						let t421: R<1> = R([vandq_u32(t418[0], t419[0])]);
						let t422: R<1> = R([vbicq_u32(t418[0], t419[0])]);
						{
							t420 = R([vbslq_u32(t421[0], t54[0], t420[0])]);
						}
						if any(&t422) {
							let t423: R<1>;
							let t424 = bits(&t422);
							if t424.count_ones() <= 2 {
								let t425 = core::mem::transmute::<R<2>, [u32; 16]>(x47);
								let t426 = core::mem::transmute::<R<1>, [u32; 8]>(x48);
								let mut t427 = [0u32; 8];
								let mut t428 = t424;
								while t428 != 0 {
									let j = t428.trailing_zeros() as usize;
									t428 &= t428 - 1;
									let t429 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t425[8 + j] as u64) << 32 | t425[j] as u64) as i64, t426[j]);
									t427[j] = t429;
								}
								t423 = core::mem::transmute::<[u32; 8], R<1>>(t427);
							} else {
								let t430 = splat64(x1 as usize as u64);
								t423 = if1a36b5535dd44a3(l, lid0, t422, t430, x47, x48);
							}
							t420 = R([vbslq_u32(t422[0], t423[0], t420[0])]);
						}
						x58 = t420;
						x61 = t15;
						let t431 = eq64(x46, x16);
						let t432: R<1> = R([vandq_u32(t418[0], t431[0])]);
						if any(&t432) {
							x62 = t54;
							x63 = 0u32;
							let mut t433 = t432;
							loop {
								let t434: R<1> = R([vceqq_u32(x62[0], t54[0])]);
								let t435: R<1> = R([vandq_u32(vdupq_n_u32(if x63 < 6u32 { u32::MAX } else { 0 }), t434[0])]);
								t433 = R([vandq_u32(t433[0], t435[0])]);
								if !any(&t433) { break; }
								let t436: R<2>;
								let t437 = bits(&t433);
								if t437.count_ones() <= 2 {
									let mut t438 = [0u32; 16];
									let mut t439 = t437;
									while t439 != 0 {
										let j = t439.trailing_zeros() as usize;
										t439 &= t439 - 1;
										let t440 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x63));
										let t441: u64 = t440 as u64;
										t438[j] = t441 as u32;
										t438[8 + j] = (t441 >> 32) as u32;
									}
									t436 = core::mem::transmute::<[u32; 16], R<2>>(t438);
								} else {
									let t442 = i33c18fc931fb820f(l, lid0, t433, x1, 7u32.wrapping_add(x63));
									t436 = splat64(t442 as u64);
								}
								let t443 = ne64(t436, splat64(0i64 as u64));
								let t444: R<1> = R([vandq_u32(t433[0], t443[0])]);
								let mut t445: R<1> = t443;
								if any(&t444) {
									let t446: R<2>;
									let t447 = bits(&t444);
									if t447.count_ones() <= 2 {
										let mut t448 = [0u32; 16];
										let mut t449 = t447;
										while t449 != 0 {
											let j = t449.trailing_zeros() as usize;
											t449 &= t449 - 1;
											let t450 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x63));
											let t451: u64 = t450 as u64;
											t448[j] = t451 as u32;
											t448[8 + j] = (t451 >> 32) as u32;
										}
										t446 = core::mem::transmute::<[u32; 16], R<2>>(t448);
									} else {
										let t452 = i33c18fc931fb820f(l, lid0, t444, x1, 7u32.wrapping_add(x63));
										t446 = splat64(t452 as u64);
									}
									let t453 = eq64(t446, x47);
									t445 = R([vbslq_u32(t444[0], t453[0], t445[0])]);
								}
								let t454: R<1> = R([vandq_u32(t433[0], t445[0])]);
								{
									let t455 = splat(x63);
									x62 = R([vbslq_u32(t454[0], t455[0], x62[0])]);
								}
								let t456: R<1> = R([vandq_u32(t433[0], live[0])]);
								let t457 = x63;
								x63 = x63.wrapping_add(1u32);
							}
							let t458: R<1> = R([vceqq_u32(x62[0], t54[0])]);
							let t459: R<1> = R([vandq_u32(t432[0], t458[0])]);
							{
								let t460 = splat(7u32);
								res = R([vbslq_u32(t459[0], t460[0], res[0])]);
								live = R([vbicq_u32(live[0], t459[0])]);
							}
							let t461: R<1> = R([vbicq_u32(vandq_u32(t432[0], live[0]), t270[0])]);
							if any(&t461) {
								let t462: R<1> = R([vorrq_u32(x53[0], x54[0])]);
								let t463: R<1> = R([vandq_u32(t461[0], t462[0])]);
								{
									let t464 = splat(5u32);
									res = R([vbslq_u32(t463[0], t464[0], res[0])]);
									live = R([vbicq_u32(live[0], t463[0])]);
								}
								let t465: R<1> = R([vbicq_u32(vandq_u32(t461[0], live[0]), t270[0])]);
								if any(&t465) {
									let t466 = splat(5u32);
									x59 = R([vbslq_u32(t465[0], t466[0], x59[0])]);
									x60 = R([vbslq_u32(t465[0], x62[0], x60[0])]);
								}
							}
						}
						let t467: R<1> = R([vbicq_u32(t418[0], t431[0])]);
						if any(&t467) {
							let t468 = eq64(x46, x17);
							let t469: R<1> = R([vandq_u32(t467[0], t468[0])]);
							if any(&t469) {
								let t470: R<1> = R([vmvnq_u32(x51[0])]);
								let t471: R<1> = R([vandq_u32(t470[0], x53[0])]);
								let t472: R<1> = R([vandq_u32(t469[0], t471[0])]);
								{
									res = R([vbslq_u32(t472[0], t98[0], res[0])]);
									live = R([vbicq_u32(live[0], t472[0])]);
								}
								let t473: R<1> = R([vbicq_u32(vandq_u32(t469[0], live[0]), t270[0])]);
								if any(&t473) {
									let mut t474 = Z1;
									let t475: R<1> = R([vandq_u32(t473[0], x51[0])]);
									let t476: R<1> = R([vbicq_u32(t473[0], x51[0])]);
									{
										t474 = R([vbslq_u32(t475[0], t91[0], t474[0])]);
									}
									{
										t474 = R([vbslq_u32(t476[0], t98[0], t474[0])]);
									}
									x59 = R([vbslq_u32(t473[0], t474[0], x59[0])]);
									let t477: R<1> = R([vceqq_u32(x58[0], t54[0])]);
									let mut t478 = Z1;
									let t479: R<1> = R([vandq_u32(t473[0], t477[0])]);
									let t480: R<1> = R([vbicq_u32(t473[0], t477[0])]);
									{
										let t481 = splat(255u32);
										t478 = R([vbslq_u32(t479[0], t481[0], t478[0])]);
									}
									{
										t478 = R([vbslq_u32(t480[0], x58[0], t478[0])]);
									}
									x60 = R([vbslq_u32(t473[0], t478[0], x60[0])]);
									x61 = R([vbslq_u32(t473[0], t91[0], x61[0])]);
								}
							}
							let t482: R<1> = R([vbicq_u32(t467[0], t468[0])]);
							if any(&t482) {
								let t483: R<1> = R([vmvnq_u32(x12[0])]);
								let t484: R<1> = R([vandq_u32(x54[0], t483[0])]);
								let t485: R<1> = R([vmvnq_u32(x22[0])]);
								let t486: R<1> = R([vandq_u32(t484[0], t485[0])]);
								let t487: R<1> = R([vorrq_u32(x53[0], t486[0])]);
								let t488: R<1> = R([vbicq_u32(t482[0], t487[0])]);
								let mut t489: R<1> = t487;
								if any(&t488) {
									let t490: R<1> = R([vmvnq_u32(x12[0])]);
									let t491: R<1> = R([vandq_u32(t488[0], t490[0])]);
									let mut t492: R<1> = t490;
									if any(&t491) {
										let t493 = eq64(x47, x13);
										let t494: R<1> = R([vbicq_u32(t491[0], t493[0])]);
										let mut t495: R<1> = t493;
										if any(&t494) {
											let t496 = i754acf1eb9c44677(l, lid0, t494, x0, x47);
											t495 = R([vbslq_u32(t494[0], t496[0], t495[0])]);
										}
										t492 = R([vbslq_u32(t491[0], t495[0], t492[0])]);
									}
									t489 = R([vbslq_u32(t488[0], t492[0], t489[0])]);
								}
								x64 = t489;
								let t497: R<1> = R([vandq_u32(x64[0], x25[0])]);
								let t498: R<1> = R([vorrq_u32(x51[0], t497[0])]);
								let mut t499 = Z1;
								let t500: R<1> = R([vandq_u32(t482[0], t498[0])]);
								let t501: R<1> = R([vbicq_u32(t482[0], t498[0])]);
								{
									t499 = R([vbslq_u32(t500[0], t91[0], t499[0])]);
								}
								{
									let mut t502 = Z1;
									let t503: R<1> = R([vandq_u32(t501[0], x64[0])]);
									let t504: R<1> = R([vbicq_u32(t501[0], x64[0])]);
									{
										let t505 = splat(2u32);
										t502 = R([vbslq_u32(t503[0], t505[0], t502[0])]);
									}
									{
										let t506 = splat(3u32);
										t502 = R([vbslq_u32(t504[0], t506[0], t502[0])]);
									}
									t499 = R([vbslq_u32(t501[0], t502[0], t499[0])]);
								}
								x59 = R([vbslq_u32(t482[0], t499[0], x59[0])]);
								let t507: R<1> = R([vceqq_u32(x58[0], t54[0])]);
								let mut t508 = Z1;
								let t509: R<1> = R([vandq_u32(t482[0], t507[0])]);
								let t510: R<1> = R([vbicq_u32(t482[0], t507[0])]);
								{
									let t511 = splat(255u32);
									t508 = R([vbslq_u32(t509[0], t511[0], t508[0])]);
								}
								{
									t508 = R([vbslq_u32(t510[0], x58[0], t508[0])]);
								}
								x60 = R([vbslq_u32(t482[0], t508[0], x60[0])]);
							}
						}
						let t512: R<1> = R([vbicq_u32(vandq_u32(t418[0], live[0]), t270[0])]);
						if any(&t512) {
							x65 = t54;
							x66 = splat(255u32);
							let t513: R<1> = R([vceqq_u32(x59[0], t91[0])]);
							let t514 = splat(2u32);
							let t515: R<1> = R([vceqq_u32(x59[0], t514[0])]);
							let t516: R<1> = R([vorrq_u32(t513[0], t515[0])]);
							let t517: R<1> = R([vandq_u32(t512[0], t516[0])]);
							if any(&t517) {
								let t518: R<1> = R([vceqq_u32(x58[0], t54[0])]);
								let mut t519 = Z1;
								let t520: R<1> = R([vandq_u32(t517[0], t518[0])]);
								let t521: R<1> = R([vbicq_u32(t517[0], t518[0])]);
								{
									t519 = R([vbslq_u32(t520[0], t54[0], t519[0])]);
								}
								if any(&t521) {
									let t522: R<1>;
									let t523 = bits(&t521);
									if t523.count_ones() <= 2 {
										let t524 = core::mem::transmute::<R<1>, [u32; 8]>(x58);
										let mut t525 = [0u32; 8];
										let mut t526 = t523;
										while t526 != 0 {
											let j = t526.trailing_zeros() as usize;
											t526 &= t526 - 1;
											let t527 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t524[j]);
											t525[j] = t527;
										}
										t522 = core::mem::transmute::<[u32; 8], R<1>>(t525);
									} else {
										t522 = i353605ab1b6da8e1(l, lid0, t521, x58);
									}
									t519 = R([vbslq_u32(t521[0], t522[0], t519[0])]);
								}
								x67 = t519;
								x68 = t54;
								let t528: R<1> = R([vcneq_u32(x67[0], t54[0])]);
								let t529: R<1> = R([vandq_u32(t517[0], t528[0])]);
								if any(&t529) {
									let t530 = splat64(x1 as usize as u64);
									let t531 = x8.as_mut_ptr() as *const u8;
									let t532 = i82bdfd4a23293c21(l, lid0, t529, x0, t530, t531, 0u32, x43, x67, &mut x69);
									let t533: R<1> = R([vceqq_u32(t532[0], t91[0])]);
									let t534: R<1> = R([vandq_u32(t529[0], t533[0])]);
									if any(&t534) {
										let t535: R<1>;
										let t536 = bits(&t534);
										if t536.count_ones() <= 2 {
											let t537 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
											let t538 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t539 = core::mem::transmute::<R<2>, [u32; 16]>(x69);
											let mut t540 = [0u32; 8];
											let mut t541 = t536;
											while t541 != 0 {
												let j = t541.trailing_zeros() as usize;
												t541 &= t541 - 1;
												let t542 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t537[j], t538[j], ((t539[8 + j] as u64) << 32 | t539[j] as u64) as i64);
												t540[j] = t542;
											}
											t535 = core::mem::transmute::<[u32; 8], R<1>>(t540);
										} else {
											t535 = i942dc814623c258a(l, lid0, t534, x1, x4, x23, x69);
										}
										x70 = t535;
										let t543: R<1> = R([vcneq_u32(x70[0], t54[0])]);
										let t544: R<1> = R([vandq_u32(t534[0], t543[0])]);
										if any(&t544) {
											let t545: R<1> = R([vaddq_u32(x70[0], t91[0])]);
											let t546: R<1> = R([vmulq_u32(t98[0], t545[0])]);
											let t547: R<1> = R([vaddq_u32(x4[0], t546[0])]);
											let t548 = ix_on(t544, t547);
											x71 = ld_u32(x1 as *const u8, t548, 1);
											let t549: R<1>;
											let t550 = bits(&t544);
											if t550.count_ones() <= 2 {
												let t551 = core::mem::transmute::<R<1>, [u32; 8]>(x71);
												let mut t552 = [0u32; 8];
												let mut t553 = t550;
												while t553 != 0 {
													let j = t553.trailing_zeros() as usize;
													t553 &= t553 - 1;
													let t554 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t551[j]);
													t552[j] = t554;
												}
												t549 = core::mem::transmute::<[u32; 8], R<1>>(t552);
											} else {
												t549 = i417e6678c131dda1(l, lid0, t544, x71);
											}
											let t555 = splat(6u32);
											let t556: R<1> = R([vcltq_u32(t549[0], t555[0])]);
											let t557: R<1> = R([vandq_u32(t544[0], t556[0])]);
											let mut t558: R<1> = t556;
											if any(&t557) {
												let t559: R<1>;
												let t560 = bits(&t557);
												if t560.count_ones() <= 2 {
													let t561 = core::mem::transmute::<R<1>, [u32; 8]>(x71);
													let mut t562 = [0u32; 8];
													let mut t563 = t560;
													while t563 != 0 {
														let j = t563.trailing_zeros() as usize;
														t563 &= t563 - 1;
														let t564 = iacc2235152d60125(l, lid0, splat(u32::MAX), t561[j]);
														t562[j] = t564;
													}
													t559 = core::mem::transmute::<[u32; 8], R<1>>(t562);
												} else {
													t559 = i8befe95a94bef25a(l, lid0, t557, x71);
												}
												let t565: R<1>;
												let t566 = bits(&t557);
												if t566.count_ones() <= 2 {
													let t567 = core::mem::transmute::<R<1>, [u32; 8]>(x71);
													let mut t568 = [0u32; 8];
													let mut t569 = t566;
													while t569 != 0 {
														let j = t569.trailing_zeros() as usize;
														t569 &= t569 - 1;
														let t570 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t567[j]);
														t568[j] = t570;
													}
													t565 = core::mem::transmute::<[u32; 8], R<1>>(t568);
												} else {
													t565 = i417e6678c131dda1(l, lid0, t557, x71);
												}
												let t571: R<1>;
												let t572 = bits(&t557);
												if t572.count_ones() <= 2 {
													let t573 = core::mem::transmute::<R<1>, [u32; 8]>(t565);
													let mut t574 = [0u32; 8];
													let mut t575 = t572;
													while t575 != 0 {
														let j = t575.trailing_zeros() as usize;
														t575 &= t575 - 1;
														let t576 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t573[j]);
														t574[j] = t576;
													}
													t571 = core::mem::transmute::<[u32; 8], R<1>>(t574);
												} else {
													t571 = i353605ab1b6da8e1(l, lid0, t557, t565);
												}
												let t577: R<1> = R([vceqq_u32(t559[0], t571[0])]);
												t558 = R([vbslq_u32(t557[0], t577[0], t558[0])]);
											}
											let t578: R<1> = R([vandq_u32(t544[0], t558[0])]);
											{
												x68 = R([vbslq_u32(t578[0], x71[0], x68[0])]);
											}
										}
									}
								}
								let t579: R<1> = R([vcneq_u32(x68[0], t54[0])]);
								let t580: R<1> = R([vandq_u32(t517[0], t579[0])]);
								{
									let t581: R<1>;
									let t582 = bits(&t580);
									if t582.count_ones() <= 2 {
										let t583 = core::mem::transmute::<R<1>, [u32; 8]>(x68);
										let mut t584 = [0u32; 8];
										let mut t585 = t582;
										while t585 != 0 {
											let j = t585.trailing_zeros() as usize;
											t585 &= t585 - 1;
											let t586 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t583[j]);
											t584[j] = t586;
										}
										t581 = core::mem::transmute::<[u32; 8], R<1>>(t584);
									} else {
										t581 = iede3aa064b7dd162(l, lid0, t580, x68);
									}
									x66 = R([vbslq_u32(t580[0], t581[0], x66[0])]);
								}
								let t587: R<1> = R([vbicq_u32(t517[0], t579[0])]);
								{
									let t588 = splat(6u32);
									let t589: R<1> = R([vceqq_u32(x58[0], t588[0])]);
									let t590: R<1> = R([vandq_u32(x12[0], t589[0])]);
									let t591: R<1> = R([vmvnq_u32(t590[0])]);
									let t592: R<1> = R([vorrq_u32(t591[0], x51[0])]);
									let t593: R<1> = R([vandq_u32(t587[0], t592[0])]);
									{
										x65 = R([vbslq_u32(t593[0], x24[0], x65[0])]);
										x66 = R([vbslq_u32(t593[0], x24[0], x66[0])]);
										let t594 = x24;
										x24 = R([vsubq_u32(x24[0], t593[0])]);
									}
								}
							}
							let t595 = splat64(x1 as usize as u64);
							x72 = i6b40cdb8f8db8b1e(l, lid0, t512, x0, t595, x8.as_mut_ptr() as *const u8, 0u32, x43);
							let t596: R<1> = R([vceqq_u32(x72[0], t54[0])]);
							let mut t597 = Z1;
							let t598: R<1> = R([vandq_u32(t512[0], t596[0])]);
							let t599: R<1> = R([vbicq_u32(t512[0], t596[0])]);
							{
								t597 = R([vbslq_u32(t598[0], t15[0], t597[0])]);
							}
							if any(&t599) {
								let t600: R<1>;
								let t601 = bits(&t599);
								if t601.count_ones() <= 2 {
									let t602 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
									let mut t603 = [0u32; 8];
									let mut t604 = t601;
									while t604 != 0 {
										let j = t604.trailing_zeros() as usize;
										t604 &= t604 - 1;
										let t605 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t602[j], 12u32);
										t603[j] = t605;
									}
									t600 = core::mem::transmute::<[u32; 8], R<1>>(t603);
								} else {
									let t606 = splat64(x1 as usize as u64);
									t600 = ie9dee7158312ecf0(l, lid0, t599, t606, x72, 12u32);
								}
								t597 = R([vbslq_u32(t599[0], t600[0], t597[0])]);
							}
							x73 = t597;
							let t607 = splat64(x1 as usize as u64);
							x74 = ifeff6312a7aa062f(l, lid0, t512, x0, t607, x8.as_mut_ptr() as *const u8, 0u32, x43);
							let t608: R<1> = R([vmulq_u32(t98[0], x23[0])]);
							let t609: R<1> = R([vaddq_u32(x4[0], t608[0])]);
							let t610 = words1(t609);
							stj_u32(t512, x59, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
							let t611: R<1> = R([x47[0]]);
							let t612: R<1> = R([vaddq_u32(x23[0], t91[0])]);
							let t613: R<1> = R([vmulq_u32(t98[0], t612[0])]);
							let t614: R<1> = R([vaddq_u32(x4[0], t613[0])]);
							let t615 = words1(t614);
							stj_u32(t512, t611, |j| (x1 as *mut u8).add(t615[j] as usize * 1));
							let t616: R<1> = R([vaddq_u32(x23[0], t514[0])]);
							let t617: R<1> = R([vmulq_u32(t98[0], t616[0])]);
							let t618: R<1> = R([vaddq_u32(x4[0], t617[0])]);
							let t619 = words1(t618);
							stj_u32(t512, x48, |j| (x1 as *mut u8).add(t619[j] as usize * 1));
							let t620: R<1> = R([x44[0]]);
							let t621: R<1> = R([vaddq_u32(x23[0], t98[0])]);
							let t622: R<1> = R([vmulq_u32(t98[0], t621[0])]);
							let t623: R<1> = R([vaddq_u32(x4[0], t622[0])]);
							let t624 = words1(t623);
							stj_u32(t512, t620, |j| (x1 as *mut u8).add(t624[j] as usize * 1));
							let t625: R<1> = R([x45[0]]);
							let t626 = splat(5u32);
							let t627: R<1> = R([vaddq_u32(x23[0], t626[0])]);
							let t628: R<1> = R([vmulq_u32(t98[0], t627[0])]);
							let t629: R<1> = R([vaddq_u32(x4[0], t628[0])]);
							let t630 = words1(t629);
							stj_u32(t512, t625, |j| (x1 as *mut u8).add(t630[j] as usize * 1));
							let t631 = splat(6u32);
							let t632: R<1> = R([vaddq_u32(x23[0], t631[0])]);
							let t633: R<1> = R([vmulq_u32(t98[0], t632[0])]);
							let t634: R<1> = R([vaddq_u32(x4[0], t633[0])]);
							let t635 = words1(t634);
							stj_u32(t512, x65, |j| (x1 as *mut u8).add(t635[j] as usize * 1));
							x75 = t15;
							x76 = 0u32;
							let mut t636 = t512;
							loop {
								let t637 = splat(x76);
								let t638: R<1> = R([vcltq_u32(t637[0], x48[0])]);
								t636 = R([vandq_u32(t636[0], t638[0])]);
								if !any(&t636) { break; }
								let t639 = splat64(x1 as usize as u64);
								let t640 = splat(x76);
								let t641 = x8.as_mut_ptr() as *const u8;
								x78 = i82bdfd4a23293c21(l, lid0, t636, x0, t639, t641, 0u32, x43, t640, &mut x77);
								x79 = t15;
								let t642: R<1> = R([vaddq_u32(x23[0], t102[0])]);
								let t643 = splat(4u32.wrapping_mul(x76));
								x80 = R([vaddq_u32(t642[0], t643[0])]);
								let t644: R<1> = R([vmulq_u32(t98[0], x80[0])]);
								let t645: R<1> = R([vaddq_u32(x4[0], t644[0])]);
								let t646 = words1(t645);
								stj_u32(t636, t15, |j| (x1 as *mut u8).add(t646[j] as usize * 1));
								let t647: R<1> = R([vceqq_u32(x78[0], t91[0])]);
								let t648: R<1> = R([vandq_u32(t636[0], t647[0])]);
								if any(&t648) {
									let t649: R<1>;
									let t650 = bits(&t648);
									if t650.count_ones() <= 2 {
										let t651 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t652 = core::mem::transmute::<R<1>, [u32; 8]>(x80);
										let t653 = core::mem::transmute::<R<2>, [u32; 16]>(x77);
										let mut t654 = [0u32; 8];
										let mut t655 = t650;
										while t655 != 0 {
											let j = t655.trailing_zeros() as usize;
											t655 &= t655 - 1;
											let t656 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t651[j], t652[j], ((t653[8 + j] as u64) << 32 | t653[j] as u64) as i64);
											t654[j] = t656;
										}
										t649 = core::mem::transmute::<[u32; 8], R<1>>(t654);
									} else {
										t649 = i942dc814623c258a(l, lid0, t648, x1, x4, x80, x77);
									}
									x81 = t649;
									let t657: R<1> = R([vcneq_u32(x81[0], t54[0])]);
									let t658: R<1> = R([vcgeq_u32(x81[0], x23[0])]);
									let t659: R<1> = R([vandq_u32(t657[0], t658[0])]);
									let t660: R<1> = R([vandq_u32(t648[0], t659[0])]);
									if any(&t660) {
										let t661 = splat(3u32);
										x78 = R([vbslq_u32(t660[0], t661[0], x78[0])]);
										let t662: R<1> = R([vaddq_u32(x81[0], t91[0])]);
										let t663: R<1> = R([vmulq_u32(t98[0], t662[0])]);
										let t664: R<1> = R([vaddq_u32(x4[0], t663[0])]);
										let t665 = ix_on(t660, t664);
										let t666 = ld_u32(x1 as *const u8, t665, 1);
										x79 = R([vbslq_u32(t660[0], t666[0], x79[0])]);
									}
									let t667: R<1> = R([vbicq_u32(t648[0], t659[0])]);
									if any(&t667) {
										let t668: R<1> = R([vcneq_u32(x81[0], t54[0])]);
										let t669: R<1> = R([vandq_u32(t667[0], t668[0])]);
										if any(&t669) {
											x78 = R([vbslq_u32(t669[0], t514[0], x78[0])]);
											let t670: R<1> = R([vaddq_u32(x81[0], t91[0])]);
											let t671: R<1> = R([vmulq_u32(t98[0], t670[0])]);
											let t672: R<1> = R([vaddq_u32(x4[0], t671[0])]);
											let t673 = ix_on(t669, t672);
											let t674 = ld_u32(x1 as *const u8, t673, 1);
											x79 = R([vbslq_u32(t669[0], t674[0], x79[0])]);
										}
										let t675: R<1> = R([vbicq_u32(t667[0], t668[0])]);
										{
											let t676: R<1> = R([vcneq_u32(x58[0], t54[0])]);
											let t677: R<1> = R([vandq_u32(x12[0], t676[0])]);
											let t678 = splat(if x76 == 0u32 { u32::MAX } else { 0 });
											let t679: R<1> = R([vandq_u32(t677[0], t678[0])]);
											let t680: R<1> = R([vandq_u32(t675[0], t679[0])]);
											{
												let t681: R<1>;
												let t682 = bits(&t680);
												if t682.count_ones() <= 2 {
													let mut t683 = [0u32; 8];
													let mut t684 = t682;
													while t684 != 0 {
														let j = t684.trailing_zeros() as usize;
														t684 &= t684 - 1;
														let t685 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t683[j] = t685;
													}
													t681 = core::mem::transmute::<[u32; 8], R<1>>(t683);
												} else {
													let t686 = ia74b283322bfa4b0(l, lid0, t680, 255u32, 255u32, 0u32);
													t681 = splat(t686);
												}
												x79 = R([vbslq_u32(t680[0], t681[0], x79[0])]);
											}
											let t687: R<1> = R([vbicq_u32(t675[0], t679[0])]);
											{
												let t688: R<1> = R([vceqq_u32(x58[0], t54[0])]);
												let mut t689 = Z1;
												let t690: R<1> = R([vandq_u32(t687[0], t688[0])]);
												let t691: R<1> = R([vbicq_u32(t687[0], t688[0])]);
												{
													let t692 = splat(254u32);
													t689 = R([vbslq_u32(t690[0], t692[0], t689[0])]);
												}
												{
													t689 = R([vbslq_u32(t691[0], x58[0], t689[0])]);
												}
												let t693: R<1>;
												let t694 = bits(&t687);
												if t694.count_ones() <= 2 {
													let t695 = core::mem::transmute::<R<1>, [u32; 8]>(x66);
													let t696 = core::mem::transmute::<R<1>, [u32; 8]>(t689);
													let mut t697 = [0u32; 8];
													let mut t698 = t694;
													while t698 != 0 {
														let j = t698.trailing_zeros() as usize;
														t698 &= t698 - 1;
														let t699 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t695[j], t696[j], x76);
														t697[j] = t699;
													}
													t693 = core::mem::transmute::<[u32; 8], R<1>>(t697);
												} else {
													t693 = i0ccbb6aa19eaf48c(l, lid0, t687, x66, t689, x76);
												}
												x79 = R([vbslq_u32(t687[0], t693[0], x79[0])]);
											}
										}
									}
								}
								let t700: R<1> = R([vceqq_u32(x78[0], t514[0])]);
								let t701: R<1> = R([vceqq_u32(x78[0], t98[0])]);
								let t702: R<1> = R([vorrq_u32(t700[0], t701[0])]);
								let t703: R<1> = R([vceqq_u32(x78[0], t626[0])]);
								let t704: R<1> = R([vorrq_u32(t702[0], t703[0])]);
								let t705: R<1> = R([vandq_u32(t636[0], t704[0])]);
								{
									let t706 = splat(1u32.wrapping_shl(x76 as u32));
									let t707: R<1> = R([vorrq_u32(x75[0], t706[0])]);
									x75 = R([vbslq_u32(t705[0], t707[0], x75[0])]);
								}
								let t708: R<1> = R([vmulq_u32(t98[0], x80[0])]);
								let t709: R<1> = R([vaddq_u32(x4[0], t708[0])]);
								let t710 = words1(t709);
								stj_u32(t636, x78, |j| (x1 as *mut u8).add(t710[j] as usize * 1));
								let t711: R<1> = R([vaddq_u32(x80[0], t91[0])]);
								let t712: R<1> = R([vmulq_u32(t98[0], t711[0])]);
								let t713: R<1> = R([vaddq_u32(x4[0], t712[0])]);
								let t714 = words1(t713);
								stj_u32(t636, x79, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
								let t715: R<1> = R([x77[0]]);
								let t716: R<1> = R([vaddq_u32(x80[0], t514[0])]);
								let t717: R<1> = R([vmulq_u32(t98[0], t716[0])]);
								let t718: R<1> = R([vaddq_u32(x4[0], t717[0])]);
								let t719 = words1(t718);
								stj_u32(t636, t715, |j| (x1 as *mut u8).add(t719[j] as usize * 1));
								let t720 = shr64(x77, 32u64 as u32);
								let t721: R<1> = R([t720[0]]);
								let t722 = splat(3u32);
								let t723: R<1> = R([vaddq_u32(x80[0], t722[0])]);
								let t724: R<1> = R([vmulq_u32(t98[0], t723[0])]);
								let t725: R<1> = R([vaddq_u32(x4[0], t724[0])]);
								let t726 = words1(t725);
								stj_u32(t636, t721, |j| (x1 as *mut u8).add(t726[j] as usize * 1));
								let t727: R<1> = R([vandq_u32(t636[0], live[0])]);
								let t728 = x76;
								x76 = x76.wrapping_add(1u32);
							}
							let t729: R<1> = R([vshlq_u32(t91[0], vreinterpretq_s32_u32(vandq_u32(x73[0], vdupq_n_u32(31))))]);
							x82 = R([vsubq_u32(t729[0], t91[0])]);
							let t730: R<1> = R([vshlq_u32(x52[0], vdupq_n_s32((8u32 & 31) as i32))]);
							let t731: R<1> = R([vorrq_u32(x60[0], t730[0])]);
							let t732: R<1> = R([vshlq_u32(x61[0], vdupq_n_s32((16u32 & 31) as i32))]);
							let t733: R<1> = R([vorrq_u32(t731[0], t732[0])]);
							let t734: R<1> = R([vandq_u32(x75[0], x82[0])]);
							let t735: R<1> = R([vceqq_u32(t734[0], x82[0])]);
							let t736: R<1> = R([vandq_u32(x74[0], t735[0])]);
							let mut t737 = Z1;
							let t738: R<1> = R([vandq_u32(t512[0], t736[0])]);
							let t739: R<1> = R([vbicq_u32(t512[0], t736[0])]);
							{
								let t740 = splat(536870912u32);
								t737 = R([vbslq_u32(t738[0], t740[0], t737[0])]);
							}
							{
								t737 = R([vbslq_u32(t739[0], t15[0], t737[0])]);
							}
							let t741: R<1> = R([vorrq_u32(t733[0], t737[0])]);
							let t742 = splat(3u32);
							let t743: R<1> = R([vaddq_u32(x23[0], t742[0])]);
							let t744: R<1> = R([vmulq_u32(t98[0], t743[0])]);
							let t745: R<1> = R([vaddq_u32(x4[0], t744[0])]);
							let t746 = words1(t745);
							stj_u32(t512, t741, |j| (x1 as *mut u8).add(t746[j] as usize * 1));
							let t747 = splat(7u32);
							let t748: R<1> = R([vaddq_u32(x23[0], t747[0])]);
							let t749: R<1> = R([vmulq_u32(t98[0], t748[0])]);
							let t750: R<1> = R([vaddq_u32(x4[0], t749[0])]);
							let t751 = words1(t750);
							stj_u32(t512, x75, |j| (x1 as *mut u8).add(t751[j] as usize * 1));
							let t752: R<1> = R([vmulq_u32(t98[0], x48[0])]);
							let t753: R<1> = R([vaddq_u32(t102[0], t752[0])]);
							let t754: R<1> = R([vaddq_u32(x23[0], t753[0])]);
							x23 = R([vbslq_u32(t512[0], t754[0], x23[0])]);
							let t755 = ne64(x46, x16);
							let t756: R<1> = R([vandq_u32(t512[0], t755[0])]);
							{
								let t757 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x25 = R([vbslq_u32(t756[0], t757[0], x25[0])]);
							}
						}
					}
				}
				let t758: R<1> = R([vandq_u32(t267[0], live[0])]);
				let t759 = x34;
				x34 = x34.wrapping_add(1u32);
				t267 = R([vandq_u32(t267[0], live[0])]);
			}
			if any(&live) {
				let t760: R<1> = R([vandq_u32(live[0], x22[0])]);
				if any(&t760) {
					let t761: R<1> = R([vmulq_u32(t98[0], x23[0])]);
					let t762: R<1> = R([vaddq_u32(x4[0], t761[0])]);
					let t763 = words1(t762);
					stj_u32(t760, t102, |j| (x1 as *mut u8).add(t763[j] as usize * 1));
					let t764: R<1> = R([x13[0]]);
					let t765: R<1> = R([vaddq_u32(x23[0], t91[0])]);
					let t766: R<1> = R([vmulq_u32(t98[0], t765[0])]);
					let t767: R<1> = R([vaddq_u32(x4[0], t766[0])]);
					let t768 = words1(t767);
					stj_u32(t760, t764, |j| (x1 as *mut u8).add(t768[j] as usize * 1));
					let t769 = splat(2u32);
					let t770: R<1> = R([vaddq_u32(x23[0], t769[0])]);
					let t771: R<1> = R([vmulq_u32(t98[0], t770[0])]);
					let t772: R<1> = R([vaddq_u32(x4[0], t771[0])]);
					let t773 = words1(t772);
					stj_u32(t760, t15, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
					let t774 = splat(3u32);
					let t775: R<1> = R([vaddq_u32(x23[0], t774[0])]);
					let t776: R<1> = R([vmulq_u32(t98[0], t775[0])]);
					let t777: R<1> = R([vaddq_u32(x4[0], t776[0])]);
					let t778 = splat(255u32);
					let t779 = words1(t777);
					stj_u32(t760, t778, |j| (x1 as *mut u8).add(t779[j] as usize * 1));
					let t780: R<1> = R([vaddq_u32(x23[0], t98[0])]);
					let t781: R<1> = R([vmulq_u32(t98[0], t780[0])]);
					let t782: R<1> = R([vaddq_u32(x4[0], t781[0])]);
					let t783 = words1(t782);
					stj_u32(t760, t54, |j| (x1 as *mut u8).add(t783[j] as usize * 1));
					let t784 = splat(5u32);
					let t785: R<1> = R([vaddq_u32(x23[0], t784[0])]);
					let t786: R<1> = R([vmulq_u32(t98[0], t785[0])]);
					let t787: R<1> = R([vaddq_u32(x4[0], t786[0])]);
					let t788 = words1(t787);
					stj_u32(t760, t54, |j| (x1 as *mut u8).add(t788[j] as usize * 1));
					let t789 = splat(6u32);
					let t790: R<1> = R([vaddq_u32(x23[0], t789[0])]);
					let t791: R<1> = R([vmulq_u32(t98[0], t790[0])]);
					let t792: R<1> = R([vaddq_u32(x4[0], t791[0])]);
					let t793 = words1(t792);
					stj_u32(t760, t54, |j| (x1 as *mut u8).add(t793[j] as usize * 1));
					let t794 = splat(7u32);
					let t795: R<1> = R([vaddq_u32(x23[0], t794[0])]);
					let t796: R<1> = R([vmulq_u32(t98[0], t795[0])]);
					let t797: R<1> = R([vaddq_u32(x4[0], t796[0])]);
					let t798 = words1(t797);
					stj_u32(t760, t15, |j| (x1 as *mut u8).add(t798[j] as usize * 1));
					let t799: R<1> = R([vaddq_u32(x4[0], t142[0])]);
					let t800 = words1(t799);
					stj_u32(t760, x24, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
					res = R([vbslq_u32(t760[0], t15[0], res[0])]);
					live = R([vbicq_u32(live[0], t760[0])]);
				}
				if any(&live) {
					let t801: R<1> = R([vmulq_u32(t98[0], x23[0])]);
					let t802: R<1> = R([vaddq_u32(x4[0], t801[0])]);
					let t803 = splat(6u32);
					let t804 = words1(t802);
					stj_u32(live, t803, |j| (x1 as *mut u8).add(t804[j] as usize * 1));
					let t805: R<1> = R([x13[0]]);
					let t806: R<1> = R([vaddq_u32(x23[0], t91[0])]);
					let t807: R<1> = R([vmulq_u32(t98[0], t806[0])]);
					let t808: R<1> = R([vaddq_u32(x4[0], t807[0])]);
					let t809 = words1(t808);
					stj_u32(live, t805, |j| (x1 as *mut u8).add(t809[j] as usize * 1));
					let t810 = splat(2u32);
					let t811: R<1> = R([vaddq_u32(x23[0], t810[0])]);
					let t812: R<1> = R([vmulq_u32(t98[0], t811[0])]);
					let t813: R<1> = R([vaddq_u32(x4[0], t812[0])]);
					let t814 = words1(t813);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t814[j] as usize * 1));
					let t815 = splat(255u32);
					let t816: R<1> = R([vorrq_u32(t815[0], x15[0])]);
					let t817 = splat(3u32);
					let t818: R<1> = R([vaddq_u32(x23[0], t817[0])]);
					let t819: R<1> = R([vmulq_u32(t98[0], t818[0])]);
					let t820: R<1> = R([vaddq_u32(x4[0], t819[0])]);
					let t821 = words1(t820);
					stj_u32(live, t816, |j| (x1 as *mut u8).add(t821[j] as usize * 1));
					let t822: R<1> = R([vaddq_u32(x23[0], t98[0])]);
					let t823: R<1> = R([vmulq_u32(t98[0], t822[0])]);
					let t824: R<1> = R([vaddq_u32(x4[0], t823[0])]);
					let t825 = words1(t824);
					stj_u32(live, t54, |j| (x1 as *mut u8).add(t825[j] as usize * 1));
					let t826 = splat(5u32);
					let t827: R<1> = R([vaddq_u32(x23[0], t826[0])]);
					let t828: R<1> = R([vmulq_u32(t98[0], t827[0])]);
					let t829: R<1> = R([vaddq_u32(x4[0], t828[0])]);
					let t830 = words1(t829);
					stj_u32(live, t54, |j| (x1 as *mut u8).add(t830[j] as usize * 1));
					let t831: R<1> = R([vaddq_u32(x23[0], t803[0])]);
					let t832: R<1> = R([vmulq_u32(t98[0], t831[0])]);
					let t833: R<1> = R([vaddq_u32(x4[0], t832[0])]);
					let t834 = words1(t833);
					stj_u32(live, t54, |j| (x1 as *mut u8).add(t834[j] as usize * 1));
					x83 = R([vbslq_u32(live[0], t15[0], x83[0])]);
					x84 = 0u32;
					let mut t835 = live;
					loop {
						let t836 = splat(x84);
						let t837: R<1> = R([vcltq_u32(t836[0], x14[0])]);
						t835 = R([vandq_u32(t835[0], t837[0])]);
						if !any(&t835) { break; }
						let t838 = x8.as_mut_ptr() as *const u8;
						x86 = i0bdb27d0700496bf(l, lid0, t835, x0, x1, t838, 0u32, x84, &mut x85);
						x87 = t15;
						let t839: R<1> = R([vaddq_u32(x23[0], t102[0])]);
						let t840 = splat(4u32.wrapping_mul(x84));
						x88 = R([vaddq_u32(t839[0], t840[0])]);
						let t841: R<1> = R([vceqq_u32(x86[0], t91[0])]);
						let t842: R<1> = R([vandq_u32(t835[0], t841[0])]);
						if any(&t842) {
							let t843: R<1>;
							let t844 = bits(&t842);
							if t844.count_ones() <= 2 {
								let t845 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t846 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
								let t847 = core::mem::transmute::<R<2>, [u32; 16]>(x85);
								let mut t848 = [0u32; 8];
								let mut t849 = t844;
								while t849 != 0 {
									let j = t849.trailing_zeros() as usize;
									t849 &= t849 - 1;
									let t850 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t845[j], t846[j], ((t847[8 + j] as u64) << 32 | t847[j] as u64) as i64);
									t848[j] = t850;
								}
								t843 = core::mem::transmute::<[u32; 8], R<1>>(t848);
							} else {
								t843 = i942dc814623c258a(l, lid0, t842, x1, x4, x23, x85);
							}
							x89 = t843;
							let t851: R<1> = R([vceqq_u32(x89[0], t54[0])]);
							let t852: R<1> = R([vandq_u32(t842[0], t851[0])]);
							{
								res = R([vbslq_u32(t852[0], t803[0], res[0])]);
								live = R([vbicq_u32(live[0], t852[0])]);
							}
							let t853: R<1> = R([vandq_u32(t842[0], live[0])]);
							if any(&t853) {
								x86 = R([vbslq_u32(t853[0], t810[0], x86[0])]);
								let t854: R<1> = R([vaddq_u32(x89[0], t91[0])]);
								let t855: R<1> = R([vmulq_u32(t98[0], t854[0])]);
								let t856: R<1> = R([vaddq_u32(x4[0], t855[0])]);
								let t857 = ix_on(t853, t856);
								let t858 = ld_u32(x1 as *const u8, t857, 1);
								x87 = R([vbslq_u32(t853[0], t858[0], x87[0])]);
							}
						}
						let t859: R<1> = R([vbicq_u32(t835[0], t841[0])]);
						if any(&t859) {
							let t860: R<1> = R([vceqq_u32(x86[0], t803[0])]);
							let t861: R<1> = R([vandq_u32(t859[0], t860[0])]);
							{
								res = R([vbslq_u32(t861[0], t803[0], res[0])]);
								live = R([vbicq_u32(live[0], t861[0])]);
							}
							let t862: R<1> = R([vbicq_u32(t859[0], t860[0])]);
							if any(&t862) {
								let t863: R<1> = R([vceqq_u32(x86[0], t15[0])]);
								let t864: R<1> = R([vandq_u32(t862[0], t863[0])]);
								{
									res = R([vbslq_u32(t864[0], t102[0], res[0])]);
									live = R([vbicq_u32(live[0], t864[0])]);
								}
							}
						}
						let t865: R<1> = R([vandq_u32(t835[0], live[0])]);
						if any(&t865) {
							let t866 = splat(1u32.wrapping_shl(x84 as u32));
							let t867: R<1> = R([vorrq_u32(x83[0], t866[0])]);
							x83 = R([vbslq_u32(t865[0], t867[0], x83[0])]);
							let t868: R<1> = R([vmulq_u32(t98[0], x88[0])]);
							let t869: R<1> = R([vaddq_u32(x4[0], t868[0])]);
							let t870 = words1(t869);
							stj_u32(t865, x86, |j| (x1 as *mut u8).add(t870[j] as usize * 1));
							let t871: R<1> = R([vaddq_u32(x88[0], t91[0])]);
							let t872: R<1> = R([vmulq_u32(t98[0], t871[0])]);
							let t873: R<1> = R([vaddq_u32(x4[0], t872[0])]);
							let t874 = words1(t873);
							stj_u32(t865, x87, |j| (x1 as *mut u8).add(t874[j] as usize * 1));
							let t875: R<1> = R([x85[0]]);
							let t876: R<1> = R([vaddq_u32(x88[0], t810[0])]);
							let t877: R<1> = R([vmulq_u32(t98[0], t876[0])]);
							let t878: R<1> = R([vaddq_u32(x4[0], t877[0])]);
							let t879 = words1(t878);
							stj_u32(t865, t875, |j| (x1 as *mut u8).add(t879[j] as usize * 1));
							let t880 = shr64(x85, 32u64 as u32);
							let t881: R<1> = R([t880[0]]);
							let t882: R<1> = R([vaddq_u32(x88[0], t817[0])]);
							let t883: R<1> = R([vmulq_u32(t98[0], t882[0])]);
							let t884: R<1> = R([vaddq_u32(x4[0], t883[0])]);
							let t885 = words1(t884);
							stj_u32(t865, t881, |j| (x1 as *mut u8).add(t885[j] as usize * 1));
						}
						let t886: R<1> = R([vandq_u32(t835[0], live[0])]);
						let t887 = x84;
						x84 = x84.wrapping_add(1u32);
						t835 = R([vandq_u32(t835[0], live[0])]);
					}
					if any(&live) {
						let t888 = splat(7u32);
						let t889: R<1> = R([vaddq_u32(x23[0], t888[0])]);
						let t890: R<1> = R([vmulq_u32(t98[0], t889[0])]);
						let t891: R<1> = R([vaddq_u32(x4[0], t890[0])]);
						let t892 = words1(t891);
						stj_u32(live, x83, |j| (x1 as *mut u8).add(t892[j] as usize * 1));
						let t893: R<1> = R([vaddq_u32(x4[0], t142[0])]);
						let t894 = words1(t893);
						stj_u32(live, x24, |j| (x1 as *mut u8).add(t894[j] as usize * 1));
						res = R([vbslq_u32(live[0], t15[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `sk_atomic_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if95734dc60f87a8b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x1 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z1;
		let t6: R<1> = R([vcneq_u32(x2[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8: R<1> = R([vsubq_u32(x2[0], t7[0])]);
		x3 = ifa235788f3a6c942(l, lid0, t4, x1, x2, t8);
		let t9: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		{
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t11: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t11) {
			x2 = x3;
		}
		let t12: R<1> = R([vandq_u32(t4[0], live[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
}

/// `po_added`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if970ca69a8884664(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = i656208bb0ca58c3e(l, lid0, live, a0, 65536u64);
	let t1 = ic48619a771d6bc6f(l, lid0, live, t0, a1);
	let t2 = ib808d7228f9513aa(l, lid0, live, x2, t1);
	let t3 = ic48619a771d6bc6f(l, lid0, live, x1, t2);
	let t4 = i656208bb0ca58c3e(l, lid0, live, a2, 65536u64);
	res = ic48619a771d6bc6f(l, lid0, live, t3, t4);
	return res;
}

/// `wave_head_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if97b19c99a907041(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if984483fd4c3f8d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `fx_wants`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9baf0ef4d8a2ea8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `refused`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cb0dc09e4ef856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `xt_full`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9da0b9424b9f860(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 120]; 8] {
	let mut x12 = [[0u8; 120]; 8];
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9fc53d59e91c29f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i2cab3e7538638aa3(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t10 = i2cab3e7538638aa3(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `probe_of_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa06e5dbf74fe25b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 208]; 8] {
	let mut x6 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = i759d10f533d75784(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t3[j] as usize * 208));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa235788f3a6c942(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `made_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa4348aa083c0079(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8) -> bool {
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
	let t0 = i6e79adbd32c800ab(l, lid0, live, x1, 328u32.wrapping_add(x5), 328u32.wrapping_add(x5).wrapping_add(x6));
	if any(&live) { core::ptr::copy(t0.as_ptr(), x3 as *mut u8, 24); }
	res = 1i32 != 0;
	return res;
}

/// `wv_rfits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa6c6b4f14eec84b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x4);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat(x4);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<1> = R([x5[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t32 = [0u32; 16];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t28 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				let t36 = splat(x4);
				t28 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 120);
			let t39 = splat(4u32);
			let t40: R<1> = R([vaddq_u32(x5[0], t39[0])]);
			let t41: R<1> = R([t40[0]]);
			let t42 = t38 + cat_w(t41, Z1);
			let t43 = lda_u32(t42, t27);
			let t44: R<1> = R([vshlq_u32(t43[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t45 = splat(255u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47: R<2>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 16], R<2>>(t52);
			} else {
				t47 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57: R<1> = R([vandq_u32(t27[0], t56[0])]);
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t57[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t57[0])]);
			}
		}
		let t59: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 120);
			let t62: R<1>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = core::mem::transmute::<[u32; 8], R<1>>(t66);
			} else {
				t62 = i8923314ba697ade8(l, lid0, t59, t61, x5);
			}
			let t69: R<1> = R([vandq_u32(t59[0], t62[0])]);
			let mut t70: R<1> = t62;
			if any(&t69) {
				let t71: R<2>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t75 = [0u32; 16];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[8 + j] = (t78 >> 32) as u32;
					}
					t71 = core::mem::transmute::<[u32; 16], R<2>>(t75);
				} else {
					let t79 = splat(x4);
					t71 = ida10d64194e4ab8c(l, lid0, t69, x2, x3, t79);
				}
				let t80 = i5084ed37c136b86c(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = R([vbslq_u32(t69[0], t81[0], t70[0])]);
			}
			let t82: R<1> = R([vandq_u32(t59[0], t70[0])]);
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t82[0], t83[0], res[0])]);
				live = R([vbicq_u32(live[0], t82[0])]);
			}
		}
		let t84: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t86[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa758b5c08dc570e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `px_hash_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa8853ba4c459586(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i4f183bad7316eb74(l, lid0, live, x0, x1, x5);
			x4 = i2051413a3e6cf3cc(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifafffa1b7f841489(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia15e57508cc34329(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `sk_sat_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb0ed58d024ed8fa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + x1;
	let t1 = lt64(t0, x0);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(18446744073709551615u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6 = x0 + x1;
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `plan_order_patterns_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb337cb0dc3335fc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = id5fcf8ed9112f9b0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id5fcf8ed9112f9b0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbc44c644352c743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(36u64);
	x3 = lda_u8(t0, live);
	let t1 = x0 + splat64(37u64);
	x4 = lda_u8(t1, live);
	let t2 = x0 + splat64(38u64);
	x5 = lda_u8(t2, live);
	let t3: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((4u32 & 31) as i32))]);
	let t4: R<1> = R([vorrq_u32(x3[0], t3[0])]);
	let t5: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t6: R<1> = R([vorrq_u32(t4[0], t5[0])]);
	let t7 = x0 + splat64(10u64);
	let t8 = lda_u8(t7, live);
	let t9: R<1> = R([vshlq_u32(t8[0], vdupq_n_s32((12u32 & 31) as i32))]);
	x6 = R([vorrq_u32(t6[0], t9[0])]);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t10 = x0 + splat64(32u32.wrapping_add(x7) as u64);
		let t11 = lda_u8(t10, live);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x7)) & 31) as i32))]);
		x6 = R([vorrq_u32(x6[0], t12[0])]);
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0802e85d949ee57f(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		let t14 = x2 + splat64((x9 as u64).wrapping_mul(4u64));
		let t15 = Z1;
		sta_u32(t14, live, t15);
		let t16 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t17 = i0802e85d949ee57f(l, lid0, live, x0, 24u64);
	let t18 = x2 + splat64(1u64.wrapping_mul(4u64));
	sta_u32(t18, live, t17);
	let t19 = x2 + splat64(3u64.wrapping_mul(4u64));
	let t20 = splat(16u32);
	sta_u32(t19, live, t20);
	let t21 = x2 + splat64(4u64.wrapping_mul(4u64));
	sta_u32(t21, live, x6);
	let t22 = i0802e85d949ee57f(l, lid0, live, x0, 44u64);
	let t23 = x2 + splat64(5u64.wrapping_mul(4u64));
	sta_u32(t23, live, t22);
	let t24 = x2 + splat64(6u64.wrapping_mul(4u64));
	let t25 = splat(1u32);
	sta_u32(t24, live, t25);
	let t26: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t27 = x2 + splat64(7u64.wrapping_mul(4u64));
	sta_u32(t27, live, t26);
	let t28: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t29: R<1> = R([vaddq_u32(t28[0], x4[0])]);
	let t30 = x2 + splat64(8u64.wrapping_mul(4u64));
	sta_u32(t30, live, t29);
	let t31: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t32: R<1> = R([vaddq_u32(t31[0], x4[0])]);
	let t33: R<1> = R([vaddq_u32(t32[0], x5[0])]);
	let t34 = x2 + splat64(9u64.wrapping_mul(4u64));
	sta_u32(t34, live, t33);
	let t35 = i0802e85d949ee57f(l, lid0, live, x0, 40u64);
	let t36 = x2 + splat64(10u64.wrapping_mul(4u64));
	sta_u32(t36, live, t35);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t37 = i0802e85d949ee57f(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		let t38 = x2 + splat64((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64));
		sta_u32(t38, live, t37);
		let t39 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t40 = x2 + splat64(19u64.wrapping_mul(4u64));
	let t41 = splat(255u32);
	sta_u32(t40, live, t41);
	let t42 = x2 + splat64(20u64.wrapping_mul(4u64));
	let t43 = splat(14641u32);
	sta_u32(t42, live, t43);
	let t44 = i0802e85d949ee57f(l, lid0, live, x0, 16u64);
	let t45 = x2 + splat64(23u64.wrapping_mul(4u64));
	sta_u32(t45, live, t44);
	let t46 = i0802e85d949ee57f(l, lid0, live, x0, 80u64);
	let t47 = x2 + splat64(24u64.wrapping_mul(4u64));
	sta_u32(t47, live, t46);
	let t48 = i0802e85d949ee57f(l, lid0, live, x0, 12u64);
	let t49: R<1> = R([vaddq_u32(t48[0], t25[0])]);
	let t50 = x2 + splat64(25u64.wrapping_mul(4u64));
	sta_u32(t50, live, t49);
	let t51: R<1> = R([x8[0]]);
	let t52 = lt64(cat_w(t51, Z1), x1);
	let mut t53 = Z1;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	{
		let t56 = splat(7u32);
		let t57: R<1> = R([vaddq_u32(x8[0], t56[0])]);
		let t58: R<1> = R([vshlq_u32(t57[0], vdupq_n_s32(-3))]);
		let t59 = splat(8u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		t53 = R([vbslq_u32(t54[0], t60[0], t53[0])]);
	}
	{
		let t61 = Z1;
		t53 = R([vbslq_u32(t55[0], t61[0], t53[0])]);
	}
	let t62 = x2 + splat64(30u64.wrapping_mul(4u64));
	sta_u32(t62, live, t53);
}

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf29e6a87ce9f48(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = R([vandq_u32(t5[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z1);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(x6[0], t15[0])]);
			let t17 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t17, x5, t16);
			let t18: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t19: R<1> = R([vandq_u32(t14[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `tr_key_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc0f394f048a7536(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = x1;
	x5 = 0u32;
	't0: loop {
		if !(x5.wrapping_add(x2) < x3) { break; }
		't1: {
			if (((((x0).wrapping_shr(((8u32).wrapping_add(x5)) as u32)) & (1u32))) == (0u32)) {
				break 't1;
			}
			if ((x4) == (0u32)) {
				res = x5;
				return res;
			}
			let t2 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	if ((((x0) & (255u32))) != (0u32)) {
		if ((x4) == (0u32)) {
			res = (x0 & 255u32).wrapping_sub(1u32);
			return res;
		}
		let t4 = x4;
		x4 = x4.wrapping_sub(1u32);
	}
	res = x3.wrapping_sub(1u32);
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc18ab832c9fc59e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ie73f551d53e0ac68(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}


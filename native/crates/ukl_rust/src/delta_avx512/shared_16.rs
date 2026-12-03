//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `chains_names_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6363d7ba00f21bff(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x16, mut x18] = [Z1; 2];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i2854445ffed4a333(l, lid0, live, t11);
		x14 = 0u32;
		loop {
			if !(x14 < 24u32) { break; }
			let t13 = ic639b04a99bb38ef(l, lid0, live, x12);
			let t14 = i7a65648a5ac5d0ec(l, lid0, live, x12, t13.wrapping_sub(24u32).wrapping_add(x14));
			let t15 = i3f926715c4274649(l, lid0, live, t14.as_ptr());
			x16 = i5e66a950da9fb2e6(l, lid0, live, t12.as_ptr(), t14.as_ptr(), t15);
			let t16 = splat(4294967295u32);
			let t17: R<1> = R([vceqq_u32(x16[0], t16[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(live[0], t17[0])]);
			let t20: R<1> = R([vbicq_u32(live[0], t17[0])]);
			{
				let t21 = Z1;
				t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
			}
			{
				t18 = R([vbslq_u32(t20[0], x16[0], t18[0])]);
			}
			let t22 = bits(&live);
			if t22 != 0 {
			    let j = 31 - t22.leading_zeros() as usize;
			    (x11.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t18)[j]);
			}
			let t23 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		x17 = 0u32;
		loop {
			if !(x17 < 156u32) { break; }
			let t24 = splat(4294967295u32);
			x18 = t24;
			let mut t25: bool = x17 != 0u32;
			if t25 {
				t25 = x17 != 111u32;
			}
			if t25 {
				let t26: u32;
				if ((x17) < (111u32)) {
					t26 = x17.wrapping_sub(1u32);
				} else {
					t26 = x17.wrapping_sub(2u32);
				}
				let t27 = i7a65648a5ac5d0ec(l, lid0, live, x12, t26);
				let t28 = i3f926715c4274649(l, lid0, live, t27.as_ptr());
				x18 = i5e66a950da9fb2e6(l, lid0, live, t12.as_ptr(), t27.as_ptr(), t28);
			}
			let t29: R<1> = R([vceqq_u32(x18[0], t24[0])]);
			let mut t30 = Z1;
			let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
			let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
			{
				let t33 = Z1;
				t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
			}
			{
				t30 = R([vbslq_u32(t32[0], x18[0], t30[0])]);
			}
			let t34 = bits(&live);
			if t34 != 0 {
			    let j = 31 - t34.leading_zeros() as usize;
			    (x11.wrapping_add((576u32.wrapping_add(4u32.wrapping_mul(x17)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t30)[j]);
			}
			let t35 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		(x11.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(472usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(476usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(480usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(496usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(500usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(508usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(512usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(520usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(528usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(536usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `wave_seed_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63913fc28892abbc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = id6ed5cdb6623b172(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id6ed5cdb6623b172(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `merge_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6399917cc34b4fba(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_pscan_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6403b45b47a5236d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6413513516dfe483(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(a0);
		t0 = i3a009b85300785f3(l, lid0, live, x0, x1, t1);
	}
	res = t0;
	return res;
}

/// `delta_set_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64171258a33c2bed(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(16u32).wrapping_sub(1u32).checked_div(16u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `seq_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i644cfea5b7cc54f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = ia3be7f6f4982494a(l, lid0, live, x0, x1, x2);
	let t0: i64;
	if ((a0) == (0u32)) {
		let t1 = i4fac18e7d22801c1(l, lid0, live, x0, x1, x2, a1 >= 3u32);
		t0 = iefb0112ff9c6b25b(l, lid0, live, a1, x3, t1);
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `ch_reaches`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64636761eb6ea6c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = i25f768ffde258994(l, lid0, live, x0, x5);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i7bf2f0baf37b246f(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = i25f768ffde258994(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i7bf2f0baf37b246f(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = i25f768ffde258994(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = ibe35eb0c1eeabde3(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = i25f768ffde258994(l, lid0, live, x0, x7);
						(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = i25f768ffde258994(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = i25f768ffde258994(l, lid0, live, x0, x11);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `enc_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64966da535ac2d9c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `chains_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64970fcb2e653cde(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ib1e659193659b360(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib1e659193659b360(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i649a7309c9702f71(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 184);
	let t3 = i134db8613b1ab0de(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t5[j] as usize * 184));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t9[j] as usize * 184));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t12[j] as usize * 184));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t15[j] as usize * 184));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t17[j] as usize * 184));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t23, 184);
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
	let t27: R<1> = R([vorrq_u32(t22[0], t26[0])]);
	let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
	{
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		let t29 = ix_on(live, t6);
		let t30 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t29, 80);
		let t31: R<1> = R([vtstq_u32(t30[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		if any(&t32) {
			let t33: R<1>;
			let t34 = bits(&t32);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 16];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
					t35[j] = t37;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
			} else {
				let t38: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
				let t39: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
				let t40 = cat_w(lo(t38), lo(t39));
				let t41 = splat64(x0b as usize as u64) + t40;
				let t42 = cat_w(lo(t41), hi(t41));
				t33 = i046cb95311d890c8(l, lid0, t32, t42, t25);
			}
			let t43 = splat(16u32);
			let t44: R<1> = R([vcltq_u32(t33[0], t43[0])]);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t32[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t32[0], t44[0])]);
			if any(&t46) {
				let t48 = ix_on(t46, t6);
				let t49 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t48, 80);
				let t50: R<1>;
				let t51 = bits(&t46);
				if t51.count_ones() <= 2 {
					let mut t52 = [0u32; 16];
					let mut t53 = t51;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
						t52[j] = t54;
					}
					t50 = core::mem::transmute::<[u32; 16], R<1>>(t52);
				} else {
					let t55: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
					let t56: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
					let t57 = cat_w(lo(t55), lo(t56));
					let t58 = splat64(x0b as usize as u64) + t57;
					let t59 = cat_w(lo(t58), hi(t58));
					t50 = i046cb95311d890c8(l, lid0, t46, t59, t25);
				}
				let t60 = splat(8u32);
				let t61: R<1> = R([vmulq_u32(t60[0], t50[0])]);
				let t62 = splat(648u32);
				let t63: R<1> = R([vaddq_u32(t62[0], t61[0])]);
				let t64: R<1> = R([t63[0]]);
				let t65 = t49 + cat_w(t64, Z1);
				let t66 = lda_u64(t65, t46);
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], t66[r], t45[r])));
			}
			{
				let t67 = splat64(0u64);
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t67[r], t45[r])));
			}
			x3 = t45;
			let t68 = eq64(x3, splat64(0u64));
			let t69: R<1> = R([vandq_u32(t32[0], t68[0])]);
			{
				live = R([vbicq_u32(live[0], t69[0])]);
			}
			let t70: R<1> = R([vandq_u32(t32[0], live[0])]);
			if any(&t70) {
				let t71 = ix_on(t70, t6);
				let t72 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t71, 80);
				let t73 = t72 + splat64(632u64);
				x4 = lda_u32(t73, t70);
				let t74 = splat(3u32);
				let t75 = words1(t0);
				stj_u32(t70, t74, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t75[j] as usize * 184));
				let t76: R<2>;
				let t77 = bits(&t70);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
					let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t80 = [0u32; 32];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t78[16 + j] as u64) << 32 | t78[j] as u64, t79[j]);
						let t83: u64 = t82;
						t80[j] = t83 as u32;
						t80[16 + j] = (t83 >> 32) as u32;
					}
					t76 = core::mem::transmute::<[u32; 32], R<2>>(t80);
				} else {
					t76 = ib078bf246a262a09(l, lid0, t70, x3, x4);
				}
				let t84 = words1(t0);
				stj_u64(t70, t76, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t84[j] as usize * 184));
				let t85 = ix_on(t70, t6);
				let t86 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t85, 80);
				let t87: R<2>;
				let t88 = bits(&t70);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 32];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
						let t92: u64 = t91 as u64;
						t89[j] = t92 as u32;
						t89[16 + j] = (t92 >> 32) as u32;
					}
					t87 = core::mem::transmute::<[u32; 32], R<2>>(t89);
				} else {
					let t93: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
					let t94: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
					let t95 = cat_w(lo(t93), lo(t94));
					let t96 = splat64(x0b as usize as u64) + t95;
					let t97 = cat_w(lo(t96), hi(t96));
					t87 = i238eace50ba912d6(l, lid0, t70, t97, 0u32);
				}
				let t98: R<1>;
				let t99 = bits(&t70);
				if t99.count_ones() <= 2 {
					let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t87);
					let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t102 = [0u32; 16];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t100[16 + j] as u64) << 32 | t100[j] as u64) as i64, t101[j]);
						t102[j] = t104;
					}
					t98 = core::mem::transmute::<[u32; 16], R<1>>(t102);
				} else {
					t98 = i3e5aa0d5c66006d2(l, lid0, t70, t87, x4);
				}
				let t105 = splat(4u32);
				let t106: R<1> = R([vmulq_u32(t105[0], t98[0])]);
				let t107: R<1> = R([t106[0]]);
				let t108 = x3 + cat_w(t107, Z1);
				let t109 = t86 + t108;
				let t110 = lda_u32(t109, t70);
				let t111 = words1(t0);
				stj_u32(t70, t110, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t111[j] as usize * 184));
				let t112 = words1(t0);
				stj_u32(t70, t25, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t112[j] as usize * 184));
				live = R([vbicq_u32(live[0], t70[0])]);
			}
		}
		if any(&live) {
			let t113 = iaa2ac57c32c3b08e(l, lid0, live, x0b, x0i, x1);
			let t114: R<1> = R([vmvnq_u32(t113[0])]);
			let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
			if any(&t115) {
				let t116 = ix_on(t115, t0);
				let t117 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t116, 184);
				let t118 = words1(t0);
				stj_u32(t115, t117, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t118[j] as usize * 184));
				live = R([vbicq_u32(live[0], t115[0])]);
			}
			if any(&live) {
				x5 = t25;
				let mut t119 = live;
				loop {
					let t120 = ix_on(t119, t0);
					let t121 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t120, 184);
					let t122: R<1> = R([vcltq_u32(x5[0], t121[0])]);
					let t123 = ix_on(t119, t6);
					let t124 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t123, 80);
					let t125: R<1> = R([vcltq_u32(x5[0], t124[0])]);
					let t126: R<1> = R([vandq_u32(t122[0], t125[0])]);
					let t127: R<1> = R([vandq_u32(t119[0], t126[0])]);
					let mut t128: R<1> = t126;
					if any(&t127) {
						let t129 = ix_on(t127, t6);
						let t130 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t129, 80);
						let t131: R<1> = R([x5[0]]);
						let t132 = t130 + cat_w(t131, Z1);
						let t133 = lda_u8(t132, t127);
						let t134: R<1>;
						let t135 = bits(&t127);
						if t135.count_ones() <= 2 {
							let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let mut t137 = [0u32; 16];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t136[j]);
								t137[j] = t139;
							}
							t134 = core::mem::transmute::<[u32; 16], R<1>>(t137);
						} else {
							let t140: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
							let t141: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
							let t142 = cat_w(lo(t140), lo(t141));
							let t143 = splat64(x0b as usize as u64) + t142;
							let t144 = cat_w(lo(t143), hi(t143));
							t134 = i046cb95311d890c8(l, lid0, t127, t144, x5);
						}
						let t145: R<1> = R([vceqq_u32(t133[0], t134[0])]);
						t128 = R([vbslq_u32(t127[0], t145[0], t128[0])]);
					}
					t119 = R([vandq_u32(t119[0], t128[0])]);
					if !any(&t119) { break; }
					let t146 = x5;
					x5 = R([vsubq_u32(x5[0], t119[0])]);
				}
				x6 = 0u32;
				let mut t147 = live;
				loop {
					let mut t148 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
					if (((x6) < (2u32))) {
						let t149 = ix_on(t147, t0);
						let t150 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t149, 184);
						t148 = R([vcltq_u32(x5[0], t150[0])]);
					}
					t147 = R([vandq_u32(t147[0], t148[0])]);
					if !any(&t147) { break; }
					let mut t151 = Z1;
					let mut t152 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
					if (((x6) == (1u32))) {
						let t153 = ix_on(t147, t0);
						let t154 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t153, 184);
						let t155 = splat(1u32);
						t152 = R([vceqq_u32(t154[0], t155[0])]);
					}
					let t156 = ix_on(t147, t6);
					let t157 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t156, 80);
					let t158 = ne64(t157, splat64(0u64));
					let t159: R<1> = R([vandq_u32(t152[0], t158[0])]);
					let t160 = ix_on(t147, t6);
					let t161 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t160, 80);
					let t162: R<1> = R([vcneq_u32(t161[0], t16[0])]);
					let t163: R<1> = R([vandq_u32(t159[0], t162[0])]);
					let t164: R<1> = R([vandq_u32(t147[0], t163[0])]);
					if any(&t164) {
						let t165 = ix_on(t164, t6);
						let t166 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t165, 80);
						let t167: R<1>;
						let t168 = bits(&t164);
						if t168.count_ones() <= 2 {
							let mut t169 = [0u32; 16];
							let mut t170 = t168;
							while t170 != 0 {
								let j = t170.trailing_zeros() as usize;
								t170 &= t170 - 1;
								let t171 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
								t169[j] = t171;
							}
							t167 = core::mem::transmute::<[u32; 16], R<1>>(t169);
						} else {
							let t172: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
							let t173: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64(x0b as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t167 = i046cb95311d890c8(l, lid0, t164, t176, t25);
						}
						let t177: R<2>;
						let t178 = bits(&t164);
						if t178.count_ones() <= 2 {
							let t179 = core::mem::transmute::<R<2>, [u32; 32]>(t166);
							let t180 = core::mem::transmute::<R<1>, [u32; 16]>(t167);
							let mut t181 = [0u32; 32];
							let mut t182 = t178;
							while t182 != 0 {
								let j = t182.trailing_zeros() as usize;
								t182 &= t182 - 1;
								let t183 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t179[16 + j] as u64) << 32 | t179[j] as u64) as usize as *const u8, t180[j]);
								let t184: u64 = t183 as usize as u64;
								t181[j] = t184 as u32;
								t181[16 + j] = (t184 >> 32) as u32;
							}
							t177 = core::mem::transmute::<[u32; 32], R<2>>(t181);
						} else {
							t177 = i227c51ba3514b5aa(l, lid0, t164, t166, t167);
						}
						x7 = t177;
						let t185 = addrs_w(x7, t164);
						let t186 = ne64(x7, splat64(0u64));
						let t187: R<1> = R([vandq_u32(t164[0], t186[0])]);
						if any(&t187) {
							let t188: R<2>;
							let t189 = bits(&t187);
							if t189.count_ones() <= 2 {
								let mut t190 = [0u32; 32];
								let mut t191 = t189;
								while t191 != 0 {
									let j = t191.trailing_zeros() as usize;
									t191 &= t191 - 1;
									let t192 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
									let t193: u64 = t192 as u64;
									t190[j] = t193 as u32;
									t190[16 + j] = (t193 >> 32) as u32;
								}
								t188 = core::mem::transmute::<[u32; 32], R<2>>(t190);
							} else {
								let t194: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
								let t195: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
								let t196 = cat_w(lo(t194), lo(t195));
								let t197 = splat64(x0b as usize as u64) + t196;
								let t198 = cat_w(lo(t197), hi(t197));
								t188 = i238eace50ba912d6(l, lid0, t187, t198, 0u32);
							}
							let t199 = icba029c2629288b7(l, lid0, t187, x7, t188);
							let t200 = ix_on(t187, t6);
							let t201 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
							x8_0 = R([vbslq_u32(t187[0], t201[0], x8_0[0])]);
							let t202 = ix_on(t187, t6);
							let t203 = ld_u32((t199.as_ptr() as *const u8).wrapping_add(4) as *const u8, t202, 8);
							x8_4 = R([vbslq_u32(t187[0], t203[0], x8_4[0])]);
							let t204 = splat(5u32);
							let t205 = words1(t0);
							stj_u32(t187, t204, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t205[j] as usize * 184));
							let t206 = x7 + splat64(136u64);
							let t207: [usize; 16] = core::array::from_fn(|j| t185[j].wrapping_add(136u64 as u64 as usize));
							let t208 = ix_on(t187, t6);
							let t209 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t208, 80);
							let t210 = t206 - t209;
							let t211: u64 = 1i64 as u64;
							let t212 = splat(t211 as u32);
							let t213 = splat((t211 >> 32) as u32);
							let (mut t214xl, mut t214xh, mut t214yl, mut t214yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
							vst1q_u32(t214xl.as_mut_ptr().add(0), t210[0]); vst1q_u32(t214xh.as_mut_ptr().add(0), t210[1]); vst1q_u32(t214yl.as_mut_ptr().add(0), t212[0]); vst1q_u32(t214yh.as_mut_ptr().add(0), t213[0]);
							for j in 0..16 { let q = (((t214xh[j] as u64) << 32 | t214xl[j] as u64) as i64).checked_div(((t214yh[j] as u64) << 32 | t214yl[j] as u64) as i64).unwrap_or(0) as u64; t214xl[j] = q as u32; t214xh[j] = (q >> 32) as u32; }
							let t215: R<1> = R([vld1q_u32(t214xl.as_ptr().add(0))]);
							let t216: R<1> = R([vld1q_u32(t214xh.as_ptr().add(0))]);
							let t217 = cat_w(t215, t216);
							let t218: R<1> = R([t217[0]]);
							let t219 = words1(t0);
							stj_u32(t187, t218, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t219[j] as usize * 184));
							let t220 = words1(t0);
							stj_u32(t187, x8_0, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t220[j] as usize * 184));
							let t221 = words1(t0);
							stj_u32(t187, x8_4, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t221[j] as usize * 184));
							live = R([vbicq_u32(live[0], t187[0])]);
						}
					}
					let t222: R<1> = R([vbicq_u32(vandq_u32(t147[0], live[0]), t151[0])]);
					if any(&t222) {
						x9 = 0u32;
						let t223: R<1>;
						let t224 = bits(&t222);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 16];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
								let t228 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t227);
								t225[j] = t228;
							}
							t223 = core::mem::transmute::<[u32; 16], R<1>>(t225);
						} else {
							t223 = i1d154bedb7f4de09(l, lid0, t222, t3.as_ptr() as *const u8, 0u32);
						}
						x10 = t223;
						let mut t229 = t222;
						loop {
							let t230 = splat(x9);
							let t231: R<1> = R([vcltq_u32(t230[0], x10[0])]);
							t229 = R([vandq_u32(t229[0], t231[0])]);
							if !any(&t229) { break; }
							let mut t232 = Z1;
							let t233: R<2>;
							let t234 = bits(&t229);
							if t234.count_ones() <= 2 {
								let mut t235 = [0u32; 32];
								let mut t236 = t234;
								while t236 != 0 {
									let j = t236.trailing_zeros() as usize;
									t236 &= t236 - 1;
									let t237: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t238 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t237, x9);
									let t239: u64 = t238 as usize as u64;
									t235[j] = t239 as u32;
									t235[16 + j] = (t239 >> 32) as u32;
								}
								t233 = core::mem::transmute::<[u32; 32], R<2>>(t235);
							} else {
								t233 = i8c672693af5a6bcf(l, lid0, t229, t3.as_ptr() as *const u8, 0u32, x9);
							}
							x11 = t233;
							let t240 = addrs_w(x11, t229);
							let t241 = x11 + splat64(0u64);
							let t242: [usize; 16] = core::array::from_fn(|j| t240[j].wrapping_add(0u64 as u64 as usize));
							x12 = ldj_u32(|j| (t242[j] as *const u8) as *const u8);
							let t243 = x11 + splat64(4u64);
							let t244: [usize; 16] = core::array::from_fn(|j| t240[j].wrapping_add(4u64 as u64 as usize));
							x13 = ldj_u32(|j| (t244[j] as *const u8) as *const u8);
							let t245: R<1>;
							if ((x6) == (0u32)) {
								let t246: R<1> = R([vceqq_u32(x13[0], t16[0])]);
								let t247 = ix_on(t229, t0);
								let t248 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t247, 184);
								let t249: R<1> = R([vcgeq_u32(x12[0], t248[0])]);
								let t250: R<1> = R([vandq_u32(t246[0], t249[0])]);
								t245 = R([vshrq_n_u32::<31>(t250[0])]);
							} else {
								let t251: R<1> = R([vceqq_u32(x13[0], t25[0])]);
								let t252 = ix_on(t229, t0);
								let t253 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t252, 184);
								let t254: R<1> = R([vceqq_u32(x12[0], t253[0])]);
								let t255: R<1> = R([vandq_u32(t251[0], t254[0])]);
								t245 = R([vshrq_n_u32::<31>(t255[0])]);
							}
							x14 = R([vtstq_u32(t245[0], t245[0])]);
							x15 = 0u32;
							let mut t256 = t229;
							loop {
								let t257 = ix_on(t256, t0);
								let t258 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t257, 184);
								let t259 = splat(x15);
								let t260: R<1> = R([vcltq_u32(t259[0], t258[0])]);
								let t261: R<1> = R([vandq_u32(t260[0], x14[0])]);
								t256 = R([vandq_u32(t256[0], t261[0])]);
								if !any(&t256) { break; }
								let t262: R<1>;
								let t263 = bits(&t256);
								if t263.count_ones() <= 2 {
									let t264 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
									let mut t265 = [0u32; 16];
									let mut t266 = t263;
									while t266 != 0 {
										let j = t266.trailing_zeros() as usize;
										t266 &= t266 - 1;
										let t267 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t264[16 + j] as u64) << 32 | t264[j] as u64) as usize as *const u8, x15);
										t265[j] = t267;
									}
									t262 = core::mem::transmute::<[u32; 16], R<1>>(t265);
								} else {
									t262 = i9004e70e911332b5(l, lid0, t256, x11, x15);
								}
								let t268: R<1>;
								let t269 = bits(&t256);
								if t269.count_ones() <= 2 {
									let mut t270 = [0u32; 16];
									let mut t271 = t269;
									while t271 != 0 {
										let j = t271.trailing_zeros() as usize;
										t271 &= t271 - 1;
										let t272 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), x15);
										t270[j] = t272;
									}
									t268 = core::mem::transmute::<[u32; 16], R<1>>(t270);
								} else {
									let t273: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
									let t274: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
									let t275 = cat_w(lo(t273), lo(t274));
									let t276 = splat64(x0b as usize as u64) + t275;
									let t277 = cat_w(lo(t276), hi(t276));
									let t278 = splat(x15);
									t268 = i046cb95311d890c8(l, lid0, t256, t277, t278);
								}
								let t279: R<1> = R([vceqq_u32(t262[0], t268[0])]);
								x14 = R([vbslq_u32(t256[0], t279[0], x14[0])]);
								let t280: R<1> = R([vandq_u32(t256[0], live[0])]);
								let t281 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t282: R<1> = R([vmvnq_u32(x14[0])]);
							let t283: R<1> = R([vandq_u32(t229[0], t282[0])]);
							if any(&t283) {
								t232 = R([vorrq_u32(t232[0], t283[0])]);
							}
							let t284: R<1> = R([vbicq_u32(vandq_u32(t229[0], live[0]), t232[0])]);
							if any(&t284) {
								if ((x6) == (0u32)) {
									let t285 = splat(4u32);
									let t286 = words1(t0);
									stj_u32(t284, t285, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t286[j] as usize * 184));
									let t287: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
									let t288: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
									let t289 = cat_w(lo(t287), lo(t288));
									let t290 = splat64(x0b as usize as u64) + t289;
									let t291 = cat_w(lo(t290), hi(t290));
									i051cfe7b6ad0aa6e(l, lid0, t284, t291, x11);
									live = R([vbicq_u32(live[0], t284[0])]);
								}
								let t292: R<1> = R([vbicq_u32(vandq_u32(t284[0], live[0]), t232[0])]);
								if any(&t292) {
									x16 = splat64(2611923443488327891u64);
									x17 = 0u32;
									let mut t293 = t292;
									loop {
										let t294 = ix_on(t293, t0);
										let t295 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t294, 184);
										let t296 = splat(x17);
										let t297: R<1> = R([vcltq_u32(t296[0], t295[0])]);
										t293 = R([vandq_u32(t293[0], t297[0])]);
										if !any(&t293) { break; }
										let t298 = ix_on(t293, t6);
										let t299 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t298, 80);
										let t300: R<2>;
										let t301 = bits(&t293);
										if t301.count_ones() <= 2 {
											let mut t302 = [0u32; 32];
											let mut t303 = t301;
											while t303 != 0 {
												let j = t303.trailing_zeros() as usize;
												t303 &= t303 - 1;
												let t304 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), x17);
												let t305: u64 = t304 as u64;
												t302[j] = t305 as u32;
												t302[16 + j] = (t305 >> 32) as u32;
											}
											t300 = core::mem::transmute::<[u32; 32], R<2>>(t302);
										} else {
											let t306: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
											let t307: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
											let t308 = cat_w(lo(t306), lo(t307));
											let t309 = splat64(x0b as usize as u64) + t308;
											let t310 = cat_w(lo(t309), hi(t309));
											t300 = i238eace50ba912d6(l, lid0, t293, t310, x17);
										}
										let t311: R<2>;
										let t312 = bits(&t293);
										if t312.count_ones() <= 2 {
											let t313 = core::mem::transmute::<R<2>, [u32; 32]>(t299);
											let t314 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
											let t315 = core::mem::transmute::<R<2>, [u32; 32]>(t300);
											let mut t316 = [0u32; 32];
											let mut t317 = t312;
											while t317 != 0 {
												let j = t317.trailing_zeros() as usize;
												t317 &= t317 - 1;
												let t318 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t313[16 + j] as u64) << 32 | t313[j] as u64) as usize as *const u8, 0u32, (t314[16 + j] as u64) << 32 | t314[j] as u64, (t315[16 + j] as u64) << 32 | t315[j] as u64);
												let t319: u64 = t318;
												t316[j] = t319 as u32;
												t316[16 + j] = (t319 >> 32) as u32;
											}
											t311 = core::mem::transmute::<[u32; 32], R<2>>(t316);
										} else {
											t311 = i9746db4fcee249a6(l, lid0, t293, t299, 0u32, x16, t300);
										}
										x16 = R(core::array::from_fn(|r| vbslq_u32(t293[0], t311[r], x16[r])));
										let t320: R<1> = R([vandq_u32(t293[0], live[0])]);
										let t321 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t322 = ix_on(t292, t6);
									let t323 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t322, 80);
									let t324: R<2>;
									let t325 = bits(&t292);
									if t325.count_ones() <= 2 {
										let t326 = core::mem::transmute::<R<2>, [u32; 32]>(t323);
										let t327 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
										let mut t328 = [0u32; 32];
										let mut t329 = t325;
										while t329 != 0 {
											let j = t329.trailing_zeros() as usize;
											t329 &= t329 - 1;
											let t330 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t326[16 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, 0u32, x9, (t327[16 + j] as u64) << 32 | t327[j] as u64);
											let t331: u64 = t330;
											t328[j] = t331 as u32;
											t328[16 + j] = (t331 >> 32) as u32;
										}
										t324 = core::mem::transmute::<[u32; 32], R<2>>(t328);
									} else {
										t324 = ic27d7adb93d375ca(l, lid0, t292, t323, 0u32, x9, x16);
									}
									x18 = t324;
									let t332 = splat(1u32);
									let t333 = words1(t0);
									stj_u32(t292, t332, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t333[j] as usize * 184));
									let t334 = splat(x9);
									let t335 = words1(t0);
									stj_u32(t292, t334, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t335[j] as usize * 184));
									let t336 = shr64(x18, 32u64 as u32);
									let t337: R<1> = R([t336[0]]);
									let t338 = words1(t0);
									stj_u32(t292, t337, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t338[j] as usize * 184));
									let t339 = ix_on(t292, t0);
									let t340 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t339, 184);
									let t341: R<1> = R([x18[0]]);
									let t342: R<1> = R([vaddq_u32(t340[0], t341[0])]);
									let t343 = words1(t0);
									stj_u32(t292, t342, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t343[j] as usize * 184));
									live = R([vbicq_u32(live[0], t292[0])]);
								}
							}
							let t344: R<1> = R([vandq_u32(t229[0], live[0])]);
							let t345 = x9;
							x9 = x9.wrapping_add(1u32);
							t229 = R([vandq_u32(t229[0], live[0])]);
						}
					}
					let t346: R<1> = R([vandq_u32(t147[0], live[0])]);
					let t347 = x6;
					x6 = x6.wrapping_add(1u32);
					t147 = R([vandq_u32(t147[0], live[0])]);
				}
				if any(&live) {
					let t348: R<1> = R([vceqq_u32(x5[0], t25[0])]);
					let t349: R<1> = R([vandq_u32(live[0], t348[0])]);
					{
						live = R([vbicq_u32(live[0], t349[0])]);
					}
					if any(&live) {
						let t350 = ix_on(live, t6);
						x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t350, 80);
						let t351 = ix_on(live, t6);
						x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t351, 80);
						let mut t352 = live;
						loop {
							let t353: R<1> = R([vcltq_u32(x19[0], x20[0])]);
							t352 = R([vandq_u32(t352[0], t353[0])]);
							if !any(&t352) { break; }
							let t354: R<1> = R([vaddq_u32(x19[0], x20[0])]);
							x21 = R([vshlq_u32(t354[0], vdupq_n_s32(-1))]);
							let t355: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(184))]);
							let t356: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(184))]);
							let t357 = cat_w(lo(t355), lo(t356));
							let t358 = splat64(x0b as usize as u64) + t357;
							let t359 = cat_w(lo(t358), hi(t358));
							let t360 = i16f14f12fbf91981(l, lid0, t352, t359, t3.as_ptr() as *const u8, 0u32, x21, x5);
							let t361 = splat(0i32 as u32);
							let t362: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t360[0]), vreinterpretq_s32_u32(t361[0]))]);
							let t363: R<1> = R([vandq_u32(t352[0], t362[0])]);
							{
								let t364 = splat(1u32);
								let t365: R<1> = R([vaddq_u32(x21[0], t364[0])]);
								x19 = R([vbslq_u32(t363[0], t365[0], x19[0])]);
							}
							let t366: R<1> = R([vbicq_u32(t352[0], t362[0])]);
							{
								x20 = R([vbslq_u32(t366[0], x21[0], x20[0])]);
							}
						}
						let t367 = words1(t0);
						stj_u32(live, t25, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t367[j] as usize * 184));
						let t368 = words1(t0);
						stj_u32(live, x5, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t368[j] as usize * 184));
						let t369 = words1(t0);
						stj_u32(live, x19, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t369[j] as usize * 184));
					}
				}
			}
		}
	}
}

/// `ch_rule_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i649cf44627ba54aa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = splat(if a0 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((a0) == (4294967295u32))) {
		let t1 = i7054678da36b5b17(l, lid0, live, a1, a0);
		let t2 = iota(x1);
		let t3 = splat(t1);
		t0 = R([vcgeq_u32(t2[0], t3[0])]);
	}
	let t4: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t5: R<1> = t0;
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a0);
		let t8 = iota(x1);
		let t9 = i7bc7563cee853aa9(l, lid0, t4, t6, t7, t8);
		let t10: R<1> = R([vmvnq_u32(t9[0])]);
		t5 = R([vbslq_u32(t4[0], t10[0], t5[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t12 = splat(4294967295u32);
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t13 = iota(x1);
		res = R([vbslq_u32(live[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64b748e93d5fad5a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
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
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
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
		let t16 = i44ecaa5fe41c6be1(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64c15a4f7fd4d551(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i89862a7674892ff4(l, lid0, live, x0, x1, 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e0c9f3bfe358cb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t6[0], live[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		x3 = R([vaddq_u32(x2[0], t8[0])]);
		x4 = x3;
		loop {
			let t9: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t10 = ix_on(live, x4);
			let t11 = ld_u8(a1 as *const u8, t10, 1);
			let t12 = splat(125i32 as u32);
			let t13: R<1> = R([vcneq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
			if !any(&t15) { break; }
			let t16: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			let t17 = x4;
			x4 = t16;
		}
		let t18: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vandq_u32(live[0], t18[0])]);
		let t21: R<1> = R([vbicq_u32(live[0], t18[0])]);
		{
			let t22: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
		}
		{
			t19 = R([vbslq_u32(t21[0], x4[0], t19[0])]);
		}
		x5 = t19;
	} else {
		x3 = x2;
		let t23 = splat64(a1 as usize as u64);
		let t24 = ia20f4848a2810d42(l, lid0, live, t23, x2, t0, 4u32);
		x5 = t24;
		x4 = t24;
		let t25 = splat(4294967295u32);
		let t26: R<1> = R([vceqq_u32(x4[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t26[0], live[0])]);
		if any(&t27) {
			res = t25;
			return res;
		}
	}
	let t28 = splat64(a1 as usize as u64);
	x6 = if26bc68000b767d6(l, lid0, live, t28, x3, x4);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(x6[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t30[0], live[0])]);
	if any(&t31) {
		res = t29;
		return res;
	}
	let t32 = splat(55296u32);
	let t33: R<1> = R([vcgeq_u32(x6[0], t32[0])]);
	let t34 = splat(56320u32);
	let t35: R<1> = R([vcltq_u32(x6[0], t34[0])]);
	let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
	let t37 = splat(1u32);
	let t38: R<1> = R([vaddq_u32(x5[0], t37[0])]);
	let t39: R<1> = R([vcltq_u32(t38[0], t0[0])]);
	let t40: R<1> = R([vandq_u32(t36[0], t39[0])]);
	let t41 = ix_on(live, x5);
	let t42 = ld_u8(a1 as *const u8, t41, 1);
	let t43 = splat(92i32 as u32);
	let t44: R<1> = R([vceqq_u32(t42[0], t43[0])]);
	let t45: R<1> = R([vandq_u32(t40[0], t44[0])]);
	let t46: R<1> = R([vaddq_u32(x5[0], t37[0])]);
	let t47 = ix_on(live, t46);
	let t48 = ld_u8(a1 as *const u8, t47, 1);
	let t49 = splat(117i32 as u32);
	let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([vandq_u32(t45[0], t50[0])]);
	let t52: R<1> = R([vandq_u32(t51[0], live[0])]);
	if any(&t52) {
		let t53 = splat(2u32);
		let t54: R<1> = R([vaddq_u32(x5[0], t53[0])]);
		x7 = ia20f4848a2810d42(l, lid0, live, t28, t54, t0, 4u32);
		let t55: R<1> = R([vceqq_u32(x7[0], t29[0])]);
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
		let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
		{
			t56 = R([vbslq_u32(t57[0], t29[0], t56[0])]);
		}
		if any(&t58) {
			let t59: R<1> = R([vaddq_u32(x5[0], t53[0])]);
			let t60: R<1>;
			let t61 = bits(&t58);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t62[j], t63[j]);
					t64[j] = t66;
				}
				t60 = core::mem::transmute::<[u32; 16], R<1>>(t64);
			} else {
				t60 = if26bc68000b767d6(l, lid0, t58, t28, t59, x7);
			}
			t56 = R([vbslq_u32(t58[0], t60[0], t56[0])]);
		}
		x8 = t56;
		let t67: R<1> = R([vcgeq_u32(x8[0], t34[0])]);
		let t68 = splat(57344u32);
		let t69: R<1> = R([vcltq_u32(x8[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
		let t71: R<1> = R([vandq_u32(t70[0], live[0])]);
		if any(&t71) {
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t72: R<1> = R([vsubq_u32(x6[0], t32[0])]);
			let t73: R<1> = R([vshlq_u32(t72[0], vdupq_n_s32((10u32 & 31) as i32))]);
			let t74 = splat(65536u32);
			let t75: R<1> = R([vaddq_u32(t74[0], t73[0])]);
			let t76: R<1> = R([vsubq_u32(x8[0], t34[0])]);
			res = R([vaddq_u32(t75[0], t76[0])]);
			return res;
		}
	}
	let t77 = i917c19a67cad7346(l, lid0, live, x6);
	let mut t78 = Z1;
	let t79: R<1> = R([vandq_u32(live[0], t77[0])]);
	let t80: R<1> = R([vbicq_u32(live[0], t77[0])]);
	{
		t78 = R([vbslq_u32(t79[0], x6[0], t78[0])]);
	}
	{
		t78 = R([vbslq_u32(t80[0], t29[0], t78[0])]);
	}
	res = t78;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64eda2be7e4e2e2d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia2a383a3478511a8(l, lid0, live, x0, x1);
	}
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i651cdee9560b1fbb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = i372f517e2ef7337d(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = ibd10874c239b7478(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `square_map_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e121468f0c021(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z2;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<2>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			t12 = R([t13.0, t13.1]);
		} else {
			let t14 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t14, 8);
		}
		x14 = t12;
		let t15 = x14 * x14;
		let t16 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t16 as *mut u32).add(0), Reg2(t15[0], t15[1]));
		} else {
			stj_u64(live, t15, |j| (t16 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `fx_lo`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e6620f433241a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_sort_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6531413071c4047c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1 as u64);
	let t1 = lda_u32(t0, live);
	let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x2[0], t3[0])]);
	}
	{
		let t6 = Z1;
		t3 = R([vbslq_u32(t5[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}


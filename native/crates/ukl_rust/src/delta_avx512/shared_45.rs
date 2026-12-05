//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_stmts_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8c2b2fd234379d7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z1; 4];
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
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
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = iec67ed22902865fc(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(44u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z1;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((420u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = R([vaddq_u32(x20[0], t19[0])]);
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = i6ff23ecfa78ca21a(l, lid0, arg0, x16, x17, x13);
	x23 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let mut t25: R<1> = t24;
		if any(&t24) {
			let t26: R<1>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 16];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i73a85abd6793070c(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t26 = ib1ce43698157b5a4(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = R([vbslq_u32(t24[0], t26[0], t25[0])]);
		}
		x26 = t25;
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(x26[0])]);
		{
			let t33 = splat(1u32);
			t31 = R([vbslq_u32(x26[0], t33[0], t31[0])]);
		}
		{
			t31 = R([vbslq_u32(t32[0], t18[0], t31[0])]);
		}
		let t34 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<1>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 16];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				let t41 = i25b9200fcee4489d(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<1>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 16];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = iec67ed22902865fc(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t44);
			} else {
				let t47 = iec67ed22902865fc(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(36u32);
			let t49: R<1> = R([vmulq_u32(t48[0], t42[0])]);
			let t50: R<1> = R([vaddq_u32(t36[0], t49[0])]);
			let t51: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t52 = splat(2u32);
			let t53: R<1> = R([vmulq_u32(t52[0], t51[0])]);
			let t54: R<1> = R([vaddq_u32(t53[0], t18[0])]);
			let t55 = splat(4u32);
			let t56: R<1> = R([vmulq_u32(t55[0], t54[0])]);
			let t57: R<1> = R([vaddq_u32(t50[0], t56[0])]);
			let t58 = splat(x13);
			let t59 = words1(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<1>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 16];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i25b9200fcee4489d(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = core::mem::transmute::<[u32; 16], R<1>>(t62);
			} else {
				let t65 = i25b9200fcee4489d(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<1>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 16];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = iec67ed22902865fc(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				let t71 = iec67ed22902865fc(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72: R<1> = R([vmulq_u32(t48[0], t66[0])]);
			let t73: R<1> = R([vaddq_u32(t60[0], t72[0])]);
			let t74: R<1> = R([vaddq_u32(x20[0], x27_0[0])]);
			let t75: R<1> = R([vmulq_u32(t52[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(t75[0], t76[0])]);
			let t78: R<1> = R([vmulq_u32(t55[0], t77[0])]);
			let t79: R<1> = R([vaddq_u32(t73[0], t78[0])]);
			let t80 = words1(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = R([vaddq_u32(x20[0], x27_4[0])]);
		x24 = x24.wrapping_add(x10);
	}
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id904b0eabc6f9da6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = i0d6f1f4e62b3818c(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9: R<1> = R([vcltq_u32(t8[0], x5[0])]);
			let t10: R<1> = R([vandq_u32(t9[0], t1[0])]);
			if !any(&t10) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([t13[0]]);
			let t15 = shl64(cat_w(t14, Z1), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t16[r], x2[r])));
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<2>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t21 = [0u32; 32];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t19[16 + j] as u64) << 32 | t19[j] as u64, (t20[16 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[16 + j] = (t24 >> 32) as u32;
					}
					t17 = core::mem::transmute::<[u32; 32], R<2>>(t21);
				} else {
					t17 = i611fd4470fc4c518(l, lid0, t1, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t0[r], x2[r])));
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i611fd4470fc4c518(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i611fd4470fc4c518(l, lid0, live, x1, t27);
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9091f6881d7b09f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ib7c24f594b631e17(l, lid0, live, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let mut t4 = splat(if (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64 { u32::MAX } else { 0 });
		if ((((x0.wrapping_add(56usize) as *const u64).read_unaligned()) >= (1024u64))) {
			let t5: R<1>;
			let t6 = bits(&live);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t8 = [0u32; 16];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				t5 = i337f88015d92e9ce(l, lid0, live, x0, x1);
			}
			let t11 = ix_on(live, t5);
			let t12 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t11, 16);
			t4 = eq64(t12, splat64((-1i64) as u64));
		}
		let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					ia24cedc4624d8b5a(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				ia24cedc4624d8b5a(l, lid0, live, x0);
			}
			let t17: R<1>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t20 = [0u32; 16];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				t17 = i337f88015d92e9ce(l, lid0, live, x0, x1);
			}
			x3 = t17;
			let t23 = ix_on(live, x3);
			let t24 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t23, 16);
			let t25 = eq64(t24, splat64((-1i64) as u64));
			let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
			{
				let t27 = words1(x3);
				stj_u64(t26, x1, |j| (x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut u8).add(t27[j] as usize * 16));
				let t28 = splat64(0i64 as u64);
				let t29 = words1(x3);
				stj_u64(t26, t28, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t29[j] as usize * 16));
				let t30 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
				if any(&t26) { (x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
			let t31: R<1> = R([vbicq_u32(live[0], t25[0])]);
			if any(&t31) {
				let t32 = ix_on(t31, x3);
				let t33 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t32, 16);
				let t34 = eq64(t33, splat64(0i64 as u64));
				let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
				{
					let t36 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
					if any(&t35) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
				}
			}
			let t37 = ix_on(live, x3);
			x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t37, 16);
			let t38 = splat64(2u64) * x4;
			let t39 = t38 * splat64(x2);
			let t40 = t39 + splat64(x2.wrapping_mul(x2));
			let t41 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) + t40;
			let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[16 + j] as u64) << 32 | t42[j] as u64); }
			let t44 = ix_on(live, x3);
			let t45 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t44, 16);
			let t46 = t45 + splat64((x2 as i64) as u64);
			let t47 = words1(x3);
			stj_u64(live, t46, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t47[j] as usize * 16));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_or`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id910e6ff58564cb1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(16 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(16 * r), x1[r]); }
	for j in 0..16 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((x0b as *mut u8).add(t1[j] as usize * 1) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id91c8f241d35c9b0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = id5de6e8fea7fc899(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `k0_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id95577886fb06e0b(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 34], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i72457e42ab1f0e64(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = i6dfa3545a964a59b(l, lid0, t2, &mut (*x0), x2);
		let t4 = cat_w(lo(x2), Z1);
		let t5 = splat64(0i64 as u64);
		ie111cecce1a06da3(l, lid0, t2, x1b, x1i, 3u32, (*x0)[22], t4, t3, t5, t5, t5);
	}
	let t6: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t6) {
		let t7 = splat(46u32);
		let t8: R<1> = R([vceqq_u32(x4[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		if any(&t9) {
			let t10 = i4632ab3d21517643(l, lid0, t9, &mut (*x0), x2);
			let t11 = Z1;
			let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t9[0], t12[0])]);
			if any(&t13) {
				let mut t14 = t13;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t14[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					res = R([vbslq_u32(t14[0], t11[0], res[0])]);
					live = R([vbicq_u32(live[0], t14[0])]);
					t14 = R([vandq_u32(t14[0], live[0])]);
					if any(&t14) {
						let t15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t14 = R([vandq_u32(t14[0], t15[0])]);
					}
					if !any(&t14) { break; }
				}
			}
			let t16: R<1> = R([vandq_u32(t9[0], live[0])]);
			if any(&t16) {
				let t17 = i4632ab3d21517643(l, lid0, t16, &mut (*x0), x2);
				let t18 = cat_w(lo(x2), Z1);
				let t19 = cat_w(lo(t17), Z1);
				let t20 = splat64(0i64 as u64);
				ie111cecce1a06da3(l, lid0, t16, x1b, x1i, 4u32, (*x0)[22], t18, t19, t20, t20, t20);
			}
		}
		let t21: R<1> = R([vbicq_u32(t6[0], t8[0])]);
		if any(&t21) {
			let t22 = splat(44u32);
			let t23: R<1> = R([vceqq_u32(x4[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
			if any(&t24) {
				let t25 = i55ccf1c849f009b5(l, lid0, t24, &mut (*x0), x2, &mut x5);
				let t26: R<1> = R([vmvnq_u32(t25[0])]);
				let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
				if any(&t27) {
					let mut t28 = t27;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t28[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t29 = splat(1u32);
						res = R([vbslq_u32(t28[0], t29[0], res[0])]);
						live = R([vbicq_u32(live[0], t28[0])]);
						t28 = R([vandq_u32(t28[0], live[0])]);
						if any(&t28) {
							let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t28 = R([vandq_u32(t28[0], t30[0])]);
						}
						if !any(&t28) { break; }
					}
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = cat_w(lo(x2), Z1);
					let t33 = splat64(0i64 as u64);
					ie111cecce1a06da3(l, lid0, t31, x1b, x1i, 5u32, (*x0)[22], t32, x5, t33, t33, t33);
				}
			}
			let t34: R<1> = R([vbicq_u32(t21[0], t23[0])]);
			if any(&t34) {
				let t35 = splat(43u32);
				let t36: R<1> = R([vceqq_u32(x4[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				if any(&t37) {
					let t38 = cat_w(lo(x2), Z1);
					let t39 = splat64(0i64 as u64);
					ie111cecce1a06da3(l, lid0, t37, x1b, x1i, 6u32, (*x0)[22], t38, t39, t39, t39, t39);
				}
				let t40: R<1> = R([vbicq_u32(t34[0], t36[0])]);
				if any(&t40) {
					let mut t41 = t40;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t41[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t42 = splat(2u32);
						res = R([vbslq_u32(t41[0], t42[0], res[0])]);
						live = R([vbicq_u32(live[0], t41[0])]);
						t41 = R([vandq_u32(t41[0], live[0])]);
						if any(&t41) {
							let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t41 = R([vandq_u32(t41[0], t43[0])]);
						}
						if !any(&t41) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t44 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t44[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id95bbf101a5f5786(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	res = i83c2795d7adc6a05(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	return res;
}

/// `wv_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id970b5c005a52718(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: *const u8, x4: *const u8) -> [u8; 176] {
	let mut x5 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<1> = R([t8[0]]);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i9323889c22cc6d2a(l, lid0, live, t10, t9);
	let t12: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t13 = splat(4u32);
	let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vmulq_u32(t0[0], t14[0])]);
	let t16: R<1> = R([vaddq_u32(t5[0], t15[0])]);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t20 = splat(2u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmulq_u32(t0[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t5[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<1> = R([t25[0]]);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i9323889c22cc6d2a(l, lid0, live, t27, t26);
	let t29: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t30 = splat(6u32);
	let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vmulq_u32(t0[0], t31[0])]);
	let t33: R<1> = R([vaddq_u32(t5[0], t32[0])]);
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t37 = splat(7u32);
	let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
	let t39: R<1> = R([vmulq_u32(t0[0], t38[0])]);
	let t40: R<1> = R([vaddq_u32(t5[0], t39[0])]);
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t44 = splat(3u32);
	let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
	let t46: R<1> = R([vmulq_u32(t0[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t5[0], t46[0])]);
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<1> = R([t49[0]]);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i9323889c22cc6d2a(l, lid0, live, t51, t50);
	let t53 = iee72aedb0d2e9192(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	if any(&live) { core::ptr::copy(t53.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 176); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(x4);
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9aa1f159d37aa1b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41: R<1> = R([vandq_u32(t38[0], t40[0])]);
				let mut t42: R<1> = t40;
				if any(&t41) {
					let t43 = ix_on(t41, t0);
					let t44 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t43, 24);
					let t45: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t44[0])]);
					t42 = R([vbslq_u32(t41[0], t45[0], t42[0])]);
				}
				t38 = R([vandq_u32(t38[0], t42[0])]);
				if !any(&t38) { break; }
				let t46 = ix_on(t38, t0);
				let t47 = ld_u64(x0b as *const u8, t46, 24);
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t49: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t49[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t50: R<1> = R([t48[0]]);
				let t51 = t47 + cat_w(t50, Z1);
				let t52 = lda_u8(t51, t38);
				let t53: R<1> = R([vshlq_u32(t52[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t54: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t53[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t54[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t55: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t56 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t57 = ix_on(live, t0);
			let t58 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t57, 24);
			let t59: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t58[0])]);
			let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
			if any(&t60) {
				let t61 = i7d881ea48724f194(l, lid0, t60, t16, &mut (*x2));
				res = R([vbslq_u32(t60[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], t60[0])]);
			}
			if any(&live) {
				let t62 = ix_on(live, t0);
				let t63 = ld_u64(x0b as *const u8, t62, 24);
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t65: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t65[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t66: R<1> = R([t64[0]]);
				let t67 = t63 + cat_w(t66, Z1);
				x6 = lda_u8(t67, live);
				let t68 = R([vdupq_n_u32(6)]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t72[0])]);
				let t74: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t73[0])]);
				let t75 = t74;
				't76: {
					let t77: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], Z))]);
					if any(&t77) {
						let t78 = splat(34u32);
						let t79 = i7d881ea48724f194(l, lid0, t77, t78, &mut (*x2));
						res = R([vbslq_u32(t77[0], t79[0], res[0])]);
						live = R([vbicq_u32(live[0], t77[0])]);
					}
					let t80: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(1)))]);
					if any(&t80) {
						let t81 = i7d881ea48724f194(l, lid0, t80, t16, &mut (*x2));
						res = R([vbslq_u32(t80[0], t81[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
					let t82: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(2)))]);
					if any(&t82) {
						let t83 = splat(10u32);
						let t84 = i7d881ea48724f194(l, lid0, t82, t83, &mut (*x2));
						res = R([vbslq_u32(t82[0], t84[0], res[0])]);
						live = R([vbicq_u32(live[0], t82[0])]);
					}
					let t85: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(3)))]);
					if any(&t85) {
						let t86 = splat(9u32);
						let t87 = i7d881ea48724f194(l, lid0, t85, t86, &mut (*x2));
						res = R([vbslq_u32(t85[0], t87[0], res[0])]);
						live = R([vbicq_u32(live[0], t85[0])]);
					}
					let t88: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(4)))]);
					if any(&t88) {
						let t89 = splat(13u32);
						let t90 = i7d881ea48724f194(l, lid0, t88, t89, &mut (*x2));
						res = R([vbslq_u32(t88[0], t90[0], res[0])]);
						live = R([vbicq_u32(live[0], t88[0])]);
					}
					let t91: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(5)))]);
					if any(&t91) {
						let t92 = i1275d705c296c00b(l, lid0, t91, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t91[0], t92[0], x7[0])]);
						let t93 = splat(4294967295u32);
						let t94: R<1> = R([vceqq_u32(x7[0], t93[0])]);
						let mut t95 = Z1;
						let t96: R<1> = R([vandq_u32(t91[0], t94[0])]);
						let t97: R<1> = R([vbicq_u32(t91[0], t94[0])]);
						{
							t95 = R([vbslq_u32(t96[0], t93[0], t95[0])]);
						}
						if any(&t97) {
							let t98 = i7d881ea48724f194(l, lid0, t97, x7, &mut (*x2));
							t95 = R([vbslq_u32(t97[0], t98[0], t95[0])]);
						}
						res = R([vbslq_u32(t91[0], t95[0], res[0])]);
						live = R([vbicq_u32(live[0], t91[0])]);
					}
					let t99: R<1> = R([vandq_u32(live[0], vcleq_u32(t75[0], vdupq_n_u32(6)))]);
					if any(&t99) {
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t101: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], t101[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t102 = i7d881ea48724f194(l, lid0, t99, t16, &mut (*x2));
						res = R([vbslq_u32(t99[0], t102[0], res[0])]);
						live = R([vbicq_u32(live[0], t99[0])]);
					}
				}
			}
		}
	}
	res
}

/// `ch_reads_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9dd9710a31bb56e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < x5) { break; }
		x7 = x1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x6))));
		x8 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t0: bool = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned() == 2u32;
		if t0 {
			let t1 = i7e6f951f51af87ab(l, lid0, live, x8);
			t0 = t1 == x2;
		}
		if t0 {
			let t2: u32;
			if ((x3) != (0u32)) {
				t2 = x6;
			} else {
				t2 = iacc2235152d60125(l, lid0, live, x8);
			}
			x4 = x4 | 1u32.wrapping_shl(t2 as u32);
		}
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `merge_encplan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9e30930f64222d4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i39bffd854542be58(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i39bffd854542be58(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_px_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9fcdefd018c5856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 16];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 16], R<1>>(t4);
		} else {
			let t7 = i15fcd1a59d87bbe6(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<1>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t2);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i8b008846a4031683(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(t8[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20: R<1> = R([vcltq_u32(t19[0], x7[0])]);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			t18 = R([vandq_u32(t18[0], t23[0])]);
			if !any(&t18) { break; }
			let t24: R<1>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = iba86900cb11503f5(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t26);
			} else {
				t24 = iba86900cb11503f5(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30: R<1> = R([vceqq_u32(t24[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t18[0], t30[0])]);
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t31[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t35: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida10d64194e4ab8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let mut t13 = Z2;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		let t16: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x3 + cat_w(t17, Z1);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t20[r], t13[r])));
	}
	{
		let t21 = splat(4u32);
		let t22: R<1> = R([vmulq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = x3 + cat_w(t23, Z1);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t27[r], t13[r])));
	}
	res = t13;
	return res;
}

/// `ft_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida1ddee9d697f8f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i50f14941f585e4f8(l, lid0, live, x0);
	res = 384u32.wrapping_add(4u32.wrapping_mul(t0.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `wv_seeds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida2fd85f5e9bcda1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x5 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 != 3u32;
	if t0 {
		t0 = x5 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x4) == (0u32)) {
		let t2 = iedeb8262966b3b5c(l, lid0, live, x1);
		res = (x0.wrapping_add(500usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x4) == (1u32)) {
		res = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
		return res;
	}
	let mut t3: bool = x4 == 2u32;
	if t3 {
		t3 = x5 >= 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t4 {
		let t5 = i59cd80ad08d379e9(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(536usize) as *const u32).read_unaligned().wrapping_sub(t5);
		return res;
	}
	if ((x4) == (2u32)) {
		let t6 = i59cd80ad08d379e9(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_sub(t6);
		return res;
	}
	let mut t7: bool = x4 == 4u32;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t7 {
		res = 0u32;
		return res;
	}
	if ((x5) != (0u32)) {
		res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t8 = i95883d5f5c3defea(l, lid0, live, x2);
	res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul(t8);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida951a5a039503cf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id7c2cb31262ff644(l, lid0, live, x0, x1, x2);
	let t1 = ibec9f87b41358bac(l, lid0, live, x0, t0);
	res = i034dcc8d62770ea2(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `ukl_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac1e0f63776b4cc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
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

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac570ee56380efb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 200);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = if6376ba454eaeba6(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t12 = [0u32; 32];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[16 + j] as u64) << 32 | t10[j] as u64, (t11[16 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 200);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
					let mut t61 = [0u32; 32];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[16 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = if6376ba454eaeba6(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idade35b8ede3e46d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = idac570ee56380efb(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i55db01af5e119f11(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `shape_ix_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf11e0ce7804221(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(x1[0], t0[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = x0 + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `wv_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb067ffc786e3db7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3: R<1>;
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t8 = [0u32; 16];
			let mut t9 = t4;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t3 = i4cd3f952feb2586f(l, lid0, t2, x0, x2, x3);
		}
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t11 = splat(3u32);
		let t12: R<1> = R([vceqq_u32(x1[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			let t15: R<1> = R([vaddq_u32(x3[0], t14[0])]);
			let t16: R<1>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t19 = [0u32; 16];
				let mut t20 = t17;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i3c46e1469933f40d(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8);
					t19[j] = t21;
				}
				t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
			} else {
				t16 = i603cbd761f180792(l, lid0, t13, x0);
			}
			let t22: R<1> = R([vcltq_u32(t15[0], t16[0])]);
			let mut t23 = Z1;
			let t24: R<1> = R([vandq_u32(t13[0], t22[0])]);
			let t25: R<1> = R([vbicq_u32(t13[0], t22[0])]);
			{
				let t26: R<1> = R([vaddq_u32(x3[0], t14[0])]);
				t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
			}
			{
				let t27 = splat(4294967295u32);
				t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
			}
			res = R([vbslq_u32(t13[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t28 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t28[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `runs_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb16c44b2d552bb4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(336usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = x1;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `span_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbd574e8f70b9cd0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbd867a245bca7d3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i17ca2dbdc74675fe(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[16 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t22 = splat(5u32);
			t15 = ifcc406ae282bdf4e(l, lid0, live, t14, x3, t22);
		}
		let t23: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t23[0])]);
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t30 = [0u32; 32];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[16 + j] = vgetq_lane_u32::<0>(t32[1]);
			}
			t26 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			let t33 = splat(3u32);
			t26 = ifcc406ae282bdf4e(l, lid0, live, t25, x3, t33);
		}
		x5 = R([t26[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t34 = live;
		loop {
			let t35: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let t36: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t36[0], vdupq_n_s32(-1))]);
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			i08f10f040bc01b3c(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<2>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t45 = [0u32; 32];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[16 + j] = vgetq_lane_u32::<0>(t47[1]);
				}
				t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t48 = splat(1u32);
				t41 = ifcc406ae282bdf4e(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<1> = R([t41[0]]);
			let t50: R<1> = R([vcltq_u32(t49[0], x2[0])]);
			let t51: R<1> = R([vandq_u32(t34[0], t50[0])]);
			{
				let t52 = splat(1u32);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				x6 = R([vbslq_u32(t51[0], t53[0], x6[0])]);
			}
			let t54: R<1> = R([vbicq_u32(t34[0], t50[0])]);
			{
				x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
			}
		}
		let t55: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t56: R<1> = R([vcltq_u32(x6[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
		let mut t58: R<1> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<2>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t60);
				let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t65 = [0u32; 32];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[16 + j] = vgetq_lane_u32::<0>(t67[1]);
				}
				t61 = core::mem::transmute::<[u32; 32], R<2>>(t65);
			} else {
				let t68 = splat(1u32);
				t61 = ifcc406ae282bdf4e(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<1> = R([t61[0]]);
			let t70: R<1> = R([vceqq_u32(t69[0], x2[0])]);
			t58 = R([vbslq_u32(t57[0], t70[0], t58[0])]);
		}
		res = R([vbslq_u32(live[0], t58[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `col_val`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc02e0ed499a2234(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `po_bound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc25f319812b7f25(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x10] = [Z1; 3];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = Z1;
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t6, 64);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 64);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		x4 = i2435627b751929a8(l, lid0, t5, x0, t7, t9, t10, t11);
		x5 = 0u32;
		let mut t12 = t5;
		loop {
			let t13 = splat(x5);
			let t14: R<1> = R([vcltq_u32(t13[0], x4[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = ix_on(t12, t0);
			let t16 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t15, 64);
			let t17 = ix_on(t12, t0);
			let t18 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 64);
			let t19 = splat64(((-1i32) as i64) as u64);
			let t20 = splat64(((-1i32) as i64) as u64);
			let t21 = splat64((x5 as i64) as u64);
			x6 = i3c1f4fb54e7ed30e(l, lid0, t12, x0, t16, t18, t19, t20, t21);
			let t22 = splat(4294967295u32);
			let t23: R<1> = R([vcneq_u32(x6[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t12[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26 = ix_on(t24, t0);
				let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 64);
				let t28 = cat_w(lo(x6), Z1);
				let t29 = i88963862ee3f2f85(l, lid0, t24, x0, t27, t28, &mut x7);
				let t30 = splat(1u32);
				let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
				t25 = R([vbslq_u32(t24[0], t31[0], t25[0])]);
			}
			let t32 = eq64(x7, x2);
			let t33: R<1> = R([vandq_u32(t25[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t12[0], t33[0])]);
			{
				let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t37 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
	}
	if any(&live) {
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t39, 64);
			let t41 = splat(x8);
			let t42: R<1> = R([vcltq_u32(t41[0], t40[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let mut t43 = Z1;
			let t44 = shr64(x3, (x8 as u64) as u32);
			let t45 = splat(1u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47 = eq64(cat_w(t46, Z1), splat64(0u64));
			let t48: R<1> = R([vandq_u32(t38[0], t47[0])]);
			if any(&t48) {
				t43 = R([vorrq_u32(t43[0], t48[0])]);
			}
			let t49: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t43[0])]);
			if any(&t49) {
				x9 = 0u32;
				let t50 = splat(x8);
				x10 = iaaf37e9fb59020a7(l, lid0, t49, x0, x1b, x1i, t50);
				let mut t51 = t49;
				loop {
					let t52 = splat(x9);
					let t53: R<1> = R([vcltq_u32(t52[0], x10[0])]);
					t51 = R([vandq_u32(t51[0], t53[0])]);
					if !any(&t51) { break; }
					let t54 = splat(x8);
					let t55 = ieaef541e9b24163f(l, lid0, t51, x0, x1b, x1i, t54, x9, &mut x11);
					let t56: R<1> = R([vceqq_u32(t55[0], t45[0])]);
					let t57 = eq64(x11, x2);
					let t58: R<1> = R([vandq_u32(t56[0], t57[0])]);
					let t59: R<1> = R([vandq_u32(t51[0], t58[0])]);
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t59[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t59[0])]);
					}
					let t61: R<1> = R([vandq_u32(t51[0], live[0])]);
					let t62 = x9;
					x9 = x9.wrapping_add(1u32);
					t51 = R([vandq_u32(t51[0], live[0])]);
				}
			}
			let t63: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t64 = x8;
			x8 = x8.wrapping_add(1u32);
			t38 = R([vandq_u32(t38[0], live[0])]);
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t65[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc6e3863b9722f4b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = id7c2cb31262ff644(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = ibec9f87b41358bac(l, lid0, t2, x0, x3);
		let t5 = i5fe4b8159e49e83c(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc6e9c43ae583635(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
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
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i6ce228e2a2113b1c(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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
			let t25: R<1> = R([vbicq_u32(t21[0], t24[0])]);
			let mut t26: R<1> = t24;
			if any(&t25) {
				let t27 = splat(x3);
				let t28: R<1> = R([vaddq_u32(t27[0], x4[0])]);
				let t29 = ix_on(t25, t28);
				let t30 = ld_u8(a0 as *const u8, t29, 1);
				let t31: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t32 = splat(255u32);
				let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
				let t34: R<1> = R([vcneq_u32(t30[0], t33[0])]);
				t26 = R([vbslq_u32(t25[0], t34[0], t26[0])]);
			}
			let t35: R<1> = R([vandq_u32(t21[0], t26[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t38 = x9;
			x9 = x9.wrapping_add(1u32);
			let t39 = x4;
			x4 = R([vsubq_u32(x4[0], t37[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t40: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t41: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_pass_stmts_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc9eb804a165318b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i48b7bf3e9f07bb82(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i48b7bf3e9f07bb82(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `anti_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idce2665280f603ee(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_rfits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd337f322fc6e805(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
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
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t8);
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
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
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
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t32 = [0u32; 32];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[16 + j] = (t35 >> 32) as u32;
				}
				t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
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
				let t49 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 32];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 32], R<2>>(t52);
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
				let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t66 = [0u32; 16];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = core::mem::transmute::<[u32; 16], R<1>>(t66);
			} else {
				t62 = i8923314ba697ade8(l, lid0, t59, t61, x5);
			}
			let t69: R<1> = R([vandq_u32(t59[0], t62[0])]);
			let mut t70: R<1> = t62;
			if any(&t69) {
				let t71: R<2>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t75 = [0u32; 32];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[16 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[16 + j] = (t78 >> 32) as u32;
					}
					t71 = core::mem::transmute::<[u32; 32], R<2>>(t75);
				} else {
					let t79 = splat(x4);
					t71 = ida10d64194e4ab8c(l, lid0, t69, x2, x3, t79);
				}
				let t80 = i5477cc3cb43eecfd(l, lid0, t69, x0b, x0i, x5);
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

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd596da06f27e3b6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = Z1;
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6 = ibec9f87b41358bac(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = R([vbslq_u32(t4[0], t9[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd78f41517331159(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(336u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = words1(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `wave_filter_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddaebe3e2d5d900a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddd45badb215f7f8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie45a9392f233cc0c(l, lid0, live, x0, x1, x2);
	let t1 = i9e24036e895ce2cd(l, lid0, live, x0, t0);
	res = i8da124ecc0d6ebc5(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddfa954280061aec(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: R<1>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x3 = i22e068d52b8a7e04(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x4 = i5d76f3623939b31c(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = ia675ffb6a2305f66(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `own_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide03f4a4ce2de1df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 80] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 80];
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i69f60da5feb217b2(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 48); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `consolidate_sort_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide35a083fe5b25de(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3e18cb46573c3566(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3e18cb46573c3566(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_is_shape`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide5a7a02dc1eb240(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(224u64 as usize) as *const u8, t1, 272);
	let t3 = eq64(t2, splat64(0i64 as u64));
	let t4: R<1> = R([vbicq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ib2b48bcbbde461c1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			let t12: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
			let t13: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
			let t14 = cat_w(lo(t12), lo(t13));
			let t15 = splat64(x0b as usize as u64) + t14;
			let t16 = cat_w(lo(t15), hi(t15));
			t6 = i35bdedd5006cfd63(l, lid0, t4, t16, x1);
		}
		let t17 = splat(18u32);
		let t18: R<1> = R([vcneq_u32(t6[0], t17[0])]);
		t5 = R([vbslq_u32(t4[0], t18[0], t5[0])]);
	}
	let t19: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21: R<1>;
		let t22 = bits(&live);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t23[j], 2u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			let t27: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
			let t28: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64(x0b as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			t21 = i407712e04a9c783a(l, lid0, live, t31, x1, 2u32);
		}
		x2 = t21;
		let t32 = splat(4294967295u32);
		let t33: R<1> = R([vcneq_u32(x2[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		let mut t35: R<1> = t33;
		if any(&t34) {
			let t36: R<2>;
			let t37 = bits(&t34);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t39 = [0u32; 32];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t38[j]);
					let t42: u64 = t41 as u64;
					t39[j] = t42 as u32;
					t39[16 + j] = (t42 >> 32) as u32;
				}
				t36 = core::mem::transmute::<[u32; 32], R<2>>(t39);
			} else {
				let t43: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(272))]);
				let t44: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(272))]);
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				t36 = i2e36442fbb214c05(l, lid0, t34, t47, x2);
			}
			let t48 = ix_on(t34, t0);
			let t49 = ld_u64(x0b.wrapping_add(224u64 as usize) as *const u8, t48, 272);
			let t50 = eq64(t36, t49);
			t35 = R([vbslq_u32(t34[0], t50[0], t35[0])]);
		}
		res = R([vbslq_u32(live[0], t35[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide92c64553b47873(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i826c046fc923a0fb(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `phase_enc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ideb392717a0993c5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x9: [R<2>; 6] = [Z2; 6];
	let mut x10: [R<2>; 6] = [Z2; 6];
	let mut x11: [R<2>; 6] = [Z2; 6];
	let mut x12: [R<2>; 6] = [Z2; 6];
	let mut x13: [R<2>; 6] = [Z2; 6];
	let mut x14: [R<2>; 6] = [Z2; 6];
	let mut x16: [R<2>; 6] = [Z2; 6];
	let mut x15: [R<2>; 6] = [Z2; 6];
	let mut x17: [R<2>; 6] = [Z2; 6];
	let mut x18: [R<1>; 6] = [Z1; 6];
	let mut x5: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x23, mut x24, mut x28, mut x38] = [Z1; 10];
	let [mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x29, mut x30, mut x31, mut x33, mut x35_0, mut x36_0, mut x35_8, mut x36_8] = [Z2; 14];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 192);
	x4 = if2c422ceed10c308(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t9, x2);
	let t10 = Z1;
	let t11: R<1> = R([vceqq_u32(x4[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 192);
		let t15 = splat(2u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		let mut t17 = Z1;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat(128u32);
			let t21: R<1> = R([vmulq_u32(x3[0], t20[0])]);
			let t22: R<1> = R([vshlq_u32(t21[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
			t17 = R([vbslq_u32(t18[0], t22[0], t17[0])]);
		}
		{
			t17 = R([vbslq_u32(t19[0], t10[0], t17[0])]);
		}
		let t23 = i38c7001976501ebb(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x2, t10, t17);
		let t24 = splat(128u32);
		let t25: R<1> = R([vmulq_u32(x3[0], t24[0])]);
		let t26 = iota(0u32);
		let t27 = ix_on(live, t26);
		let t28 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 32);
		x6 = R([vsubq_u32(t25[0], t28[0])]);
		let t29 = ix_on(live, t26);
		let t30 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t29, 32);
		let t31: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		x7 = i64966da535ac2d9c(l, lid0, live, t30, t31);
		let t32 = splat(6u32);
		x8 = R([vceqq_u32(x4[0], t32[0])]);
		x19 = i4ea8112d54c74df0(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = i5a8ab582a059ff4a(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36: R<1> = R([vsubq_u32(t34[0], t35[0])]);
		x21 = i4ea8112d54c74df0(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39: R<1> = R([vsubq_u32(t38[0], t35[0])]);
		x22 = i5a8ab582a059ff4a(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = R([vcgtq_u32(x6[0], t10[0])]);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z2;
		let t41: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t42: R<1> = R([vbicq_u32(live[0], x23[0])]);
		if any(&t41) {
			let t43: R<1> = R([vsubq_u32(x6[0], t35[0])]);
			let t44 = i4ea8112d54c74df0(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
			t40 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], t40[r])));
		}
		{
			let t45 = splat64(0i64 as u64);
			t40 = R(core::array::from_fn(|r| vbslq_u32(t42[0], t45[r], t40[r])));
		}
		x25 = t40;
		let mut t46 = Z2;
		let t47: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t48: R<1> = R([vbicq_u32(live[0], x23[0])]);
		if any(&t47) {
			let t49: R<1> = R([vsubq_u32(x6[0], t35[0])]);
			let t50 = i5a8ab582a059ff4a(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
			t46 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t50[r], t46[r])));
		}
		{
			let t51 = splat64(0i64 as u64);
			t46 = R(core::array::from_fn(|r| vbslq_u32(t48[0], t51[r], t46[r])));
		}
		x26 = t46;
		x27 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x27);
			let t54: R<1> = R([vcltq_u32(t53[0], x4[0])]);
			t52 = R([vandq_u32(t52[0], t54[0])]);
			if !any(&t52) { break; }
			let t55: R<2>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
				let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x20);
				let mut t59 = [0u32; 32];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t57[16 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[16 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[16 + j] = (t62 >> 32) as u32;
				}
				t55 = core::mem::transmute::<[u32; 32], R<2>>(t59);
			} else {
				let t63 = splat(x27);
				t55 = ie95de5869cc4d87b(l, lid0, t52, t63, x19, x20);
			}
			let t64 = x27 as usize;
			x9[t64] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t55[r], x9[t64][r])));
			let t65 = x27 as usize;
			let t66: R<2>;
			let t67 = bits(&t52);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x21);
				let t69 = core::mem::transmute::<R<2>, [u32; 32]>(x22);
				let mut t70 = [0u32; 32];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t68[16 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[16 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[16 + j] = (t73 >> 32) as u32;
				}
				t66 = core::mem::transmute::<[u32; 32], R<2>>(t70);
			} else {
				let t74 = splat(x27);
				t66 = ie95de5869cc4d87b(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<2>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = core::mem::transmute::<R<2>, [u32; 32]>(x9[t65]);
				let t80 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
				let t81 = core::mem::transmute::<R<1>, [u32; 16]>(t76);
				let mut t82 = [0u32; 32];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = i477b64830f37bf10(l, lid0, splat(u32::MAX), ((t79[16 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[16 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[16 + j] = (t85 >> 32) as u32;
				}
				t77 = core::mem::transmute::<[u32; 32], R<2>>(t82);
			} else {
				t77 = i183e8f1f6f98dd0f(l, lid0, t52, x9[t65], t66, t76);
			}
			let t86 = x27 as usize;
			x10[t86] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t77[r], x10[t86][r])));
			let t87 = x27 as usize;
			let t88 = splat64(9223372036854775807i64 as u64);
			x11[t87] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t88[r], x11[t87][r])));
			let t89 = x27 as usize;
			let t90 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x12[t89] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t90[r], x12[t89][r])));
			let t91: R<2>;
			let t92 = bits(&t52);
			if t92.count_ones() <= 2 {
				let t93 = core::mem::transmute::<R<2>, [u32; 32]>(x25);
				let t94 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
				let mut t95 = [0u32; 32];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t93[16 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[16 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[16 + j] = (t98 >> 32) as u32;
				}
				t91 = core::mem::transmute::<[u32; 32], R<2>>(t95);
			} else {
				let t99 = splat(x27);
				t91 = ie95de5869cc4d87b(l, lid0, t52, t99, x25, x26);
			}
			let t100 = x27 as usize;
			x13[t100] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t91[r], x13[t100][r])));
			let t101 = x27 as usize;
			let t102 = splat64(!0u64);
			x14[t101] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t102[r], x14[t101][r])));
			let t103 = x27 as usize;
			let t104 = splat64(9223372036854775807i64 as u64);
			x16[t103] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t104[r], x16[t103][r])));
			let t105 = x27 as usize;
			let t106 = splat64(0u64);
			x15[t105] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t106[r], x15[t105][r])));
			let t107 = x27 as usize;
			let t108 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x17[t107] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t108[r], x17[t107][r])));
			let t109 = x27 as usize;
			x18[t109] = R([vbslq_u32(t52[0], t10[0], x18[t109][0])]);
			let t110: R<1> = R([vandq_u32(t52[0], live[0])]);
			let t111 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		x28 = x6;
		let mut t112 = live;
		loop {
			let t113: R<1> = R([vcltq_u32(x28[0], x7[0])]);
			t112 = R([vandq_u32(t112[0], t113[0])]);
			if !any(&t112) { break; }
			x29 = i4ea8112d54c74df0(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = i5a8ab582a059ff4a(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
			x31 = x29 - x30;
			let t114 = x29 ^ x30;
			let t115 = x29 ^ x31;
			let t116 = t114 & t115;
			let t117 = lt64s(t116, splat64(0i64 as u64));
			let t118: R<1> = R([vandq_u32(x8[0], t117[0])]);
			let t119: R<1> = R([vorrq_u32(x24[0], t118[0])]);
			x24 = R([vbslq_u32(t112[0], t119[0], x24[0])]);
			x32 = 0u32;
			let mut t120 = t112;
			loop {
				let t121 = splat(x32);
				let t122: R<1> = R([vcltq_u32(t121[0], x4[0])]);
				t120 = R([vandq_u32(t120[0], t122[0])]);
				if !any(&t120) { break; }
				let t123: R<2>;
				let t124 = bits(&t120);
				if t124.count_ones() <= 2 {
					let t125 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
					let t126 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
					let mut t127 = [0u32; 32];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x32, ((t125[16 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[16 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[16 + j] = (t130 >> 32) as u32;
					}
					t123 = core::mem::transmute::<[u32; 32], R<2>>(t127);
				} else {
					let t131 = splat(x32);
					t123 = ie95de5869cc4d87b(l, lid0, t120, t131, x29, x30);
				}
				x33 = t123;
				let t132 = x32 as usize;
				let t133 = lt64s(x33, x11[t132]);
				let mut t134 = Z2;
				let t135: R<1> = R([vandq_u32(t120[0], t133[0])]);
				let t136: R<1> = R([vbicq_u32(t120[0], t133[0])]);
				{
					t134 = R(core::array::from_fn(|r| vbslq_u32(t135[0], x33[r], t134[r])));
				}
				{
					let t137 = x32 as usize;
					t134 = R(core::array::from_fn(|r| vbslq_u32(t136[0], x11[t137][r], t134[r])));
				}
				let t138 = x32 as usize;
				x11[t138] = R(core::array::from_fn(|r| vbslq_u32(t120[0], t134[r], x11[t138][r])));
				let t139 = x32 as usize;
				let t140 = lt64s(x12[t139], x33);
				let mut t141 = Z2;
				let t142: R<1> = R([vandq_u32(t120[0], t140[0])]);
				let t143: R<1> = R([vbicq_u32(t120[0], t140[0])]);
				{
					t141 = R(core::array::from_fn(|r| vbslq_u32(t142[0], x33[r], t141[r])));
				}
				{
					let t144 = x32 as usize;
					t141 = R(core::array::from_fn(|r| vbslq_u32(t143[0], x12[t144][r], t141[r])));
				}
				let t145 = x32 as usize;
				x12[t145] = R(core::array::from_fn(|r| vbslq_u32(t120[0], t141[r], x12[t145][r])));
				let t146 = x32 as usize;
				let t147: R<1> = R([vmvnq_u32(x23[0])]);
				let t148: R<1> = R([vbicq_u32(t120[0], t147[0])]);
				let mut t149: R<1> = t147;
				if any(&t148) {
					let t150 = x32 as usize;
					let t151 = ne64(x33, x13[t150]);
					t149 = R([vbslq_u32(t148[0], t151[0], t149[0])]);
				}
				let mut t152 = Z1;
				let t153: R<1> = R([vandq_u32(t120[0], t149[0])]);
				let t154: R<1> = R([vbicq_u32(t120[0], t149[0])]);
				{
					t152 = R([vbslq_u32(t153[0], t35[0], t152[0])]);
				}
				{
					t152 = R([vbslq_u32(t154[0], t10[0], t152[0])]);
				}
				let t155: R<1> = R([vaddq_u32(x18[t146][0], t152[0])]);
				x18[t146] = R([vbslq_u32(t120[0], t155[0], x18[t146][0])]);
				let t156 = x32 as usize;
				x13[t156] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x33[r], x13[t156][r])));
				let t157 = x32 as usize;
				let t158 = x32 as usize;
				let t159 = i5e7c29f44399daed(l, lid0, t120, x33, x9[t157], x28, x10[t158]);
				let t160 = x32 as usize;
				x35_0 = x14[t160];
				let t161 = x32 as usize;
				x35_8 = x16[t161];
				let t162 = x32 as usize;
				x36_0 = x15[t162];
				let t163 = x32 as usize;
				x36_8 = x17[t163];
				let mut t164 = [[0u8; 16]; 16];
				let t165 = core::mem::transmute::<R<2>, [u32; 32]>(x35_0);
				let t166 = core::mem::transmute::<R<2>, [u32; 32]>(x35_8);
				for j in 0..16 { (t164[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t165[16 + j] as u64) << 32 | t165[j] as u64); (t164[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t166[16 + j] as u64) << 32 | t166[j] as u64) as i64); }
				let t167 = i758dadcbe5322c05(l, lid0, t120, t164.as_ptr() as *const u8, 0u32, t159.as_ptr() as *const u8, 0u32);
				let t168 = ix_on(t120, t26);
				x35_0 = ld_u64((t167.as_ptr() as *const u8) as *const u8, t168, 16);
				let t169 = ix_on(t120, t26);
				x35_8 = ld_u64((t167.as_ptr() as *const u8).wrapping_add(8) as *const u8, t169, 16);
				let mut t170 = [[0u8; 16]; 16];
				let t171 = core::mem::transmute::<R<2>, [u32; 32]>(x36_0);
				let t172 = core::mem::transmute::<R<2>, [u32; 32]>(x36_8);
				for j in 0..16 { (t170[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t171[16 + j] as u64) << 32 | t171[j] as u64); (t170[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t172[16 + j] as u64) << 32 | t172[j] as u64) as i64); }
				let t173 = i9fcda57586b7a1b7(l, lid0, t120, t170.as_ptr() as *const u8, 0u32, t159.as_ptr() as *const u8, 0u32);
				let t174 = ix_on(t120, t26);
				x36_0 = ld_u64((t173.as_ptr() as *const u8) as *const u8, t174, 16);
				let t175 = ix_on(t120, t26);
				x36_8 = ld_u64((t173.as_ptr() as *const u8).wrapping_add(8) as *const u8, t175, 16);
				let t176 = x32 as usize;
				x14[t176] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x35_0[r], x14[t176][r])));
				let t177 = x32 as usize;
				x16[t177] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x35_8[r], x16[t177][r])));
				let t178 = x32 as usize;
				x15[t178] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x36_0[r], x15[t178][r])));
				let t179 = x32 as usize;
				x17[t179] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x36_8[r], x17[t179][r])));
				let t180: R<1> = R([vandq_u32(t120[0], live[0])]);
				let t181 = x32;
				x32 = x32.wrapping_add(1u32);
			}
			x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t182: R<1> = R([vandq_u32(t112[0], live[0])]);
			let t183: R<1> = R([vaddq_u32(x28[0], t35[0])]);
			let t184 = x28;
			x28 = t183;
		}
		x37 = 0u32;
		let mut t185 = live;
		loop {
			let t186 = splat(x37);
			let t187: R<1> = R([vcltq_u32(t186[0], x4[0])]);
			t185 = R([vandq_u32(t185[0], t187[0])]);
			if !any(&t185) { break; }
			let t188: R<1>;
			let t189 = bits(&t185);
			if t189.count_ones() <= 2 {
				let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t191 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t192 = [0u32; 16];
				let mut t193 = t189;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					let t194: *const u8 = (x0b.wrapping_add(80u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192));
					let t195 = i4d3fc0f9a8c091bd(l, lid0, splat(u32::MAX), t194, t190[j], t191[j], x37);
					t192[j] = t195;
				}
				t188 = core::mem::transmute::<[u32; 16], R<1>>(t192);
			} else {
				let t196 = splat(x37);
				t188 = i10f917c933bdc701(l, lid0, t185, x0b.wrapping_add(80u64 as usize), x0i, x2, x3, t196);
			}
			x38 = t188;
			let t197 = x37 as usize;
			let t198 = ix_on(t185, t0);
			let t199 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t198, 192);
			let t200: R<1> = R([x38[0]]);
			let t201 = t199 + cat_w(t200, Z1);
			sta_u64(t201, t185, x11[t197]);
			let t202 = x37 as usize;
			let t203 = ix_on(t185, t0);
			let t204 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t203, 192);
			let t205 = splat(8u32);
			let t206: R<1> = R([vaddq_u32(x38[0], t205[0])]);
			let t207: R<1> = R([t206[0]]);
			let t208 = t204 + cat_w(t207, Z1);
			sta_u64(t208, t185, x12[t202]);
			let t209 = x37 as usize;
			let t210 = ix_on(t185, t0);
			let t211 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t210, 192);
			let t212 = splat(16u32);
			let t213: R<1> = R([vaddq_u32(x38[0], t212[0])]);
			let t214: R<1> = R([t213[0]]);
			let t215 = t211 + cat_w(t214, Z1);
			sta_u64(t215, t185, x14[t209]);
			let t216 = x37 as usize;
			let t217 = ix_on(t185, t0);
			let t218 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t217, 192);
			let t219 = splat(24u32);
			let t220: R<1> = R([vaddq_u32(x38[0], t219[0])]);
			let t221: R<1> = R([t220[0]]);
			let t222 = t218 + cat_w(t221, Z1);
			sta_u64(t222, t185, x16[t216]);
			let t223 = x37 as usize;
			let t224 = ix_on(t185, t0);
			let t225 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t224, 192);
			let t226 = splat(32u32);
			let t227: R<1> = R([vaddq_u32(x38[0], t226[0])]);
			let t228: R<1> = R([t227[0]]);
			let t229 = t225 + cat_w(t228, Z1);
			sta_u64(t229, t185, x15[t223]);
			let t230 = x37 as usize;
			let t231 = ix_on(t185, t0);
			let t232 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t231, 192);
			let t233 = splat(40u32);
			let t234: R<1> = R([vaddq_u32(x38[0], t233[0])]);
			let t235: R<1> = R([t234[0]]);
			let t236 = t232 + cat_w(t235, Z1);
			sta_u64(t236, t185, x17[t230]);
			let t237 = x37 as usize;
			let t238: R<1> = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), x24[0])]);
			let mut t239 = Z1;
			let t240: R<1> = R([vandq_u32(t185[0], t238[0])]);
			let t241: R<1> = R([vbicq_u32(t185[0], t238[0])]);
			{
				let t242 = splat(65536u32);
				t239 = R([vbslq_u32(t240[0], t242[0], t239[0])]);
			}
			{
				t239 = R([vbslq_u32(t241[0], t10[0], t239[0])]);
			}
			let t243: R<1> = R([vorrq_u32(x18[t237][0], t239[0])]);
			let t244 = ix_on(t185, t0);
			let t245 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t244, 192);
			let t246 = splat(56u32);
			let t247: R<1> = R([vaddq_u32(x38[0], t246[0])]);
			let t248: R<1> = R([t247[0]]);
			let t249 = t245 + cat_w(t248, Z1);
			sta_u32(t249, t185, t243);
			let t250: R<1> = R([vandq_u32(t185[0], live[0])]);
			let t251 = x37;
			x37 = x37.wrapping_add(1u32);
		}
	}
}


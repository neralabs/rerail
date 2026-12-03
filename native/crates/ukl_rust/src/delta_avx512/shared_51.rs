//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `semi_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if354f187d8b4c91b(l: &Launch, lid0: u32, x0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, shared: *const u8, shared_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z1; 27];
	let [mut x26, mut x42] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = iba981afb3b278e7a(l, lid0, splat(u32::MAX), arg2);
	let t1 = i4ecaf2ebb6448d25(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = ic4a317e659b8c503(l, lid0, x0, t0.as_ptr());
	let t6 = ic4a317e659b8c503(l, lid0, x0, t1.as_ptr());
	let t7: u32;
	if x12 {
		let t8 = iota(0u32);
		let t9 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t8, 24);
		let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
		t7 = { let j = 0usize; t10[j] };
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t11 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t12 = splat(if x13 { u32::MAX } else { 0 });
		if !(x13) {
			let mut t13 = splat(if x12 { u32::MAX } else { 0 });
			if (x12) {
				let t14 = iota(0u32);
				let t15 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t14, 24);
				t13 = R([vceqzq_u32(t15[0])]);
			}
			t12 = t13;
		}
		t11 = t12;
	}
	let mut t16 = Z1;
	let t17: R<1> = R([vmvnq_u32(t11[0])]);
	if any(&t11) {
		let t18 = iota(0u32);
		let t19 = ix_on(t11, t18);
		let t20 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t19, 24);
		t16 = R([vbslq_u32(t11[0], t20[0], t16[0])]);
	}
	{
		let t21 = Z1;
		t16 = R([vbslq_u32(t17[0], t21[0], t16[0])]);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t24, 24);
		t23 = R([vceqzq_u32(t25[0])]);
	}
	x18 = t23;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t26 = Z1;
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29: R<1> = R([vcltq_u32(t27[0], t28[0])]);
		if !all(&t29) { break; }
		x24 = i95efd111a754557e(l, lid0, splat(u32::MAX), x0, t5.as_ptr() as *const u8, 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31: R<1> = R([vcneq_u32(x24[0], t30[0])]);
		let mut t32: R<1> = t31;
		if any(&t31) {
			let t33 = idb8f9d23191a7549(l, lid0, t31, x0, arg2, x2, x24, &mut x23);
			let t34 = splat(0i32 as u32);
			let t35: R<1> = R([vcneq_u32(t33[0], t34[0])]);
			t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
		}
		let mut t36 = Z1;
		let t37: R<1> = R([vmvnq_u32(t32[0])]);
		{
			let t38 = splat(1u32);
			t36 = R([vbslq_u32(t32[0], t38[0], t36[0])]);
		}
		{
			t36 = R([vbslq_u32(t37[0], t26[0], t36[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t36[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42: R<1> = R([vcltq_u32(t40[0], t41[0])]);
		t39 = R([vandq_u32(t39[0], t42[0])]);
		if !any(&t39) { break; }
		x24 = i95efd111a754557e(l, lid0, t39, x0, t5.as_ptr() as *const u8, 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44: R<1> = R([vcneq_u32(x24[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(t39[0], t44[0])]);
		let mut t46: R<1> = t44;
		if any(&t45) {
			let t47 = idb8f9d23191a7549(l, lid0, t45, x0, arg2, x2, x24, &mut x23);
			let t48 = splat(0i32 as u32);
			let t49: R<1> = R([vcneq_u32(t47[0], t48[0])]);
			t46 = R([vbslq_u32(t45[0], t49[0], t46[0])]);
		}
		let mut t50 = Z1;
		let t51: R<1> = R([vandq_u32(t39[0], t46[0])]);
		let t52: R<1> = R([vbicq_u32(t39[0], t46[0])]);
		{
			let t53 = splat(1u32);
			t50 = R([vbslq_u32(t51[0], t53[0], t50[0])]);
		}
		{
			t50 = R([vbslq_u32(t52[0], t26[0], t50[0])]);
		}
		let t54: R<1> = R([vaddq_u32(x20[0], t50[0])]);
		x20 = R([vbslq_u32(t39[0], t54[0], x20[0])]);
		let t55: R<1> = R([vandq_u32(t39[0], live[0])]);
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		let t58: R<1> = R([vcltq_u32(x25[0], x17[0])]);
		t57 = R([vandq_u32(t57[0], t58[0])]);
		if !any(&t57) { break; }
		let mut t59 = Z1;
		let t60 = t6.as_ptr() as *const u8;
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i0b25c65d255cc6ef(l, lid0, t57, x0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(0i32 as u32);
		let t64: R<1> = R([vceqq_u32(x27[0], t63[0])]);
		let t65: R<1> = R([vandq_u32(t57[0], t64[0])]);
		if any(&t65) {
			t59 = R([vorrq_u32(t59[0], t65[0])]);
		}
		let t66: R<1> = R([vbicq_u32(vandq_u32(t57[0], live[0]), t59[0])]);
		if any(&t66) {
			let t67: u32;
			if x13 {
				t67 = 1u32;
			} else {
				t67 = 0u32;
			}
			let t68 = splat(t67);
			let t69: R<1> = R([vaddq_u32(x21[0], t68[0])]);
			x21 = R([vbslq_u32(t66[0], t69[0], x21[0])]);
			let t70: R<1> = R([vandq_u32(x18[0], t66[0])]);
			if any(&t70) {
				let t71 = i287cdd50d9c746ff(l, lid0, t66, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t63, 0u64 as u64 as usize as *const u8, t26, 0u64 as u64 as usize as *const u8, t26, x19);
				let t72: R<1> = R([vaddq_u32(x20[0], t71[0])]);
				x20 = R([vbslq_u32(t66[0], t72[0], x20[0])]);
			}
		}
		let t73: R<1> = R([vandq_u32(t57[0], live[0])]);
		let t74 = splat(x7);
		let t75: R<1> = R([vaddq_u32(x25[0], t74[0])]);
		x25 = R([vbslq_u32(t73[0], t75[0], x25[0])]);
	}
	let t76 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x20, x6, x7, shared);
	x20 = splat(t76);
	let t77 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x21, x6, x7, shared);
	x21 = splat(t77);
	if (((x6) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 15))) {
	} else {
		let t78: R<1> = R([vceqq_u32(t56[0], t26[0])]);
		let t79: R<1> = R([vandq_u32(live[0], t78[0])]);
		{
			let t80: R<1>;
			if x12 {
				let t81 = splat64(x3 as usize as u64);
				t80 = i315b9df1566aeb43(l, lid0, t79, t81, x20);
			} else {
				t80 = splat(4294967295u32);
			}
			let t82 = bits(&t79);
			if t82 != 0 {
			    let j = 31 - t82.leading_zeros() as usize;
			    (shared_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t80)[j]);
			}
			let t83: R<1>;
			if x13 {
				let t84 = splat64(x5 as usize as u64);
				t83 = i315b9df1566aeb43(l, lid0, t79, t84, x21);
			} else {
				t83 = splat(4294967295u32);
			}
			let t85 = bits(&t79);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (shared_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t83)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x28 = (shared_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (shared_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t86 = splat(4294967295u32);
		x35 = t86;
		let t87 = iota(x34);
		let t88 = splat(x16);
		let t89: R<1> = R([vcltq_u32(t87[0], t88[0])]);
		let mut t90 = Z1;
		let t91: R<1> = R([vmvnq_u32(t89[0])]);
		if any(&t89) {
			let t92 = i95efd111a754557e(l, lid0, t89, x0, t5.as_ptr() as *const u8, 0u32, t87);
			t90 = R([vbslq_u32(t89[0], t92[0], t90[0])]);
		}
		{
			t90 = R([vbslq_u32(t91[0], t86[0], t90[0])]);
		}
		x36 = t90;
		let t93: R<1> = R([vcneq_u32(x36[0], t86[0])]);
		let mut t94 = Z1;
		let t95: R<1> = R([vmvnq_u32(t93[0])]);
		if any(&t93) {
			let t96 = idb8f9d23191a7549(l, lid0, t93, x0, arg2, x2, x36, &mut x35);
			t94 = R([vbslq_u32(t93[0], t96[0], t94[0])]);
		}
		{
			let t97 = splat(0i32 as u32);
			t94 = R([vbslq_u32(t95[0], t97[0], t94[0])]);
		}
		x37 = t94;
		let t98 = splat(0i32 as u32);
		let t99: R<1> = R([vcneq_u32(x37[0], t98[0])]);
		let mut t100 = Z1;
		let t101: R<1> = R([vmvnq_u32(t99[0])]);
		{
			let t102 = splat(1u32);
			t100 = R([vbslq_u32(t99[0], t102[0], t100[0])]);
		}
		{
			t100 = R([vbslq_u32(t101[0], t26[0], t100[0])]);
		}
		let t103 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t100, x6, x7, shared);
		let t104 = iota(0u32);
		x38_0 = ld_u32((t103.as_ptr() as *const u8) as *const u8, t104, 8);
		x38_4 = ld_u32((t103.as_ptr() as *const u8).wrapping_add(4) as *const u8, t104, 8);
		let t105: R<1> = R([vcneq_u32(x37[0], t98[0])]);
		let t106 = splat(x19);
		let t107: R<1> = R([vceqq_u32(x37[0], t106[0])]);
		let t108: R<1> = R([vandq_u32(t105[0], t107[0])]);
		let mut t109 = Z1;
		let t110: R<1> = R([vmvnq_u32(t108[0])]);
		{
			let t111 = splat(1u32);
			t109 = R([vbslq_u32(t108[0], t111[0], t109[0])]);
		}
		{
			t109 = R([vbslq_u32(t110[0], t26[0], t109[0])]);
		}
		let t112 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t109, x6, x7, shared);
		x39_0 = ld_u32((t112.as_ptr() as *const u8) as *const u8, t104, 8);
		x39_4 = ld_u32((t112.as_ptr() as *const u8).wrapping_add(4) as *const u8, t104, 8);
		let t113: R<1> = R([vcneq_u32(x37[0], t98[0])]);
		let t114 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t115: R<1> = R([vandq_u32(t113[0], t114[0])]);
		if any(&t115) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t116 = splat(x28);
				let t117: R<1> = R([vaddq_u32(t116[0], x30[0])]);
				let t118: R<1> = R([vaddq_u32(t117[0], x38_0[0])]);
				let t119 = splat(x40);
				let t120 = i1c165f4b51a4f777(l, lid0, t115, x0, x35, x36, t119);
				let t121 = bits(&t115);
				if t121.count_ones() <= 2 {
					let t122 = core::mem::transmute::<R<1>, [u32; 16]>(t118);
					let t123 = core::mem::transmute::<R<2>, [u32; 32]>(t120);
					let mut t124 = t121;
					while t124 != 0 {
						let j = t124.trailing_zeros() as usize;
						t124 &= t124 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t122[j], x40, ((t123[16 + j] as u64) << 32 | t123[j] as u64) as i64);
					}
				} else {
					let t125 = splat64(x3 as usize as u64);
					let t126 = splat(x40);
					ib268247b768f5e80(l, lid0, t115, t125, t118, t126, t120);
				}
				let t127 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t128 = splat(x28);
			let t129: R<1> = R([vaddq_u32(t128[0], x30[0])]);
			let t130: R<1> = R([vaddq_u32(t129[0], x38_0[0])]);
			let t131 = splat64(x3 as usize as u64);
			i5615f9c80185bcfb(l, lid0, t115, t131, t130, x37);
		}
		let t132: R<1> = R([vcneq_u32(x37[0], t98[0])]);
		let t133 = splat(x19);
		let t134: R<1> = R([vceqq_u32(x37[0], t133[0])]);
		let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
		if any(&t135) {
			let t136: R<1> = R([vaddq_u32(x31[0], x39_0[0])]);
			let t137 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t138 = i1c165f4b51a4f777(l, lid0, t135, x0, x35, x36, t137);
			let t139 = bits(&t135);
			if t139.count_ones() <= 2 {
				let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
				let t141 = core::mem::transmute::<R<2>, [u32; 32]>(t138);
				let mut t142 = t139;
				while t142 != 0 {
					let j = t142.trailing_zeros() as usize;
					t142 &= t142 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x4, t140[j], ((t141[16 + j] as u64) << 32 | t141[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, t135, x4, t136, t138);
			}
		}
		x30 = R([vaddq_u32(x30[0], x38_4[0])]);
		x31 = R([vaddq_u32(x31[0], x39_4[0])]);
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		let t143 = splat(x41);
		let t144: R<1> = R([vcltq_u32(t143[0], x17[0])]);
		if !any(&t144) { break; }
		x42 = splat64(0i64 as u64);
		let t145 = iota(x6.wrapping_add(x41));
		let t146 = splat(u32::MAX);
		let t147 = t6.as_ptr() as *const u8;
		let t148 = t1.as_ptr();
		let t149 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i0b25c65d255cc6ef(l, lid0, t146, x0, t147, 0u32, t148, t149, t145, &mut x42);
		let t150 = splat(1i32 as u32);
		let t151: R<1> = R([vceqq_u32(x43[0], t150[0])]);
		let t152: R<1> = R([vshrq_n_u32::<31>(t151[0])]);
		let t153 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t154: R<1> = R([vcneq_u32(t152[0], t153[0])]);
		let mut t155 = Z1;
		let t156: R<1> = R([vmvnq_u32(t154[0])]);
		{
			t155 = R([vbslq_u32(t154[0], t150[0], t155[0])]);
		}
		{
			let t157 = splat((-1i32) as u32);
			t155 = R([vbslq_u32(t156[0], t157[0], t155[0])]);
		}
		x44 = t155;
		let t158 = splat(0i32 as u32);
		let t159: R<1> = R([vcneq_u32(x43[0], t158[0])]);
		let t160: R<1> = R([vandq_u32(x18[0], t159[0])]);
		let mut t161 = Z1;
		let t162: R<1> = R([vmvnq_u32(t160[0])]);
		if any(&t160) {
			let t163 = iade9b8cc243c6994(l, lid0, t160, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t26, 0u64 as u64 as usize as *const u8, t26, x19);
			t161 = R([vbslq_u32(t160[0], t163[0], t161[0])]);
		}
		{
			t161 = R([vbslq_u32(t162[0], t26[0], t161[0])]);
		}
		x45 = t161;
		let t164: R<1> = R([vcneq_u32(x43[0], t158[0])]);
		let t165: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t164[0])]);
		let mut t166 = Z1;
		let t167: R<1> = R([vmvnq_u32(t165[0])]);
		{
			let t168 = splat(1u32);
			t166 = R([vbslq_u32(t165[0], t168[0], t166[0])]);
		}
		{
			t166 = R([vbslq_u32(t167[0], t26[0], t166[0])]);
		}
		let t169 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t166, x6, x7, shared);
		let t170 = iota(0u32);
		x46_0 = ld_u32((t169.as_ptr() as *const u8) as *const u8, t170, 8);
		x46_4 = ld_u32((t169.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t171 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x45, x6, x7, shared);
		x47_0 = ld_u32((t171.as_ptr() as *const u8) as *const u8, t170, 8);
		x47_4 = ld_u32((t171.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t172 = splat(x19);
		let t173: R<1> = R([vceqq_u32(x44[0], t172[0])]);
		let mut t174 = Z1;
		let t175: R<1> = R([vmvnq_u32(t173[0])]);
		{
			t174 = R([vbslq_u32(t173[0], x45[0], t174[0])]);
		}
		{
			t174 = R([vbslq_u32(t175[0], t26[0], t174[0])]);
		}
		let t176 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t174, x6, x7, shared);
		x48_0 = ld_u32((t176.as_ptr() as *const u8) as *const u8, t170, 8);
		x48_4 = ld_u32((t176.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t177: R<1> = R([vcneq_u32(x43[0], t158[0])]);
		let t178: R<1> = R([vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t177[0])]);
		let t179 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t180: R<1> = R([vandq_u32(t178[0], t179[0])]);
		{
			let t181 = splat(x29);
			let t182: R<1> = R([vaddq_u32(t181[0], x32[0])]);
			let t183: R<1> = R([vaddq_u32(t182[0], x46_0[0])]);
			let t184 = bits(&t180);
			if t184.count_ones() <= 2 {
				let t185 = core::mem::transmute::<R<1>, [u32; 16]>(t183);
				let t186 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
				let mut t187 = t184;
				while t187 != 0 {
					let j = t187.trailing_zeros() as usize;
					t187 &= t187 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x5, t185[j], 0u32, ((t186[16 + j] as u64) << 32 | t186[j] as u64) as i64);
				}
			} else {
				let t188 = splat64(x5 as usize as u64);
				ib268247b768f5e80(l, lid0, t180, t188, t183, t26, x42);
			}
			let t189 = splat(x29);
			let t190: R<1> = R([vaddq_u32(t189[0], x32[0])]);
			let t191: R<1> = R([vaddq_u32(t190[0], x46_0[0])]);
			let t192 = splat64(x5 as usize as u64);
			i5615f9c80185bcfb(l, lid0, t180, t192, t191, x43);
		}
		let t193: R<1> = R([vcneq_u32(x45[0], t26[0])]);
		if any(&t193) {
			let t194: *const u8;
			if ((x28) != (4294967295u32)) {
				t194 = x3;
			} else {
				t194 = 0u64 as u64 as usize as *const u8;
			}
			let t195 = splat(x28);
			let t196: R<1> = R([vaddq_u32(t195[0], x30[0])]);
			let t197: R<1> = R([vaddq_u32(t196[0], x47_0[0])]);
			let t198: R<1> = R([vaddq_u32(x31[0], x48_0[0])]);
			let t199 = iade9b8cc243c6994(l, lid0, t193, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t194, t197, x4, t198, x19);
		}
		x32 = R([vaddq_u32(x32[0], x46_4[0])]);
		x30 = R([vaddq_u32(x30[0], x47_4[0])]);
		x31 = R([vaddq_u32(x31[0], x48_4[0])]);
		x41 = x41.wrapping_add(x7);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t200 = i8558cafff7a07375(l, lid0, x4, x31, x6, x7, shared);
}

/// `room_of_room_of_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if35d4eb61f9b9ab8(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ia9373224a69fb339(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ia9373224a69fb339(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if37d6aa02f582256(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(a0.wrapping_add(8usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x1))));
}

/// `clif_f17_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if37f01246f466fe8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i46ec08937a6ad735(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(*((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>))))));
	return res;
}

/// `k0_pass_clear_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3b73d6ef48e9b3f(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != (0u32)) {
			let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t12 = ib59470767bced6f5(l, lid0, live, t13);
		} else {
			t12 = 0u32;
		}
		let t14 = splat(t12);
		let t15: R<1> = R([vcltq_u32(t1[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		{
			let t17: R<2>;
			let t18 = bits(&t16);
			if t18.count_ones() <= 2 {
				let mut t19 = [0u32; 32];
				let mut t20 = t18;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t22: u64 = t21 as usize as u64;
					t19[j] = t22 as u32;
					t19[16 + j] = (t22 >> 32) as u32;
				}
				t17 = core::mem::transmute::<[u32; 32], R<2>>(t19);
			} else {
				let t23 = i3263a9b19f7c8ac8(l, lid0, t16, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t17 = splat64(t23 as usize as u64);
			}
			let t24: R<2>;
			let t25 = bits(&t16);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 32];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[16 + j] = (t29 >> 32) as u32;
				}
				t24 = core::mem::transmute::<[u32; 32], R<2>>(t26);
			} else {
				let t30 = i3263a9b19f7c8ac8(l, lid0, t16, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31 = t24 + splat64(616u64);
			let t32 = lda_u32(t31, t16);
			let t33: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t34: R<1> = R([vaddq_u32(t32[0], t33[0])]);
			let t35: R<1> = R([t34[0]]);
			let t36 = t17 + cat_w(t35, Z1);
			let t37 = Z1;
			sta_u32(t36, t16, t37);
		}
		let t38: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != (0u32)) {
			let t39 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t38 = ib59470767bced6f5(l, lid0, live, t39);
		} else {
			t38 = 0u32;
		}
		let t40 = splat(t38);
		let t41: R<1> = R([vcltq_u32(t1[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		{
			let t43: R<2>;
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = [0u32; 32];
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t48: u64 = t47 as usize as u64;
					t45[j] = t48 as u32;
					t45[16 + j] = (t48 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t49 = i3263a9b19f7c8ac8(l, lid0, t42, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t43 = splat64(t49 as usize as u64);
			}
			let t50: R<2>;
			let t51 = bits(&t42);
			if t51.count_ones() <= 2 {
				let mut t52 = [0u32; 32];
				let mut t53 = t51;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t55: u64 = t54 as usize as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t50 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				let t56 = i3263a9b19f7c8ac8(l, lid0, t42, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t50 = splat64(t56 as usize as u64);
			}
			let t57 = t50 + splat64(616u64);
			let t58 = lda_u32(t57, t42);
			let t59: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t60: R<1> = R([vaddq_u32(t58[0], t59[0])]);
			let t61: R<1> = R([t60[0]]);
			let t62 = t43 + cat_w(t61, Z1);
			let t63 = Z1;
			sta_u32(t62, t42, t63);
		}
		let t64: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != (0u32)) {
			let t65 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t64 = ib59470767bced6f5(l, lid0, live, t65);
		} else {
			t64 = 0u32;
		}
		let t66 = splat(t64);
		let t67: R<1> = R([vcltq_u32(t1[0], t66[0])]);
		let t68: R<1> = R([vandq_u32(live[0], t67[0])]);
		{
			let t69: R<2>;
			let t70 = bits(&t68);
			if t70.count_ones() <= 2 {
				let mut t71 = [0u32; 32];
				let mut t72 = t70;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t74: u64 = t73 as usize as u64;
					t71[j] = t74 as u32;
					t71[16 + j] = (t74 >> 32) as u32;
				}
				t69 = core::mem::transmute::<[u32; 32], R<2>>(t71);
			} else {
				let t75 = i3263a9b19f7c8ac8(l, lid0, t68, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t69 = splat64(t75 as usize as u64);
			}
			let t76: R<2>;
			let t77 = bits(&t68);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 32];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t81: u64 = t80 as usize as u64;
					t78[j] = t81 as u32;
					t78[16 + j] = (t81 >> 32) as u32;
				}
				t76 = core::mem::transmute::<[u32; 32], R<2>>(t78);
			} else {
				let t82 = i3263a9b19f7c8ac8(l, lid0, t68, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t76 = splat64(t82 as usize as u64);
			}
			let t83 = t76 + splat64(616u64);
			let t84 = lda_u32(t83, t68);
			let t85: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t86: R<1> = R([vaddq_u32(t84[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t69 + cat_w(t87, Z1);
			let t89 = Z1;
			sta_u32(t88, t68, t89);
		}
		let t90: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != (0u32)) {
			let t91 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t90 = ib59470767bced6f5(l, lid0, live, t91);
		} else {
			t90 = 0u32;
		}
		let t92 = splat(t90);
		let t93: R<1> = R([vcltq_u32(t1[0], t92[0])]);
		let t94: R<1> = R([vandq_u32(live[0], t93[0])]);
		{
			let t95: R<2>;
			let t96 = bits(&t94);
			if t96.count_ones() <= 2 {
				let mut t97 = [0u32; 32];
				let mut t98 = t96;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t100: u64 = t99 as usize as u64;
					t97[j] = t100 as u32;
					t97[16 + j] = (t100 >> 32) as u32;
				}
				t95 = core::mem::transmute::<[u32; 32], R<2>>(t97);
			} else {
				let t101 = i3263a9b19f7c8ac8(l, lid0, t94, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t95 = splat64(t101 as usize as u64);
			}
			let t102: R<2>;
			let t103 = bits(&t94);
			if t103.count_ones() <= 2 {
				let mut t104 = [0u32; 32];
				let mut t105 = t103;
				while t105 != 0 {
					let j = t105.trailing_zeros() as usize;
					t105 &= t105 - 1;
					let t106 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t107: u64 = t106 as usize as u64;
					t104[j] = t107 as u32;
					t104[16 + j] = (t107 >> 32) as u32;
				}
				t102 = core::mem::transmute::<[u32; 32], R<2>>(t104);
			} else {
				let t108 = i3263a9b19f7c8ac8(l, lid0, t94, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t102 = splat64(t108 as usize as u64);
			}
			let t109 = t102 + splat64(616u64);
			let t110 = lda_u32(t109, t94);
			let t111: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t112: R<1> = R([vaddq_u32(t110[0], t111[0])]);
			let t113: R<1> = R([t112[0]]);
			let t114 = t95 + cat_w(t113, Z1);
			let t115 = Z1;
			sta_u32(t114, t94, t115);
		}
		let t116: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != (0u32)) {
			let t117 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t116 = ib59470767bced6f5(l, lid0, live, t117);
		} else {
			t116 = 0u32;
		}
		let t118 = splat(t116);
		let t119: R<1> = R([vcltq_u32(t1[0], t118[0])]);
		let t120: R<1> = R([vandq_u32(live[0], t119[0])]);
		{
			let t121: R<2>;
			let t122 = bits(&t120);
			if t122.count_ones() <= 2 {
				let mut t123 = [0u32; 32];
				let mut t124 = t122;
				while t124 != 0 {
					let j = t124.trailing_zeros() as usize;
					t124 &= t124 - 1;
					let t125 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t126: u64 = t125 as usize as u64;
					t123[j] = t126 as u32;
					t123[16 + j] = (t126 >> 32) as u32;
				}
				t121 = core::mem::transmute::<[u32; 32], R<2>>(t123);
			} else {
				let t127 = i3263a9b19f7c8ac8(l, lid0, t120, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t121 = splat64(t127 as usize as u64);
			}
			let t128: R<2>;
			let t129 = bits(&t120);
			if t129.count_ones() <= 2 {
				let mut t130 = [0u32; 32];
				let mut t131 = t129;
				while t131 != 0 {
					let j = t131.trailing_zeros() as usize;
					t131 &= t131 - 1;
					let t132 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t133: u64 = t132 as usize as u64;
					t130[j] = t133 as u32;
					t130[16 + j] = (t133 >> 32) as u32;
				}
				t128 = core::mem::transmute::<[u32; 32], R<2>>(t130);
			} else {
				let t134 = i3263a9b19f7c8ac8(l, lid0, t120, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t128 = splat64(t134 as usize as u64);
			}
			let t135 = t128 + splat64(616u64);
			let t136 = lda_u32(t135, t120);
			let t137: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t138: R<1> = R([vaddq_u32(t136[0], t137[0])]);
			let t139: R<1> = R([t138[0]]);
			let t140 = t121 + cat_w(t139, Z1);
			let t141 = Z1;
			sta_u32(t140, t120, t141);
		}
		let t142: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != (0u32)) {
			let t143 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t142 = ib59470767bced6f5(l, lid0, live, t143);
		} else {
			t142 = 0u32;
		}
		let t144 = splat(t142);
		let t145: R<1> = R([vcltq_u32(t1[0], t144[0])]);
		let t146: R<1> = R([vandq_u32(live[0], t145[0])]);
		{
			let t147: R<2>;
			let t148 = bits(&t146);
			if t148.count_ones() <= 2 {
				let mut t149 = [0u32; 32];
				let mut t150 = t148;
				while t150 != 0 {
					let j = t150.trailing_zeros() as usize;
					t150 &= t150 - 1;
					let t151 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t152: u64 = t151 as usize as u64;
					t149[j] = t152 as u32;
					t149[16 + j] = (t152 >> 32) as u32;
				}
				t147 = core::mem::transmute::<[u32; 32], R<2>>(t149);
			} else {
				let t153 = i3263a9b19f7c8ac8(l, lid0, t146, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t147 = splat64(t153 as usize as u64);
			}
			let t154: R<2>;
			let t155 = bits(&t146);
			if t155.count_ones() <= 2 {
				let mut t156 = [0u32; 32];
				let mut t157 = t155;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t159: u64 = t158 as usize as u64;
					t156[j] = t159 as u32;
					t156[16 + j] = (t159 >> 32) as u32;
				}
				t154 = core::mem::transmute::<[u32; 32], R<2>>(t156);
			} else {
				let t160 = i3263a9b19f7c8ac8(l, lid0, t146, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t154 = splat64(t160 as usize as u64);
			}
			let t161 = t154 + splat64(616u64);
			let t162 = lda_u32(t161, t146);
			let t163: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t164: R<1> = R([vaddq_u32(t162[0], t163[0])]);
			let t165: R<1> = R([t164[0]]);
			let t166 = t147 + cat_w(t165, Z1);
			let t167 = Z1;
			sta_u32(t166, t146, t167);
		}
		let t168: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != (0u32)) {
			let t169 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t168 = ib59470767bced6f5(l, lid0, live, t169);
		} else {
			t168 = 0u32;
		}
		let t170 = splat(t168);
		let t171: R<1> = R([vcltq_u32(t1[0], t170[0])]);
		let t172: R<1> = R([vandq_u32(live[0], t171[0])]);
		{
			let t173: R<2>;
			let t174 = bits(&t172);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 32];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t178: u64 = t177 as usize as u64;
					t175[j] = t178 as u32;
					t175[16 + j] = (t178 >> 32) as u32;
				}
				t173 = core::mem::transmute::<[u32; 32], R<2>>(t175);
			} else {
				let t179 = i3263a9b19f7c8ac8(l, lid0, t172, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t173 = splat64(t179 as usize as u64);
			}
			let t180: R<2>;
			let t181 = bits(&t172);
			if t181.count_ones() <= 2 {
				let mut t182 = [0u32; 32];
				let mut t183 = t181;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t185: u64 = t184 as usize as u64;
					t182[j] = t185 as u32;
					t182[16 + j] = (t185 >> 32) as u32;
				}
				t180 = core::mem::transmute::<[u32; 32], R<2>>(t182);
			} else {
				let t186 = i3263a9b19f7c8ac8(l, lid0, t172, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t180 = splat64(t186 as usize as u64);
			}
			let t187 = t180 + splat64(616u64);
			let t188 = lda_u32(t187, t172);
			let t189: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t190: R<1> = R([vaddq_u32(t188[0], t189[0])]);
			let t191: R<1> = R([t190[0]]);
			let t192 = t173 + cat_w(t191, Z1);
			let t193 = Z1;
			sta_u32(t192, t172, t193);
		}
		let t194: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != (0u32)) {
			let t195 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t194 = ib59470767bced6f5(l, lid0, live, t195);
		} else {
			t194 = 0u32;
		}
		let t196 = splat(t194);
		let t197: R<1> = R([vcltq_u32(t1[0], t196[0])]);
		let t198: R<1> = R([vandq_u32(live[0], t197[0])]);
		{
			let t199: R<2>;
			let t200 = bits(&t198);
			if t200.count_ones() <= 2 {
				let mut t201 = [0u32; 32];
				let mut t202 = t200;
				while t202 != 0 {
					let j = t202.trailing_zeros() as usize;
					t202 &= t202 - 1;
					let t203 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t204: u64 = t203 as usize as u64;
					t201[j] = t204 as u32;
					t201[16 + j] = (t204 >> 32) as u32;
				}
				t199 = core::mem::transmute::<[u32; 32], R<2>>(t201);
			} else {
				let t205 = i3263a9b19f7c8ac8(l, lid0, t198, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t199 = splat64(t205 as usize as u64);
			}
			let t206: R<2>;
			let t207 = bits(&t198);
			if t207.count_ones() <= 2 {
				let mut t208 = [0u32; 32];
				let mut t209 = t207;
				while t209 != 0 {
					let j = t209.trailing_zeros() as usize;
					t209 &= t209 - 1;
					let t210 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t211: u64 = t210 as usize as u64;
					t208[j] = t211 as u32;
					t208[16 + j] = (t211 >> 32) as u32;
				}
				t206 = core::mem::transmute::<[u32; 32], R<2>>(t208);
			} else {
				let t212 = i3263a9b19f7c8ac8(l, lid0, t198, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t206 = splat64(t212 as usize as u64);
			}
			let t213 = t206 + splat64(616u64);
			let t214 = lda_u32(t213, t198);
			let t215: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t216: R<1> = R([vaddq_u32(t214[0], t215[0])]);
			let t217: R<1> = R([t216[0]]);
			let t218 = t199 + cat_w(t217, Z1);
			let t219 = Z1;
			sta_u32(t218, t198, t219);
		}
	}
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3dd915c981a8c52(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `clif_tape_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if43811799c28c85f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = ib66761701bb718d7(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = i961df2a4ad0b8e54(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4789732e2c5d00e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = idc958b54fb389b62(l, lid0, live, x0, x1, x2);
	let t1 = i87cf572f39f39ab4(l, lid0, live, x0, t0);
	res = i6f65989250b28feb(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a548d2324559dc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4: R<1> = R([vcltq_u32(x0[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		let t6: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t7 = splat(192u32);
		let t8: R<1> = R([vorrq_u32(t7[0], t6[0])]);
		let t9 = splat(63u32);
		let t10: R<1> = R([vandq_u32(x0[0], t9[0])]);
		let t11: R<1> = R([vorrq_u32(t0[0], t10[0])]);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t13: R<1> = R([vorrq_u32(t8[0], t12[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t13[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15: R<1> = R([vcltq_u32(x0[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(t15[0], live[0])]);
	if any(&t16) {
		let t17: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		let t18 = splat(224u32);
		let t19: R<1> = R([vorrq_u32(t18[0], t17[0])]);
		let t20: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t21 = splat(63u32);
		let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vorrq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vshlq_u32(t23[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t25: R<1> = R([vorrq_u32(t19[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(x0[0], t21[0])]);
		let t27: R<1> = R([vorrq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vshlq_u32(t27[0], vdupq_n_s32((16u32 & 31) as i32))]);
		let t29: R<1> = R([vorrq_u32(t25[0], t28[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t29[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 3u32;
		return res;
	}
	let t30: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
	let t31 = splat(240u32);
	let t32: R<1> = R([vorrq_u32(t31[0], t30[0])]);
	let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t34 = splat(63u32);
	let t35: R<1> = R([vandq_u32(t33[0], t34[0])]);
	let t36: R<1> = R([vorrq_u32(t0[0], t35[0])]);
	let t37: R<1> = R([vshlq_u32(t36[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t38: R<1> = R([vorrq_u32(t32[0], t37[0])]);
	let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
	let t40: R<1> = R([vandq_u32(t39[0], t34[0])]);
	let t41: R<1> = R([vorrq_u32(t0[0], t40[0])]);
	let t42: R<1> = R([vshlq_u32(t41[0], vdupq_n_s32((16u32 & 31) as i32))]);
	let t43: R<1> = R([vorrq_u32(t38[0], t42[0])]);
	let t44: R<1> = R([vandq_u32(x0[0], t34[0])]);
	let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
	let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((24u32 & 31) as i32))]);
	let t47: R<1> = R([vorrq_u32(t43[0], t46[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	res = 4u32;
	return res;
}

/// `k0_free_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a789fdf7d52a3e(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = (x0.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
	loop {
		let mut t0: bool = x3 != 0u32;
		if t0 {
			t0 = x2 < x1;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
		}
		if !t1 { break; }
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
		x3 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = x2;
	return res;
}

/// `row_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4d8394a124448a5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	x5 = ieca28be3e006d6f7(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = i6f65989250b28feb(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = ifa9277999591ae87(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atoms_span`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4f8b1f886891105(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `sk_few_remove`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4ff76c662f2ffb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		if any(&t4) {
			t2 = R([vorrq_u32(t2[0], t4[0])]);
		}
		let t5: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
				live = R([vbicq_u32(live[0], t5[0])]);
			}
			let t7: R<1> = R([vbicq_u32(vandq_u32(t5[0], live[0]), t2[0])]);
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], res[r])));
				live = R([vbicq_u32(live[0], t7[0])]);
			}
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if564251c6af5ebfb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0usize) as *const u32).read_unaligned();
	return res;
}

/// `wave_semi_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if582284807e63d4f(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ic0424854e8181edc(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ic0424854e8181edc(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `fr_stride`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5adf496533b22be(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	res = lda_u32(t0, live);
	return res;
}

/// `merge_encplan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5b3e0acf23f60a4(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i04413c2151f27d1a(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i69f60da5feb217b2(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t17 = if9ee2fac816f33cf(l, lid0, live, t15, t12.as_ptr(), t16);
		let t18 = ic2f05bd840f78299(l, lid0, live, t12.as_ptr(), t14.as_ptr(), x35, t17.as_ptr());
		i8874efe53d5061c8(l, lid0, live, t18.as_ptr(), x35, arg5);
	}
}

/// `wave_head_write_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5c3915f60ca47a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `phase_bloom_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if610ec03765b4c45(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let [mut x4, mut x5, mut x6, mut x9] = [Z1; 4];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 472);
	let t3 = iota(x3);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t6, 208);
	x5 = i2e7ff3d92a83bab7(l, lid0, live, t7, x4);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t8, 472);
	x6 = i1867f52f81e600ed(l, lid0, live, t9);
	let t10 = ix_on(live, t5);
	let t11 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t10, 208);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t12, 472);
	let mut t14x = [0u32; 16];
	let mut t14y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t14y.as_mut_ptr().add(16 * r), t13[r]); }
	for j in 0..16 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
	let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
	x7 = i8af221291e0dc410(l, lid0, live, x2b.wrapping_add(232u64 as usize), x2i, t11, x5, t15);
	x8 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_bloom_mask(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x7)))));
	let t16 = ix_on(live, t5);
	let t17 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t16, 208);
	let t18: R<1> = R([vmulq_u32(x4[0], x6[0])]);
	let t19 = shr64(x7, 32u64 as u32);
	let t20: R<1> = R([t19[0]]);
	let t21 = splat(1u32);
	let t22: R<1> = R([vsubq_u32(x6[0], t21[0])]);
	let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
	let t24: R<1> = R([vaddq_u32(t18[0], t23[0])]);
	x9 = i76862d642ca070be(l, lid0, live, x1, t17, x6, t24);
	let t25: R<1> = R([x8[0]]);
	let t26 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_or(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 16>(x1 as usize, ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x9))), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t25)))));
	let t27 = shr64(x8, 32u64 as u32);
	let t28: R<1> = R([t27[0]]);
	let t29 = Z1;
	let t30: R<1> = R([vcneq_u32(t28[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
	{
		let t32 = shr64(x8, 32u64 as u32);
		let t33: R<1> = R([t32[0]]);
		let t34 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_or(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t31)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 16>(x1.wrapping_add(4u64 as usize) as usize, ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x9))), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t33)))));
	}
}

/// `wv_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if61663bf41c816c9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = ia047b8e9a88e1a90(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = R([vandq_u32(t0[0], t1[0])]);
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x14[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vmulq_u32(t4[0], t7[0])]);
		let t9 = splat(384u32);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12: R<1> = R([vceqq_u32(x16[0], t6[0])]);
		let t13: R<1> = R([vandq_u32(t2[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			let t17: R<1> = R([vsubq_u32(x16[0], t16[0])]);
			let t18 = i2e54bd8c2105d668(l, lid0, t15, x0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x14[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t20) {
				let t21: R<1> = R([vaddq_u32(x14[0], t16[0])]);
				let t22 = splat(x13);
				x14 = R([vandq_u32(t21[0], t22[0])]);
			}
		}
		let t23: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `chains_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6215b77909ddb5d(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib634db12f839ae38(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib634db12f839ae38(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `i128_lt`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if634d5080aaf3d46(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 88);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 88);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17: R<1> = R([vandq_u32(t11[0], t16[0])]);
	res = R([vorrq_u32(t6[0], t17[0])]);
	return res;
}

/// `ch_head`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6753cef51633a2d(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (18446744073709551615u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x0 as u32;
	}
	res = t0;
	return res;
}

/// `wv_kernel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6b32ef2b360713a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(3u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(7u32);
		let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			let t11 = splat(1u32);
			t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
		}
		{
			let t12 = splat(8u32);
			let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t10[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t10[0], t13[0])]);
			{
				let t17 = splat(6u32);
				t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
			}
			{
				t14 = R([vbslq_u32(t16[0], x0[0], t14[0])]);
			}
			t8 = R([vbslq_u32(t10[0], t14[0], t8[0])]);
		}
		t2 = R([vbslq_u32(t4[0], t8[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `intern_hash_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6be895e4a3c224e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: *const u8 = core::ptr::null();
	let [mut x36, mut x37] = [Z1; 2];
	let mut x39 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i437c3cd4704b4792(l, lid0, live, t0.as_ptr(), arg1, arg2);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i2854445ffed4a333(l, lid0, live, t13);
		let t15 = i023b79c6d094f719(l, lid0, live, t12.as_ptr(), t1);
		let t16 = Z1;
		x36 = t16;
		x37 = t16;
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u8((t15.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 56);
		let t20: R<1> = R([vtstq_u32(t19[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 32];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26: *const u8 = ((t15.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t27 = icaf357dcd0558c60(l, lid0, splat(u32::MAX), t26);
					t24[j] = vgetq_lane_u32::<0>(t27[0]);
					t24[16 + j] = vgetq_lane_u32::<0>(t27[1]);
				}
				t22 = core::mem::transmute::<[u32; 32], R<2>>(t24);
			} else {
				t22 = ib1a292016da535ee(l, lid0, t21, t15.as_ptr() as *const u8, 0u32);
			}
			let t28: R<1>;
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t22);
				let mut t31 = [0u32; 16];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33: *const u8 = ((t15.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t34 = ib172f6812a015a7c(l, lid0, splat(u32::MAX), t14.as_ptr(), t33, (t30[16 + j] as u64) << 32 | t30[j] as u64);
					t31[j] = vgetq_lane_u32::<0>(t34[0]);
				}
				t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
			} else {
				t28 = ibeb9543070bd2899(l, lid0, t21, t14.as_ptr(), t15.as_ptr() as *const u8, 0u32, t22);
			}
			x36 = R([vbslq_u32(t21[0], t28[0], x36[0])]);
			let t35 = splat(4294967295u32);
			let t36: R<1> = R([vceqq_u32(x36[0], t35[0])]);
			let t37: R<1> = R([vandq_u32(t21[0], t36[0])]);
			if any(&t37) {
				let t38 = ix_on(t37, t17);
				let t39 = ld_u8((t15.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t38, 56);
				let t40: R<1> = R([vtstq_u32(t39[0], t39[0])]);
				let mut t41 = Z1;
				let t42: R<1> = R([vandq_u32(t37[0], t40[0])]);
				let t43: R<1> = R([vbicq_u32(t37[0], t40[0])]);
				{
					t41 = R([vbslq_u32(t42[0], t35[0], t41[0])]);
				}
				{
					let t44 = splat(4294967294u32);
					t41 = R([vbslq_u32(t43[0], t44[0], t41[0])]);
				}
				x36 = R([vbslq_u32(t37[0], t41[0], x36[0])]);
			}
		}
		let t45 = ix_on(live, t17);
		let t46 = ld_u8((t15.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t45, 56);
		let t47: R<1> = R([vtstq_u32(t46[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(live[0], t47[0])]);
		if any(&t48) {
			let t49: R<2>;
			let t50 = bits(&t48);
			if t50.count_ones() <= 2 {
				let mut t51 = [0u32; 32];
				let mut t52 = t50;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53: *const u8 = ((t15.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t54 = icaf357dcd0558c60(l, lid0, splat(u32::MAX), t53);
					t51[j] = vgetq_lane_u32::<0>(t54[0]);
					t51[16 + j] = vgetq_lane_u32::<0>(t54[1]);
				}
				t49 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				t49 = ib1a292016da535ee(l, lid0, t48, (t15.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			}
			let t55: R<1>;
			let t56 = bits(&t48);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 32]>(t49);
				let mut t58 = [0u32; 16];
				let mut t59 = t56;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60: *const u8 = ((t15.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t61 = ib172f6812a015a7c(l, lid0, splat(u32::MAX), t14.as_ptr(), t60, (t57[16 + j] as u64) << 32 | t57[j] as u64);
					t58[j] = vgetq_lane_u32::<0>(t61[0]);
				}
				t55 = core::mem::transmute::<[u32; 16], R<1>>(t58);
			} else {
				t55 = ibeb9543070bd2899(l, lid0, t48, t14.as_ptr(), (t15.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t49);
			}
			x37 = R([vbslq_u32(t48[0], t55[0], x37[0])]);
			let t62 = splat(4294967295u32);
			let t63: R<1> = R([vceqq_u32(x37[0], t62[0])]);
			let t64: R<1> = R([vandq_u32(t48[0], t63[0])]);
			{
				x37 = R([vbslq_u32(t64[0], t62[0], x37[0])]);
			}
		}
		x38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t65 = splat64(t12.as_ptr() as usize as u64);
		x39 = ie94bf0d23aeb4259(l, lid0, live, t65, t1);
		let t66: R<2> = R([live[0], live[0]]);
		let t67 = x39 & t66;
		let t68 = splat64(x38 as usize as u64) + t67;
		sta_u32(t68, live, x36);
		let t69 = x39 + splat64(4u64);
		let t70: R<2> = R([live[0], live[0]]);
		let t71 = t69 & t70;
		let t72 = splat64(x38 as usize as u64) + t71;
		sta_u32(t72, live, x37);
	}
}

/// `cache_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6c95a7c3fe7bfbf(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: *const u8) -> u32 {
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

/// `wave_head_clear_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6dc5fe2ded799c7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != (0u32)) {
			let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t12 = ib59470767bced6f5(l, lid0, live, t13);
		} else {
			t12 = 0u32;
		}
		let t14 = splat(t12);
		let t15: R<1> = R([vcltq_u32(t1[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		{
			let t17: R<2>;
			let t18 = bits(&t16);
			if t18.count_ones() <= 2 {
				let mut t19 = [0u32; 32];
				let mut t20 = t18;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t22: u64 = t21 as usize as u64;
					t19[j] = t22 as u32;
					t19[16 + j] = (t22 >> 32) as u32;
				}
				t17 = core::mem::transmute::<[u32; 32], R<2>>(t19);
			} else {
				let t23 = i3263a9b19f7c8ac8(l, lid0, t16, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t17 = splat64(t23 as usize as u64);
			}
			let t24: R<2>;
			let t25 = bits(&t16);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 32];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[16 + j] = (t29 >> 32) as u32;
				}
				t24 = core::mem::transmute::<[u32; 32], R<2>>(t26);
			} else {
				let t30 = i3263a9b19f7c8ac8(l, lid0, t16, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31 = t24 + splat64(616u64);
			let t32 = lda_u32(t31, t16);
			let t33: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t34: R<1> = R([vaddq_u32(t32[0], t33[0])]);
			let t35: R<1> = R([t34[0]]);
			let t36 = t17 + cat_w(t35, Z1);
			let t37 = Z1;
			sta_u32(t36, t16, t37);
		}
		let t38: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != (0u32)) {
			let t39 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t38 = ib59470767bced6f5(l, lid0, live, t39);
		} else {
			t38 = 0u32;
		}
		let t40 = splat(t38);
		let t41: R<1> = R([vcltq_u32(t1[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		{
			let t43: R<2>;
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = [0u32; 32];
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t48: u64 = t47 as usize as u64;
					t45[j] = t48 as u32;
					t45[16 + j] = (t48 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t49 = i3263a9b19f7c8ac8(l, lid0, t42, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t43 = splat64(t49 as usize as u64);
			}
			let t50: R<2>;
			let t51 = bits(&t42);
			if t51.count_ones() <= 2 {
				let mut t52 = [0u32; 32];
				let mut t53 = t51;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t55: u64 = t54 as usize as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t50 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				let t56 = i3263a9b19f7c8ac8(l, lid0, t42, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t50 = splat64(t56 as usize as u64);
			}
			let t57 = t50 + splat64(616u64);
			let t58 = lda_u32(t57, t42);
			let t59: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t60: R<1> = R([vaddq_u32(t58[0], t59[0])]);
			let t61: R<1> = R([t60[0]]);
			let t62 = t43 + cat_w(t61, Z1);
			let t63 = Z1;
			sta_u32(t62, t42, t63);
		}
		let t64: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != (0u32)) {
			let t65 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t64 = ib59470767bced6f5(l, lid0, live, t65);
		} else {
			t64 = 0u32;
		}
		let t66 = splat(t64);
		let t67: R<1> = R([vcltq_u32(t1[0], t66[0])]);
		let t68: R<1> = R([vandq_u32(live[0], t67[0])]);
		{
			let t69: R<2>;
			let t70 = bits(&t68);
			if t70.count_ones() <= 2 {
				let mut t71 = [0u32; 32];
				let mut t72 = t70;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t74: u64 = t73 as usize as u64;
					t71[j] = t74 as u32;
					t71[16 + j] = (t74 >> 32) as u32;
				}
				t69 = core::mem::transmute::<[u32; 32], R<2>>(t71);
			} else {
				let t75 = i3263a9b19f7c8ac8(l, lid0, t68, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t69 = splat64(t75 as usize as u64);
			}
			let t76: R<2>;
			let t77 = bits(&t68);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 32];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t81: u64 = t80 as usize as u64;
					t78[j] = t81 as u32;
					t78[16 + j] = (t81 >> 32) as u32;
				}
				t76 = core::mem::transmute::<[u32; 32], R<2>>(t78);
			} else {
				let t82 = i3263a9b19f7c8ac8(l, lid0, t68, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t76 = splat64(t82 as usize as u64);
			}
			let t83 = t76 + splat64(616u64);
			let t84 = lda_u32(t83, t68);
			let t85: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t86: R<1> = R([vaddq_u32(t84[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t69 + cat_w(t87, Z1);
			let t89 = Z1;
			sta_u32(t88, t68, t89);
		}
		let t90: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != (0u32)) {
			let t91 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t90 = ib59470767bced6f5(l, lid0, live, t91);
		} else {
			t90 = 0u32;
		}
		let t92 = splat(t90);
		let t93: R<1> = R([vcltq_u32(t1[0], t92[0])]);
		let t94: R<1> = R([vandq_u32(live[0], t93[0])]);
		{
			let t95: R<2>;
			let t96 = bits(&t94);
			if t96.count_ones() <= 2 {
				let mut t97 = [0u32; 32];
				let mut t98 = t96;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t100: u64 = t99 as usize as u64;
					t97[j] = t100 as u32;
					t97[16 + j] = (t100 >> 32) as u32;
				}
				t95 = core::mem::transmute::<[u32; 32], R<2>>(t97);
			} else {
				let t101 = i3263a9b19f7c8ac8(l, lid0, t94, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t95 = splat64(t101 as usize as u64);
			}
			let t102: R<2>;
			let t103 = bits(&t94);
			if t103.count_ones() <= 2 {
				let mut t104 = [0u32; 32];
				let mut t105 = t103;
				while t105 != 0 {
					let j = t105.trailing_zeros() as usize;
					t105 &= t105 - 1;
					let t106 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t107: u64 = t106 as usize as u64;
					t104[j] = t107 as u32;
					t104[16 + j] = (t107 >> 32) as u32;
				}
				t102 = core::mem::transmute::<[u32; 32], R<2>>(t104);
			} else {
				let t108 = i3263a9b19f7c8ac8(l, lid0, t94, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t102 = splat64(t108 as usize as u64);
			}
			let t109 = t102 + splat64(616u64);
			let t110 = lda_u32(t109, t94);
			let t111: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t112: R<1> = R([vaddq_u32(t110[0], t111[0])]);
			let t113: R<1> = R([t112[0]]);
			let t114 = t95 + cat_w(t113, Z1);
			let t115 = Z1;
			sta_u32(t114, t94, t115);
		}
		let t116: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != (0u32)) {
			let t117 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t116 = ib59470767bced6f5(l, lid0, live, t117);
		} else {
			t116 = 0u32;
		}
		let t118 = splat(t116);
		let t119: R<1> = R([vcltq_u32(t1[0], t118[0])]);
		let t120: R<1> = R([vandq_u32(live[0], t119[0])]);
		{
			let t121: R<2>;
			let t122 = bits(&t120);
			if t122.count_ones() <= 2 {
				let mut t123 = [0u32; 32];
				let mut t124 = t122;
				while t124 != 0 {
					let j = t124.trailing_zeros() as usize;
					t124 &= t124 - 1;
					let t125 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t126: u64 = t125 as usize as u64;
					t123[j] = t126 as u32;
					t123[16 + j] = (t126 >> 32) as u32;
				}
				t121 = core::mem::transmute::<[u32; 32], R<2>>(t123);
			} else {
				let t127 = i3263a9b19f7c8ac8(l, lid0, t120, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t121 = splat64(t127 as usize as u64);
			}
			let t128: R<2>;
			let t129 = bits(&t120);
			if t129.count_ones() <= 2 {
				let mut t130 = [0u32; 32];
				let mut t131 = t129;
				while t131 != 0 {
					let j = t131.trailing_zeros() as usize;
					t131 &= t131 - 1;
					let t132 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t133: u64 = t132 as usize as u64;
					t130[j] = t133 as u32;
					t130[16 + j] = (t133 >> 32) as u32;
				}
				t128 = core::mem::transmute::<[u32; 32], R<2>>(t130);
			} else {
				let t134 = i3263a9b19f7c8ac8(l, lid0, t120, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t128 = splat64(t134 as usize as u64);
			}
			let t135 = t128 + splat64(616u64);
			let t136 = lda_u32(t135, t120);
			let t137: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t138: R<1> = R([vaddq_u32(t136[0], t137[0])]);
			let t139: R<1> = R([t138[0]]);
			let t140 = t121 + cat_w(t139, Z1);
			let t141 = Z1;
			sta_u32(t140, t120, t141);
		}
		let t142: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != (0u32)) {
			let t143 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t142 = ib59470767bced6f5(l, lid0, live, t143);
		} else {
			t142 = 0u32;
		}
		let t144 = splat(t142);
		let t145: R<1> = R([vcltq_u32(t1[0], t144[0])]);
		let t146: R<1> = R([vandq_u32(live[0], t145[0])]);
		{
			let t147: R<2>;
			let t148 = bits(&t146);
			if t148.count_ones() <= 2 {
				let mut t149 = [0u32; 32];
				let mut t150 = t148;
				while t150 != 0 {
					let j = t150.trailing_zeros() as usize;
					t150 &= t150 - 1;
					let t151 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t152: u64 = t151 as usize as u64;
					t149[j] = t152 as u32;
					t149[16 + j] = (t152 >> 32) as u32;
				}
				t147 = core::mem::transmute::<[u32; 32], R<2>>(t149);
			} else {
				let t153 = i3263a9b19f7c8ac8(l, lid0, t146, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t147 = splat64(t153 as usize as u64);
			}
			let t154: R<2>;
			let t155 = bits(&t146);
			if t155.count_ones() <= 2 {
				let mut t156 = [0u32; 32];
				let mut t157 = t155;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t159: u64 = t158 as usize as u64;
					t156[j] = t159 as u32;
					t156[16 + j] = (t159 >> 32) as u32;
				}
				t154 = core::mem::transmute::<[u32; 32], R<2>>(t156);
			} else {
				let t160 = i3263a9b19f7c8ac8(l, lid0, t146, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t154 = splat64(t160 as usize as u64);
			}
			let t161 = t154 + splat64(616u64);
			let t162 = lda_u32(t161, t146);
			let t163: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t164: R<1> = R([vaddq_u32(t162[0], t163[0])]);
			let t165: R<1> = R([t164[0]]);
			let t166 = t147 + cat_w(t165, Z1);
			let t167 = Z1;
			sta_u32(t166, t146, t167);
		}
		let t168: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != (0u32)) {
			let t169 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t168 = ib59470767bced6f5(l, lid0, live, t169);
		} else {
			t168 = 0u32;
		}
		let t170 = splat(t168);
		let t171: R<1> = R([vcltq_u32(t1[0], t170[0])]);
		let t172: R<1> = R([vandq_u32(live[0], t171[0])]);
		{
			let t173: R<2>;
			let t174 = bits(&t172);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 32];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t178: u64 = t177 as usize as u64;
					t175[j] = t178 as u32;
					t175[16 + j] = (t178 >> 32) as u32;
				}
				t173 = core::mem::transmute::<[u32; 32], R<2>>(t175);
			} else {
				let t179 = i3263a9b19f7c8ac8(l, lid0, t172, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t173 = splat64(t179 as usize as u64);
			}
			let t180: R<2>;
			let t181 = bits(&t172);
			if t181.count_ones() <= 2 {
				let mut t182 = [0u32; 32];
				let mut t183 = t181;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t185: u64 = t184 as usize as u64;
					t182[j] = t185 as u32;
					t182[16 + j] = (t185 >> 32) as u32;
				}
				t180 = core::mem::transmute::<[u32; 32], R<2>>(t182);
			} else {
				let t186 = i3263a9b19f7c8ac8(l, lid0, t172, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t180 = splat64(t186 as usize as u64);
			}
			let t187 = t180 + splat64(616u64);
			let t188 = lda_u32(t187, t172);
			let t189: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t190: R<1> = R([vaddq_u32(t188[0], t189[0])]);
			let t191: R<1> = R([t190[0]]);
			let t192 = t173 + cat_w(t191, Z1);
			let t193 = Z1;
			sta_u32(t192, t172, t193);
		}
		let t194: u32;
		if ((((((arg2.wrapping_add(20usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != (0u32)) {
			let t195 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t194 = ib59470767bced6f5(l, lid0, live, t195);
		} else {
			t194 = 0u32;
		}
		let t196 = splat(t194);
		let t197: R<1> = R([vcltq_u32(t1[0], t196[0])]);
		let t198: R<1> = R([vandq_u32(live[0], t197[0])]);
		{
			let t199: R<2>;
			let t200 = bits(&t198);
			if t200.count_ones() <= 2 {
				let mut t201 = [0u32; 32];
				let mut t202 = t200;
				while t202 != 0 {
					let j = t202.trailing_zeros() as usize;
					t202 &= t202 - 1;
					let t203 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t204: u64 = t203 as usize as u64;
					t201[j] = t204 as u32;
					t201[16 + j] = (t204 >> 32) as u32;
				}
				t199 = core::mem::transmute::<[u32; 32], R<2>>(t201);
			} else {
				let t205 = i3263a9b19f7c8ac8(l, lid0, t198, t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t199 = splat64(t205 as usize as u64);
			}
			let t206: R<2>;
			let t207 = bits(&t198);
			if t207.count_ones() <= 2 {
				let mut t208 = [0u32; 32];
				let mut t209 = t207;
				while t209 != 0 {
					let j = t209.trailing_zeros() as usize;
					t209 &= t209 - 1;
					let t210 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t211: u64 = t210 as usize as u64;
					t208[j] = t211 as u32;
					t208[16 + j] = (t211 >> 32) as u32;
				}
				t206 = core::mem::transmute::<[u32; 32], R<2>>(t208);
			} else {
				let t212 = i3263a9b19f7c8ac8(l, lid0, t198, t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t206 = splat64(t212 as usize as u64);
			}
			let t213 = t206 + splat64(616u64);
			let t214 = lda_u32(t213, t198);
			let t215: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t216: R<1> = R([vaddq_u32(t214[0], t215[0])]);
			let t217: R<1> = R([t216[0]]);
			let t218 = t199 + cat_w(t217, Z1);
			let t219 = Z1;
			sta_u32(t218, t198, t219);
		}
	}
}

/// `st_side`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7097213ed0d2a53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `probe_may`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if73fac7bca69d079(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: bool = false;
	let mut x10: u32 = 0;
	let mut x11: i64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = i3263a9b19f7c8ac8(l, lid0, live, x0, x1);
	x3 = x2.wrapping_add(432usize);
	x4 = 0u32;
	x5 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		't1: {
			x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
			x7 = (x3.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x2.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as usize) as *const u64).read_unaligned();
			let mut t2: bool = ((x3.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned() & 16u32) != 0u32;
			if t2 {
				t2 = x7 == (x0.wrapping_add(300usize) as *const u32).read_unaligned();
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x8 != 0u64;
			}
			x9 = t3;
			x10 = 0u32;
			loop {
				let mut t4: bool = x10 < x7;
				if t4 {
					t4 = x9;
				}
				if !t4 { break; }
				let t5 = i6cf357adfb835b57(l, lid0, live, x0, x10);
				x9 = ((x3.wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32) == t5;
				let t6 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			if !(x9) {
				break 't1;
			}
			x11 = ieb272e1d7911abcf(l, lid0, live, x0, 0u32);
			if (((x0.wrapping_add(300usize) as *const u32).read_unaligned()) > (1u32)) {
				x12 = 2611923443488327891u64;
				x13 = 0u32;
				loop {
					if !(x13 < (x0.wrapping_add(300usize) as *const u32).read_unaligned()) { break; }
					let t7 = ieb272e1d7911abcf(l, lid0, live, x0, x13);
					x12 = ::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(x12), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(t7 as u64)).0;
					let t8 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t9 = ::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(x12), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(24301u64)).0;
				x11 = t9 as i64;
			}
			let t10 = ::rerail_reads::lanes::clif_bloom_hash(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(x11 as u64)).0;
			let t11 = ::rerail_reads::lanes::clif_bloom_may(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x8 as u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(t10)).0;
			if ((t11) == (0u32)) {
				res = 0i32 != 0;
				return res;
			}
		}
		let t12 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}


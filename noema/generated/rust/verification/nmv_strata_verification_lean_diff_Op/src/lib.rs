#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_char_cyc_4::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_verification_lean_diff_cyc_1::*;

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0(mut a0: Tstrata_verification_lean_diff_Op) -> Arc<String> {
let mut r_3: Arc<String>;
let mut x_4: Arc<String>;
let mut x_5: Arc<String>;
let mut t_6: u8;
let mut r_21: Arc<String>;
let mut x_22: Arc<String>;
let mut r_447: Arc<String>;
{ let __nm_s = a0.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_3 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_0: u64;
v_0 = __f0.clone();
r_3 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o15(v_0);
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
x_5 = k_strata_verification_lean_diff_Caller_tok_21d737e6(a0.f_1.clone());
t_6 = (((a0.f_2.clone()) == (1u64)) as u8);
if (t_6) != 0 {
r_21 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o16(a0.clone(), x_5.clone(), x_4);
} else {
r_21 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o17(a0.clone(), x_5.clone(), x_4);
}
x_22 = r_21;
{ let __nm_s = a0.f_3.clone();
match &*__nm_s.v {
__nm_Tstrata_verification_lean_diff_OpKind::C0(__f0) => {
let mut v_23: Arc<Vec<Tstd_Tuple2_c305c835>>;
v_23 = __f0.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o18(x_22, v_23);
}
__nm_Tstrata_verification_lean_diff_OpKind::C1(__f0, __f1, __f2) => {
let mut v_26: u64;
let mut v_27: Tstd_Option_dc91a3d8;
let mut v_28: Arc<Vec<Tstd_Tuple2_c305c835>>;
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o19(x_22, v_26, v_27, v_28);
}
__nm_Tstrata_verification_lean_diff_OpKind::C2(__f0, __f1, __f2) => {
let mut v_36: u64;
let mut v_37: Tstd_Option_dc91a3d8;
let mut v_38: Arc<Vec<Tstd_Tuple2_c305c835>>;
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o20(x_22, v_36, v_37, v_38);
}
__nm_Tstrata_verification_lean_diff_OpKind::C3(__f0, __f1) => {
let mut v_45: u64;
let mut v_46: Tstd_Option_dc91a3d8;
v_45 = __f0.clone();
v_46 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o21(x_22, v_45, v_46);
}
__nm_Tstrata_verification_lean_diff_OpKind::C4(__f0, __f1) => {
let mut v_51: u64;
let mut v_52: u8;
v_51 = __f0.clone();
v_52 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o22(x_22, v_51, v_52);
}
__nm_Tstrata_verification_lean_diff_OpKind::C5(__f0, __f1) => {
let mut v_59: u64;
let mut v_60: u8;
v_59 = __f0.clone();
v_60 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o23(x_22, v_59, v_60);
}
__nm_Tstrata_verification_lean_diff_OpKind::C6(__f0) => {
let mut v_67: Arc<Vec<u64>>;
v_67 = __f0.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o0(x_22, v_67);
}
__nm_Tstrata_verification_lean_diff_OpKind::C7(__f0, __f1) => {
let mut v_77: u64;
let mut v_78: Arc<String>;
v_77 = __f0.clone();
v_78 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o24(x_22, v_77, v_78);
}
__nm_Tstrata_verification_lean_diff_OpKind::C8(__f0, __f1) => {
let mut v_84: u64;
let mut v_85: u64;
v_84 = __f0.clone();
v_85 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o25(x_22, v_84, v_85);
}
__nm_Tstrata_verification_lean_diff_OpKind::C9(__f0, __f1) => {
let mut v_93: u64;
let mut v_94: u64;
v_93 = __f0.clone();
v_94 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o26(x_22, v_93, v_94);
}
__nm_Tstrata_verification_lean_diff_OpKind::C10(__f0, __f1) => {
let mut v_102: u64;
let mut v_103: Arc<String>;
v_102 = __f0.clone();
v_103 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o27(x_22, v_102, v_103);
}
__nm_Tstrata_verification_lean_diff_OpKind::C11(__f0, __f1) => {
let mut v_109: u64;
let mut v_110: u64;
v_109 = __f0.clone();
v_110 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o28(x_22, v_109, v_110);
}
__nm_Tstrata_verification_lean_diff_OpKind::C12(__f0, __f1) => {
let mut v_118: u64;
let mut v_119: u64;
v_118 = __f0.clone();
v_119 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o29(x_22, v_118, v_119);
}
__nm_Tstrata_verification_lean_diff_OpKind::C13(__f0, __f1) => {
let mut v_127: u64;
let mut v_128: u64;
v_127 = __f0.clone();
v_128 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o30(x_22, v_127, v_128);
}
__nm_Tstrata_verification_lean_diff_OpKind::C14(__f0, __f1) => {
let mut v_136: u64;
let mut v_137: u64;
v_136 = __f0.clone();
v_137 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o31(x_22, v_136, v_137);
}
__nm_Tstrata_verification_lean_diff_OpKind::C15(__f0, __f1, __f2, __f3) => {
let mut v_145: u64;
let mut v_146: Arc<String>;
let mut v_147: Arc<Vec<u64>>;
let mut v_148: u64;
v_145 = __f0.clone();
v_146 = __f1.clone();
v_147 = __f2.clone();
v_148 = __f3.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o1(x_22, v_145, v_146, v_147, v_148);
}
__nm_Tstrata_verification_lean_diff_OpKind::C16(__f0) => {
let mut v_180: u64;
v_180 = __f0.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o32(x_22, v_180);
}
__nm_Tstrata_verification_lean_diff_OpKind::C17(__f0, __f1, __f2) => {
let mut v_184: u64;
let mut v_185: u64;
let mut v_186: Tstd_Option_ac72a09a;
v_184 = __f0.clone();
v_185 = __f1.clone();
v_186 = __f2.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o2(x_22, v_184, v_185, v_186);
}
__nm_Tstrata_verification_lean_diff_OpKind::C18(__f0, __f1, __f2) => {
let mut v_197: Tstd_Option_dc91a3d8;
let mut v_198: u8;
let mut v_199: Arc<Vec<Arc<String>>>;
v_197 = __f0.clone();
v_198 = __f1.clone();
v_199 = __f2.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o3(x_22, v_197, v_198, v_199);
}
__nm_Tstrata_verification_lean_diff_OpKind::C19(__f0) => {
let mut v_222: Arc<Vec<Arc<String>>>;
v_222 = __f0.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o4(a0, x_5, v_222);
}
__nm_Tstrata_verification_lean_diff_OpKind::C20(__f0, __f1) => {
let mut v_238: Arc<String>;
let mut v_239: Arc<Vec<Arc<String>>>;
v_238 = __f0.clone();
v_239 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o5(a0, x_5, v_238, v_239);
}
__nm_Tstrata_verification_lean_diff_OpKind::C21(__f0, __f1, __f2) => {
let mut v_253: Arc<String>;
let mut v_254: Arc<Vec<Arc<String>>>;
let mut v_255: Arc<Vec<Arc<String>>>;
v_253 = __f0.clone();
v_254 = __f1.clone();
v_255 = __f2.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o6(a0, x_5, v_253, v_254, v_255);
}
__nm_Tstrata_verification_lean_diff_OpKind::C22(__f0, __f1, __f2) => {
let mut v_276: Arc<String>;
let mut v_277: Arc<String>;
let mut v_278: Arc<Vec<Arc<String>>>;
v_276 = __f0.clone();
v_277 = __f1.clone();
v_278 = __f2.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o7(a0, x_5, v_276, v_277, v_278);
}
__nm_Tstrata_verification_lean_diff_OpKind::C23(__f0, __f1, __f2, __f3, __f4) => {
let mut v_294: Arc<String>;
let mut v_295: Arc<String>;
let mut v_296: Tstd_Option_dc91a3d8;
let mut v_297: u64;
let mut v_298: Tstd_Option_ac72a09a;
v_294 = __f0.clone();
v_295 = __f1.clone();
v_296 = __f2.clone();
v_297 = __f3.clone();
v_298 = __f4.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o8(x_22, v_294, v_295, v_296, v_297, v_298);
}
__nm_Tstrata_verification_lean_diff_OpKind::C24(__f0) => {
let mut v_315: Arc<String>;
v_315 = __f0.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o33(a0, x_5, v_315);
}
__nm_Tstrata_verification_lean_diff_OpKind::C25(__f0, __f1) => {
let mut v_322: i64;
let mut v_323: Arc<Vec<Arc<String>>>;
v_322 = __f0.clone();
v_323 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o9(x_22, v_322, v_323);
}
__nm_Tstrata_verification_lean_diff_OpKind::C26(__f0, __f1, __f2) => {
let mut v_342: i64;
let mut v_343: u64;
let mut v_344: i64;
v_342 = __f0.clone();
v_343 = __f1.clone();
v_344 = __f2.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o10(x_22, v_342, v_343, v_344);
}
__nm_Tstrata_verification_lean_diff_OpKind::C27(__f0, __f1, __f2) => {
let mut v_356: i64;
let mut v_357: Arc<String>;
let mut v_358: Arc<Vec<Arc<String>>>;
v_356 = __f0.clone();
v_357 = __f1.clone();
v_358 = __f2.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o11(x_22, v_356, v_357, v_358);
}
__nm_Tstrata_verification_lean_diff_OpKind::C28(__f0, __f1, __f2, __f3) => {
let mut v_379: u64;
let mut v_380: Arc<String>;
let mut v_381: Arc<String>;
let mut v_382: u8;
v_379 = __f0.clone();
v_380 = __f1.clone();
v_381 = __f2.clone();
v_382 = __f3.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o12(a0, x_5, v_379, v_380, v_381, v_382);
}
__nm_Tstrata_verification_lean_diff_OpKind::C29(__f0, __f1, __f2, __f3) => {
let mut v_398: i64;
let mut v_399: Arc<String>;
let mut v_400: Tstd_Option_ac72a09a;
let mut v_401: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_398 = __f0.clone();
v_399 = __f1.clone();
v_400 = __f2.clone();
v_401 = __f3.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o13(x_22, v_398, v_399, v_400, v_401);
}
__nm_Tstrata_verification_lean_diff_OpKind::C30(__f0) => {
let mut v_419: Arc<String>;
let mut t_420: Arc<String>;
v_419 = __f0.clone();
t_420 = __nm_cat(x_22, &*{" segment "});
r_447 = __nm_cat(t_420, &*{v_419});
}
__nm_Tstrata_verification_lean_diff_OpKind::C31(__f0) => {
let mut v_421: Arc<String>;
v_421 = __f0.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o34(a0, v_421);
}
__nm_Tstrata_verification_lean_diff_OpKind::C32(__f0, __f1) => {
let mut v_426: u64;
let mut v_427: Arc<Vec<Arc<String>>>;
v_426 = __f0.clone();
v_427 = __f1.clone();
r_447 = k_strata_verification_lean_diff_Op_render_34bbe9e0_o14(a0, x_5, v_426, v_427);
}
_ => {
__nm_trap();
}
}
}
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o0(mut x_22: Arc<String>, mut v_67: Arc<Vec<u64>>) -> Arc<String> {
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_71: u64;
let mut t_72: u64;
let mut r_447: Arc<String>;
t_68 = __nm_cat(x_22, &*{" composite"});
t_69 = __nm_t3776096e9733584b();
t_71 = 0u64;
t_72 = (v_67.len() as u64);
'l_L_73: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_70: u64;
let mut t_74: Arc<String>;
let mut t_75: Big;
let mut t_76: Arc<String>;
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = v_67[__nm_ix(t_71)].clone();
t_74 = __nm_cat(t_69, &*{" "});
t_75 = __nm_bofu(((t_70) as u128));
t_76 = __nm_bdec(t_75);
t_69 = __nm_cat(t_74, &*{t_76});
t_71 = (t_71).wrapping_add(1u64);
}
r_447 = __nm_cat(t_68, &*{t_69});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o1(mut x_22: Arc<String>, mut v_145: u64, mut v_146: Arc<String>, mut v_147: Arc<Vec<u64>>, mut v_148: u64) -> Arc<String> {
let mut t_149: Arc<String>;
let mut t_150: Big;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: u8;
let mut r_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Big;
let mut t_179: Arc<String>;
let mut r_447: Arc<String>;
t_149 = __nm_cat(x_22, &*{" invite "});
t_150 = __nm_bofu(((v_145) as u128));
t_151 = __nm_bdec(t_150);
t_152 = __nm_cat(t_149, &*{t_151});
t_153 = __nm_cat(t_152, &*{" "});
t_154 = __nm_cat(t_153, &*{v_146});
t_155 = __nm_cat(t_154, &*{" "});
t_156 = __nm_bofu((((v_147.len() as u64)) as u128));
t_157 = Big::S(0i64);
t_158 = __nm_beq(t_156, t_157);
if (t_158) != 0 {
r_175 = __nm_t3b8cd80840d11ba8();
} else {
let mut t_159: Tstd_Option_ac72a09a;
let mut t_160: Tstd_Option_ac72a09a;
let mut t_162: u64;
let mut t_163: u64;
let mut r_174: Arc<String>;
t_159 = __nm_ce976b50b3a22bcf2();
t_160 = t_159;
t_162 = 0u64;
t_163 = (v_147.len() as u64);
'l_L_164: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_161: u64;
let mut r_172: Tstd_Option_ac72a09a;
if ((((t_162) >= (t_163)) as u8)) != 0 {
break 'l_L_164;
} else {
}
t_161 = v_147[__nm_ix(t_162)].clone();
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_165: Big;
let mut t_166: Arc<String>;
t_165 = __nm_bofu(((t_161) as u128));
t_166 = __nm_bdec(t_165);
r_172 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_166)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Big;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
v_167 = __f0;
t_168 = __nm_cat(v_167, &*{","});
t_169 = __nm_bofu(((t_161) as u128));
t_170 = __nm_bdec(t_169);
t_171 = __nm_cat(t_168, &*{t_170});
r_172 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_171)) };
}
_ => {
__nm_trap();
}
}
}
t_160 = r_172;
t_162 = (t_162).wrapping_add(1u64);
}
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_174 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_173: Arc<String>;
v_173 = __f0;
r_174 = v_173;
}
_ => {
__nm_trap();
}
}
}
r_175 = r_174;
}
t_176 = __nm_cat(t_155, &*{r_175});
t_177 = __nm_cat(t_176, &*{" @"});
t_178 = __nm_bofu(((v_148) as u128));
t_179 = __nm_bdec(t_178);
r_447 = __nm_cat(t_177, &*{t_179});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o10(mut x_22: Arc<String>, mut v_342: i64, mut v_343: u64, mut v_344: i64) -> Arc<String> {
let mut t_345: Arc<String>;
let mut t_346: Big;
let mut t_347: Arc<String>;
let mut t_348: Arc<String>;
let mut t_349: Arc<String>;
let mut t_350: Big;
let mut t_351: Arc<String>;
let mut t_352: Arc<String>;
let mut t_353: Arc<String>;
let mut t_354: Big;
let mut t_355: Arc<String>;
let mut r_447: Arc<String>;
t_345 = __nm_cat(x_22, &*{" ledger expire @"});
t_346 = __nm_bofs(((v_342) as i128));
t_347 = __nm_bdec(t_346);
t_348 = __nm_cat(t_345, &*{t_347});
t_349 = __nm_cat(t_348, &*{" "});
t_350 = __nm_bofu(((v_343) as u128));
t_351 = __nm_bdec(t_350);
t_352 = __nm_cat(t_349, &*{t_351});
t_353 = __nm_cat(t_352, &*{" "});
t_354 = __nm_bofs(((v_344) as i128));
t_355 = __nm_bdec(t_354);
r_447 = __nm_cat(t_353, &*{t_355});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o11(mut x_22: Arc<String>, mut v_356: i64, mut v_357: Arc<String>, mut v_358: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_359: Arc<String>;
let mut t_360: Big;
let mut t_361: Arc<String>;
let mut t_362: Arc<String>;
let mut t_363: Arc<String>;
let mut t_364: Arc<String>;
let mut t_365: Tstd_Option_ac72a09a;
let mut t_366: Tstd_Option_ac72a09a;
let mut t_368: u64;
let mut t_369: u64;
let mut r_378: Arc<String>;
let mut r_447: Arc<String>;
t_359 = __nm_cat(x_22, &*{" ledger tx @"});
t_360 = __nm_bofs(((v_356) as i128));
t_361 = __nm_bdec(t_360);
t_362 = __nm_cat(t_359, &*{t_361});
t_363 = __nm_cat(t_362, &*{" "});
t_364 = __nm_cat(t_363, &*{v_357});
t_365 = __nm_ce976b50b3a22bcf2();
t_366 = t_365;
t_368 = 0u64;
t_369 = (v_358.len() as u64);
'l_L_370: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_367: Arc<String>;
let mut r_376: Tstd_Option_ac72a09a;
if ((((t_368) >= (t_369)) as u8)) != 0 {
break 'l_L_370;
} else {
}
t_367 = v_358[__nm_ix(t_368)].clone();
{ let __nm_s = t_366;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_371: Arc<String>;
t_371 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{t_367});
r_376 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_371)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_372: Arc<String>;
let mut t_373: Arc<String>;
let mut t_374: Arc<String>;
let mut t_375: Arc<String>;
v_372 = __f0;
t_373 = __nm_cat(v_372, &*{" ;"});
t_374 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{t_367});
t_375 = __nm_cat(t_373, &*{t_374});
r_376 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_375)) };
}
_ => {
__nm_trap();
}
}
}
t_366 = r_376;
t_368 = (t_368).wrapping_add(1u64);
}
{ let __nm_s = t_366;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_378 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_377: Arc<String>;
v_377 = __f0;
r_378 = v_377;
}
_ => {
__nm_trap();
}
}
}
r_447 = __nm_cat(t_364, &*{r_378});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o12(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut v_379: u64, mut v_380: Arc<String>, mut v_381: Arc<String>, mut v_382: u8) -> Arc<String> {
let mut t_383: Big;
let mut t_384: Arc<String>;
let mut t_385: Arc<String>;
let mut t_386: Arc<String>;
let mut t_387: Arc<String>;
let mut t_388: Arc<String>;
let mut t_389: Big;
let mut t_390: Arc<String>;
let mut t_391: Arc<String>;
let mut t_392: Arc<String>;
let mut t_393: Arc<String>;
let mut t_394: u8;
let mut r_395: Arc<String>;
let mut t_396: Arc<String>;
let mut r_397: Arc<String>;
let mut r_447: Arc<String>;
t_383 = __nm_bofu(((a0.f_0) as u128));
t_384 = __nm_bdec(t_383);
t_385 = __nm_cat(__nm_tfe2dfa6e9a85c13f(), &*{t_384});
t_386 = __nm_cat(t_385, &*{" "});
t_387 = __nm_cat(t_386, &*{x_5});
t_388 = __nm_cat(t_387, &*{" ledger "});
t_389 = __nm_bofu(((v_379) as u128));
t_390 = __nm_bdec(t_389);
t_391 = __nm_cat(t_388, &*{t_390});
t_392 = __nm_cat(t_391, &*{" "});
t_393 = __nm_cat(t_392, &*{v_380});
t_394 = __nm_seq(&*{v_381.clone()}, &*{""});
if (t_394) != 0 {
r_395 = __nm_t3776096e9733584b();
} else {
r_395 = __nm_cat(__nm_te5a628452ef2db00(), &*{v_381});
}
t_396 = __nm_cat(t_393, &*{r_395});
if (v_382) != 0 {
r_397 = __nm_t8f6e91201b96e303();
} else {
r_397 = __nm_t3776096e9733584b();
}
r_447 = __nm_cat(t_396, &*{r_397});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o13(mut x_22: Arc<String>, mut v_398: i64, mut v_399: Arc<String>, mut v_400: Tstd_Option_ac72a09a, mut v_401: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<String> {
let mut t_402: Arc<String>;
let mut t_403: Big;
let mut t_404: Arc<String>;
let mut t_405: Arc<String>;
let mut t_406: Arc<String>;
let mut t_407: Arc<String>;
let mut r_409: Arc<String>;
let mut t_410: Arc<String>;
let mut t_411: Arc<String>;
let mut t_413: u64;
let mut t_414: u64;
let mut r_447: Arc<String>;
t_402 = __nm_cat(x_22, &*{" invoke @"});
t_403 = __nm_bofs(((v_398) as i128));
t_404 = __nm_bdec(t_403);
t_405 = __nm_cat(t_402, &*{t_404});
t_406 = __nm_cat(t_405, &*{" "});
t_407 = __nm_cat(t_406, &*{v_399});
{ let __nm_s = v_400;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_409 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_408: Arc<String>;
v_408 = __f0;
r_409 = __nm_cat(__nm_tbe06fe7038f630e0(), &*{v_408});
}
_ => {
__nm_trap();
}
}
}
t_410 = __nm_cat(t_407, &*{r_409});
t_411 = __nm_t3776096e9733584b();
t_413 = 0u64;
t_414 = (v_401.len() as u64);
'l_L_415: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_412: Tstd_Tuple2_c93ae201;
let mut t_416: Arc<String>;
let mut t_417: Arc<String>;
let mut t_418: Arc<String>;
if ((((t_413) >= (t_414)) as u8)) != 0 {
break 'l_L_415;
} else {
}
t_412 = v_401[__nm_ix(t_413)].clone();
t_416 = __nm_cat(t_411, &*{" "});
t_417 = __nm_cat(t_416, &*{t_412.f_0});
t_418 = __nm_cat(t_417, &*{"="});
t_411 = __nm_cat(t_418, &*{t_412.f_1});
t_413 = (t_413).wrapping_add(1u64);
}
r_447 = __nm_cat(t_410, &*{t_411});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o14(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut v_426: u64, mut v_427: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_428: Big;
let mut t_429: Arc<String>;
let mut t_430: Arc<String>;
let mut t_431: Arc<String>;
let mut t_432: Arc<String>;
let mut t_433: Arc<String>;
let mut t_434: Big;
let mut t_435: Arc<String>;
let mut t_436: Arc<String>;
let mut t_437: Arc<String>;
let mut t_438: Big;
let mut t_439: Arc<String>;
let mut t_440: Arc<String>;
let mut t_441: Arc<String>;
let mut t_443: u64;
let mut t_444: u64;
let mut r_447: Arc<String>;
t_428 = __nm_bofu(((a0.f_0) as u128));
t_429 = __nm_bdec(t_428);
t_430 = __nm_cat(__nm_t632ee9ba46ba4b4a(), &*{t_429});
t_431 = __nm_cat(t_430, &*{" "});
t_432 = __nm_cat(t_431, &*{x_5});
t_433 = __nm_cat(t_432, &*{" type "});
t_434 = __nm_bofu(((a0.f_2) as u128));
t_435 = __nm_bdec(t_434);
t_436 = __nm_cat(t_433, &*{t_435});
t_437 = __nm_cat(t_436, &*{" "});
t_438 = __nm_bofu(((v_426) as u128));
t_439 = __nm_bdec(t_438);
t_440 = __nm_cat(t_437, &*{t_439});
t_441 = __nm_t3776096e9733584b();
t_443 = 0u64;
t_444 = (v_427.len() as u64);
'l_L_445: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_442: Arc<String>;
let mut t_446: Arc<String>;
if ((((t_443) >= (t_444)) as u8)) != 0 {
break 'l_L_445;
} else {
}
t_442 = v_427[__nm_ix(t_443)].clone();
t_446 = __nm_cat(t_441, &*{" "});
t_441 = __nm_cat(t_446, &*{t_442});
t_443 = (t_443).wrapping_add(1u64);
}
r_447 = __nm_cat(t_440, &*{t_441});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o15(mut v_0: u64) -> Arc<String> {
let mut t_1: Big;
let mut t_2: Arc<String>;
let mut r_3: Arc<String>;
t_1 = __nm_bofu(((v_0) as u128));
t_2 = __nm_bdec(t_1);
r_3 = __nm_cat(__nm_t4de71cd8b32c8f70(), &*{t_2});
return r_3;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o16(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut x_4: Arc<String>) -> Arc<String> {
let mut t_7: Big;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut r_21: Arc<String>;
t_7 = __nm_bofu(((a0.f_0) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(__nm_t4177df8073be3de0(), &*{t_8});
t_10 = __nm_cat(t_9, &*{" "});
t_11 = __nm_cat(t_10, &*{x_5});
r_21 = __nm_cat(t_11, &*{x_4});
return r_21;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o17(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut x_4: Arc<String>) -> Arc<String> {
let mut t_12: Big;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut r_21: Arc<String>;
t_12 = __nm_bofu(((a0.f_0) as u128));
t_13 = __nm_bdec(t_12);
t_14 = __nm_cat(__nm_t4177df8073be3de0(), &*{t_13});
t_15 = __nm_cat(t_14, &*{" "});
t_16 = __nm_cat(t_15, &*{x_5});
t_17 = __nm_cat(t_16, &*{x_4});
t_18 = __nm_cat(t_17, &*{" type "});
t_19 = __nm_bofu(((a0.f_2) as u128));
t_20 = __nm_bdec(t_19);
r_21 = __nm_cat(t_18, &*{t_20});
return r_21;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o18(mut x_22: Arc<String>, mut v_23: Arc<Vec<Tstd_Tuple2_c305c835>>) -> Arc<String> {
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut r_447: Arc<String>;
t_24 = __nm_cat(x_22, &*{" create"});
t_25 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_23);
r_447 = __nm_cat(t_24, &*{t_25});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o19(mut x_22: Arc<String>, mut v_26: u64, mut v_27: Tstd_Option_dc91a3d8, mut v_28: Arc<Vec<Tstd_Tuple2_c305c835>>) -> Arc<String> {
let mut t_29: Arc<String>;
let mut t_30: Big;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut r_447: Arc<String>;
t_29 = __nm_cat(x_22, &*{" update "});
t_30 = __nm_bofu(((v_26) as u128));
t_31 = __nm_bdec(t_30);
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_27);
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_28);
r_447 = __nm_cat(t_34, &*{t_35});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o2(mut x_22: Arc<String>, mut v_184: u64, mut v_185: u64, mut v_186: Tstd_Option_ac72a09a) -> Arc<String> {
let mut t_187: Arc<String>;
let mut t_188: Big;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Big;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut r_196: Arc<String>;
let mut r_447: Arc<String>;
t_187 = __nm_cat(x_22, &*{" redeem "});
t_188 = __nm_bofu(((v_184) as u128));
t_189 = __nm_bdec(t_188);
t_190 = __nm_cat(t_187, &*{t_189});
t_191 = __nm_cat(t_190, &*{" @"});
t_192 = __nm_bofu(((v_185) as u128));
t_193 = __nm_bdec(t_192);
t_194 = __nm_cat(t_191, &*{t_193});
{ let __nm_s = v_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_196 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_195: Arc<String>;
v_195 = __f0;
r_196 = __nm_cat(__nm_t59575b15a1a0e0c0(), &*{v_195});
}
_ => {
__nm_trap();
}
}
}
r_447 = __nm_cat(t_194, &*{r_196});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o20(mut x_22: Arc<String>, mut v_36: u64, mut v_37: Tstd_Option_dc91a3d8, mut v_38: Arc<Vec<Tstd_Tuple2_c305c835>>) -> Arc<String> {
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut r_447: Arc<String>;
t_39 = __nm_cat(x_22, &*{" patch "});
t_40 = k_strata_verification_lean_diff_id_text_eb452c68(v_36);
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_37);
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_38);
r_447 = __nm_cat(t_43, &*{t_44});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o21(mut x_22: Arc<String>, mut v_45: u64, mut v_46: Tstd_Option_dc91a3d8) -> Arc<String> {
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut r_447: Arc<String>;
t_47 = __nm_cat(x_22, &*{" delete "});
t_48 = k_strata_verification_lean_diff_id_text_eb452c68(v_45);
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_46);
r_447 = __nm_cat(t_49, &*{t_50});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o22(mut x_22: Arc<String>, mut v_51: u64, mut v_52: u8) -> Arc<String> {
let mut t_53: Arc<String>;
let mut t_54: Big;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut r_58: Arc<String>;
let mut r_447: Arc<String>;
t_53 = __nm_cat(x_22, &*{" require "});
t_54 = __nm_bofu(((v_51) as u128));
t_55 = __nm_bdec(t_54);
t_56 = __nm_cat(t_53, &*{t_55});
t_57 = __nm_cat(t_56, &*{" "});
if (v_52) != 0 {
r_58 = __nm_t3a479dfbca7f9a56();
} else {
r_58 = __nm_t10608ac7bdd90f70();
}
r_447 = __nm_cat(t_57, &*{r_58});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o23(mut x_22: Arc<String>, mut v_59: u64, mut v_60: u8) -> Arc<String> {
let mut t_61: Arc<String>;
let mut t_62: Big;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut r_66: Arc<String>;
let mut r_447: Arc<String>;
t_61 = __nm_cat(x_22, &*{" unique "});
t_62 = __nm_bofu(((v_59) as u128));
t_63 = __nm_bdec(t_62);
t_64 = __nm_cat(t_61, &*{t_63});
t_65 = __nm_cat(t_64, &*{" "});
if (v_60) != 0 {
r_66 = __nm_t3a479dfbca7f9a56();
} else {
r_66 = __nm_t10608ac7bdd90f70();
}
r_447 = __nm_cat(t_65, &*{r_66});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o24(mut x_22: Arc<String>, mut v_77: u64, mut v_78: Arc<String>) -> Arc<String> {
let mut t_79: Arc<String>;
let mut t_80: Big;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut r_447: Arc<String>;
t_79 = __nm_cat(x_22, &*{" create-tenant "});
t_80 = __nm_bofu(((v_77) as u128));
t_81 = __nm_bdec(t_80);
t_82 = __nm_cat(t_79, &*{t_81});
t_83 = __nm_cat(t_82, &*{" "});
r_447 = __nm_cat(t_83, &*{v_78});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o25(mut x_22: Arc<String>, mut v_84: u64, mut v_85: u64) -> Arc<String> {
let mut t_86: Arc<String>;
let mut t_87: Big;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Big;
let mut t_92: Arc<String>;
let mut r_447: Arc<String>;
t_86 = __nm_cat(x_22, &*{" assign "});
t_87 = __nm_bofu(((v_84) as u128));
t_88 = __nm_bdec(t_87);
t_89 = __nm_cat(t_86, &*{t_88});
t_90 = __nm_cat(t_89, &*{" "});
t_91 = __nm_bofu(((v_85) as u128));
t_92 = __nm_bdec(t_91);
r_447 = __nm_cat(t_90, &*{t_92});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o26(mut x_22: Arc<String>, mut v_93: u64, mut v_94: u64) -> Arc<String> {
let mut t_95: Arc<String>;
let mut t_96: Big;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Big;
let mut t_101: Arc<String>;
let mut r_447: Arc<String>;
t_95 = __nm_cat(x_22, &*{" revoke "});
t_96 = __nm_bofu(((v_93) as u128));
t_97 = __nm_bdec(t_96);
t_98 = __nm_cat(t_95, &*{t_97});
t_99 = __nm_cat(t_98, &*{" "});
t_100 = __nm_bofu(((v_94) as u128));
t_101 = __nm_bdec(t_100);
r_447 = __nm_cat(t_99, &*{t_101});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o27(mut x_22: Arc<String>, mut v_102: u64, mut v_103: Arc<String>) -> Arc<String> {
let mut t_104: Arc<String>;
let mut t_105: Big;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut r_447: Arc<String>;
t_104 = __nm_cat(x_22, &*{" team "});
t_105 = __nm_bofu(((v_102) as u128));
t_106 = __nm_bdec(t_105);
t_107 = __nm_cat(t_104, &*{t_106});
t_108 = __nm_cat(t_107, &*{" "});
r_447 = __nm_cat(t_108, &*{v_103});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o28(mut x_22: Arc<String>, mut v_109: u64, mut v_110: u64) -> Arc<String> {
let mut t_111: Arc<String>;
let mut t_112: Big;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Big;
let mut t_117: Arc<String>;
let mut r_447: Arc<String>;
t_111 = __nm_cat(x_22, &*{" team-assign "});
t_112 = __nm_bofu(((v_109) as u128));
t_113 = __nm_bdec(t_112);
t_114 = __nm_cat(t_111, &*{t_113});
t_115 = __nm_cat(t_114, &*{" "});
t_116 = __nm_bofu(((v_110) as u128));
t_117 = __nm_bdec(t_116);
r_447 = __nm_cat(t_115, &*{t_117});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o29(mut x_22: Arc<String>, mut v_118: u64, mut v_119: u64) -> Arc<String> {
let mut t_120: Arc<String>;
let mut t_121: Big;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Big;
let mut t_126: Arc<String>;
let mut r_447: Arc<String>;
t_120 = __nm_cat(x_22, &*{" team-revoke "});
t_121 = __nm_bofu(((v_118) as u128));
t_122 = __nm_bdec(t_121);
t_123 = __nm_cat(t_120, &*{t_122});
t_124 = __nm_cat(t_123, &*{" "});
t_125 = __nm_bofu(((v_119) as u128));
t_126 = __nm_bdec(t_125);
r_447 = __nm_cat(t_124, &*{t_126});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o3(mut x_22: Arc<String>, mut v_197: Tstd_Option_dc91a3d8, mut v_198: u8, mut v_199: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_200: Arc<String>;
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut r_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Big;
let mut t_207: Big;
let mut t_208: u8;
let mut r_221: Arc<String>;
let mut r_447: Arc<String>;
t_200 = __nm_cat(x_22, &*{" schema"});
t_201 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_197);
t_202 = __nm_cat(t_200, &*{t_201});
t_203 = __nm_cat(t_202, &*{" "});
if (v_198) != 0 {
r_204 = __nm_t3a479dfbca7f9a56();
} else {
r_204 = __nm_t10608ac7bdd90f70();
}
t_205 = __nm_cat(t_203, &*{r_204});
t_206 = __nm_bofu((((v_199.len() as u64)) as u128));
t_207 = Big::S(0i64);
t_208 = __nm_beq(t_206, t_207);
if (t_208) != 0 {
r_221 = __nm_t3776096e9733584b();
} else {
let mut t_209: Tstd_Option_ac72a09a;
let mut t_210: Tstd_Option_ac72a09a;
let mut t_212: u64;
let mut t_213: u64;
let mut r_220: Arc<String>;
t_209 = __nm_ce976b50b3a22bcf2();
t_210 = t_209;
t_212 = 0u64;
t_213 = (v_199.len() as u64);
'l_L_214: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_211: Arc<String>;
let mut r_218: Tstd_Option_ac72a09a;
if ((((t_212) >= (t_213)) as u8)) != 0 {
break 'l_L_214;
} else {
}
t_211 = v_199[__nm_ix(t_212)].clone();
{ let __nm_s = t_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_218 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_211)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
v_215 = __f0;
t_216 = __nm_cat(v_215, &*{" ; "});
t_217 = __nm_cat(t_216, &*{t_211});
r_218 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_217)) };
}
_ => {
__nm_trap();
}
}
}
t_210 = r_218;
t_212 = (t_212).wrapping_add(1u64);
}
{ let __nm_s = t_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_220 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_219: Arc<String>;
v_219 = __f0;
r_220 = v_219;
}
_ => {
__nm_trap();
}
}
}
r_221 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{r_220});
}
r_447 = __nm_cat(t_205, &*{r_221});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o30(mut x_22: Arc<String>, mut v_127: u64, mut v_128: u64) -> Arc<String> {
let mut t_129: Arc<String>;
let mut t_130: Big;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Big;
let mut t_135: Arc<String>;
let mut r_447: Arc<String>;
t_129 = __nm_cat(x_22, &*{" team-add "});
t_130 = __nm_bofu(((v_127) as u128));
t_131 = __nm_bdec(t_130);
t_132 = __nm_cat(t_129, &*{t_131});
t_133 = __nm_cat(t_132, &*{" "});
t_134 = __nm_bofu(((v_128) as u128));
t_135 = __nm_bdec(t_134);
r_447 = __nm_cat(t_133, &*{t_135});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o31(mut x_22: Arc<String>, mut v_136: u64, mut v_137: u64) -> Arc<String> {
let mut t_138: Arc<String>;
let mut t_139: Big;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Big;
let mut t_144: Arc<String>;
let mut r_447: Arc<String>;
t_138 = __nm_cat(x_22, &*{" team-remove "});
t_139 = __nm_bofu(((v_136) as u128));
t_140 = __nm_bdec(t_139);
t_141 = __nm_cat(t_138, &*{t_140});
t_142 = __nm_cat(t_141, &*{" "});
t_143 = __nm_bofu(((v_137) as u128));
t_144 = __nm_bdec(t_143);
r_447 = __nm_cat(t_142, &*{t_144});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o32(mut x_22: Arc<String>, mut v_180: u64) -> Arc<String> {
let mut t_181: Arc<String>;
let mut t_182: Big;
let mut t_183: Arc<String>;
let mut r_447: Arc<String>;
t_181 = __nm_cat(x_22, &*{" invite-revoke "});
t_182 = __nm_bofu(((v_180) as u128));
t_183 = __nm_bdec(t_182);
r_447 = __nm_cat(t_181, &*{t_183});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o33(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut v_315: Arc<String>) -> Arc<String> {
let mut t_316: Big;
let mut t_317: Arc<String>;
let mut t_318: Arc<String>;
let mut t_319: Arc<String>;
let mut t_320: Arc<String>;
let mut t_321: Arc<String>;
let mut r_447: Arc<String>;
t_316 = __nm_bofu(((a0.f_0) as u128));
t_317 = __nm_bdec(t_316);
t_318 = __nm_cat(__nm_tfe2dfa6e9a85c13f(), &*{t_317});
t_319 = __nm_cat(t_318, &*{" "});
t_320 = __nm_cat(t_319, &*{x_5});
t_321 = __nm_cat(t_320, &*{" setting "});
r_447 = __nm_cat(t_321, &*{v_315});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o34(mut a0: Tstrata_verification_lean_diff_Op, mut v_421: Arc<String>) -> Arc<String> {
let mut t_422: Big;
let mut t_423: Arc<String>;
let mut t_424: Arc<String>;
let mut t_425: Arc<String>;
let mut r_447: Arc<String>;
t_422 = __nm_bofu(((a0.f_0) as u128));
t_423 = __nm_bdec(t_422);
t_424 = __nm_cat(__nm_t2f2d6d9e843dcb6e(), &*{t_423});
t_425 = __nm_cat(t_424, &*{" "});
r_447 = __nm_cat(t_425, &*{v_421});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o4(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut v_222: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_223: Big;
let mut t_224: Arc<String>;
let mut t_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
let mut t_228: Arc<String>;
let mut t_229: Big;
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut t_234: u64;
let mut t_235: u64;
let mut r_447: Arc<String>;
t_223 = __nm_bofu(((a0.f_0) as u128));
t_224 = __nm_bdec(t_223);
t_225 = __nm_cat(__nm_tfe2dfa6e9a85c13f(), &*{t_224});
t_226 = __nm_cat(t_225, &*{" "});
t_227 = __nm_cat(t_226, &*{x_5});
t_228 = __nm_cat(t_227, &*{" records "});
t_229 = __nm_bofu(((a0.f_2) as u128));
t_230 = __nm_bdec(t_229);
t_231 = __nm_cat(t_228, &*{t_230});
t_232 = __nm_t3776096e9733584b();
t_234 = 0u64;
t_235 = (v_222.len() as u64);
'l_L_236: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_233: Arc<String>;
let mut t_237: Arc<String>;
if ((((t_234) >= (t_235)) as u8)) != 0 {
break 'l_L_236;
} else {
}
t_233 = v_222[__nm_ix(t_234)].clone();
t_237 = __nm_cat(t_232, &*{" "});
t_232 = __nm_cat(t_237, &*{t_233});
t_234 = (t_234).wrapping_add(1u64);
}
r_447 = __nm_cat(t_231, &*{t_232});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o5(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut v_238: Arc<String>, mut v_239: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_240: Big;
let mut t_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Arc<String>;
let mut t_244: Arc<String>;
let mut t_245: Arc<String>;
let mut t_246: Arc<String>;
let mut t_247: Arc<String>;
let mut t_249: u64;
let mut t_250: u64;
let mut r_447: Arc<String>;
t_240 = __nm_bofu(((a0.f_0) as u128));
t_241 = __nm_bdec(t_240);
t_242 = __nm_cat(__nm_tfe2dfa6e9a85c13f(), &*{t_241});
t_243 = __nm_cat(t_242, &*{" "});
t_244 = __nm_cat(t_243, &*{x_5});
t_245 = __nm_cat(t_244, &*{" query "});
t_246 = __nm_cat(t_245, &*{v_238});
t_247 = __nm_t3776096e9733584b();
t_249 = 0u64;
t_250 = (v_239.len() as u64);
'l_L_251: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_248: Arc<String>;
let mut t_252: Arc<String>;
if ((((t_249) >= (t_250)) as u8)) != 0 {
break 'l_L_251;
} else {
}
t_248 = v_239[__nm_ix(t_249)].clone();
t_252 = __nm_cat(t_247, &*{" "});
t_247 = __nm_cat(t_252, &*{t_248});
t_249 = (t_249).wrapping_add(1u64);
}
r_447 = __nm_cat(t_246, &*{t_247});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o6(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut v_253: Arc<String>, mut v_254: Arc<Vec<Arc<String>>>, mut v_255: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_256: Big;
let mut t_257: Arc<String>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_265: u64;
let mut t_266: u64;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
let mut t_272: u64;
let mut t_273: u64;
let mut r_447: Arc<String>;
t_256 = __nm_bofu(((a0.f_0) as u128));
t_257 = __nm_bdec(t_256);
t_258 = __nm_cat(__nm_tfe2dfa6e9a85c13f(), &*{t_257});
t_259 = __nm_cat(t_258, &*{" "});
t_260 = __nm_cat(t_259, &*{x_5});
t_261 = __nm_cat(t_260, &*{" search "});
t_262 = __nm_cat(t_261, &*{v_253});
t_263 = __nm_t3776096e9733584b();
t_265 = 0u64;
t_266 = (v_254.len() as u64);
'l_L_267: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_264: Arc<String>;
let mut t_268: Arc<String>;
if ((((t_265) >= (t_266)) as u8)) != 0 {
break 'l_L_267;
} else {
}
t_264 = v_254[__nm_ix(t_265)].clone();
t_268 = __nm_cat(t_263, &*{" "});
t_263 = __nm_cat(t_268, &*{t_264});
t_265 = (t_265).wrapping_add(1u64);
}
t_269 = __nm_cat(t_262, &*{t_263});
t_270 = __nm_t3776096e9733584b();
t_272 = 0u64;
t_273 = (v_255.len() as u64);
'l_L_274: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_271: Arc<String>;
let mut t_275: Arc<String>;
if ((((t_272) >= (t_273)) as u8)) != 0 {
break 'l_L_274;
} else {
}
t_271 = v_255[__nm_ix(t_272)].clone();
t_275 = __nm_cat(t_270, &*{" "});
t_270 = __nm_cat(t_275, &*{t_271});
t_272 = (t_272).wrapping_add(1u64);
}
r_447 = __nm_cat(t_269, &*{t_270});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o7(mut a0: Tstrata_verification_lean_diff_Op, mut x_5: Arc<String>, mut v_276: Arc<String>, mut v_277: Arc<String>, mut v_278: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_279: Big;
let mut t_280: Arc<String>;
let mut t_281: Arc<String>;
let mut t_282: Arc<String>;
let mut t_283: Arc<String>;
let mut t_284: Arc<String>;
let mut t_285: Arc<String>;
let mut t_286: Arc<String>;
let mut t_287: Arc<String>;
let mut t_288: Arc<String>;
let mut t_290: u64;
let mut t_291: u64;
let mut r_447: Arc<String>;
t_279 = __nm_bofu(((a0.f_0) as u128));
t_280 = __nm_bdec(t_279);
t_281 = __nm_cat(__nm_tfe2dfa6e9a85c13f(), &*{t_280});
t_282 = __nm_cat(t_281, &*{" "});
t_283 = __nm_cat(t_282, &*{x_5});
t_284 = __nm_cat(t_283, &*{" aggregate "});
t_285 = __nm_cat(t_284, &*{v_276});
t_286 = __nm_cat(t_285, &*{" "});
t_287 = __nm_cat(t_286, &*{v_277});
t_288 = __nm_t3776096e9733584b();
t_290 = 0u64;
t_291 = (v_278.len() as u64);
'l_L_292: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_289: Arc<String>;
let mut t_293: Arc<String>;
if ((((t_290) >= (t_291)) as u8)) != 0 {
break 'l_L_292;
} else {
}
t_289 = v_278[__nm_ix(t_290)].clone();
t_293 = __nm_cat(t_288, &*{" "});
t_288 = __nm_cat(t_293, &*{t_289});
t_290 = (t_290).wrapping_add(1u64);
}
r_447 = __nm_cat(t_287, &*{t_288});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o8(mut x_22: Arc<String>, mut v_294: Arc<String>, mut v_295: Arc<String>, mut v_296: Tstd_Option_dc91a3d8, mut v_297: u64, mut v_298: Tstd_Option_ac72a09a) -> Arc<String> {
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut r_306: Arc<String>;
let mut t_307: Arc<String>;
let mut t_308: u8;
let mut r_311: Arc<String>;
let mut t_312: Arc<String>;
let mut r_314: Arc<String>;
let mut r_447: Arc<String>;
t_299 = __nm_cat(x_22, &*{" setting "});
t_300 = __nm_cat(t_299, &*{v_294});
t_301 = __nm_cat(t_300, &*{" "});
t_302 = __nm_cat(t_301, &*{v_295});
{ let __nm_s = v_296;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_306 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_303: u64;
let mut t_304: Big;
let mut t_305: Arc<String>;
v_303 = __f0;
t_304 = __nm_bofu(((v_303) as u128));
t_305 = __nm_bdec(t_304);
r_306 = __nm_cat(__nm_t9c6197c82d06a0e6(), &*{t_305});
}
_ => {
__nm_trap();
}
}
}
t_307 = __nm_cat(t_302, &*{r_306});
t_308 = (((v_297) == (0u64)) as u8);
if (t_308) != 0 {
r_311 = __nm_t3776096e9733584b();
} else {
let mut t_309: Big;
let mut t_310: Arc<String>;
t_309 = __nm_bofu(((v_297) as u128));
t_310 = __nm_bdec(t_309);
r_311 = __nm_cat(__nm_tea279763bf476580(), &*{t_310});
}
t_312 = __nm_cat(t_307, &*{r_311});
{ let __nm_s = v_298;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_314 = __nm_t79c98c2d9f3971e8();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_313: Arc<String>;
v_313 = __f0;
r_314 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{v_313});
}
_ => {
__nm_trap();
}
}
}
r_447 = __nm_cat(t_312, &*{r_314});
return r_447;
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0_o9(mut x_22: Arc<String>, mut v_322: i64, mut v_323: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_324: Arc<String>;
let mut t_325: Big;
let mut t_326: Arc<String>;
let mut t_327: Arc<String>;
let mut t_328: Tstd_Option_ac72a09a;
let mut t_329: Tstd_Option_ac72a09a;
let mut t_331: u64;
let mut t_332: u64;
let mut r_341: Arc<String>;
let mut r_447: Arc<String>;
t_324 = __nm_cat(x_22, &*{" ledger post @"});
t_325 = __nm_bofs(((v_322) as i128));
t_326 = __nm_bdec(t_325);
t_327 = __nm_cat(t_324, &*{t_326});
t_328 = __nm_ce976b50b3a22bcf2();
t_329 = t_328;
t_331 = 0u64;
t_332 = (v_323.len() as u64);
'l_L_333: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
let mut t_330: Arc<String>;
let mut r_339: Tstd_Option_ac72a09a;
if ((((t_331) >= (t_332)) as u8)) != 0 {
break 'l_L_333;
} else {
}
t_330 = v_323[__nm_ix(t_331)].clone();
{ let __nm_s = t_329;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_334: Arc<String>;
t_334 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{t_330});
r_339 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_334)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_335: Arc<String>;
let mut t_336: Arc<String>;
let mut t_337: Arc<String>;
let mut t_338: Arc<String>;
v_335 = __f0;
t_336 = __nm_cat(v_335, &*{" ;"});
t_337 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{t_330});
t_338 = __nm_cat(t_336, &*{t_337});
r_339 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_338)) };
}
_ => {
__nm_trap();
}
}
}
t_329 = r_339;
t_331 = (t_331).wrapping_add(1u64);
}
{ let __nm_s = t_329;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_341 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_340: Arc<String>;
v_340 = __f0;
r_341 = v_340;
}
_ => {
__nm_trap();
}
}
}
r_447 = __nm_cat(t_327, &*{r_341});
return r_447;
}

struct __nm_Ks {
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t10608ac7bdd90f70: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2f2d6d9e843dcb6e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a479dfbca7f9a56: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b8cd80840d11ba8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4177df8073be3de0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4de71cd8b32c8f70: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59575b15a1a0e0c0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t632ee9ba46ba4b4a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t79c98c2d9f3971e8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8f6e91201b96e303: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9c6197c82d06a0e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7ce2e9ba5625416: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe06fe7038f630e0: std::cell::RefCell<Option<Arc<String>>>,
__nm_te5a628452ef2db00: std::cell::RefCell<Option<Arc<String>>>,
__nm_tea279763bf476580: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfe2dfa6e9a85c13f: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t10608ac7bdd90f70: std::cell::RefCell::new(None), __nm_t2f2d6d9e843dcb6e: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t3a479dfbca7f9a56: std::cell::RefCell::new(None), __nm_t3b8cd80840d11ba8: std::cell::RefCell::new(None), __nm_t4177df8073be3de0: std::cell::RefCell::new(None), __nm_t4de71cd8b32c8f70: std::cell::RefCell::new(None), __nm_t59575b15a1a0e0c0: std::cell::RefCell::new(None), __nm_t632ee9ba46ba4b4a: std::cell::RefCell::new(None), __nm_t79c98c2d9f3971e8: std::cell::RefCell::new(None), __nm_t8f6e91201b96e303: std::cell::RefCell::new(None), __nm_t9c6197c82d06a0e6: std::cell::RefCell::new(None), __nm_ta7ce2e9ba5625416: std::cell::RefCell::new(None), __nm_tbe06fe7038f630e0: std::cell::RefCell::new(None), __nm_te5a628452ef2db00: std::cell::RefCell::new(None), __nm_tea279763bf476580: std::cell::RefCell::new(None), __nm_tfe2dfa6e9a85c13f: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t10608ac7bdd90f70() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t10608ac7bdd90f70, || Arc::new(String::from("lax")))) }
#[inline]
fn __nm_t2f2d6d9e843dcb6e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2f2d6d9e843dcb6e, || Arc::new(String::from("plan ")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t3a479dfbca7f9a56() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a479dfbca7f9a56, || Arc::new(String::from("strict")))) }
#[inline]
fn __nm_t3b8cd80840d11ba8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b8cd80840d11ba8, || Arc::new(String::from("-")))) }
#[inline]
fn __nm_t4177df8073be3de0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4177df8073be3de0, || Arc::new(String::from("op ")))) }
#[inline]
fn __nm_t4de71cd8b32c8f70() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4de71cd8b32c8f70, || Arc::new(String::from(" hop=")))) }
#[inline]
fn __nm_t59575b15a1a0e0c0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59575b15a1a0e0c0, || Arc::new(String::from(" verified=")))) }
#[inline]
fn __nm_t632ee9ba46ba4b4a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t632ee9ba46ba4b4a, || Arc::new(String::from("fill ")))) }
#[inline]
fn __nm_t79c98c2d9f3971e8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t79c98c2d9f3971e8, || Arc::new(String::from(" remove")))) }
#[inline]
fn __nm_t8f6e91201b96e303() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8f6e91201b96e303, || Arc::new(String::from(" own")))) }
#[inline]
fn __nm_t9c6197c82d06a0e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9c6197c82d06a0e6, || Arc::new(String::from(" team=")))) }
#[inline]
fn __nm_ta7ce2e9ba5625416() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7ce2e9ba5625416, || Arc::new(String::from(" ")))) }
#[inline]
fn __nm_tbe06fe7038f630e0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe06fe7038f630e0, || Arc::new(String::from(" key=")))) }
#[inline]
fn __nm_te5a628452ef2db00() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te5a628452ef2db00, || Arc::new(String::from(" scope=")))) }
#[inline]
fn __nm_tea279763bf476580() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tea279763bf476580, || Arc::new(String::from(" v=")))) }
#[inline]
fn __nm_tfe2dfa6e9a85c13f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfe2dfa6e9a85c13f, || Arc::new(String::from("read ")))) }


#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_blocks::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_debug_cyc_2::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_templates_apply_4ca7377d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut r_396: Tstd_Tuple2_19b4253f;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
let mut v_228: Tstrata_types_MailTemplateDecl;
v_228 = __f0.clone();
r_396 = k_strata_kernel_templates_apply_4ca7377d_u_o0(v_228, a0);
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
let mut v_239: Tstrata_types_TemplateId;
v_239 = __f0.clone();
r_396 = k_strata_kernel_templates_apply_4ca7377d_u_o1(a0, v_239);
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
let mut v_257: Tstrata_types_NoticeTemplateDecl;
v_257 = __f0.clone();
r_396 = k_strata_kernel_templates_apply_4ca7377d_u_o2(v_257, a0);
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
let mut v_268: Tstrata_types_TemplateId;
v_268 = __f0.clone();
r_396 = k_strata_kernel_templates_apply_4ca7377d_u_o3(a0, v_268);
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
let mut v_286: Tstrata_types_TokenDecl;
v_286 = __f0.clone();
r_396 = k_strata_kernel_templates_apply_4ca7377d_u_o4(v_286, a0);
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
let mut v_296: Arc<String>;
v_296 = __f0.clone();
r_396 = k_strata_kernel_templates_apply_4ca7377d_u_o5(a0, v_296);
}
_ => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_Result_bf59562b;
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = k_strata_kernel_templates_apply_4ca7377d_u_k1bbd2e02();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_396 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
}
}
return r_396;
}

fn k_strata_kernel_templates_apply_4ca7377d_u_k06269fe4__nm_init() -> Arc<String> {
return Arc::new(String::from("no mail template "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_k06269fe4() -> Arc<String> { __nm_konst(15423122603317916293u64, "k_strata_kernel_templates_apply_4ca7377d_u_k06269fe4", k_strata_kernel_templates_apply_4ca7377d_u_k06269fe4__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_k1bbd2e02__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a change of a template or a token"));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_k1bbd2e02() -> Arc<String> { __nm_konst(7714164956197390584u64, "k_strata_kernel_templates_apply_4ca7377d_u_k1bbd2e02", k_strata_kernel_templates_apply_4ca7377d_u_k1bbd2e02__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_k42dcb7d4__nm_init() -> Arc<String> {
return Arc::new(String::from("remove token "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_k42dcb7d4() -> Arc<String> { __nm_konst(1376067205238523445u64, "k_strata_kernel_templates_apply_4ca7377d_u_k42dcb7d4", k_strata_kernel_templates_apply_4ca7377d_u_k42dcb7d4__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_k713c1486__nm_init() -> Arc<String> {
return Arc::new(String::from("define mail template "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_k713c1486() -> Arc<String> { __nm_konst(3439305188304632086u64, "k_strata_kernel_templates_apply_4ca7377d_u_k713c1486", k_strata_kernel_templates_apply_4ca7377d_u_k713c1486__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_k80e66cac__nm_init() -> Arc<String> {
return Arc::new(String::from("define token "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_k80e66cac() -> Arc<String> { __nm_konst(3400830430362847333u64, "k_strata_kernel_templates_apply_4ca7377d_u_k80e66cac", k_strata_kernel_templates_apply_4ca7377d_u_k80e66cac__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_k882bc194__nm_init() -> Tstd_Option_08182db2 {
return Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) };
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_k882bc194() -> Tstd_Option_08182db2 { __nm_konst(14726562680582919008u64, "k_strata_kernel_templates_apply_4ca7377d_u_k882bc194", k_strata_kernel_templates_apply_4ca7377d_u_k882bc194__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_k9e2b1f6e__nm_init() -> Arc<String> {
return Arc::new(String::from("no notice template "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_k9e2b1f6e() -> Arc<String> { __nm_konst(14772886680817528999u64, "k_strata_kernel_templates_apply_4ca7377d_u_k9e2b1f6e", k_strata_kernel_templates_apply_4ca7377d_u_k9e2b1f6e__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_ka1717bef__nm_init() -> Arc<String> {
return Arc::new(String::from("define notice template "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_ka1717bef() -> Arc<String> { __nm_konst(11198855580174267240u64, "k_strata_kernel_templates_apply_4ca7377d_u_ka1717bef", k_strata_kernel_templates_apply_4ca7377d_u_ka1717bef__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_ka453ba98__nm_init() -> Arc<String> {
return Arc::new(String::from("no token "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_ka453ba98() -> Arc<String> { __nm_konst(1998062131761526127u64, "k_strata_kernel_templates_apply_4ca7377d_u_ka453ba98", k_strata_kernel_templates_apply_4ca7377d_u_ka453ba98__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_kab4d881c__nm_init() -> Arc<String> {
return Arc::new(String::from("remove notice template "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_kab4d881c() -> Arc<String> { __nm_konst(16093295686662025497u64, "k_strata_kernel_templates_apply_4ca7377d_u_kab4d881c", k_strata_kernel_templates_apply_4ca7377d_u_kab4d881c__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_kc49c57b6__nm_init() -> Tstd_Option_4aadd276 {
return Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) };
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_kc49c57b6() -> Tstd_Option_4aadd276 { __nm_konst(13501936983540639776u64, "k_strata_kernel_templates_apply_4ca7377d_u_kc49c57b6", k_strata_kernel_templates_apply_4ca7377d_u_kc49c57b6__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_kd2dfe754__nm_init() -> Arc<String> {
return Arc::new(String::from("remove mail template "));
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_kd2dfe754() -> Arc<String> { __nm_konst(140801002573750209u64, "k_strata_kernel_templates_apply_4ca7377d_u_kd2dfe754", k_strata_kernel_templates_apply_4ca7377d_u_kd2dfe754__nm_init) }

fn k_strata_kernel_templates_apply_4ca7377d_u_kf6281ae4__nm_init() -> Tstd_Option_b7b7d024 {
return Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) };
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_kf6281ae4() -> Tstd_Option_b7b7d024 { __nm_konst(10579073143584361336u64, "k_strata_kernel_templates_apply_4ca7377d_u_kf6281ae4", k_strata_kernel_templates_apply_4ca7377d_u_kf6281ae4__nm_init) }

pub fn k_strata_kernel_templates_apply_4ca7377d_u_o0(mut v_228: Tstrata_types_MailTemplateDecl, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Tstrata_types_Result_bf59562b;
let mut t_233: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut r_235: Tstd_Map_89c59361;
let mut t_236: Tstd_Map_89c59361;
let mut t_237: Tstd_Option_4aadd276;
let mut t_238: Tstrata_types_TenantSchema;
let mut r_396: Tstd_Tuple2_19b4253f;
t_229 = k_strata_kernel_templates_apply_4ca7377d_u_k713c1486();
t_230 = v_228.f_0.f_0.clone();
t_231 = __nm_cat(t_229, &*{t_230});
t_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_231)) };
t_233 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_235 = k_std_map_empty_35cc26e1();
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_234: Tstd_Map_89c59361;
v_234 = __f0;
r_235 = v_234;
}
_ => {
__nm_trap();
}
}
}
t_236 = k_std_map_insert_bce1e17f_u(t_233, r_235, v_228.f_0.clone(), v_228.clone());
t_237 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C1(t_236)) };
t_238 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: t_237, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_396 = Tstd_Tuple2_19b4253f { f_0: t_232, f_1: t_238 };
return r_396;
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_o1(mut a0: Tstrata_types_TenantSchema, mut v_239: Tstrata_types_TemplateId) -> Tstd_Tuple2_19b4253f {
let mut r_242: u8;
let mut r_247: Tstrata_types_Result_bf59562b;
let mut r_255: Tstd_Option_4aadd276;
let mut t_256: Tstrata_types_TenantSchema;
let mut r_396: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_242 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_240: Tstd_Map_89c59361;
let mut t_241: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_240 = __f0.clone();
t_241 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_242 = k_std_map_has_5bd37e71_u(t_241, v_240, v_239.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_242) != 0 {
let mut t_243: Arc<String>;
let mut t_244: Arc<String>;
t_243 = k_strata_kernel_templates_apply_4ca7377d_u_kd2dfe754();
t_244 = __nm_cat(t_243, &*{v_239.f_0.clone()});
r_247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_244)) };
} else {
let mut t_245: Arc<String>;
let mut t_246: Arc<String>;
t_245 = k_strata_kernel_templates_apply_4ca7377d_u_k06269fe4();
t_246 = __nm_cat(t_245, &*{v_239.f_0.clone()});
r_247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_246)) };
}
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_255 = k_strata_kernel_templates_apply_4ca7377d_u_kc49c57b6();
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_248: Tstd_Map_89c59361;
let mut t_249: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut x_250: Tstd_Map_89c59361;
let mut t_251: Big;
let mut t_252: Big;
let mut t_253: u8;
let mut r_254: Tstd_Option_4aadd276;
v_248 = __f0;
t_249 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
x_250 = k_std_map_remove_e6697e34_u(t_249, v_248, v_239);
t_251 = k_std_map_size_c3eb92cc(x_250.clone());
t_252 = Big::S(0i64);
t_253 = __nm_beq(t_251, t_252);
if (t_253) != 0 {
r_254 = k_strata_kernel_templates_apply_4ca7377d_u_kc49c57b6();
} else {
r_254 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C1(x_250)) };
}
r_255 = r_254;
}
_ => {
__nm_trap();
}
}
}
t_256 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: r_255, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_396 = Tstd_Tuple2_19b4253f { f_0: r_247, f_1: t_256 };
return r_396;
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_o2(mut v_257: Tstrata_types_NoticeTemplateDecl, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Tstrata_types_Result_bf59562b;
let mut t_262: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut r_264: Tstd_Map_6067714f;
let mut t_265: Tstd_Map_6067714f;
let mut t_266: Tstd_Option_08182db2;
let mut t_267: Tstrata_types_TenantSchema;
let mut r_396: Tstd_Tuple2_19b4253f;
t_258 = k_strata_kernel_templates_apply_4ca7377d_u_ka1717bef();
t_259 = v_257.f_0.f_0.clone();
t_260 = __nm_cat(t_258, &*{t_259});
t_261 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_260)) };
t_262 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_264 = k_std_map_empty_bfe20ba6();
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_263: Tstd_Map_6067714f;
v_263 = __f0;
r_264 = v_263;
}
_ => {
__nm_trap();
}
}
}
t_265 = k_std_map_insert_8bfa2cff_u(t_262, r_264, v_257.f_0.clone(), v_257.clone());
t_266 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C1(t_265)) };
t_267 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: t_266, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_396 = Tstd_Tuple2_19b4253f { f_0: t_261, f_1: t_267 };
return r_396;
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_o3(mut a0: Tstrata_types_TenantSchema, mut v_268: Tstrata_types_TemplateId) -> Tstd_Tuple2_19b4253f {
let mut r_271: u8;
let mut r_276: Tstrata_types_Result_bf59562b;
let mut r_284: Tstd_Option_08182db2;
let mut t_285: Tstrata_types_TenantSchema;
let mut r_396: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_271 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_269: Tstd_Map_6067714f;
let mut t_270: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_269 = __f0.clone();
t_270 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_271 = k_std_map_has_ed48918e_u(t_270, v_269, v_268.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_271) != 0 {
let mut t_272: Arc<String>;
let mut t_273: Arc<String>;
t_272 = k_strata_kernel_templates_apply_4ca7377d_u_kab4d881c();
t_273 = __nm_cat(t_272, &*{v_268.f_0.clone()});
r_276 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_273)) };
} else {
let mut t_274: Arc<String>;
let mut t_275: Arc<String>;
t_274 = k_strata_kernel_templates_apply_4ca7377d_u_k9e2b1f6e();
t_275 = __nm_cat(t_274, &*{v_268.f_0.clone()});
r_276 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_275)) };
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_284 = k_strata_kernel_templates_apply_4ca7377d_u_k882bc194();
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_277: Tstd_Map_6067714f;
let mut t_278: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut x_279: Tstd_Map_6067714f;
let mut t_280: Big;
let mut t_281: Big;
let mut t_282: u8;
let mut r_283: Tstd_Option_08182db2;
v_277 = __f0;
t_278 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
x_279 = k_std_map_remove_97187290_u(t_278, v_277, v_268);
t_280 = k_std_map_size_acf2da74(x_279.clone());
t_281 = Big::S(0i64);
t_282 = __nm_beq(t_280, t_281);
if (t_282) != 0 {
r_283 = k_strata_kernel_templates_apply_4ca7377d_u_k882bc194();
} else {
r_283 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C1(x_279)) };
}
r_284 = r_283;
}
_ => {
__nm_trap();
}
}
}
t_285 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: r_284, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_396 = Tstd_Tuple2_19b4253f { f_0: r_276, f_1: t_285 };
return r_396;
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_o4(mut v_286: Tstrata_types_TokenDecl, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut t_287: Arc<String>;
let mut t_288: Arc<String>;
let mut t_289: Tstrata_types_Result_bf59562b;
let mut t_290: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut r_292: Tstd_Map_19a9c94d;
let mut t_293: Tstd_Map_19a9c94d;
let mut t_294: Tstd_Option_b7b7d024;
let mut t_295: Tstrata_types_TenantSchema;
let mut r_396: Tstd_Tuple2_19b4253f;
t_287 = k_strata_kernel_templates_apply_4ca7377d_u_k80e66cac();
t_288 = __nm_cat(t_287, &*{v_286.f_0.clone()});
t_289 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_288)) };
t_290 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = a0.f_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7b7d024::C0 => {
r_292 = k_std_map_empty_de481d65();
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_291: Tstd_Map_19a9c94d;
v_291 = __f0;
r_292 = v_291;
}
_ => {
__nm_trap();
}
}
}
t_293 = k_std_map_insert_0cec6db1_u(t_290, r_292, v_286.f_0.clone(), v_286.clone());
t_294 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C1(t_293)) };
t_295 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: t_294, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_396 = Tstd_Tuple2_19b4253f { f_0: t_289, f_1: t_295 };
return r_396;
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u_o5(mut a0: Tstrata_types_TenantSchema, mut v_296: Arc<String>) -> Tstd_Tuple2_19b4253f {
let mut r_299: u8;
let mut r_304: Tstrata_types_Result_bf59562b;
let mut r_312: Tstd_Option_b7b7d024;
let mut t_313: Tstrata_types_TenantSchema;
let mut r_396: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_299 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_297: Tstd_Map_19a9c94d;
let mut t_298: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_297 = __f0.clone();
t_298 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_299 = k_std_map_has_e04d1dcc_u(t_298, v_297, v_296.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_299) != 0 {
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
t_300 = k_strata_kernel_templates_apply_4ca7377d_u_k42dcb7d4();
t_301 = __nm_cat(t_300, &*{v_296.clone()});
r_304 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_301)) };
} else {
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
t_302 = k_strata_kernel_templates_apply_4ca7377d_u_ka453ba98();
t_303 = __nm_cat(t_302, &*{v_296.clone()});
r_304 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_303)) };
}
{ let __nm_s = a0.f_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7b7d024::C0 => {
r_312 = k_strata_kernel_templates_apply_4ca7377d_u_kf6281ae4();
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_305: Tstd_Map_19a9c94d;
let mut t_306: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_307: Tstd_Map_19a9c94d;
let mut t_308: Big;
let mut t_309: Big;
let mut t_310: u8;
let mut r_311: Tstd_Option_b7b7d024;
v_305 = __f0;
t_306 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_307 = k_std_map_remove_9e7d5083_u(t_306, v_305, v_296);
t_308 = k_std_map_size_3a1e7d04(x_307.clone());
t_309 = Big::S(0i64);
t_310 = __nm_beq(t_308, t_309);
if (t_310) != 0 {
r_311 = k_strata_kernel_templates_apply_4ca7377d_u_kf6281ae4();
} else {
r_311 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C1(x_307)) };
}
r_312 = r_311;
}
_ => {
__nm_trap();
}
}
}
t_313 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: r_312, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_396 = Tstd_Tuple2_19b4253f { f_0: r_304, f_1: t_313 };
return r_396;
}

pub fn k_strata_kernel_templates_is_name_127d28c7(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_19: u8;
t_0 = Big::S(64i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_19 = 0u8;
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_18: u8;
t_3 = k_std_str_char_len_96e96389(a0.clone());
t_4 = Big::S(1i64);
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_18 = 0u8;
} else {
let mut t_6: Big;
let mut t_7: u32;
let mut t_8: u8;
let mut r_17: u8;
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
let mut t_16: Arc<dyn Fn(u32) -> u8>;
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_templates_is_name_127d28c7_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_17 = k_std_str_all_chars_2cab6ee1_u(a0, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_templates_is_name_127d28c7_l_9(mut a0: u32) -> u8 {
let mut t_10: u8;
let mut r_15: u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
let mut t_11: u8;
let mut r_14: u8;
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
let mut t_12: Big;
let mut t_13: Big;
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_templates_line_problem_416253c7(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_14: Tstd_Option_ac72a09a;
t_0 = k_std_str_trim_f3b21b62(a0.clone());
t_1 = __nm_bofu(((__nm_sblen(&*{t_0})) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_14 = k_strata_kernel_templates_line_problem_416253c7_k3eddbbec();
} else {
let mut t_7: Arc<dyn Fn(u32) -> u8>;
let mut t_8: u8;
let mut r_13: Tstd_Option_ac72a09a;
t_7 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_templates_line_problem_416253c7_l_4(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_8 = k_std_str_any_chars_0109a723_u(a0.clone(), t_7);
if (t_8) != 0 {
r_13 = k_strata_kernel_templates_line_problem_416253c7_k9faf65df();
} else {
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_12: Tstd_Option_ac72a09a;
t_9 = Big::S(998i64);
t_10 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_12 = k_strata_kernel_templates_line_problem_416253c7_k6fc69d73();
} else {
r_12 = k_strata_kernel_templates_line_problem_416253c7_ke852a63e();
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

fn k_strata_kernel_templates_line_problem_416253c7_k3eddbbec__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("is empty")))) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k3eddbbec() -> Tstd_Option_ac72a09a { __nm_konst(3279297275686951148u64, "k_strata_kernel_templates_line_problem_416253c7_k3eddbbec", k_strata_kernel_templates_line_problem_416253c7_k3eddbbec__nm_init) }

fn k_strata_kernel_templates_line_problem_416253c7_k6fc69d73__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("is longer than 998 bytes")))) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k6fc69d73() -> Tstd_Option_ac72a09a { __nm_konst(2481517174210335212u64, "k_strata_kernel_templates_line_problem_416253c7_k6fc69d73", k_strata_kernel_templates_line_problem_416253c7_k6fc69d73__nm_init) }

fn k_strata_kernel_templates_line_problem_416253c7_k9faf65df__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("has a line break")))) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k9faf65df() -> Tstd_Option_ac72a09a { __nm_konst(3198851456639603495u64, "k_strata_kernel_templates_line_problem_416253c7_k9faf65df", k_strata_kernel_templates_line_problem_416253c7_k9faf65df__nm_init) }

fn k_strata_kernel_templates_line_problem_416253c7_ke852a63e__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_ke852a63e() -> Tstd_Option_ac72a09a { __nm_konst(17262528475514070197u64, "k_strata_kernel_templates_line_problem_416253c7_ke852a63e", k_strata_kernel_templates_line_problem_416253c7_ke852a63e__nm_init) }

pub fn k_strata_kernel_templates_line_problem_416253c7_l_4(mut a0: u32) -> u8 {
let mut t_5: u8;
let mut t_6: u8;
t_5 = (((a0) == (13u32)) as u8);
t_6 = (((a0) == (10u32)) as u8);
return ((t_5) | (t_6));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_1: Arc<Vec<Tstrata_types_AutomationDef>>;
let mut r_3: Arc<Vec<Tstd_Tuple2_f132b38e>>;
let mut r_5: Arc<Vec<Tstd_Tuple2_07461b06>>;
let mut r_7: Arc<Vec<Tstd_Tuple2_e0dbabe7>>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_10: u64;
let mut t_11: u64;
let mut t_29: Arc<Vec<Arc<String>>>;
let mut t_31: u64;
let mut t_32: u64;
let mut t_40: Arc<Vec<Arc<String>>>;
let mut t_42: u64;
let mut t_43: u64;
let mut t_191: Arc<Vec<Arc<String>>>;
let mut t_193: u64;
let mut t_194: u64;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1 = k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_0: Tstd_Map_2d8a65c3;
v_0 = __f0.clone();
r_1 = k_std_map_values_e7ba4442(v_0);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_3 = k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866();
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_2: Tstd_Map_19a9c94d;
v_2 = __f0.clone();
r_3 = k_std_map_entries_b3d51411(v_2);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_5 = k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277();
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_4: Tstd_Map_6067714f;
v_4 = __f0.clone();
r_5 = k_std_map_entries_c50de35e(v_4);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_7 = k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2();
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_6: Tstd_Map_89c59361;
v_6 = __f0.clone();
r_7 = k_std_map_entries_7e9dbede(v_6);
}
_ => {
__nm_trap();
}
}
}
t_8 = a1;
t_10 = 0u64;
t_11 = (r_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_9: Tstd_Tuple2_e0dbabe7;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_TemplateId;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstd_Tuple2_c93ae201;
let mut t_18: Tstrata_types_StructuredBlocks;
let mut x_19: Arc<Vec<Arc<String>>>;
let mut r_22: u8;
let mut r_28: Arc<Vec<Arc<String>>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = r_7[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011();
t_14 = t_9.f_1.f_0.clone();
t_15 = k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c();
t_16 = t_9.f_1.f_1.clone();
t_17 = Tstd_Tuple2_c93ae201 { f_0: t_15, f_1: t_16 };
t_18 = t_9.f_1.f_2;
x_19 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), t_13, t_9.f_0.clone(), t_14, t_17, t_18.f_0, t_8);
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_22 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_20: Tstd_Map_6067714f;
let mut t_21: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_22 = k_std_map_has_ed48918e_u(t_21, v_20, t_9.f_0.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_22) != 0 {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
t_23 = k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1();
t_24 = t_9.f_0.f_0;
t_25 = k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_cat(t_23, &*{t_26});
r_28 = { let mut __t = x_19; let __v = t_27; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_28 = x_19;
}
t_8 = r_28;
t_10 = (t_10).wrapping_add(1u64);
}
t_29 = t_8;
t_31 = 0u64;
t_32 = (r_5.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_30: Tstd_Tuple2_07461b06;
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_TemplateId;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Tstd_Tuple2_c93ae201;
let mut t_39: Tstrata_types_StructuredBlocks;
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = r_5[__nm_ix(t_31)].clone();
t_34 = k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f();
t_35 = t_30.f_1.f_0.clone();
t_36 = k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4();
t_37 = t_30.f_1.f_1.clone();
t_38 = Tstd_Tuple2_c93ae201 { f_0: t_36, f_1: t_37 };
t_39 = t_30.f_1.f_2;
t_29 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), t_34, t_30.f_0, t_35, t_38, t_39.f_0, t_29);
t_31 = (t_31).wrapping_add(1u64);
}
t_40 = t_29;
t_42 = 0u64;
t_43 = (r_3.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_41: Tstd_Tuple2_f132b38e;
let mut t_45: Big;
let mut t_46: Arc<String>;
let mut t_47: Big;
let mut t_48: u8;
let mut r_190: Arc<Vec<Arc<String>>>;
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = r_3[__nm_ix(t_42)].clone();
t_45 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_46 = t_41.f_1.f_2.clone();
t_47 = __nm_bofu(((__nm_sblen(&*{t_46})) as u128));
t_48 = __nm_blt(t_45, t_47);
if (t_48) != 0 {
r_190 = k_strata_kernel_templates_problems_ca8fa7cd_u_o0(t_41, t_40);
} else {
r_190 = k_strata_kernel_templates_problems_ca8fa7cd_u_o1(t_41, t_40);
}
t_40 = r_190;
t_42 = (t_42).wrapping_add(1u64);
}
t_191 = t_40;
t_193 = 0u64;
t_194 = (r_1.len() as u64);
'l_L_195: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_192: Tstrata_types_AutomationDef;
let mut t_196: Arc<Vec<Tstd_Tuple2_f4f1e80d>>;
let mut t_197: Arc<Vec<Arc<String>>>;
let mut t_199: u64;
let mut t_200: u64;
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
t_192 = r_1[__nm_ix(t_193)].clone();
t_196 = k_std_map_entries_34121954(t_192.f_5.clone());
t_197 = t_191;
t_199 = 0u64;
t_200 = (t_196.len() as u64);
'l_L_201: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_198: Tstd_Tuple2_f4f1e80d;
let mut t_202: Tstrata_types_AutomationStep;
let mut r_377: Arc<Vec<Arc<String>>>;
if ((((t_199) >= (t_200)) as u8)) != 0 {
break 'l_L_201;
} else {
}
t_198 = t_196[__nm_ix(t_199)].clone();
t_202 = t_198.f_1.f_0.clone();
{ let __nm_s = t_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
let mut v_214: Tstrata_types_TemplateId;
v_214 = __f0;
r_377 = k_strata_kernel_templates_problems_ca8fa7cd_u_o2(a0.clone(), v_214, t_192.clone(), t_198, t_197);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_262: Tstrata_types_TemplateId;
v_262 = __f0;
r_377 = k_strata_kernel_templates_problems_ca8fa7cd_u_o3(a0.clone(), v_262, t_192.clone(), t_198, t_197);
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_310: Tstrata_types_TemplateId;
v_310 = __f1;
r_377 = k_strata_kernel_templates_problems_ca8fa7cd_u_o4(a0.clone(), v_310, t_192.clone(), t_198, t_197);
}
_ => {
r_377 = t_197;
}
}
}
t_197 = r_377;
t_199 = (t_199).wrapping_add(1u64);
}
t_191 = t_197;
t_193 = (t_193).wrapping_add(1u64);
}
return t_191;
}

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1__nm_init() -> Arc<String> {
return Arc::new(String::from("template "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1() -> Arc<String> { __nm_konst(3993664658064521135u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1", k_strata_kernel_templates_problems_ca8fa7cd_u_k0a879ab1__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80__nm_init() -> Arc<String> {
return Arc::new(String::from(": the fallback is longer than "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80() -> Arc<String> { __nm_konst(14826489754325381358u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80", k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277__nm_init() -> Arc<Vec<Tstd_Tuple2_07461b06>> {
return Arc::new(Vec::<Tstd_Tuple2_07461b06>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277() -> Arc<Vec<Tstd_Tuple2_07461b06>> { __nm_konst(6373543006696383512u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277", k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011__nm_init() -> Arc<String> {
return Arc::new(String::from("mail"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011() -> Arc<String> { __nm_konst(11295809861752038153u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011", k_strata_kernel_templates_problems_ca8fa7cd_u_k35a98011__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f__nm_init() -> Arc<String> {
return Arc::new(String::from("notice"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f() -> Arc<String> { __nm_konst(3270614382950879979u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f", k_strata_kernel_templates_problems_ca8fa7cd_u_k39fb133f__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb() -> Arc<String> { __nm_konst(1361103960468159168u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb", k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f() -> Arc<String> { __nm_konst(16474834880220828124u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f", k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866__nm_init() -> Arc<Vec<Tstd_Tuple2_f132b38e>> {
return Arc::new(Vec::<Tstd_Tuple2_f132b38e>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866() -> Arc<Vec<Tstd_Tuple2_f132b38e>> { __nm_konst(11375167359326630537u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866", k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2__nm_init() -> Arc<String> {
return Arc::new(String::from(": is stored under another name, "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2() -> Arc<String> { __nm_konst(9342833142290456403u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2", k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e__nm_init() -> Arc<String> {
return Arc::new(String::from("token "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e() -> Arc<String> { __nm_konst(4714852509417533921u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e", k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f__nm_init() -> Arc<String> {
return Arc::new(String::from(": creates a notice from the mail template "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f() -> Arc<String> { __nm_konst(65172564755409591u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f", k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab__nm_init() -> Arc<String> {
return Arc::new(String::from(": is both a mail template and a notice template"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab() -> Arc<String> { __nm_konst(17873346563891979845u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab", k_strata_kernel_templates_problems_ca8fa7cd_u_k8dafc9ab__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4() -> Arc<String> { __nm_konst(1403165408458112078u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4", k_strata_kernel_templates_problems_ca8fa7cd_u_ka6a565e4__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b__nm_init() -> Arc<String> {
return Arc::new(String::from(": sends the notice template "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b() -> Arc<String> { __nm_konst(10634418965804328744u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b", k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081() -> Arc<String> { __nm_konst(7866603369032132832u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081", k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea__nm_init() -> Arc<String> {
return Arc::new(String::from(" as mail"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea() -> Arc<String> { __nm_konst(6602820749337335598u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea", k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2__nm_init() -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> {
return Arc::new(Vec::<Tstd_Tuple2_e0dbabe7>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2() -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> { __nm_konst(11287415860027139651u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2", k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d__nm_init() -> Arc<Vec<Tstrata_types_AutomationDef>> {
return Arc::new(Vec::<Tstrata_types_AutomationDef>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d() -> Arc<Vec<Tstrata_types_AutomationDef>> { __nm_konst(1596463199577415286u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d", k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c__nm_init() -> Arc<String> {
return Arc::new(String::from("subject"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c() -> Arc<String> { __nm_konst(7260733191454905489u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c", k_strata_kernel_templates_problems_ca8fa7cd_u_kd061921c__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5__nm_init() -> Arc<String> {
return Arc::new(String::from(": expression: "));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5() -> Arc<String> { __nm_konst(17503732913253750007u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5", k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5__nm_init) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812__nm_init() -> Arc<String> {
return Arc::new(String::from(": the name is lower-case letters, digits and underscores, beginning with a letter"));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812() -> Arc<String> { __nm_konst(9141932201550158195u64, "k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812", k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812__nm_init) }

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o0(mut t_41: Tstd_Tuple2_f132b38e, mut t_40: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_49: Tstrata_types_Expression;
let mut t_50: Tstrata_types_Result_51e0da99;
let mut r_114: Arc<Vec<Arc<String>>>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Big;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut r_190: Arc<Vec<Arc<String>>>;
t_49 = t_41.f_1.f_1.clone();
t_50 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_49.f_0);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut t_52: Arc<String>;
let mut t_53: u8;
let mut t_54: u8;
let mut r_79: Arc<Vec<Arc<String>>>;
t_52 = t_41.f_1.f_0.clone();
t_53 = k_strata_kernel_templates_is_name_127d28c7(t_52);
t_54 = ((t_53) ^ (1u8));
if (t_54) != 0 {
let mut t_55: Arc<String>;
let mut t_56: u8;
let mut t_57: u8;
let mut r_64: Arc<Vec<Arc<String>>>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
t_55 = t_41.f_1.f_0.clone();
t_56 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_55});
t_57 = ((t_56) ^ (1u8));
if (t_57) != 0 {
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
t_58 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_59 = __nm_cat(t_58, &*{t_41.f_0.clone()});
t_60 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_61 = t_41.f_1.f_0;
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_59, &*{t_62});
r_64 = { let mut __t = t_40; let __v = t_63; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_64 = t_40;
}
t_65 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_66 = __nm_cat(t_65, &*{t_41.f_0.clone()});
t_67 = k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812();
t_68 = __nm_cat(t_66, &*{t_67});
r_79 = { let mut __t = r_64; let __v = t_68; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_69: Arc<String>;
let mut t_70: u8;
let mut t_71: u8;
let mut r_78: Arc<Vec<Arc<String>>>;
t_69 = t_41.f_1.f_0.clone();
t_70 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_69});
t_71 = ((t_70) ^ (1u8));
if (t_71) != 0 {
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
t_72 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_73 = __nm_cat(t_72, &*{t_41.f_0.clone()});
t_74 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_75 = t_41.f_1.f_0;
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_73, &*{t_76});
r_78 = { let mut __t = t_40; let __v = t_77; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_78 = t_40;
}
r_79 = r_78;
}
r_114 = r_79;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: u8;
let mut t_83: u8;
let mut r_108: Arc<Vec<Arc<String>>>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
v_80 = __f0;
t_81 = t_41.f_1.f_0.clone();
t_82 = k_strata_kernel_templates_is_name_127d28c7(t_81);
t_83 = ((t_82) ^ (1u8));
if (t_83) != 0 {
let mut t_84: Arc<String>;
let mut t_85: u8;
let mut t_86: u8;
let mut r_93: Arc<Vec<Arc<String>>>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
t_84 = t_41.f_1.f_0.clone();
t_85 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_84});
t_86 = ((t_85) ^ (1u8));
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
t_87 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_88 = __nm_cat(t_87, &*{t_41.f_0.clone()});
t_89 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_90 = t_41.f_1.f_0;
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = __nm_cat(t_88, &*{t_91});
r_93 = { let mut __t = t_40; let __v = t_92; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_93 = t_40;
}
t_94 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_95 = __nm_cat(t_94, &*{t_41.f_0.clone()});
t_96 = k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812();
t_97 = __nm_cat(t_95, &*{t_96});
r_108 = { let mut __t = r_93; let __v = t_97; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_98: Arc<String>;
let mut t_99: u8;
let mut t_100: u8;
let mut r_107: Arc<Vec<Arc<String>>>;
t_98 = t_41.f_1.f_0.clone();
t_99 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_98});
t_100 = ((t_99) ^ (1u8));
if (t_100) != 0 {
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
t_101 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_102 = __nm_cat(t_101, &*{t_41.f_0.clone()});
t_103 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_104 = t_41.f_1.f_0;
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = __nm_cat(t_102, &*{t_105});
r_107 = { let mut __t = t_40; let __v = t_106; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_107 = t_40;
}
r_108 = r_107;
}
t_109 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_110 = __nm_cat(t_109, &*{t_41.f_0.clone()});
t_111 = k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5();
t_112 = __nm_cat(t_111, &*{v_80});
t_113 = __nm_cat(t_110, &*{t_112});
r_114 = { let mut __t = r_108; let __v = t_113; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_115 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_116 = __nm_cat(t_115, &*{t_41.f_0});
t_117 = k_strata_kernel_templates_problems_ca8fa7cd_u_k11aa2b80();
t_118 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_119 = __nm_bdec(t_118);
t_120 = k_strata_kernel_templates_problems_ca8fa7cd_u_k4b8a613f();
t_121 = __nm_cat(t_119, &*{t_120});
t_122 = __nm_cat(t_117, &*{t_121});
t_123 = __nm_cat(t_116, &*{t_122});
r_190 = { let mut __t = r_114; let __v = t_123; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
return r_190;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o1(mut t_41: Tstd_Tuple2_f132b38e, mut t_40: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_124: Tstrata_types_Expression;
let mut t_125: Tstrata_types_Result_51e0da99;
let mut r_189: Arc<Vec<Arc<String>>>;
let mut r_190: Arc<Vec<Arc<String>>>;
t_124 = t_41.f_1.f_1.clone();
t_125 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_124.f_0);
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut t_127: Arc<String>;
let mut t_128: u8;
let mut t_129: u8;
let mut r_154: Arc<Vec<Arc<String>>>;
t_127 = t_41.f_1.f_0.clone();
t_128 = k_strata_kernel_templates_is_name_127d28c7(t_127);
t_129 = ((t_128) ^ (1u8));
if (t_129) != 0 {
let mut t_130: Arc<String>;
let mut t_131: u8;
let mut t_132: u8;
let mut r_139: Arc<Vec<Arc<String>>>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
t_130 = t_41.f_1.f_0.clone();
t_131 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_130});
t_132 = ((t_131) ^ (1u8));
if (t_132) != 0 {
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
t_133 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_134 = __nm_cat(t_133, &*{t_41.f_0.clone()});
t_135 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_136 = t_41.f_1.f_0;
t_137 = __nm_cat(t_135, &*{t_136});
t_138 = __nm_cat(t_134, &*{t_137});
r_139 = { let mut __t = t_40; let __v = t_138; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_139 = t_40;
}
t_140 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_141 = __nm_cat(t_140, &*{t_41.f_0});
t_142 = k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812();
t_143 = __nm_cat(t_141, &*{t_142});
r_154 = { let mut __t = r_139; let __v = t_143; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_144: Arc<String>;
let mut t_145: u8;
let mut t_146: u8;
let mut r_153: Arc<Vec<Arc<String>>>;
t_144 = t_41.f_1.f_0.clone();
t_145 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_144});
t_146 = ((t_145) ^ (1u8));
if (t_146) != 0 {
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
t_147 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_148 = __nm_cat(t_147, &*{t_41.f_0});
t_149 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_150 = t_41.f_1.f_0;
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = __nm_cat(t_148, &*{t_151});
r_153 = { let mut __t = t_40; let __v = t_152; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_153 = t_40;
}
r_154 = r_153;
}
r_189 = r_154;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: u8;
let mut t_158: u8;
let mut r_183: Arc<Vec<Arc<String>>>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
v_155 = __f0;
t_156 = t_41.f_1.f_0.clone();
t_157 = k_strata_kernel_templates_is_name_127d28c7(t_156);
t_158 = ((t_157) ^ (1u8));
if (t_158) != 0 {
let mut t_159: Arc<String>;
let mut t_160: u8;
let mut t_161: u8;
let mut r_168: Arc<Vec<Arc<String>>>;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
t_159 = t_41.f_1.f_0.clone();
t_160 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_159});
t_161 = ((t_160) ^ (1u8));
if (t_161) != 0 {
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
t_162 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_163 = __nm_cat(t_162, &*{t_41.f_0.clone()});
t_164 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_165 = t_41.f_1.f_0;
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = __nm_cat(t_163, &*{t_166});
r_168 = { let mut __t = t_40; let __v = t_167; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_168 = t_40;
}
t_169 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_170 = __nm_cat(t_169, &*{t_41.f_0.clone()});
t_171 = k_strata_kernel_templates_problems_ca8fa7cd_u_kecdc1812();
t_172 = __nm_cat(t_170, &*{t_171});
r_183 = { let mut __t = r_168; let __v = t_172; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_173: Arc<String>;
let mut t_174: u8;
let mut t_175: u8;
let mut r_182: Arc<Vec<Arc<String>>>;
t_173 = t_41.f_1.f_0.clone();
t_174 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_173});
t_175 = ((t_174) ^ (1u8));
if (t_175) != 0 {
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
t_176 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_177 = __nm_cat(t_176, &*{t_41.f_0.clone()});
t_178 = k_strata_kernel_templates_problems_ca8fa7cd_u_k722b42d2();
t_179 = t_41.f_1.f_0;
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = __nm_cat(t_177, &*{t_180});
r_182 = { let mut __t = t_40; let __v = t_181; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_182 = t_40;
}
r_183 = r_182;
}
t_184 = k_strata_kernel_templates_problems_ca8fa7cd_u_k76fdfc5e();
t_185 = __nm_cat(t_184, &*{t_41.f_0});
t_186 = k_strata_kernel_templates_problems_ca8fa7cd_u_ke02f97b5();
t_187 = __nm_cat(t_186, &*{v_155});
t_188 = __nm_cat(t_185, &*{t_187});
r_189 = { let mut __t = r_183; let __v = t_188; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
return r_190;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o2(mut a0: Tstrata_types_TenantSchema, mut v_214: Tstrata_types_TemplateId, mut t_192: Tstrata_types_AutomationDef, mut t_198: Tstd_Tuple2_f4f1e80d, mut t_197: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_221: u8;
let mut r_224: u8;
let mut t_225: u8;
let mut t_226: u8;
let mut t_227: u8;
let mut r_261: Arc<Vec<Arc<String>>>;
let mut r_377: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_221 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_219: Tstd_Map_6067714f;
let mut t_220: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_219 = __f0.clone();
t_220 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_221 = k_std_map_has_ed48918e_u(t_220, v_219, v_214.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_224 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_222: Tstd_Map_89c59361;
let mut t_223: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_222 = __f0.clone();
t_223 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_224 = k_std_map_has_5bd37e71_u(t_223, v_222, v_214.clone());
}
_ => {
__nm_trap();
}
}
}
t_225 = ((r_224) ^ (1u8));
t_226 = ((r_221) & (t_225));
t_227 = ((1u8) & (t_226));
if (t_227) != 0 {
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
t_228 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_229 = t_192.f_0.f_0;
t_230 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_231 = t_198.f_0.f_0;
t_232 = __nm_cat(t_230, &*{t_231});
t_233 = __nm_cat(t_229, &*{t_232});
t_234 = __nm_cat(t_228, &*{t_233});
t_235 = k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b();
t_236 = k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea();
t_237 = __nm_cat(v_214.f_0, &*{t_236});
t_238 = __nm_cat(t_235, &*{t_237});
t_239 = __nm_cat(t_234, &*{t_238});
r_261 = { let mut __t = t_197; let __v = t_239; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_240: u8;
let mut r_243: u8;
let mut r_246: u8;
let mut t_247: u8;
let mut t_248: u8;
let mut t_249: u8;
let mut r_260: Arc<Vec<Arc<String>>>;
t_240 = ((1u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_243 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_241: Tstd_Map_89c59361;
let mut t_242: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_241 = __f0;
t_242 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_243 = k_std_map_has_5bd37e71_u(t_242, v_241, v_214.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_246 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_244: Tstd_Map_6067714f;
let mut t_245: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_244 = __f0;
t_245 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_246 = k_std_map_has_ed48918e_u(t_245, v_244, v_214.clone());
}
_ => {
__nm_trap();
}
}
}
t_247 = ((r_246) ^ (1u8));
t_248 = ((r_243) & (t_247));
t_249 = ((t_240) & (t_248));
if (t_249) != 0 {
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_252: Arc<String>;
let mut t_253: Arc<String>;
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
let mut t_256: Arc<String>;
let mut t_257: Arc<String>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
t_250 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_251 = t_192.f_0.f_0;
t_252 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_253 = t_198.f_0.f_0;
t_254 = __nm_cat(t_252, &*{t_253});
t_255 = __nm_cat(t_251, &*{t_254});
t_256 = __nm_cat(t_250, &*{t_255});
t_257 = k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f();
t_258 = __nm_cat(t_257, &*{v_214.f_0});
t_259 = __nm_cat(t_256, &*{t_258});
r_260 = { let mut __t = t_197; let __v = t_259; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_260 = t_197;
}
r_261 = r_260;
}
r_377 = r_261;
return r_377;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o3(mut a0: Tstrata_types_TenantSchema, mut v_262: Tstrata_types_TemplateId, mut t_192: Tstrata_types_AutomationDef, mut t_198: Tstd_Tuple2_f4f1e80d, mut t_197: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_268: u8;
let mut r_271: u8;
let mut t_272: u8;
let mut t_273: u8;
let mut t_274: u8;
let mut r_308: Arc<Vec<Arc<String>>>;
let mut r_377: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_268 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_266: Tstd_Map_6067714f;
let mut t_267: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_266 = __f0.clone();
t_267 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_268 = k_std_map_has_ed48918e_u(t_267, v_266, v_262.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_271 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_269: Tstd_Map_89c59361;
let mut t_270: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_269 = __f0.clone();
t_270 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_271 = k_std_map_has_5bd37e71_u(t_270, v_269, v_262.clone());
}
_ => {
__nm_trap();
}
}
}
t_272 = ((r_271) ^ (1u8));
t_273 = ((r_268) & (t_272));
t_274 = ((0u8) & (t_273));
if (t_274) != 0 {
let mut t_275: Arc<String>;
let mut t_276: Arc<String>;
let mut t_277: Arc<String>;
let mut t_278: Arc<String>;
let mut t_279: Arc<String>;
let mut t_280: Arc<String>;
let mut t_281: Arc<String>;
let mut t_282: Arc<String>;
let mut t_283: Arc<String>;
let mut t_284: Arc<String>;
let mut t_285: Arc<String>;
let mut t_286: Arc<String>;
t_275 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_276 = t_192.f_0.f_0;
t_277 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_278 = t_198.f_0.f_0;
t_279 = __nm_cat(t_277, &*{t_278});
t_280 = __nm_cat(t_276, &*{t_279});
t_281 = __nm_cat(t_275, &*{t_280});
t_282 = k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b();
t_283 = k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea();
t_284 = __nm_cat(v_262.f_0, &*{t_283});
t_285 = __nm_cat(t_282, &*{t_284});
t_286 = __nm_cat(t_281, &*{t_285});
r_308 = { let mut __t = t_197; let __v = t_286; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_287: u8;
let mut r_290: u8;
let mut r_293: u8;
let mut t_294: u8;
let mut t_295: u8;
let mut t_296: u8;
let mut r_307: Arc<Vec<Arc<String>>>;
t_287 = ((0u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_290 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_288: Tstd_Map_89c59361;
let mut t_289: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_288 = __f0;
t_289 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_290 = k_std_map_has_5bd37e71_u(t_289, v_288, v_262.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_293 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_291: Tstd_Map_6067714f;
let mut t_292: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_291 = __f0;
t_292 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_293 = k_std_map_has_ed48918e_u(t_292, v_291, v_262.clone());
}
_ => {
__nm_trap();
}
}
}
t_294 = ((r_293) ^ (1u8));
t_295 = ((r_290) & (t_294));
t_296 = ((t_287) & (t_295));
if (t_296) != 0 {
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Arc<String>;
t_297 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_298 = t_192.f_0.f_0;
t_299 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_300 = t_198.f_0.f_0;
t_301 = __nm_cat(t_299, &*{t_300});
t_302 = __nm_cat(t_298, &*{t_301});
t_303 = __nm_cat(t_297, &*{t_302});
t_304 = k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f();
t_305 = __nm_cat(t_304, &*{v_262.f_0});
t_306 = __nm_cat(t_303, &*{t_305});
r_307 = { let mut __t = t_197; let __v = t_306; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_307 = t_197;
}
r_308 = r_307;
}
r_377 = r_308;
return r_377;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o4(mut a0: Tstrata_types_TenantSchema, mut v_310: Tstrata_types_TemplateId, mut t_192: Tstrata_types_AutomationDef, mut t_198: Tstd_Tuple2_f4f1e80d, mut t_197: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_318: u8;
let mut r_321: u8;
let mut t_322: u8;
let mut t_323: u8;
let mut t_324: u8;
let mut r_358: Arc<Vec<Arc<String>>>;
let mut r_377: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_318 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_316: Tstd_Map_6067714f;
let mut t_317: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_316 = __f0.clone();
t_317 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_318 = k_std_map_has_ed48918e_u(t_317, v_316, v_310.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_321 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_319: Tstd_Map_89c59361;
let mut t_320: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_319 = __f0.clone();
t_320 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_321 = k_std_map_has_5bd37e71_u(t_320, v_319, v_310.clone());
}
_ => {
__nm_trap();
}
}
}
t_322 = ((r_321) ^ (1u8));
t_323 = ((r_318) & (t_322));
t_324 = ((1u8) & (t_323));
if (t_324) != 0 {
let mut t_325: Arc<String>;
let mut t_326: Arc<String>;
let mut t_327: Arc<String>;
let mut t_328: Arc<String>;
let mut t_329: Arc<String>;
let mut t_330: Arc<String>;
let mut t_331: Arc<String>;
let mut t_332: Arc<String>;
let mut t_333: Arc<String>;
let mut t_334: Arc<String>;
let mut t_335: Arc<String>;
let mut t_336: Arc<String>;
t_325 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_326 = t_192.f_0.f_0;
t_327 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_328 = t_198.f_0.f_0;
t_329 = __nm_cat(t_327, &*{t_328});
t_330 = __nm_cat(t_326, &*{t_329});
t_331 = __nm_cat(t_325, &*{t_330});
t_332 = k_strata_kernel_templates_problems_ca8fa7cd_u_kb70f721b();
t_333 = k_strata_kernel_templates_problems_ca8fa7cd_u_kbfb057ea();
t_334 = __nm_cat(v_310.f_0, &*{t_333});
t_335 = __nm_cat(t_332, &*{t_334});
t_336 = __nm_cat(t_331, &*{t_335});
r_358 = { let mut __t = t_197; let __v = t_336; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_337: u8;
let mut r_340: u8;
let mut r_343: u8;
let mut t_344: u8;
let mut t_345: u8;
let mut t_346: u8;
let mut r_357: Arc<Vec<Arc<String>>>;
t_337 = ((1u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_340 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_338: Tstd_Map_89c59361;
let mut t_339: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_338 = __f0;
t_339 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_340 = k_std_map_has_5bd37e71_u(t_339, v_338, v_310.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_343 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_341: Tstd_Map_6067714f;
let mut t_342: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_341 = __f0;
t_342 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_343 = k_std_map_has_ed48918e_u(t_342, v_341, v_310.clone());
}
_ => {
__nm_trap();
}
}
}
t_344 = ((r_343) ^ (1u8));
t_345 = ((r_340) & (t_344));
t_346 = ((t_337) & (t_345));
if (t_346) != 0 {
let mut t_347: Arc<String>;
let mut t_348: Arc<String>;
let mut t_349: Arc<String>;
let mut t_350: Arc<String>;
let mut t_351: Arc<String>;
let mut t_352: Arc<String>;
let mut t_353: Arc<String>;
let mut t_354: Arc<String>;
let mut t_355: Arc<String>;
let mut t_356: Arc<String>;
t_347 = k_strata_kernel_templates_problems_ca8fa7cd_u_kba3b1081();
t_348 = t_192.f_0.f_0;
t_349 = k_strata_kernel_templates_problems_ca8fa7cd_u_k3f4233eb();
t_350 = t_198.f_0.f_0;
t_351 = __nm_cat(t_349, &*{t_350});
t_352 = __nm_cat(t_348, &*{t_351});
t_353 = __nm_cat(t_347, &*{t_352});
t_354 = k_strata_kernel_templates_problems_ca8fa7cd_u_k7b6f064f();
t_355 = __nm_cat(t_354, &*{v_310.f_0});
t_356 = __nm_cat(t_353, &*{t_355});
r_357 = { let mut __t = t_197; let __v = t_356; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_357 = t_197;
}
r_358 = r_357;
}
r_377 = r_358;
return r_377;
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_TemplateId, mut a3: Tstrata_types_TemplateId, mut a4: Tstd_Tuple2_c93ae201, mut a5: Arc<String>, mut a6: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Tstrata_kernel_blocks_Analysis;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut r_65: Arc<Vec<Arc<String>>>;
let mut t_66: Arc<Vec<Arc<String>>>;
let mut t_68: u64;
let mut t_69: u64;
let mut t_77: Arc<Vec<Arc<String>>>;
let mut t_79: u64;
let mut t_80: u64;
x_0 = k_strata_kernel_blocks_analyse_7967b7b1(a5);
t_1 = k_std_set_elements_d9bfcab4(x_0.f_1);
t_2 = k_strata_kernel_templates_line_problem_416253c7(a4.f_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_65 = k_strata_kernel_templates_template_problem_e0a49b13_u_o0(a3, a2.clone(), a1.clone(), a6);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_65 = k_strata_kernel_templates_template_problem_e0a49b13_u_o1(a3, a2.clone(), a1.clone(), a6, v_29, a4);
}
_ => {
__nm_trap();
}
}
}
t_66 = r_65;
t_68 = 0u64;
t_69 = (x_0.f_0.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.templates.template_problems");
let mut t_67: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = x_0.f_0[__nm_ix(t_68)].clone();
t_71 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_72 = __nm_cat(t_71, &*{a2.f_0.clone()});
t_73 = __nm_cat(a1.clone(), &*{t_72});
t_74 = k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb();
t_75 = __nm_cat(t_74, &*{t_67});
t_76 = __nm_cat(t_73, &*{t_75});
{ let __v = t_76; __nm_push("strata.kernel.templates.template_problems", &mut t_66, __v); }
t_68 = (t_68).wrapping_add(1u64);
}
t_77 = t_66;
t_79 = 0u64;
t_80 = (t_1.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.templates.template_problems");
let mut t_78: Arc<String>;
let mut r_84: u8;
let mut t_85: u8;
let mut r_94: Arc<Vec<Arc<String>>>;
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = t_1[__nm_ix(t_79)].clone();
{ let __nm_s = a0.f_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_84 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_82: Tstd_Map_19a9c94d;
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_82 = __f0.clone();
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_84 = k_std_map_has_e04d1dcc_u(t_83, v_82, t_78.clone());
}
_ => {
__nm_trap();
}
}
}
t_85 = ((r_84) ^ (1u8));
if (t_85) != 0 {
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
t_86 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_87 = __nm_cat(t_86, &*{a2.f_0.clone()});
t_88 = __nm_cat(a1.clone(), &*{t_87});
t_89 = k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593();
t_90 = k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d();
t_91 = __nm_cat(t_78, &*{t_90});
t_92 = __nm_cat(t_89, &*{t_91});
t_93 = __nm_cat(t_88, &*{t_92});
r_94 = { let mut __t = t_77; let __v = t_93; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_94 = t_77;
}
t_77 = r_94;
t_79 = (t_79).wrapping_add(1u64);
}
return t_77;
}

fn k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8() -> Arc<String> { __nm_konst(8573100545199821740u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8", k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0__nm_init() -> Arc<String> {
return Arc::new(String::from(": the "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0() -> Arc<String> { __nm_konst(18352944686841301984u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0", k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8__nm_init() -> Arc<String> {
return Arc::new(String::from(": is stored under another id, "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8() -> Arc<String> { __nm_konst(2528632934866145018u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8", k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14__nm_init() -> Arc<String> {
return Arc::new(String::from(" template "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14() -> Arc<String> { __nm_konst(14540407481279769460u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14", k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956__nm_init() -> Arc<String> {
return Arc::new(String::from(": the id is lower-case letters, digits and underscores, beginning with a letter"));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956() -> Arc<String> { __nm_konst(15077215817711039638u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956", k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d() -> Arc<String> { __nm_konst(10047070336690684134u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d", k_strata_kernel_templates_template_problem_e0a49b13_u_ka4fcc78d__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb__nm_init() -> Arc<String> {
return Arc::new(String::from(": the body "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb() -> Arc<String> { __nm_konst(15430602505756929648u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb", k_strata_kernel_templates_template_problem_e0a49b13_u_kcef139eb__nm_init) }

fn k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593__nm_init() -> Arc<String> {
return Arc::new(String::from(": the body places the token "));
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593() -> Arc<String> { __nm_konst(12031190952541214350u64, "k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593", k_strata_kernel_templates_template_problem_e0a49b13_u_kd9d3c593__nm_init) }

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_o0(mut a3: Tstrata_types_TemplateId, mut a2: Tstrata_types_TemplateId, mut a1: Arc<String>, mut a6: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_3: u8;
let mut t_4: u8;
let mut r_28: Arc<Vec<Arc<String>>>;
let mut r_65: Arc<Vec<Arc<String>>>;
t_3 = k_strata_kernel_templates_is_name_127d28c7(a3.f_0.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
let mut t_5: u8;
let mut t_6: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_5 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_7 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_8 = __nm_cat(t_7, &*{a2.f_0.clone()});
t_9 = __nm_cat(a1.clone(), &*{t_8});
t_10 = k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8();
t_11 = __nm_cat(t_10, &*{a3.f_0});
t_12 = __nm_cat(t_9, &*{t_11});
r_13 = { let mut __t = a6; let __v = t_12; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_13 = a6;
}
t_14 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_15 = __nm_cat(t_14, &*{a2.f_0});
t_16 = __nm_cat(a1, &*{t_15});
t_17 = k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956();
t_18 = __nm_cat(t_16, &*{t_17});
r_28 = { let mut __t = r_13; let __v = t_18; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
let mut t_19: u8;
let mut t_20: u8;
let mut r_27: Arc<Vec<Arc<String>>>;
t_19 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_20 = ((t_19) ^ (1u8));
if (t_20) != 0 {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_21 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_22 = __nm_cat(t_21, &*{a2.f_0});
t_23 = __nm_cat(a1, &*{t_22});
t_24 = k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8();
t_25 = __nm_cat(t_24, &*{a3.f_0});
t_26 = __nm_cat(t_23, &*{t_25});
r_27 = { let mut __t = a6; let __v = t_26; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_27 = a6;
}
r_28 = r_27;
}
r_65 = r_28;
return r_65;
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u_o1(mut a3: Tstrata_types_TemplateId, mut a2: Tstrata_types_TemplateId, mut a1: Arc<String>, mut a6: Arc<Vec<Arc<String>>>, mut v_29: Arc<String>, mut a4: Tstd_Tuple2_c93ae201) -> Arc<Vec<Arc<String>>> {
let mut t_30: u8;
let mut t_31: u8;
let mut r_55: Arc<Vec<Arc<String>>>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut r_65: Arc<Vec<Arc<String>>>;
t_30 = k_strata_kernel_templates_is_name_127d28c7(a3.f_0.clone());
t_31 = ((t_30) ^ (1u8));
if (t_31) != 0 {
let mut t_32: u8;
let mut t_33: u8;
let mut r_40: Arc<Vec<Arc<String>>>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_32 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_33 = ((t_32) ^ (1u8));
if (t_33) != 0 {
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_34 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_35 = __nm_cat(t_34, &*{a2.f_0.clone()});
t_36 = __nm_cat(a1.clone(), &*{t_35});
t_37 = k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8();
t_38 = __nm_cat(t_37, &*{a3.f_0});
t_39 = __nm_cat(t_36, &*{t_38});
r_40 = { let mut __t = a6; let __v = t_39; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_40 = a6;
}
t_41 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_42 = __nm_cat(t_41, &*{a2.f_0.clone()});
t_43 = __nm_cat(a1.clone(), &*{t_42});
t_44 = k_strata_kernel_templates_template_problem_e0a49b13_u_ka0ac3956();
t_45 = __nm_cat(t_43, &*{t_44});
r_55 = { let mut __t = r_40; let __v = t_45; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
let mut t_46: u8;
let mut t_47: u8;
let mut r_54: Arc<Vec<Arc<String>>>;
t_46 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_47 = ((t_46) ^ (1u8));
if (t_47) != 0 {
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
t_48 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_49 = __nm_cat(t_48, &*{a2.f_0.clone()});
t_50 = __nm_cat(a1.clone(), &*{t_49});
t_51 = k_strata_kernel_templates_template_problem_e0a49b13_u_k59196bf8();
t_52 = __nm_cat(t_51, &*{a3.f_0});
t_53 = __nm_cat(t_50, &*{t_52});
r_54 = { let mut __t = a6; let __v = t_53; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_54 = a6;
}
r_55 = r_54;
}
t_56 = k_strata_kernel_templates_template_problem_e0a49b13_u_k99b1ec14();
t_57 = __nm_cat(t_56, &*{a2.f_0});
t_58 = __nm_cat(a1, &*{t_57});
t_59 = k_strata_kernel_templates_template_problem_e0a49b13_u_k5247bac0();
t_60 = k_strata_kernel_templates_template_problem_e0a49b13_u_k1e979fe8();
t_61 = __nm_cat(t_60, &*{v_29});
t_62 = __nm_cat(a4.f_0, &*{t_61});
t_63 = __nm_cat(t_59, &*{t_62});
t_64 = __nm_cat(t_58, &*{t_63});
r_65 = { let mut __t = r_55; let __v = t_64; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
return r_65;
}


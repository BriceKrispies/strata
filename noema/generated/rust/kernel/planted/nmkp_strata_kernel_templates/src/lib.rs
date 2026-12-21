#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_blocks::*;
use nmkp_strata_kernel_debug_cyc::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_templates_apply_4ca7377d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut r_331: Tstd_Tuple2_19b4253f;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
let mut v_186: Tstrata_types_MailTemplateDecl;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Tstrata_types_Result_bf59562b;
let mut t_190: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut r_192: Tstd_Map_89c59361;
let mut t_193: Tstd_Map_89c59361;
let mut t_194: Tstd_Option_4aadd276;
let mut t_195: Tstrata_types_TenantSchema;
v_186 = __f0.clone();
t_187 = v_186.f_0.f_0.clone();
t_188 = __nm_cat(__nm_t22c118f9515e76a3(), &*{t_187});
t_189 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_188)) };
t_190 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_192 = k_std_map_empty_35cc26e1();
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_191: Tstd_Map_89c59361;
v_191 = __f0;
r_192 = v_191;
}
_ => {
__nm_trap();
}
}
}
t_193 = k_std_map_insert_bce1e17f_u(t_190, r_192, v_186.f_0.clone(), v_186.clone());
t_194 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C1(t_193)) };
t_195 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: t_194, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_331 = Tstd_Tuple2_19b4253f { f_0: t_189, f_1: t_195 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
let mut v_196: Tstrata_types_TemplateId;
let mut r_199: u8;
let mut r_202: Tstrata_types_Result_bf59562b;
let mut r_210: Tstd_Option_4aadd276;
let mut t_211: Tstrata_types_TenantSchema;
v_196 = __f0.clone();
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_199 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_197: Tstd_Map_89c59361;
let mut t_198: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_197 = __f0.clone();
t_198 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_199 = k_std_map_has_5bd37e71_u(t_198, v_197, v_196.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_199) != 0 {
let mut t_200: Arc<String>;
t_200 = __nm_cat(__nm_t9ef0d91e454cd8e5(), &*{v_196.f_0.as_str()});
r_202 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_200)) };
} else {
let mut t_201: Arc<String>;
t_201 = __nm_cat(__nm_t9a15f0fff523dce8(), &*{v_196.f_0.as_str()});
r_202 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_201)) };
}
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_210 = __nm_c6db9c85a602711f5();
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_203: Tstd_Map_89c59361;
let mut t_204: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut x_205: Tstd_Map_89c59361;
let mut t_206: Big;
let mut t_207: Big;
let mut t_208: u8;
let mut r_209: Tstd_Option_4aadd276;
v_203 = __f0;
t_204 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
x_205 = k_std_map_remove_e6697e34_u(t_204, v_203, v_196);
t_206 = k_std_map_size_c3eb92cc(x_205.clone());
t_207 = Big::S(0i64);
t_208 = __nm_beq(t_206, t_207);
if (t_208) != 0 {
r_209 = __nm_c6db9c85a602711f5();
} else {
r_209 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C1(x_205)) };
}
r_210 = r_209;
}
_ => {
__nm_trap();
}
}
}
t_211 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: r_210, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_331 = Tstd_Tuple2_19b4253f { f_0: r_202, f_1: t_211 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
let mut v_212: Tstrata_types_NoticeTemplateDecl;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Tstrata_types_Result_bf59562b;
let mut t_216: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut r_218: Tstd_Map_6067714f;
let mut t_219: Tstd_Map_6067714f;
let mut t_220: Tstd_Option_08182db2;
let mut t_221: Tstrata_types_TenantSchema;
v_212 = __f0.clone();
t_213 = v_212.f_0.f_0.clone();
t_214 = __nm_cat(__nm_t55c2435c7ba9aa65(), &*{t_213});
t_215 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_214)) };
t_216 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_218 = k_std_map_empty_bfe20ba6();
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_217: Tstd_Map_6067714f;
v_217 = __f0;
r_218 = v_217;
}
_ => {
__nm_trap();
}
}
}
t_219 = k_std_map_insert_8bfa2cff_u(t_216, r_218, v_212.f_0.clone(), v_212.clone());
t_220 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C1(t_219)) };
t_221 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: t_220, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_331 = Tstd_Tuple2_19b4253f { f_0: t_215, f_1: t_221 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
let mut v_222: Tstrata_types_TemplateId;
let mut r_225: u8;
let mut r_228: Tstrata_types_Result_bf59562b;
let mut r_236: Tstd_Option_08182db2;
let mut t_237: Tstrata_types_TenantSchema;
v_222 = __f0.clone();
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_225 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_223: Tstd_Map_6067714f;
let mut t_224: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_223 = __f0.clone();
t_224 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_225 = k_std_map_has_ed48918e_u(t_224, v_223, v_222.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_225) != 0 {
let mut t_226: Arc<String>;
t_226 = __nm_cat(__nm_t88248022c3a384c8(), &*{v_222.f_0.as_str()});
r_228 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_226)) };
} else {
let mut t_227: Arc<String>;
t_227 = __nm_cat(__nm_t28f2848a94a7a70a(), &*{v_222.f_0.as_str()});
r_228 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_227)) };
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_236 = __nm_c81ed3f7f25fde4a9();
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_229: Tstd_Map_6067714f;
let mut t_230: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut x_231: Tstd_Map_6067714f;
let mut t_232: Big;
let mut t_233: Big;
let mut t_234: u8;
let mut r_235: Tstd_Option_08182db2;
v_229 = __f0;
t_230 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
x_231 = k_std_map_remove_97187290_u(t_230, v_229, v_222);
t_232 = k_std_map_size_acf2da74(x_231.clone());
t_233 = Big::S(0i64);
t_234 = __nm_beq(t_232, t_233);
if (t_234) != 0 {
r_235 = __nm_c81ed3f7f25fde4a9();
} else {
r_235 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C1(x_231)) };
}
r_236 = r_235;
}
_ => {
__nm_trap();
}
}
}
t_237 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: r_236, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_331 = Tstd_Tuple2_19b4253f { f_0: r_228, f_1: t_237 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
let mut v_238: Tstrata_types_TokenDecl;
let mut t_239: Arc<String>;
let mut t_240: Tstrata_types_Result_bf59562b;
let mut t_241: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut r_243: Tstd_Map_19a9c94d;
let mut t_244: Tstd_Map_19a9c94d;
let mut t_245: Tstd_Option_b7b7d024;
let mut t_246: Tstrata_types_TenantSchema;
v_238 = __f0.clone();
t_239 = __nm_cat(__nm_t6b420d60562a73de(), &*{v_238.f_0.as_str()});
t_240 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_239)) };
t_241 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = a0.f_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7b7d024::C0 => {
r_243 = k_std_map_empty_de481d65();
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_242: Tstd_Map_19a9c94d;
v_242 = __f0;
r_243 = v_242;
}
_ => {
__nm_trap();
}
}
}
t_244 = k_std_map_insert_0cec6db1_u(t_241, r_243, v_238.f_0.clone(), v_238.clone());
t_245 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C1(t_244)) };
t_246 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: t_245, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_331 = Tstd_Tuple2_19b4253f { f_0: t_240, f_1: t_246 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
let mut v_247: Arc<String>;
let mut r_250: u8;
let mut r_253: Tstrata_types_Result_bf59562b;
let mut r_261: Tstd_Option_b7b7d024;
let mut t_262: Tstrata_types_TenantSchema;
v_247 = __f0.clone();
{ let __nm_s = a0.f_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_250 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_248: Tstd_Map_19a9c94d;
let mut t_249: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_248 = __f0.clone();
t_249 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_250 = k_std_map_has_e04d1dcc_u(t_249, v_248, v_247.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_250) != 0 {
let mut t_251: Arc<String>;
t_251 = __nm_cat(__nm_t219732bcab8c3f1e(), &*{v_247.as_str()});
r_253 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_251)) };
} else {
let mut t_252: Arc<String>;
t_252 = __nm_cat(__nm_t2960a3e445d356dc(), &*{v_247.as_str()});
r_253 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_252)) };
}
{ let __nm_s = a0.f_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7b7d024::C0 => {
r_261 = __nm_cc7daabecf2c63d76();
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_254: Tstd_Map_19a9c94d;
let mut t_255: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_256: Tstd_Map_19a9c94d;
let mut t_257: Big;
let mut t_258: Big;
let mut t_259: u8;
let mut r_260: Tstd_Option_b7b7d024;
v_254 = __f0;
t_255 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_256 = k_std_map_remove_9e7d5083_u(t_255, v_254, v_247);
t_257 = k_std_map_size_3a1e7d04(x_256.clone());
t_258 = Big::S(0i64);
t_259 = __nm_beq(t_257, t_258);
if (t_259) != 0 {
r_260 = __nm_cc7daabecf2c63d76();
} else {
r_260 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C1(x_256)) };
}
r_261 = r_260;
}
_ => {
__nm_trap();
}
}
}
t_262 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: r_261, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_331 = Tstd_Tuple2_19b4253f { f_0: r_253, f_1: t_262 };
}
_ => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Result_bf59562b;
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(t_2, &*{" is not a change of a template or a token"});
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_331 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
}
}
return r_331;
}

pub fn k_strata_kernel_templates_is_name_127d28c7(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_19: u8;
t_0 = Big::S(64i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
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
r_12 = __nm_ce976b50b3a22bcf2();
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

fn k_strata_kernel_templates_line_problem_416253c7_k3eddbbec__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t3da9cff22f0c449d())) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k3eddbbec() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_templates_line_problem_416253c7_k3eddbbec, k_strata_kernel_templates_line_problem_416253c7_k3eddbbec__nm_init)) }

fn k_strata_kernel_templates_line_problem_416253c7_k6fc69d73__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t3ae5255813008a84())) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k6fc69d73() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_templates_line_problem_416253c7_k6fc69d73, k_strata_kernel_templates_line_problem_416253c7_k6fc69d73__nm_init)) }

fn k_strata_kernel_templates_line_problem_416253c7_k9faf65df__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_te62ff13f4296eeff())) };
}

pub fn k_strata_kernel_templates_line_problem_416253c7_k9faf65df() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_templates_line_problem_416253c7_k9faf65df, k_strata_kernel_templates_line_problem_416253c7_k9faf65df__nm_init)) }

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
let mut t_25: Arc<Vec<Arc<String>>>;
let mut t_27: u64;
let mut t_28: u64;
let mut t_34: Arc<Vec<Arc<String>>>;
let mut t_36: u64;
let mut t_37: u64;
let mut t_154: Arc<Vec<Arc<String>>>;
let mut t_156: u64;
let mut t_157: u64;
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
let mut t_13: Tstrata_types_TemplateId;
let mut t_14: Arc<String>;
let mut t_15: Tstd_Tuple2_c93ae201;
let mut t_16: Tstrata_types_StructuredBlocks;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut r_20: u8;
let mut r_24: Arc<Vec<Arc<String>>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = r_7[__nm_ix(t_10)].clone();
t_13 = t_9.f_1.f_0.clone();
t_14 = t_9.f_1.f_1.clone();
t_15 = Tstd_Tuple2_c93ae201 { f_0: __nm_t08e5c3d3622e9594(), f_1: t_14 };
t_16 = t_9.f_1.f_2;
x_17 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), __nm_t7f0e351f6e3c1c0c(), t_9.f_0.clone(), t_13, t_15, t_16.f_0, t_8);
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_18: Tstd_Map_6067714f;
let mut t_19: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_20 = k_std_map_has_ed48918e_u(t_19, v_18, t_9.f_0.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_20) != 0 {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_21 = t_9.f_0.f_0;
t_22 = __nm_cat(t_21, &*{": is both a mail template and a notice template"});
t_23 = __nm_cat(__nm_tcb2b5aa807c20432(), &*{t_22});
r_24 = { let mut __t = x_17; let __v = t_23; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_24 = x_17;
}
t_8 = r_24;
t_10 = (t_10).wrapping_add(1u64);
}
t_25 = t_8;
t_27 = 0u64;
t_28 = (r_5.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_26: Tstd_Tuple2_07461b06;
let mut t_30: Tstrata_types_TemplateId;
let mut t_31: Arc<String>;
let mut t_32: Tstd_Tuple2_c93ae201;
let mut t_33: Tstrata_types_StructuredBlocks;
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = r_5[__nm_ix(t_27)].clone();
t_30 = t_26.f_1.f_0.clone();
t_31 = t_26.f_1.f_1.clone();
t_32 = Tstd_Tuple2_c93ae201 { f_0: __nm_tcc65a358ebe2d6d4(), f_1: t_31 };
t_33 = t_26.f_1.f_2;
t_25 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), __nm_t5d8fd8e042041abb(), t_26.f_0, t_30, t_32, t_33.f_0, t_25);
t_27 = (t_27).wrapping_add(1u64);
}
t_34 = t_25;
t_36 = 0u64;
t_37 = (r_3.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_35: Tstd_Tuple2_f132b38e;
let mut t_39: Big;
let mut t_40: Arc<String>;
let mut t_41: Big;
let mut t_42: u8;
let mut r_153: Arc<Vec<Arc<String>>>;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = r_3[__nm_ix(t_36)].clone();
t_39 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_40 = t_35.f_1.f_2.clone();
t_41 = __nm_bofu(((__nm_sblen(&*{t_40})) as u128));
t_42 = __nm_blt(t_39, t_41);
if (t_42) != 0 {
r_153 = k_strata_kernel_templates_problems_ca8fa7cd_u_o0(t_35, t_34);
} else {
r_153 = k_strata_kernel_templates_problems_ca8fa7cd_u_o1(t_35, t_34);
}
t_34 = r_153;
t_36 = (t_36).wrapping_add(1u64);
}
t_154 = t_34;
t_156 = 0u64;
t_157 = (r_1.len() as u64);
'l_L_158: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_155: Tstrata_types_AutomationDef;
let mut t_159: Arc<Vec<Tstd_Tuple2_f4f1e80d>>;
let mut t_160: Arc<Vec<Arc<String>>>;
let mut t_162: u64;
let mut t_163: u64;
if ((((t_156) >= (t_157)) as u8)) != 0 {
break 'l_L_158;
} else {
}
t_155 = r_1[__nm_ix(t_156)].clone();
t_159 = k_std_map_entries_34121954(t_155.f_5.clone());
t_160 = t_154;
t_162 = 0u64;
t_163 = (t_159.len() as u64);
'l_L_164: loop {
__nm_tick("strata.kernel.templates.problems");
let mut t_161: Tstd_Tuple2_f4f1e80d;
let mut t_165: Tstrata_types_AutomationStep;
let mut r_319: Arc<Vec<Arc<String>>>;
if ((((t_162) >= (t_163)) as u8)) != 0 {
break 'l_L_164;
} else {
}
t_161 = t_159[__nm_ix(t_162)].clone();
t_165 = t_161.f_1.f_0.clone();
{ let __nm_s = t_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
let mut v_177: Tstrata_types_TemplateId;
v_177 = __f0;
r_319 = k_strata_kernel_templates_problems_ca8fa7cd_u_o2(a0.clone(), v_177, t_155.clone(), t_161, t_160);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_218: Tstrata_types_TemplateId;
v_218 = __f0;
r_319 = k_strata_kernel_templates_problems_ca8fa7cd_u_o3(a0.clone(), v_218, t_155.clone(), t_161, t_160);
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_259: Tstrata_types_TemplateId;
v_259 = __f1;
r_319 = k_strata_kernel_templates_problems_ca8fa7cd_u_o4(a0.clone(), v_259, t_155.clone(), t_161, t_160);
}
_ => {
r_319 = t_160;
}
}
}
t_160 = r_319;
t_162 = (t_162).wrapping_add(1u64);
}
t_154 = t_160;
t_156 = (t_156).wrapping_add(1u64);
}
return t_154;
}

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277__nm_init() -> Arc<Vec<Tstd_Tuple2_07461b06>> {
return Arc::new(Vec::<Tstd_Tuple2_07461b06>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277() -> Arc<Vec<Tstd_Tuple2_07461b06>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277, k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277__nm_init)) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866__nm_init() -> Arc<Vec<Tstd_Tuple2_f132b38e>> {
return Arc::new(Vec::<Tstd_Tuple2_f132b38e>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866() -> Arc<Vec<Tstd_Tuple2_f132b38e>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866, k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866__nm_init)) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2__nm_init() -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> {
return Arc::new(Vec::<Tstd_Tuple2_e0dbabe7>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2() -> Arc<Vec<Tstd_Tuple2_e0dbabe7>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2, k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2__nm_init)) }

fn k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d__nm_init() -> Arc<Vec<Tstrata_types_AutomationDef>> {
return Arc::new(Vec::<Tstrata_types_AutomationDef>::new());
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d() -> Arc<Vec<Tstrata_types_AutomationDef>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d, k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d__nm_init)) }

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o0(mut t_35: Tstd_Tuple2_f132b38e, mut t_34: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_43: Tstrata_types_Expression;
let mut t_44: Tstrata_types_Result_51e0da99;
let mut r_94: Arc<Vec<Arc<String>>>;
let mut t_95: Arc<String>;
let mut t_96: Big;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut r_153: Arc<Vec<Arc<String>>>;
t_43 = t_35.f_1.f_1.clone();
t_44 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_43.f_0);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut t_48: u8;
let mut r_67: Arc<Vec<Arc<String>>>;
t_46 = t_35.f_1.f_0.clone();
t_47 = k_strata_kernel_templates_is_name_127d28c7(t_46);
t_48 = ((t_47) ^ (1u8));
if (t_48) != 0 {
let mut t_49: Arc<String>;
let mut t_50: u8;
let mut t_51: u8;
let mut r_56: Arc<Vec<Arc<String>>>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_49 = t_35.f_1.f_0.clone();
t_50 = __nm_seq(&*{t_35.f_0.as_str()}, &*{t_49});
t_51 = ((t_50) ^ (1u8));
if (t_51) != 0 {
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
t_52 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_53 = t_35.f_1.f_0;
t_54 = __nm_cat(__nm_tb9b55c5295ad87a5(), &*{t_53});
t_55 = __nm_cat(t_52, &*{t_54});
r_56 = { let mut __t = t_34; let __v = t_55; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_56 = t_34;
}
t_57 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_58 = __nm_cat(t_57, &*{": the name is lower-case letters, digits and underscores, beginning with a letter"});
r_67 = { let mut __t = r_56; let __v = t_58; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_59: Arc<String>;
let mut t_60: u8;
let mut t_61: u8;
let mut r_66: Arc<Vec<Arc<String>>>;
t_59 = t_35.f_1.f_0.clone();
t_60 = __nm_seq(&*{t_35.f_0.as_str()}, &*{t_59});
t_61 = ((t_60) ^ (1u8));
if (t_61) != 0 {
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
t_62 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_63 = t_35.f_1.f_0;
t_64 = __nm_cat(__nm_tb9b55c5295ad87a5(), &*{t_63});
t_65 = __nm_cat(t_62, &*{t_64});
r_66 = { let mut __t = t_34; let __v = t_65; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_66 = t_34;
}
r_67 = r_66;
}
r_94 = r_67;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: u8;
let mut t_71: u8;
let mut r_90: Arc<Vec<Arc<String>>>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
v_68 = __f0;
t_69 = t_35.f_1.f_0.clone();
t_70 = k_strata_kernel_templates_is_name_127d28c7(t_69);
t_71 = ((t_70) ^ (1u8));
if (t_71) != 0 {
let mut t_72: Arc<String>;
let mut t_73: u8;
let mut t_74: u8;
let mut r_79: Arc<Vec<Arc<String>>>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
t_72 = t_35.f_1.f_0.clone();
t_73 = __nm_seq(&*{t_35.f_0.as_str()}, &*{t_72});
t_74 = ((t_73) ^ (1u8));
if (t_74) != 0 {
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
t_75 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_76 = t_35.f_1.f_0;
t_77 = __nm_cat(__nm_tb9b55c5295ad87a5(), &*{t_76});
t_78 = __nm_cat(t_75, &*{t_77});
r_79 = { let mut __t = t_34; let __v = t_78; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_79 = t_34;
}
t_80 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_81 = __nm_cat(t_80, &*{": the name is lower-case letters, digits and underscores, beginning with a letter"});
r_90 = { let mut __t = r_79; let __v = t_81; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_82: Arc<String>;
let mut t_83: u8;
let mut t_84: u8;
let mut r_89: Arc<Vec<Arc<String>>>;
t_82 = t_35.f_1.f_0.clone();
t_83 = __nm_seq(&*{t_35.f_0.as_str()}, &*{t_82});
t_84 = ((t_83) ^ (1u8));
if (t_84) != 0 {
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_85 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_86 = t_35.f_1.f_0;
t_87 = __nm_cat(__nm_tb9b55c5295ad87a5(), &*{t_86});
t_88 = __nm_cat(t_85, &*{t_87});
r_89 = { let mut __t = t_34; let __v = t_88; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_89 = t_34;
}
r_90 = r_89;
}
t_91 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_92 = __nm_cat(__nm_t2337380ca6577169(), &*{v_68});
t_93 = __nm_cat(t_91, &*{t_92});
r_94 = { let mut __t = r_90; let __v = t_93; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_95 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0});
t_96 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_97 = __nm_bdec(t_96);
t_98 = __nm_cat(t_97, &*{" bytes"});
t_99 = __nm_cat(__nm_t6f23912dce7eb2eb(), &*{t_98});
t_100 = __nm_cat(t_95, &*{t_99});
r_153 = { let mut __t = r_94; let __v = t_100; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
return r_153;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o1(mut t_35: Tstd_Tuple2_f132b38e, mut t_34: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_101: Tstrata_types_Expression;
let mut t_102: Tstrata_types_Result_51e0da99;
let mut r_152: Arc<Vec<Arc<String>>>;
let mut r_153: Arc<Vec<Arc<String>>>;
t_101 = t_35.f_1.f_1.clone();
t_102 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_101.f_0);
{ let __nm_s = t_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut t_104: Arc<String>;
let mut t_105: u8;
let mut t_106: u8;
let mut r_125: Arc<Vec<Arc<String>>>;
t_104 = t_35.f_1.f_0.clone();
t_105 = k_strata_kernel_templates_is_name_127d28c7(t_104);
t_106 = ((t_105) ^ (1u8));
if (t_106) != 0 {
let mut t_107: Arc<String>;
let mut t_108: u8;
let mut t_109: u8;
let mut r_114: Arc<Vec<Arc<String>>>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
t_107 = t_35.f_1.f_0.clone();
t_108 = __nm_seq(&*{t_35.f_0.as_str()}, &*{t_107});
t_109 = ((t_108) ^ (1u8));
if (t_109) != 0 {
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
t_110 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_111 = t_35.f_1.f_0;
t_112 = __nm_cat(__nm_tb9b55c5295ad87a5(), &*{t_111});
t_113 = __nm_cat(t_110, &*{t_112});
r_114 = { let mut __t = t_34; let __v = t_113; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_114 = t_34;
}
t_115 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0});
t_116 = __nm_cat(t_115, &*{": the name is lower-case letters, digits and underscores, beginning with a letter"});
r_125 = { let mut __t = r_114; let __v = t_116; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_117: Arc<String>;
let mut t_118: u8;
let mut t_119: u8;
let mut r_124: Arc<Vec<Arc<String>>>;
t_117 = t_35.f_1.f_0.clone();
t_118 = __nm_seq(&*{t_35.f_0.as_str()}, &*{t_117});
t_119 = ((t_118) ^ (1u8));
if (t_119) != 0 {
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
t_120 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0});
t_121 = t_35.f_1.f_0;
t_122 = __nm_cat(__nm_tb9b55c5295ad87a5(), &*{t_121});
t_123 = __nm_cat(t_120, &*{t_122});
r_124 = { let mut __t = t_34; let __v = t_123; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_124 = t_34;
}
r_125 = r_124;
}
r_152 = r_125;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: u8;
let mut t_129: u8;
let mut r_148: Arc<Vec<Arc<String>>>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
v_126 = __f0;
t_127 = t_35.f_1.f_0.clone();
t_128 = k_strata_kernel_templates_is_name_127d28c7(t_127);
t_129 = ((t_128) ^ (1u8));
if (t_129) != 0 {
let mut t_130: Arc<String>;
let mut t_131: u8;
let mut t_132: u8;
let mut r_137: Arc<Vec<Arc<String>>>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
t_130 = t_35.f_1.f_0.clone();
t_131 = __nm_seq(&*{t_35.f_0.as_str()}, &*{t_130});
t_132 = ((t_131) ^ (1u8));
if (t_132) != 0 {
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
t_133 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_134 = t_35.f_1.f_0;
t_135 = __nm_cat(__nm_tb9b55c5295ad87a5(), &*{t_134});
t_136 = __nm_cat(t_133, &*{t_135});
r_137 = { let mut __t = t_34; let __v = t_136; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_137 = t_34;
}
t_138 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_139 = __nm_cat(t_138, &*{": the name is lower-case letters, digits and underscores, beginning with a letter"});
r_148 = { let mut __t = r_137; let __v = t_139; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_140: Arc<String>;
let mut t_141: u8;
let mut t_142: u8;
let mut r_147: Arc<Vec<Arc<String>>>;
t_140 = t_35.f_1.f_0.clone();
t_141 = __nm_seq(&*{t_35.f_0.as_str()}, &*{t_140});
t_142 = ((t_141) ^ (1u8));
if (t_142) != 0 {
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
t_143 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0.as_str()});
t_144 = t_35.f_1.f_0;
t_145 = __nm_cat(__nm_tb9b55c5295ad87a5(), &*{t_144});
t_146 = __nm_cat(t_143, &*{t_145});
r_147 = { let mut __t = t_34; let __v = t_146; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_147 = t_34;
}
r_148 = r_147;
}
t_149 = __nm_cat(__nm_tf9a2250d97ac7e33(), &*{t_35.f_0});
t_150 = __nm_cat(__nm_t2337380ca6577169(), &*{v_126});
t_151 = __nm_cat(t_149, &*{t_150});
r_152 = { let mut __t = r_148; let __v = t_151; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
return r_153;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o2(mut a0: Tstrata_types_TenantSchema, mut v_177: Tstrata_types_TemplateId, mut t_155: Tstrata_types_AutomationDef, mut t_161: Tstd_Tuple2_f4f1e80d, mut t_160: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_184: u8;
let mut r_187: u8;
let mut t_188: u8;
let mut t_189: u8;
let mut t_190: u8;
let mut r_217: Arc<Vec<Arc<String>>>;
let mut r_319: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_184 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_182: Tstd_Map_6067714f;
let mut t_183: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_182 = __f0.clone();
t_183 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_184 = k_std_map_has_ed48918e_u(t_183, v_182, v_177.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_187 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_185: Tstd_Map_89c59361;
let mut t_186: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_185 = __f0.clone();
t_186 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_187 = k_std_map_has_5bd37e71_u(t_186, v_185, v_177.clone());
}
_ => {
__nm_trap();
}
}
}
t_188 = ((r_187) ^ (1u8));
t_189 = ((r_184) & (t_188));
t_190 = ((1u8) & (t_189));
if (t_190) != 0 {
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
t_191 = t_155.f_0.f_0;
t_192 = t_161.f_0.f_0;
t_193 = __nm_cat(__nm_t3a586aaa070548f1(), &*{t_192});
t_194 = __nm_cat(t_191, &*{t_193});
t_195 = __nm_cat(__nm_t46d131d99258791c(), &*{t_194});
t_196 = __nm_cat(v_177.f_0, &*{" as mail"});
t_197 = __nm_cat(__nm_ta4409d41d48d8f3b(), &*{t_196});
t_198 = __nm_cat(t_195, &*{t_197});
r_217 = { let mut __t = t_160; let __v = t_198; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_199: u8;
let mut r_202: u8;
let mut r_205: u8;
let mut t_206: u8;
let mut t_207: u8;
let mut t_208: u8;
let mut r_216: Arc<Vec<Arc<String>>>;
t_199 = ((1u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_202 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_200: Tstd_Map_89c59361;
let mut t_201: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_200 = __f0;
t_201 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_202 = k_std_map_has_5bd37e71_u(t_201, v_200, v_177.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_205 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_203: Tstd_Map_6067714f;
let mut t_204: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_203 = __f0;
t_204 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_205 = k_std_map_has_ed48918e_u(t_204, v_203, v_177.clone());
}
_ => {
__nm_trap();
}
}
}
t_206 = ((r_205) ^ (1u8));
t_207 = ((r_202) & (t_206));
t_208 = ((t_199) & (t_207));
if (t_208) != 0 {
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
t_209 = t_155.f_0.f_0;
t_210 = t_161.f_0.f_0;
t_211 = __nm_cat(__nm_t3a586aaa070548f1(), &*{t_210});
t_212 = __nm_cat(t_209, &*{t_211});
t_213 = __nm_cat(__nm_t46d131d99258791c(), &*{t_212});
t_214 = __nm_cat(__nm_t474db065388e9b4e(), &*{v_177.f_0});
t_215 = __nm_cat(t_213, &*{t_214});
r_216 = { let mut __t = t_160; let __v = t_215; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_216 = t_160;
}
r_217 = r_216;
}
r_319 = r_217;
return r_319;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o3(mut a0: Tstrata_types_TenantSchema, mut v_218: Tstrata_types_TemplateId, mut t_155: Tstrata_types_AutomationDef, mut t_161: Tstd_Tuple2_f4f1e80d, mut t_160: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_224: u8;
let mut r_227: u8;
let mut t_228: u8;
let mut t_229: u8;
let mut t_230: u8;
let mut r_257: Arc<Vec<Arc<String>>>;
let mut r_319: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_224 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_222: Tstd_Map_6067714f;
let mut t_223: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_222 = __f0.clone();
t_223 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_224 = k_std_map_has_ed48918e_u(t_223, v_222, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_227 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_225: Tstd_Map_89c59361;
let mut t_226: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_225 = __f0.clone();
t_226 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_227 = k_std_map_has_5bd37e71_u(t_226, v_225, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_228 = ((r_227) ^ (1u8));
t_229 = ((r_224) & (t_228));
t_230 = ((0u8) & (t_229));
if (t_230) != 0 {
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
t_231 = t_155.f_0.f_0;
t_232 = t_161.f_0.f_0;
t_233 = __nm_cat(__nm_t3a586aaa070548f1(), &*{t_232});
t_234 = __nm_cat(t_231, &*{t_233});
t_235 = __nm_cat(__nm_t46d131d99258791c(), &*{t_234});
t_236 = __nm_cat(v_218.f_0, &*{" as mail"});
t_237 = __nm_cat(__nm_ta4409d41d48d8f3b(), &*{t_236});
t_238 = __nm_cat(t_235, &*{t_237});
r_257 = { let mut __t = t_160; let __v = t_238; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_239: u8;
let mut r_242: u8;
let mut r_245: u8;
let mut t_246: u8;
let mut t_247: u8;
let mut t_248: u8;
let mut r_256: Arc<Vec<Arc<String>>>;
t_239 = ((0u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_242 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_240: Tstd_Map_89c59361;
let mut t_241: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_240 = __f0;
t_241 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_242 = k_std_map_has_5bd37e71_u(t_241, v_240, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_245 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_243: Tstd_Map_6067714f;
let mut t_244: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_243 = __f0;
t_244 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_245 = k_std_map_has_ed48918e_u(t_244, v_243, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_246 = ((r_245) ^ (1u8));
t_247 = ((r_242) & (t_246));
t_248 = ((t_239) & (t_247));
if (t_248) != 0 {
let mut t_249: Arc<String>;
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_252: Arc<String>;
let mut t_253: Arc<String>;
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
t_249 = t_155.f_0.f_0;
t_250 = t_161.f_0.f_0;
t_251 = __nm_cat(__nm_t3a586aaa070548f1(), &*{t_250});
t_252 = __nm_cat(t_249, &*{t_251});
t_253 = __nm_cat(__nm_t46d131d99258791c(), &*{t_252});
t_254 = __nm_cat(__nm_t474db065388e9b4e(), &*{v_218.f_0});
t_255 = __nm_cat(t_253, &*{t_254});
r_256 = { let mut __t = t_160; let __v = t_255; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_256 = t_160;
}
r_257 = r_256;
}
r_319 = r_257;
return r_319;
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u_o4(mut a0: Tstrata_types_TenantSchema, mut v_259: Tstrata_types_TemplateId, mut t_155: Tstrata_types_AutomationDef, mut t_161: Tstd_Tuple2_f4f1e80d, mut t_160: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_267: u8;
let mut r_270: u8;
let mut t_271: u8;
let mut t_272: u8;
let mut t_273: u8;
let mut r_300: Arc<Vec<Arc<String>>>;
let mut r_319: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_267 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_265: Tstd_Map_6067714f;
let mut t_266: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_265 = __f0.clone();
t_266 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_267 = k_std_map_has_ed48918e_u(t_266, v_265, v_259.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_270 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_268: Tstd_Map_89c59361;
let mut t_269: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_268 = __f0.clone();
t_269 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_270 = k_std_map_has_5bd37e71_u(t_269, v_268, v_259.clone());
}
_ => {
__nm_trap();
}
}
}
t_271 = ((r_270) ^ (1u8));
t_272 = ((r_267) & (t_271));
t_273 = ((1u8) & (t_272));
if (t_273) != 0 {
let mut t_274: Arc<String>;
let mut t_275: Arc<String>;
let mut t_276: Arc<String>;
let mut t_277: Arc<String>;
let mut t_278: Arc<String>;
let mut t_279: Arc<String>;
let mut t_280: Arc<String>;
let mut t_281: Arc<String>;
t_274 = t_155.f_0.f_0;
t_275 = t_161.f_0.f_0;
t_276 = __nm_cat(__nm_t3a586aaa070548f1(), &*{t_275});
t_277 = __nm_cat(t_274, &*{t_276});
t_278 = __nm_cat(__nm_t46d131d99258791c(), &*{t_277});
t_279 = __nm_cat(v_259.f_0, &*{" as mail"});
t_280 = __nm_cat(__nm_ta4409d41d48d8f3b(), &*{t_279});
t_281 = __nm_cat(t_278, &*{t_280});
r_300 = { let mut __t = t_160; let __v = t_281; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
let mut t_282: u8;
let mut r_285: u8;
let mut r_288: u8;
let mut t_289: u8;
let mut t_290: u8;
let mut t_291: u8;
let mut r_299: Arc<Vec<Arc<String>>>;
t_282 = ((1u8) ^ (1u8));
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_285 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_283: Tstd_Map_89c59361;
let mut t_284: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_283 = __f0;
t_284 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_285 = k_std_map_has_5bd37e71_u(t_284, v_283, v_259.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_288 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_286: Tstd_Map_6067714f;
let mut t_287: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
v_286 = __f0;
t_287 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_288 = k_std_map_has_ed48918e_u(t_287, v_286, v_259.clone());
}
_ => {
__nm_trap();
}
}
}
t_289 = ((r_288) ^ (1u8));
t_290 = ((r_285) & (t_289));
t_291 = ((t_282) & (t_290));
if (t_291) != 0 {
let mut t_292: Arc<String>;
let mut t_293: Arc<String>;
let mut t_294: Arc<String>;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
t_292 = t_155.f_0.f_0;
t_293 = t_161.f_0.f_0;
t_294 = __nm_cat(__nm_t3a586aaa070548f1(), &*{t_293});
t_295 = __nm_cat(t_292, &*{t_294});
t_296 = __nm_cat(__nm_t46d131d99258791c(), &*{t_295});
t_297 = __nm_cat(__nm_t474db065388e9b4e(), &*{v_259.f_0});
t_298 = __nm_cat(t_296, &*{t_297});
r_299 = { let mut __t = t_160; let __v = t_298; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_299 = t_160;
}
r_300 = r_299;
}
r_319 = r_300;
return r_319;
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_TemplateId, mut a3: Tstrata_types_TemplateId, mut a4: Tstd_Tuple2_c93ae201, mut a5: Arc<String>, mut a6: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Tstrata_kernel_blocks_Analysis;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut r_50: Arc<Vec<Arc<String>>>;
let mut t_51: Arc<Vec<Arc<String>>>;
let mut t_53: u64;
let mut t_54: u64;
let mut t_60: Arc<Vec<Arc<String>>>;
let mut t_62: u64;
let mut t_63: u64;
x_0 = k_strata_kernel_blocks_analyse_7967b7b1(a5);
t_1 = k_std_set_elements_d9bfcab4(x_0.f_1);
t_2 = k_strata_kernel_templates_line_problem_416253c7(a4.f_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_3: u8;
let mut t_4: u8;
let mut r_22: Arc<Vec<Arc<String>>>;
t_3 = k_strata_kernel_templates_is_name_127d28c7(a3.f_0.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
let mut t_5: u8;
let mut t_6: u8;
let mut r_11: Arc<Vec<Arc<String>>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_5 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
t_7 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_8 = __nm_cat(a1.clone(), &*{t_7});
t_9 = __nm_cat(__nm_tea547912a86acf91(), &*{a3.f_0});
t_10 = __nm_cat(t_8, &*{t_9});
r_11 = { let mut __t = a6; let __v = t_10; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_11 = a6;
}
t_12 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_13 = __nm_cat(a1.clone(), &*{t_12});
t_14 = __nm_cat(t_13, &*{": the id is lower-case letters, digits and underscores, beginning with a letter"});
r_22 = { let mut __t = r_11; let __v = t_14; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
let mut t_15: u8;
let mut t_16: u8;
let mut r_21: Arc<Vec<Arc<String>>>;
t_15 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_17 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_18 = __nm_cat(a1.clone(), &*{t_17});
t_19 = __nm_cat(__nm_tea547912a86acf91(), &*{a3.f_0});
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = { let mut __t = a6; let __v = t_20; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_21 = a6;
}
r_22 = r_21;
}
r_50 = r_22;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_23: Arc<String>;
let mut t_24: u8;
let mut t_25: u8;
let mut r_43: Arc<Vec<Arc<String>>>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
v_23 = __f0;
t_24 = k_strata_kernel_templates_is_name_127d28c7(a3.f_0.clone());
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
let mut t_26: u8;
let mut t_27: u8;
let mut r_32: Arc<Vec<Arc<String>>>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
t_26 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_28 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_29 = __nm_cat(a1.clone(), &*{t_28});
t_30 = __nm_cat(__nm_tea547912a86acf91(), &*{a3.f_0});
t_31 = __nm_cat(t_29, &*{t_30});
r_32 = { let mut __t = a6; let __v = t_31; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_32 = a6;
}
t_33 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_34 = __nm_cat(a1.clone(), &*{t_33});
t_35 = __nm_cat(t_34, &*{": the id is lower-case letters, digits and underscores, beginning with a letter"});
r_43 = { let mut __t = r_32; let __v = t_35; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
let mut t_36: u8;
let mut t_37: u8;
let mut r_42: Arc<Vec<Arc<String>>>;
t_36 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_37 = ((t_36) ^ (1u8));
if (t_37) != 0 {
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_38 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_39 = __nm_cat(a1.clone(), &*{t_38});
t_40 = __nm_cat(__nm_tea547912a86acf91(), &*{a3.f_0});
t_41 = __nm_cat(t_39, &*{t_40});
r_42 = { let mut __t = a6; let __v = t_41; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_42 = a6;
}
r_43 = r_42;
}
t_44 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_45 = __nm_cat(a1.clone(), &*{t_44});
t_46 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{v_23});
t_47 = __nm_cat(a4.f_0, &*{t_46});
t_48 = __nm_cat(__nm_tf5b79fadf8588bf2(), &*{t_47});
t_49 = __nm_cat(t_45, &*{t_48});
r_50 = { let mut __t = r_43; let __v = t_49; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_51 = r_50;
t_53 = 0u64;
t_54 = (x_0.f_0.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.templates.template_problems");
let mut t_52: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = x_0.f_0[__nm_ix(t_53)].clone();
t_56 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_57 = __nm_cat(a1.clone(), &*{t_56});
t_58 = __nm_cat(__nm_t5b4b58ddc3900132(), &*{t_52});
t_59 = __nm_cat(t_57, &*{t_58});
{ let __v = t_59; __nm_push("strata.kernel.templates.template_problems", &mut t_51, __v); }
t_53 = (t_53).wrapping_add(1u64);
}
t_60 = t_51;
t_62 = 0u64;
t_63 = (t_1.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.templates.template_problems");
let mut t_61: Arc<String>;
let mut r_67: u8;
let mut t_68: u8;
let mut r_74: Arc<Vec<Arc<String>>>;
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_1[__nm_ix(t_62)].clone();
{ let __nm_s = a0.f_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_67 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_65: Tstd_Map_19a9c94d;
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_65 = __f0.clone();
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_67 = k_std_map_has_e04d1dcc_u(t_66, v_65, t_61.clone());
}
_ => {
__nm_trap();
}
}
}
t_68 = ((r_67) ^ (1u8));
if (t_68) != 0 {
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
t_69 = __nm_cat(__nm_ta7a8b0483a5d94ed(), &*{a2.f_0.as_str()});
t_70 = __nm_cat(a1.clone(), &*{t_69});
t_71 = __nm_cat(t_61, &*{", which the tenant does not define"});
t_72 = __nm_cat(__nm_t9ae3c0aa3af3cb0d(), &*{t_71});
t_73 = __nm_cat(t_70, &*{t_72});
r_74 = { let mut __t = t_60; let __v = t_73; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_74 = t_60;
}
t_60 = r_74;
t_62 = (t_62).wrapping_add(1u64);
}
return t_60;
}

struct __nm_Ks {
__nm_c6db9c85a602711f5: std::cell::RefCell<Option<Tstd_Option_4aadd276>>,
__nm_c81ed3f7f25fde4a9: std::cell::RefCell<Option<Tstd_Option_08182db2>>,
__nm_cc7daabecf2c63d76: std::cell::RefCell<Option<Tstd_Option_b7b7d024>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t08e5c3d3622e9594: std::cell::RefCell<Option<Arc<String>>>,
__nm_t219732bcab8c3f1e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t22c118f9515e76a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2337380ca6577169: std::cell::RefCell<Option<Arc<String>>>,
__nm_t28f2848a94a7a70a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2960a3e445d356dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a586aaa070548f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3ae5255813008a84: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3da9cff22f0c449d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t46d131d99258791c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t474db065388e9b4e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t55c2435c7ba9aa65: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5b4b58ddc3900132: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5d8fd8e042041abb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b420d60562a73de: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6f23912dce7eb2eb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7f0e351f6e3c1c0c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t88248022c3a384c8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9a15f0fff523dce8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ae3c0aa3af3cb0d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ef0d91e454cd8e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta4409d41d48d8f3b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7a8b0483a5d94ed: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7ce2e9ba5625416: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9b55c5295ad87a5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcb2b5aa807c20432: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcc65a358ebe2d6d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_te62ff13f4296eeff: std::cell::RefCell<Option<Arc<String>>>,
__nm_tea547912a86acf91: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf5b79fadf8588bf2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf9a2250d97ac7e33: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_templates_line_problem_416253c7_k3eddbbec: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_templates_line_problem_416253c7_k6fc69d73: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_templates_line_problem_416253c7_k9faf65df: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_07461b06>>>>,
k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_f132b38e>>>>,
k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_e0dbabe7>>>>,
k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_AutomationDef>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c6db9c85a602711f5: std::cell::RefCell::new(None), __nm_c81ed3f7f25fde4a9: std::cell::RefCell::new(None), __nm_cc7daabecf2c63d76: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t08e5c3d3622e9594: std::cell::RefCell::new(None), __nm_t219732bcab8c3f1e: std::cell::RefCell::new(None), __nm_t22c118f9515e76a3: std::cell::RefCell::new(None), __nm_t2337380ca6577169: std::cell::RefCell::new(None), __nm_t28f2848a94a7a70a: std::cell::RefCell::new(None), __nm_t2960a3e445d356dc: std::cell::RefCell::new(None), __nm_t3a586aaa070548f1: std::cell::RefCell::new(None), __nm_t3ae5255813008a84: std::cell::RefCell::new(None), __nm_t3da9cff22f0c449d: std::cell::RefCell::new(None), __nm_t46d131d99258791c: std::cell::RefCell::new(None), __nm_t474db065388e9b4e: std::cell::RefCell::new(None), __nm_t55c2435c7ba9aa65: std::cell::RefCell::new(None), __nm_t5b4b58ddc3900132: std::cell::RefCell::new(None), __nm_t5d8fd8e042041abb: std::cell::RefCell::new(None), __nm_t6b420d60562a73de: std::cell::RefCell::new(None), __nm_t6f23912dce7eb2eb: std::cell::RefCell::new(None), __nm_t7f0e351f6e3c1c0c: std::cell::RefCell::new(None), __nm_t88248022c3a384c8: std::cell::RefCell::new(None), __nm_t9a15f0fff523dce8: std::cell::RefCell::new(None), __nm_t9ae3c0aa3af3cb0d: std::cell::RefCell::new(None), __nm_t9ef0d91e454cd8e5: std::cell::RefCell::new(None), __nm_ta4409d41d48d8f3b: std::cell::RefCell::new(None), __nm_ta7a8b0483a5d94ed: std::cell::RefCell::new(None), __nm_ta7ce2e9ba5625416: std::cell::RefCell::new(None), __nm_tb9b55c5295ad87a5: std::cell::RefCell::new(None), __nm_tcb2b5aa807c20432: std::cell::RefCell::new(None), __nm_tcc65a358ebe2d6d4: std::cell::RefCell::new(None), __nm_te62ff13f4296eeff: std::cell::RefCell::new(None), __nm_tea547912a86acf91: std::cell::RefCell::new(None), __nm_tf5b79fadf8588bf2: std::cell::RefCell::new(None), __nm_tf9a2250d97ac7e33: std::cell::RefCell::new(None), k_strata_kernel_templates_line_problem_416253c7_k3eddbbec: std::cell::RefCell::new(None), k_strata_kernel_templates_line_problem_416253c7_k6fc69d73: std::cell::RefCell::new(None), k_strata_kernel_templates_line_problem_416253c7_k9faf65df: std::cell::RefCell::new(None), k_strata_kernel_templates_problems_ca8fa7cd_u_k182e5277: std::cell::RefCell::new(None), k_strata_kernel_templates_problems_ca8fa7cd_u_k4dca2866: std::cell::RefCell::new(None), k_strata_kernel_templates_problems_ca8fa7cd_u_kbfe6b3c2: std::cell::RefCell::new(None), k_strata_kernel_templates_problems_ca8fa7cd_u_kcdcd708d: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c6db9c85a602711f5() -> Tstd_Option_4aadd276 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6db9c85a602711f5, || Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) })) }
#[inline]
fn __nm_c81ed3f7f25fde4a9() -> Tstd_Option_08182db2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c81ed3f7f25fde4a9, || Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) })) }
#[inline]
fn __nm_cc7daabecf2c63d76() -> Tstd_Option_b7b7d024 { __NM_KS.with(|k| __nm_kget(&k.__nm_cc7daabecf2c63d76, || Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t08e5c3d3622e9594() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08e5c3d3622e9594, || Arc::new(String::from("subject")))) }
#[inline]
fn __nm_t219732bcab8c3f1e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t219732bcab8c3f1e, || Arc::new(String::from("remove token ")))) }
#[inline]
fn __nm_t22c118f9515e76a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t22c118f9515e76a3, || Arc::new(String::from("define mail template ")))) }
#[inline]
fn __nm_t2337380ca6577169() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2337380ca6577169, || Arc::new(String::from(": expression: ")))) }
#[inline]
fn __nm_t28f2848a94a7a70a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t28f2848a94a7a70a, || Arc::new(String::from("no notice template ")))) }
#[inline]
fn __nm_t2960a3e445d356dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2960a3e445d356dc, || Arc::new(String::from("no token ")))) }
#[inline]
fn __nm_t3a586aaa070548f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a586aaa070548f1, || Arc::new(String::from(".")))) }
#[inline]
fn __nm_t3ae5255813008a84() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3ae5255813008a84, || Arc::new(String::from("is longer than 998 bytes")))) }
#[inline]
fn __nm_t3da9cff22f0c449d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3da9cff22f0c449d, || Arc::new(String::from("is empty")))) }
#[inline]
fn __nm_t46d131d99258791c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t46d131d99258791c, || Arc::new(String::from("automation ")))) }
#[inline]
fn __nm_t474db065388e9b4e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t474db065388e9b4e, || Arc::new(String::from(": creates a notice from the mail template ")))) }
#[inline]
fn __nm_t55c2435c7ba9aa65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t55c2435c7ba9aa65, || Arc::new(String::from("define notice template ")))) }
#[inline]
fn __nm_t5b4b58ddc3900132() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5b4b58ddc3900132, || Arc::new(String::from(": the body ")))) }
#[inline]
fn __nm_t5d8fd8e042041abb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5d8fd8e042041abb, || Arc::new(String::from("notice")))) }
#[inline]
fn __nm_t6b420d60562a73de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b420d60562a73de, || Arc::new(String::from("define token ")))) }
#[inline]
fn __nm_t6f23912dce7eb2eb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6f23912dce7eb2eb, || Arc::new(String::from(": the fallback is longer than ")))) }
#[inline]
fn __nm_t7f0e351f6e3c1c0c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7f0e351f6e3c1c0c, || Arc::new(String::from("mail")))) }
#[inline]
fn __nm_t88248022c3a384c8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t88248022c3a384c8, || Arc::new(String::from("remove notice template ")))) }
#[inline]
fn __nm_t9a15f0fff523dce8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9a15f0fff523dce8, || Arc::new(String::from("no mail template ")))) }
#[inline]
fn __nm_t9ae3c0aa3af3cb0d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ae3c0aa3af3cb0d, || Arc::new(String::from(": the body places the token ")))) }
#[inline]
fn __nm_t9ef0d91e454cd8e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ef0d91e454cd8e5, || Arc::new(String::from("remove mail template ")))) }
#[inline]
fn __nm_ta4409d41d48d8f3b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta4409d41d48d8f3b, || Arc::new(String::from(": sends the notice template ")))) }
#[inline]
fn __nm_ta7a8b0483a5d94ed() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7a8b0483a5d94ed, || Arc::new(String::from(" template ")))) }
#[inline]
fn __nm_ta7ce2e9ba5625416() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7ce2e9ba5625416, || Arc::new(String::from(" ")))) }
#[inline]
fn __nm_tb9b55c5295ad87a5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9b55c5295ad87a5, || Arc::new(String::from(": is stored under another name, ")))) }
#[inline]
fn __nm_tcb2b5aa807c20432() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcb2b5aa807c20432, || Arc::new(String::from("template ")))) }
#[inline]
fn __nm_tcc65a358ebe2d6d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcc65a358ebe2d6d4, || Arc::new(String::from("title")))) }
#[inline]
fn __nm_te62ff13f4296eeff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te62ff13f4296eeff, || Arc::new(String::from("has a line break")))) }
#[inline]
fn __nm_tea547912a86acf91() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tea547912a86acf91, || Arc::new(String::from(": is stored under another id, ")))) }
#[inline]
fn __nm_tf5b79fadf8588bf2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf5b79fadf8588bf2, || Arc::new(String::from(": the ")))) }
#[inline]
fn __nm_tf9a2250d97ac7e33() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf9a2250d97ac7e33, || Arc::new(String::from("token ")))) }


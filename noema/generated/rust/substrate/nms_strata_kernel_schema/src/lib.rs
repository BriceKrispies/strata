#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_types_1::*;

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e(mut a0: Tstrata_types_Action) -> Tstd_Option_bdfa7315 {
let mut r_0: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Action::C0 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376();
}
__nm_Tstrata_types_Action::C1 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a();
}
__nm_Tstrata_types_Action::C2 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7();
}
__nm_Tstrata_types_Action::C3 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f();
}
__nm_Tstrata_types_Action::C4 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d__nm_init() -> Tstd_Option_bdfa7315 {
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C0) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d() -> Tstd_Option_bdfa7315 { __nm_konst(17827525065311061474u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d", k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d__nm_init) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C2) };
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7() -> Tstd_Option_bdfa7315 { __nm_konst(9343370096209977048u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7", k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7__nm_init) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376() -> Tstd_Option_bdfa7315 { __nm_konst(1030310632874102227u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376", k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376__nm_init) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C1) };
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a() -> Tstd_Option_bdfa7315 { __nm_konst(12584472640925866287u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a", k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a__nm_init) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C3) };
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f() -> Tstd_Option_bdfa7315 { __nm_konst(16573335805822100717u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f", k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f__nm_init) }

pub fn k_strata_kernel_schema_Permission_grants_2675fc16(mut a0: Tstrata_types_Permission) -> Arc<Vec<Tstrata_types_Grant>> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstd_Set_ce3f58bf = Tstd_Set_ce3f58bf::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_ObjectAction>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectAction| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant>);
let mut t_9: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut r_13: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006();
t_2 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_0)) };
r_13 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.schema.Permission.grants", &mut __t, __v); __t };
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
t_5 = k_std_set_elements_1cbeed7f(v_4);
t_8 = { let __c0 = v_3; (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Tstrata_types_Grant { k_strata_kernel_schema_Permission_grants_2675fc16_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant>) };
t_9 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_10 = 0u64;
t_11 = (t_5.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.schema.Permission.grants");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
{ let __v = (&*(t_8.clone()))(t_5[__nm_ix(t_10)].clone()); __nm_push("strata.kernel.schema.Permission.grants", &mut t_9, __v); }
t_10 = (t_10).wrapping_add(1u64);
}
r_13 = t_9;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

fn k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006__nm_init() -> Arc<Vec<Tstrata_types_Grant>> {
return Arc::new(Vec::<Tstrata_types_Grant>::new());
}

pub fn k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006() -> Arc<Vec<Tstrata_types_Grant>> { __nm_konst(17351212199364627816u64, "k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006", k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006__nm_init) }

pub fn k_strata_kernel_schema_Permission_grants_2675fc16_l_6(mut cp_7: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectAction) -> Tstrata_types_Grant {
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_7, a0)) };
}

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_TeamDef>> {
let mut v_0: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_1 = k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_372d457e(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093__nm_init() -> Arc<Vec<Tstrata_types_TeamDef>> {
return Arc::new(Vec::<Tstrata_types_TeamDef>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093() -> Arc<Vec<Tstrata_types_TeamDef>> { __nm_konst(1561432449222619101u64, "k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093", k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_1aa56dfa {
let mut v_0: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_236bd226 = Tstd_Option_236bd226::__nm_zero();
let mut x_3: Tstd_Option_236bd226 = Tstd_Option_236bd226::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_5: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_6: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d6ed177d::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df();
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_98514bb9_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_236bd226::C0 => {
r_5 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796();
}
__nm_Tstd_Option_236bd226::C1(__f0) => {
v_4 = __f0;
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e();
t_8 = t_7;
t_10 = 0u64;
t_11 = (x_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.schema.TenantSchema.grants_of");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = x_6[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_schema_Permission_grants_2675fc16(t_9);
t_8 = k_std_array_concat_24c5c3a1_u(t_8, t_13);
t_10 = (t_10).wrapping_add(1u64);
}
x_14 = t_8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
return k_std_set_of_array_893d8d87_u(t_15, x_14);
}

fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df__nm_init() -> Tstd_Option_236bd226 {
return Tstd_Option_236bd226 { v: Arc::new(__nm_Tstd_Option_236bd226::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df() -> Tstd_Option_236bd226 { __nm_konst(1652723229077667527u64, "k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df", k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df__nm_init) }

fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e__nm_init() -> Arc<Vec<Tstrata_types_Grant>> {
return Arc::new(Vec::<Tstrata_types_Grant>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e() -> Arc<Vec<Tstrata_types_Grant>> { __nm_konst(1743301634182450429u64, "k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e", k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e__nm_init) }

fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796__nm_init() -> Arc<Vec<Tstrata_types_Permission>> {
return Arc::new(Vec::<Tstrata_types_Permission>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796() -> Arc<Vec<Tstrata_types_Permission>> { __nm_konst(5342158373203208226u64, "k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796", k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TeamId) -> Tstd_Option_f234e490 {
let mut v_0: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_16f7a146_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d__nm_init() -> Tstd_Option_f234e490 {
return Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d() -> Tstd_Option_f234e490 { __nm_konst(10598126168806533867u64, "k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d", k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d__nm_init) }


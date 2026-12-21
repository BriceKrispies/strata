#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_set::*;

pub fn k_std_cmp_bool_a94df41e(mut a0: u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Tstd_Ordering { k_std_cmp_bool_a94df41e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Ordering>) };
}

fn k_std_cmp_bool_a94df41e_k197419f4__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_bool_a94df41e_k197419f4() -> Tstd_Ordering { __nm_konst(6905557663226183016u64, "k_std_cmp_bool_a94df41e_k197419f4", k_std_cmp_bool_a94df41e_k197419f4__nm_init) }

fn k_std_cmp_bool_a94df41e_k2de44c7d__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_bool_a94df41e_k2de44c7d() -> Tstd_Ordering { __nm_konst(13524803355405758258u64, "k_std_cmp_bool_a94df41e_k2de44c7d", k_std_cmp_bool_a94df41e_k2de44c7d__nm_init) }

fn k_std_cmp_bool_a94df41e_k49ee1bca__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_bool_a94df41e_k49ee1bca() -> Tstd_Ordering { __nm_konst(8117952092589769846u64, "k_std_cmp_bool_a94df41e_k49ee1bca", k_std_cmp_bool_a94df41e_k49ee1bca__nm_init) }

pub fn k_std_cmp_bool_a94df41e_l_0(mut cp_1: u8, mut a0: u8) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_7: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = ((cp_1) ^ (1u8));
if (t_2) != 0 {
r_3 = a0;
} else {
r_3 = 0u8;
}
if (r_3) != 0 {
r_7 = k_std_cmp_bool_a94df41e_k197419f4();
} else {
t_4 = ((a0) ^ (1u8));
if (t_4) != 0 {
r_5 = cp_1;
} else {
r_5 = 0u8;
}
if (r_5) != 0 {
r_6 = k_std_cmp_bool_a94df41e_k49ee1bca();
} else {
r_6 = k_std_cmp_bool_a94df41e_k2de44c7d();
}
r_7 = r_6;
}
return r_7;
}

pub fn k_std_cmp_bool_a94df41e_u(mut a0: u8, mut a1: u8) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut r_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = ((a0) ^ (1u8));
if (t_0) != 0 {
r_1 = a1;
} else {
r_1 = 0u8;
}
if (r_1) != 0 {
r_5 = k_std_cmp_bool_a94df41e_u_k35a46533();
} else {
t_2 = ((a1) ^ (1u8));
if (t_2) != 0 {
r_3 = a0;
} else {
r_3 = 0u8;
}
if (r_3) != 0 {
r_4 = k_std_cmp_bool_a94df41e_u_ka13ee9aa();
} else {
r_4 = k_std_cmp_bool_a94df41e_u_kd747508e();
}
r_5 = r_4;
}
return r_5;
}

fn k_std_cmp_bool_a94df41e_u_k35a46533__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_bool_a94df41e_u_k35a46533() -> Tstd_Ordering { __nm_konst(300331358209816786u64, "k_std_cmp_bool_a94df41e_u_k35a46533", k_std_cmp_bool_a94df41e_u_k35a46533__nm_init) }

fn k_std_cmp_bool_a94df41e_u_ka13ee9aa__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_bool_a94df41e_u_ka13ee9aa() -> Tstd_Ordering { __nm_konst(15430890755128084722u64, "k_std_cmp_bool_a94df41e_u_ka13ee9aa", k_std_cmp_bool_a94df41e_u_ka13ee9aa__nm_init) }

fn k_std_cmp_bool_a94df41e_u_kd747508e__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_bool_a94df41e_u_kd747508e() -> Tstd_Ordering { __nm_konst(11133735809102995804u64, "k_std_cmp_bool_a94df41e_u_kd747508e", k_std_cmp_bool_a94df41e_u_kd747508e__nm_init) }

pub fn k_std_cmp_i64_bee64939_u(mut a0: i64, mut a1: i64) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = (((a0) < (a1)) as u8);
if (t_0) != 0 {
r_3 = k_std_cmp_i64_bee64939_u_k8cdd766f();
} else {
t_1 = (((a1) < (a0)) as u8);
if (t_1) != 0 {
r_2 = k_std_cmp_i64_bee64939_u_k40e35a32();
} else {
r_2 = k_std_cmp_i64_bee64939_u_ke39fac11();
}
r_3 = r_2;
}
return r_3;
}

fn k_std_cmp_i64_bee64939_u_k40e35a32__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_i64_bee64939_u_k40e35a32() -> Tstd_Ordering { __nm_konst(8171877323765758008u64, "k_std_cmp_i64_bee64939_u_k40e35a32", k_std_cmp_i64_bee64939_u_k40e35a32__nm_init) }

fn k_std_cmp_i64_bee64939_u_k8cdd766f__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_i64_bee64939_u_k8cdd766f() -> Tstd_Ordering { __nm_konst(13299371956016050712u64, "k_std_cmp_i64_bee64939_u_k8cdd766f", k_std_cmp_i64_bee64939_u_k8cdd766f__nm_init) }

fn k_std_cmp_i64_bee64939_u_ke39fac11__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_i64_bee64939_u_ke39fac11() -> Tstd_Ordering { __nm_konst(7068551361816054569u64, "k_std_cmp_i64_bee64939_u_ke39fac11", k_std_cmp_i64_bee64939_u_ke39fac11__nm_init) }

pub fn k_std_cmp_int_5ed9dfa4(mut a0: Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Big| -> Tstd_Ordering { k_std_cmp_int_5ed9dfa4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstd_Ordering>) };
}

fn k_std_cmp_int_5ed9dfa4_k3b1f3784__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_int_5ed9dfa4_k3b1f3784() -> Tstd_Ordering { __nm_konst(7305072420770627092u64, "k_std_cmp_int_5ed9dfa4_k3b1f3784", k_std_cmp_int_5ed9dfa4_k3b1f3784__nm_init) }

fn k_std_cmp_int_5ed9dfa4_k54b1fa5b__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_int_5ed9dfa4_k54b1fa5b() -> Tstd_Ordering { __nm_konst(14772687291212367197u64, "k_std_cmp_int_5ed9dfa4_k54b1fa5b", k_std_cmp_int_5ed9dfa4_k54b1fa5b__nm_init) }

fn k_std_cmp_int_5ed9dfa4_k5edc981f__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_int_5ed9dfa4_k5edc981f() -> Tstd_Ordering { __nm_konst(2752119309537260128u64, "k_std_cmp_int_5ed9dfa4_k5edc981f", k_std_cmp_int_5ed9dfa4_k5edc981f__nm_init) }

pub fn k_std_cmp_int_5ed9dfa4_l_0(mut cp_1: Big, mut a0: Big) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = __nm_blt(cp_1.clone(), a0.clone());
if (t_2) != 0 {
r_5 = k_std_cmp_int_5ed9dfa4_k3b1f3784();
} else {
t_3 = __nm_blt(a0, cp_1);
if (t_3) != 0 {
r_4 = k_std_cmp_int_5ed9dfa4_k54b1fa5b();
} else {
r_4 = k_std_cmp_int_5ed9dfa4_k5edc981f();
}
r_5 = r_4;
}
return r_5;
}

pub fn k_std_cmp_str_ffdd67d4(mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Ordering { k_std_cmp_str_ffdd67d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>) };
}

fn k_std_cmp_str_ffdd67d4_k35cfdf92__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_str_ffdd67d4_k35cfdf92() -> Tstd_Ordering { __nm_konst(2972037818768985812u64, "k_std_cmp_str_ffdd67d4_k35cfdf92", k_std_cmp_str_ffdd67d4_k35cfdf92__nm_init) }

fn k_std_cmp_str_ffdd67d4_kb7585fd6__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_str_ffdd67d4_kb7585fd6() -> Tstd_Ordering { __nm_konst(604072454459800121u64, "k_std_cmp_str_ffdd67d4_kb7585fd6", k_std_cmp_str_ffdd67d4_kb7585fd6__nm_init) }

fn k_std_cmp_str_ffdd67d4_kc69e3180__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_str_ffdd67d4_kc69e3180() -> Tstd_Ordering { __nm_konst(17325312099311772382u64, "k_std_cmp_str_ffdd67d4_kc69e3180", k_std_cmp_str_ffdd67d4_kc69e3180__nm_init) }

pub fn k_std_cmp_str_ffdd67d4_l_0(mut cp_1: Arc<String>, mut a0: Arc<String>) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = __nm_slt(&*{cp_1.clone()}, &*{a0.clone()});
if (t_2) != 0 {
r_5 = k_std_cmp_str_ffdd67d4_k35cfdf92();
} else {
t_3 = __nm_slt(&*{a0}, &*{cp_1});
if (t_3) != 0 {
r_4 = k_std_cmp_str_ffdd67d4_kc69e3180();
} else {
r_4 = k_std_cmp_str_ffdd67d4_kb7585fd6();
}
r_5 = r_4;
}
return r_5;
}

pub fn k_std_cmp_str_ffdd67d4_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = __nm_slt(&*{a0.clone()}, &*{a1.clone()});
if (t_0) != 0 {
r_3 = k_std_cmp_str_ffdd67d4_u_kfe65b106();
} else {
t_1 = __nm_slt(&*{a1}, &*{a0});
if (t_1) != 0 {
r_2 = k_std_cmp_str_ffdd67d4_u_k9378074e();
} else {
r_2 = k_std_cmp_str_ffdd67d4_u_kf56e92dc();
}
r_3 = r_2;
}
return r_3;
}

fn k_std_cmp_str_ffdd67d4_u_k9378074e__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_str_ffdd67d4_u_k9378074e() -> Tstd_Ordering { __nm_konst(14412258452384348872u64, "k_std_cmp_str_ffdd67d4_u_k9378074e", k_std_cmp_str_ffdd67d4_u_k9378074e__nm_init) }

fn k_std_cmp_str_ffdd67d4_u_kf56e92dc__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_str_ffdd67d4_u_kf56e92dc() -> Tstd_Ordering { __nm_konst(12296537333108782219u64, "k_std_cmp_str_ffdd67d4_u_kf56e92dc", k_std_cmp_str_ffdd67d4_u_kf56e92dc__nm_init) }

fn k_std_cmp_str_ffdd67d4_u_kfe65b106__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_str_ffdd67d4_u_kfe65b106() -> Tstd_Ordering { __nm_konst(8615066113181240789u64, "k_std_cmp_str_ffdd67d4_u_kfe65b106", k_std_cmp_str_ffdd67d4_u_kfe65b106__nm_init) }

pub fn k_std_cmp_u32_05485ef5_u(mut a0: u32, mut a1: u32) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = (((a0) < (a1)) as u8);
if (t_0) != 0 {
r_3 = k_std_cmp_u32_05485ef5_u_kd8abfbdf();
} else {
t_1 = (((a1) < (a0)) as u8);
if (t_1) != 0 {
r_2 = k_std_cmp_u32_05485ef5_u_k59d33450();
} else {
r_2 = k_std_cmp_u32_05485ef5_u_k380634fb();
}
r_3 = r_2;
}
return r_3;
}

fn k_std_cmp_u32_05485ef5_u_k380634fb__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_u32_05485ef5_u_k380634fb() -> Tstd_Ordering { __nm_konst(516331925954449900u64, "k_std_cmp_u32_05485ef5_u_k380634fb", k_std_cmp_u32_05485ef5_u_k380634fb__nm_init) }

fn k_std_cmp_u32_05485ef5_u_k59d33450__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_u32_05485ef5_u_k59d33450() -> Tstd_Ordering { __nm_konst(7181230205741823849u64, "k_std_cmp_u32_05485ef5_u_k59d33450", k_std_cmp_u32_05485ef5_u_k59d33450__nm_init) }

fn k_std_cmp_u32_05485ef5_u_kd8abfbdf__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_u32_05485ef5_u_kd8abfbdf() -> Tstd_Ordering { __nm_konst(17866000820445013639u64, "k_std_cmp_u32_05485ef5_u_kd8abfbdf", k_std_cmp_u32_05485ef5_u_kd8abfbdf__nm_init) }

pub fn k_std_cmp_u64_e16f91d7(mut a0: u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Tstd_Ordering { k_std_cmp_u64_e16f91d7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstd_Ordering>) };
}

fn k_std_cmp_u64_e16f91d7_k6909ba86__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_u64_e16f91d7_k6909ba86() -> Tstd_Ordering { __nm_konst(8934837348846434065u64, "k_std_cmp_u64_e16f91d7_k6909ba86", k_std_cmp_u64_e16f91d7_k6909ba86__nm_init) }

fn k_std_cmp_u64_e16f91d7_k7d629856__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_u64_e16f91d7_k7d629856() -> Tstd_Ordering { __nm_konst(2288005301753707281u64, "k_std_cmp_u64_e16f91d7_k7d629856", k_std_cmp_u64_e16f91d7_k7d629856__nm_init) }

fn k_std_cmp_u64_e16f91d7_kc036f9b2__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_u64_e16f91d7_kc036f9b2() -> Tstd_Ordering { __nm_konst(2620992712593180970u64, "k_std_cmp_u64_e16f91d7_kc036f9b2", k_std_cmp_u64_e16f91d7_kc036f9b2__nm_init) }

pub fn k_std_cmp_u64_e16f91d7_l_0(mut cp_1: u64, mut a0: u64) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = (((cp_1) < (a0)) as u8);
if (t_2) != 0 {
r_5 = k_std_cmp_u64_e16f91d7_k7d629856();
} else {
t_3 = (((a0) < (cp_1)) as u8);
if (t_3) != 0 {
r_4 = k_std_cmp_u64_e16f91d7_kc036f9b2();
} else {
r_4 = k_std_cmp_u64_e16f91d7_k6909ba86();
}
r_5 = r_4;
}
return r_5;
}

pub fn k_std_cmp_u64_e16f91d7_u(mut a0: u64, mut a1: u64) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = (((a0) < (a1)) as u8);
if (t_0) != 0 {
r_3 = k_std_cmp_u64_e16f91d7_u_kd93f17df();
} else {
t_1 = (((a1) < (a0)) as u8);
if (t_1) != 0 {
r_2 = k_std_cmp_u64_e16f91d7_u_kddbac509();
} else {
r_2 = k_std_cmp_u64_e16f91d7_u_k1903ed84();
}
r_3 = r_2;
}
return r_3;
}

fn k_std_cmp_u64_e16f91d7_u_k1903ed84__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_u64_e16f91d7_u_k1903ed84() -> Tstd_Ordering { __nm_konst(3370064109598293129u64, "k_std_cmp_u64_e16f91d7_u_k1903ed84", k_std_cmp_u64_e16f91d7_u_k1903ed84__nm_init) }

fn k_std_cmp_u64_e16f91d7_u_kd93f17df__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_u64_e16f91d7_u_kd93f17df() -> Tstd_Ordering { __nm_konst(16434834350005211001u64, "k_std_cmp_u64_e16f91d7_u_kd93f17df", k_std_cmp_u64_e16f91d7_u_kd93f17df__nm_init) }

fn k_std_cmp_u64_e16f91d7_u_kddbac509__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_u64_e16f91d7_u_kddbac509() -> Tstd_Ordering { __nm_konst(12806560594308186899u64, "k_std_cmp_u64_e16f91d7_u_kddbac509", k_std_cmp_u64_e16f91d7_u_kddbac509__nm_init) }

pub fn k_std_cmp_u8_a8bc51a4(mut a0: u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Tstd_Ordering { k_std_cmp_u8_a8bc51a4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Ordering>) };
}

fn k_std_cmp_u8_a8bc51a4_k2fe65163__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_std_cmp_u8_a8bc51a4_k2fe65163() -> Tstd_Ordering { __nm_konst(7622772901682888835u64, "k_std_cmp_u8_a8bc51a4_k2fe65163", k_std_cmp_u8_a8bc51a4_k2fe65163__nm_init) }

fn k_std_cmp_u8_a8bc51a4_k4ac82150__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_std_cmp_u8_a8bc51a4_k4ac82150() -> Tstd_Ordering { __nm_konst(10371679428047235083u64, "k_std_cmp_u8_a8bc51a4_k4ac82150", k_std_cmp_u8_a8bc51a4_k4ac82150__nm_init) }

fn k_std_cmp_u8_a8bc51a4_k669f900d__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_std_cmp_u8_a8bc51a4_k669f900d() -> Tstd_Ordering { __nm_konst(7254973102085545170u64, "k_std_cmp_u8_a8bc51a4_k669f900d", k_std_cmp_u8_a8bc51a4_k669f900d__nm_init) }

pub fn k_std_cmp_u8_a8bc51a4_l_0(mut cp_1: u8, mut a0: u8) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = (((cp_1) < (a0)) as u8);
if (t_2) != 0 {
r_5 = k_std_cmp_u8_a8bc51a4_k2fe65163();
} else {
t_3 = (((a0) < (cp_1)) as u8);
if (t_3) != 0 {
r_4 = k_std_cmp_u8_a8bc51a4_k669f900d();
} else {
r_4 = k_std_cmp_u8_a8bc51a4_k4ac82150();
}
r_5 = r_4;
}
return r_5;
}


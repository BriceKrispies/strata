#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_int::*;
use nmkp_std_set::*;

pub fn k_std_f64_ryu_b6e9f87e_u(mut a0: Big, mut a1: Big) -> Tstd_Tuple2_686bac9e {
let mut t_0: Big;
let mut t_1: u8;
let mut r_2: Big;
let mut t_3: Big;
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_8: Big;
let mut x_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut x_13: u8;
let mut t_14: Big;
let mut x_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut t_18: u8;
let mut r_20: u8;
let mut r_21: Big;
let mut x_22: Big;
let mut t_23: Big;
let mut x_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut x_27: Big;
let mut t_28: Big;
let mut t_29: u8;
let mut r_204: Tstd_Tuple2_686bac9e;
t_0 = Big::S(0i64);
t_1 = __nm_beq(a1.clone(), t_0);
if (t_1) != 0 {
r_2 = Big::S(1i64);
} else {
r_2 = a1.clone();
}
t_3 = Big::S(1077i64);
x_4 = __nm_bsub(r_2, t_3);
t_5 = Big::S(0i64);
t_6 = __nm_beq(a1.clone(), t_5);
if (t_6) != 0 {
r_8 = a0.clone();
} else {
let mut t_7: Big;
t_7 = Big::S(4503599627370496i64);
r_8 = __nm_badd(a0.clone(), t_7);
}
x_9 = r_8;
t_10 = Big::S(2i64);
if (__nm_beq(t_10.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_11 = __nm_bemod(x_9.clone(), t_10);
t_12 = Big::S(0i64);
x_13 = __nm_beq(t_11, t_12);
t_14 = Big::S(4i64);
x_15 = __nm_bmul(t_14, x_9);
t_16 = Big::S(0i64);
t_17 = __nm_beq(a0, t_16);
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
r_20 = 1u8;
} else {
let mut t_19: Big;
t_19 = Big::S(1i64);
r_20 = __nm_ble(a1, t_19);
}
if (r_20) != 0 {
r_21 = Big::S(1i64);
} else {
r_21 = Big::S(0i64);
}
x_22 = r_21;
t_23 = Big::S(2i64);
x_24 = __nm_badd(x_15.clone(), t_23);
t_25 = Big::S(1i64);
t_26 = __nm_bsub(x_15.clone(), t_25);
x_27 = __nm_bsub(t_26, x_22.clone());
t_28 = Big::S(0i64);
t_29 = __nm_ble(t_28, x_4.clone());
if (t_29) != 0 {
r_204 = k_std_f64_ryu_b6e9f87e_u_o0(x_4, x_15, x_13, x_27, x_24);
} else {
r_204 = k_std_f64_ryu_b6e9f87e_u_o3(x_4, x_15, x_13, x_22, x_24, x_27);
}
return r_204;
}

pub fn k_std_f64_ryu_b6e9f87e_u_o0(mut x_4: Big, mut x_15: Big, mut x_13: u8, mut x_27: Big, mut x_24: Big) -> Tstd_Tuple2_686bac9e {
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut r_36: Big;
let mut x_37: Big;
let mut t_38: Big;
let mut x_39: Big;
let mut x_40: Big;
let mut t_41: Big;
let mut x_42: Big;
let mut t_43: Big;
let mut x_44: u8;
let mut r_48: u8;
let mut x_49: u8;
let mut r_52: u8;
let mut x_53: u8;
let mut r_54: u8;
let mut r_58: u8;
let mut x_59: u8;
let mut r_60: u8;
let mut r_65: u8;
let mut x_66: u8;
let mut r_67: u8;
let mut r_119: Tstd_Tuple2_686bac9e;
let mut r_204: Tstd_Tuple2_686bac9e;
t_30 = Big::S(78913i64);
t_31 = __nm_bmul(x_4.clone(), t_30);
t_32 = Big::S(262144i64);
if (__nm_beq(t_32.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_33 = __nm_bediv(t_31, t_32);
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_4.clone());
if (t_35) != 0 {
r_36 = Big::S(1i64);
} else {
r_36 = Big::S(0i64);
}
x_37 = __nm_bsub(t_33, r_36);
t_38 = Big::S(10i64);
x_39 = k_std_int_pow_4110ee14_u(t_38, x_37.clone());
x_40 = k_std_int_pow2_817abaa9(x_4);
t_41 = Big::S(5i64);
x_42 = k_std_int_pow_4110ee14_u(t_41, x_37.clone());
t_43 = Big::S(21i64);
x_44 = __nm_ble(x_37.clone(), t_43);
if (x_44) != 0 {
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Big;
t_45 = Big::S(5i64);
if (__nm_beq(t_45.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_46 = __nm_bemod(x_15.clone(), t_45);
t_47 = Big::S(0i64);
r_48 = __nm_beq(t_46, t_47);
} else {
r_48 = 0u8;
}
x_49 = r_48;
if (x_49) != 0 {
let mut t_50: Big;
let mut t_51: Big;
if (__nm_beq(x_42.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_50 = __nm_bemod(x_15.clone(), x_42.clone());
t_51 = Big::S(0i64);
r_52 = __nm_beq(t_50, t_51);
} else {
r_52 = 0u8;
}
x_53 = r_52;
if (x_44) != 0 {
r_54 = ((x_49) ^ (1u8));
} else {
r_54 = 0u8;
}
if (r_54) != 0 {
let mut r_57: u8;
if (x_13) != 0 {
let mut t_55: Big;
let mut t_56: Big;
if (__nm_beq(x_42.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_55 = __nm_bemod(x_27.clone(), x_42.clone());
t_56 = Big::S(0i64);
r_57 = __nm_beq(t_55, t_56);
} else {
r_57 = 0u8;
}
r_58 = r_57;
} else {
r_58 = 0u8;
}
x_59 = r_58;
if (x_44) != 0 {
r_60 = ((x_49) ^ (1u8));
} else {
r_60 = 0u8;
}
if (r_60) != 0 {
let mut t_61: u8;
let mut r_64: u8;
t_61 = ((x_13) ^ (1u8));
if (t_61) != 0 {
let mut t_62: Big;
let mut t_63: Big;
if (__nm_beq(x_42.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_62 = __nm_bemod(x_24.clone(), x_42);
t_63 = Big::S(0i64);
r_64 = __nm_beq(t_62, t_63);
} else {
r_64 = 0u8;
}
r_65 = r_64;
} else {
r_65 = 0u8;
}
x_66 = r_65;
if (x_59) != 0 {
r_67 = 1u8;
} else {
r_67 = x_53;
}
if (r_67) != 0 {
r_119 = k_std_f64_ryu_b6e9f87e_u_o1(x_15, x_40, x_39, x_24, x_66, x_27, x_59, x_53, x_37, x_13);
} else {
r_119 = k_std_f64_ryu_b6e9f87e_u_o2(x_27, x_40, x_39, x_24, x_66, x_15, x_37);
}
r_204 = r_119;
return r_204;
}

pub fn k_std_f64_ryu_b6e9f87e_u_o1(mut x_15: Big, mut x_40: Big, mut x_39: Big, mut x_24: Big, mut x_66: u8, mut x_27: Big, mut x_59: u8, mut x_53: u8, mut x_37: Big, mut x_13: u8) -> Tstd_Tuple2_686bac9e {
let mut t_68: Big;
let mut t_69: Big;
let mut t_70: Big;
let mut t_71: Big;
let mut r_72: Big;
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: Big;
let mut t_76: Big;
let mut r_119: Tstd_Tuple2_686bac9e;
t_68 = __nm_bmul(x_15, x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_69 = __nm_bediv(t_68, x_39.clone());
t_70 = __nm_bmul(x_24, x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_71 = __nm_bediv(t_70, x_39.clone());
if (x_66) != 0 {
r_72 = Big::S(1i64);
} else {
r_72 = Big::S(0i64);
}
t_73 = __nm_bsub(t_71, r_72);
t_74 = __nm_bmul(x_27, x_40);
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_75 = __nm_bediv(t_74, x_39);
t_76 = Big::S(0i64);
r_119 = k_std_f64_ryu_general_f22b3d1d_u(t_69, t_73, t_75, x_59, x_53, t_76, x_37, x_13);
return r_119;
}

pub fn k_std_f64_ryu_b6e9f87e_u_o2(mut x_27: Big, mut x_40: Big, mut x_39: Big, mut x_24: Big, mut x_66: u8, mut x_15: Big, mut x_37: Big) -> Tstd_Tuple2_686bac9e {
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: Big;
let mut r_83: Big;
let mut t_84: Big;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: u8;
let mut r_118: Tstd_Tuple2_686bac9e;
let mut r_119: Tstd_Tuple2_686bac9e;
t_77 = __nm_bmul(x_27.clone(), x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_78 = __nm_bediv(t_77, x_39.clone());
t_79 = Big::S(100i64);
if (__nm_beq(t_79.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_80 = __nm_bediv(t_78, t_79);
t_81 = __nm_bmul(x_24.clone(), x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_82 = __nm_bediv(t_81, x_39.clone());
if (x_66) != 0 {
r_83 = Big::S(1i64);
} else {
r_83 = Big::S(0i64);
}
t_84 = __nm_bsub(t_82, r_83);
t_85 = Big::S(100i64);
if (__nm_beq(t_85.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_86 = __nm_bediv(t_84, t_85);
t_87 = __nm_blt(t_80, t_86);
if (t_87) != 0 {
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: Big;
let mut t_93: Big;
let mut r_94: Big;
let mut t_95: Big;
let mut t_96: Big;
let mut t_97: Big;
let mut t_98: Big;
let mut t_99: Big;
let mut t_100: Big;
let mut t_101: Big;
let mut t_102: Big;
let mut t_103: Big;
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: Big;
let mut t_107: u8;
let mut t_108: Big;
let mut t_109: Big;
t_88 = __nm_bmul(x_15.clone(), x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_89 = __nm_bediv(t_88, x_39.clone());
t_90 = Big::S(100i64);
if (__nm_beq(t_90.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_91 = __nm_bediv(t_89, t_90);
t_92 = __nm_bmul(x_24, x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_93 = __nm_bediv(t_92, x_39.clone());
if (x_66) != 0 {
r_94 = Big::S(1i64);
} else {
r_94 = Big::S(0i64);
}
t_95 = __nm_bsub(t_93, r_94);
t_96 = Big::S(100i64);
if (__nm_beq(t_96.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_97 = __nm_bediv(t_95, t_96);
t_98 = __nm_bmul(x_27, x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_99 = __nm_bediv(t_98, x_39.clone());
t_100 = Big::S(100i64);
if (__nm_beq(t_100.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_101 = __nm_bediv(t_99, t_100);
t_102 = Big::S(50i64);
t_103 = __nm_bmul(x_15, x_40);
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_104 = __nm_bediv(t_103, x_39);
t_105 = Big::S(100i64);
if (__nm_beq(t_105.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_106 = __nm_bemod(t_104, t_105);
t_107 = __nm_ble(t_102, t_106);
t_108 = Big::S(2i64);
t_109 = __nm_badd(x_37, t_108);
r_118 = k_std_f64_ryu_common_dc192f38_u(t_91, t_97, t_101, t_107, t_109);
} else {
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: Big;
let mut r_114: Big;
let mut t_115: Big;
let mut t_116: Big;
let mut t_117: Big;
t_110 = __nm_bmul(x_15, x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_111 = __nm_bediv(t_110, x_39.clone());
t_112 = __nm_bmul(x_24, x_40.clone());
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_113 = __nm_bediv(t_112, x_39.clone());
if (x_66) != 0 {
r_114 = Big::S(1i64);
} else {
r_114 = Big::S(0i64);
}
t_115 = __nm_bsub(t_113, r_114);
t_116 = __nm_bmul(x_27, x_40);
if (__nm_beq(x_39.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_117 = __nm_bediv(t_116, x_39);
r_118 = k_std_f64_ryu_common_dc192f38_u(t_111, t_115, t_117, 0u8, x_37);
}
r_119 = r_118;
return r_119;
}

pub fn k_std_f64_ryu_b6e9f87e_u_o3(mut x_4: Big, mut x_15: Big, mut x_13: u8, mut x_22: Big, mut x_24: Big, mut x_27: Big) -> Tstd_Tuple2_686bac9e {
let mut x_120: Big;
let mut t_121: Big;
let mut t_122: Big;
let mut t_123: Big;
let mut t_124: Big;
let mut t_125: Big;
let mut t_126: u8;
let mut r_127: Big;
let mut x_128: Big;
let mut t_129: Big;
let mut t_130: Big;
let mut x_131: Big;
let mut x_132: Big;
let mut t_133: Big;
let mut x_134: u8;
let mut r_140: u8;
let mut x_141: u8;
let mut r_144: u8;
let mut x_145: u8;
let mut r_146: u8;
let mut x_147: u8;
let mut r_148: u8;
let mut r_203: Tstd_Tuple2_686bac9e;
let mut r_204: Tstd_Tuple2_686bac9e;
x_120 = __nm_bneg(x_4.clone());
t_121 = Big::S(732923i64);
t_122 = __nm_bmul(x_120.clone(), t_121);
t_123 = Big::S(1048576i64);
if (__nm_beq(t_123.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_124 = __nm_bediv(t_122, t_123);
t_125 = Big::S(1i64);
t_126 = __nm_blt(t_125, x_120.clone());
if (t_126) != 0 {
r_127 = Big::S(1i64);
} else {
r_127 = Big::S(0i64);
}
x_128 = __nm_bsub(t_124, r_127);
t_129 = Big::S(5i64);
t_130 = __nm_bsub(x_120, x_128.clone());
x_131 = k_std_int_pow_4110ee14_u(t_129, t_130);
x_132 = k_std_int_pow2_817abaa9(x_128.clone());
t_133 = Big::S(1i64);
x_134 = __nm_ble(x_128.clone(), t_133);
if (x_134) != 0 {
r_140 = 1u8;
} else {
let mut t_135: Big;
let mut t_136: u8;
let mut r_139: u8;
t_135 = Big::S(63i64);
t_136 = __nm_blt(x_128.clone(), t_135);
if (t_136) != 0 {
let mut t_137: Big;
let mut t_138: Big;
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_137 = __nm_bemod(x_15.clone(), x_132.clone());
t_138 = Big::S(0i64);
r_139 = __nm_beq(t_137, t_138);
} else {
r_139 = 0u8;
}
r_140 = r_139;
}
x_141 = r_140;
if (x_134) != 0 {
let mut r_143: u8;
if (x_13) != 0 {
let mut t_142: Big;
t_142 = Big::S(1i64);
r_143 = __nm_beq(x_22, t_142);
} else {
r_143 = 0u8;
}
r_144 = r_143;
} else {
r_144 = 0u8;
}
x_145 = r_144;
if (x_134) != 0 {
r_146 = ((x_13) ^ (1u8));
} else {
r_146 = 0u8;
}
x_147 = r_146;
if (x_145) != 0 {
r_148 = 1u8;
} else {
r_148 = x_141;
}
if (r_148) != 0 {
r_203 = k_std_f64_ryu_b6e9f87e_u_o4(x_15, x_131, x_132, x_24, x_147, x_27, x_128, x_4, x_145, x_141, x_13);
} else {
r_203 = k_std_f64_ryu_b6e9f87e_u_o5(x_27, x_131, x_132, x_24, x_147, x_15, x_128, x_4);
}
r_204 = r_203;
return r_204;
}

pub fn k_std_f64_ryu_b6e9f87e_u_o4(mut x_15: Big, mut x_131: Big, mut x_132: Big, mut x_24: Big, mut x_147: u8, mut x_27: Big, mut x_128: Big, mut x_4: Big, mut x_145: u8, mut x_141: u8, mut x_13: u8) -> Tstd_Tuple2_686bac9e {
let mut t_149: Big;
let mut t_150: Big;
let mut t_151: Big;
let mut t_152: Big;
let mut r_153: Big;
let mut t_154: Big;
let mut t_155: Big;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: Big;
let mut r_203: Tstd_Tuple2_686bac9e;
t_149 = __nm_bmul(x_15, x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_150 = __nm_bediv(t_149, x_132.clone());
t_151 = __nm_bmul(x_24, x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_152 = __nm_bediv(t_151, x_132.clone());
if (x_147) != 0 {
r_153 = Big::S(1i64);
} else {
r_153 = Big::S(0i64);
}
t_154 = __nm_bsub(t_152, r_153);
t_155 = __nm_bmul(x_27, x_131);
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_156 = __nm_bediv(t_155, x_132);
t_157 = Big::S(0i64);
t_158 = __nm_badd(x_128, x_4);
r_203 = k_std_f64_ryu_general_f22b3d1d_u(t_150, t_154, t_156, x_145, x_141, t_157, t_158, x_13);
return r_203;
}

pub fn k_std_f64_ryu_b6e9f87e_u_o5(mut x_27: Big, mut x_131: Big, mut x_132: Big, mut x_24: Big, mut x_147: u8, mut x_15: Big, mut x_128: Big, mut x_4: Big) -> Tstd_Tuple2_686bac9e {
let mut t_159: Big;
let mut t_160: Big;
let mut t_161: Big;
let mut t_162: Big;
let mut t_163: Big;
let mut t_164: Big;
let mut r_165: Big;
let mut t_166: Big;
let mut t_167: Big;
let mut t_168: Big;
let mut t_169: u8;
let mut r_202: Tstd_Tuple2_686bac9e;
let mut r_203: Tstd_Tuple2_686bac9e;
t_159 = __nm_bmul(x_27.clone(), x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_160 = __nm_bediv(t_159, x_132.clone());
t_161 = Big::S(100i64);
if (__nm_beq(t_161.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_162 = __nm_bediv(t_160, t_161);
t_163 = __nm_bmul(x_24.clone(), x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_164 = __nm_bediv(t_163, x_132.clone());
if (x_147) != 0 {
r_165 = Big::S(1i64);
} else {
r_165 = Big::S(0i64);
}
t_166 = __nm_bsub(t_164, r_165);
t_167 = Big::S(100i64);
if (__nm_beq(t_167.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_168 = __nm_bediv(t_166, t_167);
t_169 = __nm_blt(t_162, t_168);
if (t_169) != 0 {
let mut t_170: Big;
let mut t_171: Big;
let mut t_172: Big;
let mut t_173: Big;
let mut t_174: Big;
let mut t_175: Big;
let mut r_176: Big;
let mut t_177: Big;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: Big;
let mut t_181: Big;
let mut t_182: Big;
let mut t_183: Big;
let mut t_184: Big;
let mut t_185: Big;
let mut t_186: Big;
let mut t_187: Big;
let mut t_188: Big;
let mut t_189: u8;
let mut t_190: Big;
let mut t_191: Big;
let mut t_192: Big;
t_170 = __nm_bmul(x_15.clone(), x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_171 = __nm_bediv(t_170, x_132.clone());
t_172 = Big::S(100i64);
if (__nm_beq(t_172.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_173 = __nm_bediv(t_171, t_172);
t_174 = __nm_bmul(x_24, x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_175 = __nm_bediv(t_174, x_132.clone());
if (x_147) != 0 {
r_176 = Big::S(1i64);
} else {
r_176 = Big::S(0i64);
}
t_177 = __nm_bsub(t_175, r_176);
t_178 = Big::S(100i64);
if (__nm_beq(t_178.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_179 = __nm_bediv(t_177, t_178);
t_180 = __nm_bmul(x_27, x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_181 = __nm_bediv(t_180, x_132.clone());
t_182 = Big::S(100i64);
if (__nm_beq(t_182.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_183 = __nm_bediv(t_181, t_182);
t_184 = Big::S(50i64);
t_185 = __nm_bmul(x_15, x_131);
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_186 = __nm_bediv(t_185, x_132);
t_187 = Big::S(100i64);
if (__nm_beq(t_187.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_188 = __nm_bemod(t_186, t_187);
t_189 = __nm_ble(t_184, t_188);
t_190 = __nm_badd(x_128, x_4);
t_191 = Big::S(2i64);
t_192 = __nm_badd(t_190, t_191);
r_202 = k_std_f64_ryu_common_dc192f38_u(t_173, t_179, t_183, t_189, t_192);
} else {
let mut t_193: Big;
let mut t_194: Big;
let mut t_195: Big;
let mut t_196: Big;
let mut r_197: Big;
let mut t_198: Big;
let mut t_199: Big;
let mut t_200: Big;
let mut t_201: Big;
t_193 = __nm_bmul(x_15, x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_194 = __nm_bediv(t_193, x_132.clone());
t_195 = __nm_bmul(x_24, x_131.clone());
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_196 = __nm_bediv(t_195, x_132.clone());
if (x_147) != 0 {
r_197 = Big::S(1i64);
} else {
r_197 = Big::S(0i64);
}
t_198 = __nm_bsub(t_196, r_197);
t_199 = __nm_bmul(x_27, x_131);
if (__nm_beq(x_132.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu", &*{"division by zero"});
} else {
}
t_200 = __nm_bediv(t_199, x_132);
t_201 = __nm_badd(x_128, x_4);
r_202 = k_std_f64_ryu_common_dc192f38_u(t_194, t_198, t_200, 0u8, t_201);
}
r_203 = r_202;
return r_203;
}

pub fn k_std_f64_ryu_common_dc192f38_u(mut a0: Big, mut a1: Big, mut a2: Big, mut a3: u8, mut a4: Big) -> Tstd_Tuple2_686bac9e {
'l_tail: loop {
__nm_tick("std.f64.ryu_common");
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_21: Tstd_Tuple2_686bac9e;
t_0 = Big::S(10i64);
if (__nm_beq(t_0.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_common", &*{"division by zero"});
} else {
}
t_1 = __nm_bediv(a2.clone(), t_0);
t_2 = Big::S(10i64);
if (__nm_beq(t_2.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_common", &*{"division by zero"});
} else {
}
t_3 = __nm_bediv(a1.clone(), t_2);
t_4 = __nm_blt(t_1, t_3);
if (t_4) != 0 {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut t_15: Big;
let mut t_16: Big;
let mut tcp_a0: Big;
let mut tcp_a1: Big;
let mut tcp_a2: Big;
let mut tcp_a3: u8;
let mut tcp_a4: Big;
t_5 = Big::S(10i64);
if (__nm_beq(t_5.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_common", &*{"division by zero"});
} else {
}
t_6 = __nm_bediv(a0.clone(), t_5);
t_7 = Big::S(10i64);
if (__nm_beq(t_7.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_common", &*{"division by zero"});
} else {
}
t_8 = __nm_bediv(a1, t_7);
t_9 = Big::S(10i64);
if (__nm_beq(t_9.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_common", &*{"division by zero"});
} else {
}
t_10 = __nm_bediv(a2, t_9);
t_11 = Big::S(5i64);
t_12 = Big::S(10i64);
if (__nm_beq(t_12.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_common", &*{"division by zero"});
} else {
}
t_13 = __nm_bemod(a0, t_12);
t_14 = __nm_ble(t_11, t_13);
t_15 = Big::S(1i64);
t_16 = __nm_badd(a4, t_15);
tcp_a0 = t_6;
tcp_a1 = t_8;
tcp_a2 = t_10;
tcp_a3 = t_14;
tcp_a4 = t_16;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
} else {
let mut t_17: u8;
let mut r_18: u8;
let mut r_19: Big;
let mut t_20: Big;
t_17 = __nm_beq(a0.clone(), a2);
if (t_17) != 0 {
r_18 = 1u8;
} else {
r_18 = a3;
}
if (r_18) != 0 {
r_19 = Big::S(1i64);
} else {
r_19 = Big::S(0i64);
}
t_20 = __nm_badd(a0, r_19);
r_21 = Tstd_Tuple2_686bac9e { f_0: t_20, f_1: a4 };
}
return r_21;
}
}

pub fn k_std_f64_ryu_general_f22b3d1d_u(mut a0: Big, mut a1: Big, mut a2: Big, mut a3: u8, mut a4: u8, mut a5: Big, mut a6: Big, mut a7: u8) -> Tstd_Tuple2_686bac9e {
'l_tail: loop {
__nm_tick("std.f64.ryu_general");
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_22: Tstd_Tuple2_686bac9e;
t_0 = Big::S(10i64);
if (__nm_beq(t_0.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_general", &*{"division by zero"});
} else {
}
t_1 = __nm_bediv(a2.clone(), t_0);
t_2 = Big::S(10i64);
if (__nm_beq(t_2.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_general", &*{"division by zero"});
} else {
}
t_3 = __nm_bediv(a1.clone(), t_2);
t_4 = __nm_blt(t_1, t_3);
if (t_4) != 0 {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut r_14: u8;
let mut r_16: u8;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut tcp_a0: Big;
let mut tcp_a1: Big;
let mut tcp_a2: Big;
let mut tcp_a3: u8;
let mut tcp_a4: u8;
let mut tcp_a5: Big;
let mut tcp_a6: Big;
let mut tcp_a7: u8;
t_5 = Big::S(10i64);
if (__nm_beq(t_5.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_general", &*{"division by zero"});
} else {
}
t_6 = __nm_bediv(a0.clone(), t_5);
t_7 = Big::S(10i64);
if (__nm_beq(t_7.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_general", &*{"division by zero"});
} else {
}
t_8 = __nm_bediv(a1, t_7);
t_9 = Big::S(10i64);
if (__nm_beq(t_9.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_general", &*{"division by zero"});
} else {
}
t_10 = __nm_bediv(a2.clone(), t_9);
if (a3) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
t_11 = Big::S(10i64);
if (__nm_beq(t_11.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_general", &*{"division by zero"});
} else {
}
t_12 = __nm_bemod(a2, t_11);
t_13 = Big::S(0i64);
r_14 = __nm_beq(t_12, t_13);
} else {
r_14 = 0u8;
}
if (a4) != 0 {
let mut t_15: Big;
t_15 = Big::S(0i64);
r_16 = __nm_beq(a5, t_15);
} else {
r_16 = 0u8;
}
t_17 = Big::S(10i64);
if (__nm_beq(t_17.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_general", &*{"division by zero"});
} else {
}
t_18 = __nm_bemod(a0, t_17);
t_19 = Big::S(1i64);
t_20 = __nm_badd(a6, t_19);
tcp_a0 = t_6;
tcp_a1 = t_8;
tcp_a2 = t_10;
tcp_a3 = r_14;
tcp_a4 = r_16;
tcp_a5 = t_18;
tcp_a6 = t_20;
tcp_a7 = a7;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
continue 'l_tail;
} else {
let mut r_21: Tstd_Tuple2_686bac9e;
if (a3) != 0 {
r_21 = k_std_f64_ryu_trailing_dc426adc_u(a0, a1, a2, a4, a5, a6, a7);
} else {
r_21 = k_std_f64_ryu_round_0e69a43e_u(a0, a2, 0u8, a4, a5, a6, a7);
}
r_22 = r_21;
}
return r_22;
}
}

pub fn k_std_f64_ryu_round_0e69a43e_u(mut a0: Big, mut a1: Big, mut a2: u8, mut a3: u8, mut a4: Big, mut a5: Big, mut a6: u8) -> Tstd_Tuple2_686bac9e {
let mut r_1: u8;
let mut r_5: u8;
let mut r_6: Big;
let mut x_7: Big;
let mut t_8: u8;
let mut r_11: u8;
let mut r_13: u8;
let mut r_14: Big;
let mut t_15: Big;
if (a3) != 0 {
let mut t_0: Big;
t_0 = Big::S(5i64);
r_1 = __nm_beq(a4.clone(), t_0);
} else {
r_1 = 0u8;
}
if (r_1) != 0 {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
t_2 = Big::S(2i64);
if (__nm_beq(t_2.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_round", &*{"division by zero"});
} else {
}
t_3 = __nm_bemod(a0.clone(), t_2);
t_4 = Big::S(0i64);
r_5 = __nm_beq(t_3, t_4);
} else {
r_5 = 0u8;
}
if (r_5) != 0 {
r_6 = Big::S(4i64);
} else {
r_6 = a4;
}
x_7 = r_6;
t_8 = __nm_beq(a0.clone(), a1);
if (t_8) != 0 {
let mut t_9: u8;
let mut r_10: u8;
t_9 = ((a6) ^ (1u8));
if (t_9) != 0 {
r_10 = 1u8;
} else {
r_10 = ((a2) ^ (1u8));
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
if (r_11) != 0 {
r_13 = 1u8;
} else {
let mut t_12: Big;
t_12 = Big::S(5i64);
r_13 = __nm_ble(t_12, x_7);
}
if (r_13) != 0 {
r_14 = Big::S(1i64);
} else {
r_14 = Big::S(0i64);
}
t_15 = __nm_badd(a0, r_14);
return Tstd_Tuple2_686bac9e { f_0: t_15, f_1: a5 };
}

pub fn k_std_f64_ryu_trailing_dc426adc_u(mut a0: Big, mut a1: Big, mut a2: Big, mut a3: u8, mut a4: Big, mut a5: Big, mut a6: u8) -> Tstd_Tuple2_686bac9e {
'l_tail: loop {
__nm_tick("std.f64.ryu_trailing");
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_16: Tstd_Tuple2_686bac9e;
t_0 = Big::S(10i64);
if (__nm_beq(t_0.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_trailing", &*{"division by zero"});
} else {
}
t_1 = __nm_bemod(a2.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut r_11: u8;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut tcp_a0: Big;
let mut tcp_a1: Big;
let mut tcp_a2: Big;
let mut tcp_a3: u8;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
let mut tcp_a6: u8;
t_4 = Big::S(10i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_trailing", &*{"division by zero"});
} else {
}
t_5 = __nm_bediv(a0.clone(), t_4);
t_6 = Big::S(10i64);
if (__nm_beq(t_6.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_trailing", &*{"division by zero"});
} else {
}
t_7 = __nm_bediv(a1, t_6);
t_8 = Big::S(10i64);
if (__nm_beq(t_8.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_trailing", &*{"division by zero"});
} else {
}
t_9 = __nm_bediv(a2, t_8);
if (a3) != 0 {
let mut t_10: Big;
t_10 = Big::S(0i64);
r_11 = __nm_beq(a4, t_10);
} else {
r_11 = 0u8;
}
t_12 = Big::S(10i64);
if (__nm_beq(t_12.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.ryu_trailing", &*{"division by zero"});
} else {
}
t_13 = __nm_bemod(a0, t_12);
t_14 = Big::S(1i64);
t_15 = __nm_badd(a5, t_14);
tcp_a0 = t_5;
tcp_a1 = t_7;
tcp_a2 = t_9;
tcp_a3 = r_11;
tcp_a4 = t_13;
tcp_a5 = t_15;
tcp_a6 = a6;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
} else {
r_16 = k_std_f64_ryu_round_0e69a43e_u(a0, a2, 1u8, a3, a4, a5, a6);
}
return r_16;
}
}

pub fn k_std_f64_to_text_e02108a5(mut a0: f64) -> Arc<String> {
let mut t_0: u64;
let mut x_1: Big;
let mut t_2: Big;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut x_7: Big;
let mut t_8: Big;
let mut x_9: u8;
let mut t_10: Big;
let mut t_11: u8;
let mut r_95: Arc<String>;
t_0 = ((a0).to_bits()) as u64;
x_1 = __nm_bofu(((t_0) as u128));
t_2 = Big::S(4503599627370496i64);
if (__nm_beq(t_2.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.to_text", &*{"division by zero"});
} else {
}
x_3 = __nm_bemod(x_1.clone(), t_2);
t_4 = Big::S(4503599627370496i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.to_text", &*{"division by zero"});
} else {
}
t_5 = __nm_bediv(x_1.clone(), t_4);
t_6 = Big::S(2048i64);
if (__nm_beq(t_6.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.f64.to_text", &*{"division by zero"});
} else {
}
x_7 = __nm_bemod(t_5, t_6);
t_8 = k_std_f64_to_text_e02108a5_k6994566d();
x_9 = __nm_ble(t_8, x_1);
t_10 = Big::S(2047i64);
t_11 = __nm_beq(x_7.clone(), t_10);
if (t_11) != 0 {
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut r_16: Arc<String>;
t_12 = Big::S(0i64);
t_13 = __nm_beq(x_3, t_12);
t_14 = ((t_13) ^ (1u8));
if (t_14) != 0 {
r_16 = __nm_t598ed82e6f03cede();
} else {
let mut r_15: Arc<String>;
if (x_9) != 0 {
r_15 = __nm_t76fd7abd404ac2eb();
} else {
r_15 = __nm_t386a9d07ed3f99e2();
}
r_16 = r_15;
}
r_95 = r_16;
} else {
r_95 = k_std_f64_to_text_e02108a5_o0(x_9, x_7, x_3);
}
return r_95;
}

fn k_std_f64_to_text_e02108a5_k6994566d__nm_init() -> Big {
return __nm_blit("9223372036854775808");
}

pub fn k_std_f64_to_text_e02108a5_k6994566d() -> Big { __NM_KS.with(|k| __nm_kget(&k.k_std_f64_to_text_e02108a5_k6994566d, k_std_f64_to_text_e02108a5_k6994566d__nm_init)) }

pub fn k_std_f64_to_text_e02108a5_o0(mut x_9: u8, mut x_7: Big, mut x_3: Big) -> Arc<String> {
let mut r_17: Arc<String>;
let mut t_18: Big;
let mut t_19: u8;
let mut r_21: u8;
let mut r_94: Arc<String>;
let mut r_95: Arc<String>;
if (x_9) != 0 {
r_17 = __nm_t3b8cd80840d11ba8();
} else {
r_17 = __nm_t3776096e9733584b();
}
t_18 = Big::S(0i64);
t_19 = __nm_beq(x_7.clone(), t_18);
if (t_19) != 0 {
let mut t_20: Big;
t_20 = Big::S(0i64);
r_21 = __nm_beq(x_3.clone(), t_20);
} else {
r_21 = 0u8;
}
if (r_21) != 0 {
r_94 = __nm_t26d43b9fdb031185();
} else {
r_94 = k_std_f64_to_text_e02108a5_o1(x_3, x_7);
}
r_95 = __nm_cat(r_17, &*{r_94});
return r_95;
}

pub fn k_std_f64_to_text_e02108a5_o1(mut x_3: Big, mut x_7: Big) -> Arc<String> {
let mut t_22: Tstd_Tuple2_686bac9e;
let mut x_23: Arc<String>;
let mut x_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut x_27: Big;
let mut t_28: Big;
let mut t_29: u8;
let mut r_31: u8;
let mut r_93: Arc<String>;
let mut r_94: Arc<String>;
t_22 = k_std_f64_ryu_b6e9f87e_u(x_3, x_7);
x_23 = __nm_bdec(t_22.f_0);
x_24 = __nm_bofu(((__nm_sblen(&*{x_23.as_str()})) as u128));
t_25 = Big::S(1i64);
t_26 = __nm_bsub(x_24.clone(), t_25);
x_27 = __nm_badd(t_22.f_1, t_26);
t_28 = Big::S(-5i64);
t_29 = __nm_ble(t_28, x_27.clone());
if (t_29) != 0 {
let mut t_30: Big;
t_30 = Big::S(15i64);
r_31 = __nm_ble(x_27.clone(), t_30);
} else {
r_31 = 0u8;
}
if (r_31) != 0 {
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_69: Arc<String>;
t_32 = Big::S(1i64);
t_33 = __nm_bsub(x_24.clone(), t_32);
t_34 = __nm_ble(t_33, x_27.clone());
if (t_34) != 0 {
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: u64;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
t_35 = Big::S(0i64);
t_36 = Big::S(1i64);
t_37 = __nm_badd(x_27, t_36);
t_38 = __nm_bsub(t_37, x_24);
t_39 = __nm_bofu(((__nm_sblen(&*{"0000000000000000000000000"})) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), t_35.clone())) | (__nm_blt(__nm_bsub(t_39.clone(), t_35.clone()), t_38.clone())))))))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: range out of bounds"});
} else {
}
t_40 = (((__nm_btos(t_35.clone())) as u64)).wrapping_add(((__nm_btos(t_38.clone())) as u64));
if ((((((__nm_sbound(&*{"0000000000000000000000000"}, ((__nm_btos(t_35.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{"0000000000000000000000000"}, t_40)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_41 = __nm_sslice(&*{"0000000000000000000000000"}, ((__nm_btos(t_35)) as u64), ((__nm_btos(t_38)) as u64));
t_42 = __nm_cat(x_23, &*{t_41});
r_69 = __nm_cat(t_42, &*{".0"});
} else {
let mut t_43: Big;
let mut t_44: u8;
let mut r_68: Arc<String>;
t_43 = Big::S(0i64);
t_44 = __nm_ble(t_43, x_27.clone());
if (t_44) != 0 {
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: u64;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: u64;
let mut t_59: Arc<String>;
t_45 = Big::S(0i64);
t_46 = Big::S(1i64);
t_47 = __nm_badd(x_27.clone(), t_46);
t_48 = __nm_bofu(((__nm_sblen(&*{x_23.as_str()})) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_48.clone(), t_45.clone())) | (__nm_blt(__nm_bsub(t_48.clone(), t_45.clone()), t_47.clone())))))))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: range out of bounds"});
} else {
}
t_49 = (((__nm_btos(t_45.clone())) as u64)).wrapping_add(((__nm_btos(t_47.clone())) as u64));
if ((((((__nm_sbound(&*{x_23.as_str()}, ((__nm_btos(t_45.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_23.as_str()}, t_49)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_50 = __nm_sslice(&*{x_23.as_str()}, ((__nm_btos(t_45)) as u64), ((__nm_btos(t_47)) as u64));
t_51 = __nm_cat(t_50, &*{"."});
t_52 = Big::S(1i64);
t_53 = __nm_badd(x_27.clone(), t_52);
t_54 = __nm_bsub(x_24, x_27);
t_55 = Big::S(1i64);
t_56 = __nm_bsub(t_54, t_55);
t_57 = __nm_bofu(((__nm_sblen(&*{x_23.as_str()})) as u128));
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), t_53.clone())) | (__nm_blt(__nm_bsub(t_57.clone(), t_53.clone()), t_56.clone())))))))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: range out of bounds"});
} else {
}
t_58 = (((__nm_btos(t_53.clone())) as u64)).wrapping_add(((__nm_btos(t_56.clone())) as u64));
if ((((((__nm_sbound(&*{x_23.as_str()}, ((__nm_btos(t_53.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_23.as_str()}, t_58)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_59 = __nm_sslice(&*{x_23}, ((__nm_btos(t_53)) as u64), ((__nm_btos(t_56)) as u64));
r_68 = __nm_cat(t_51, &*{t_59});
} else {
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: Big;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: u64;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
t_60 = Big::S(0i64);
t_61 = __nm_bneg(x_27);
t_62 = Big::S(1i64);
t_63 = __nm_bsub(t_61, t_62);
t_64 = __nm_bofu(((__nm_sblen(&*{"0000000000000000000000000"})) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), t_60.clone())) | (__nm_blt(__nm_bsub(t_64.clone(), t_60.clone()), t_63.clone())))))))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: range out of bounds"});
} else {
}
t_65 = (((__nm_btos(t_60.clone())) as u64)).wrapping_add(((__nm_btos(t_63.clone())) as u64));
if ((((((__nm_sbound(&*{"0000000000000000000000000"}, ((__nm_btos(t_60.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{"0000000000000000000000000"}, t_65)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_66 = __nm_sslice(&*{"0000000000000000000000000"}, ((__nm_btos(t_60)) as u64), ((__nm_btos(t_63)) as u64));
t_67 = __nm_cat(__nm_tb0308ae34baf43b6(), &*{t_66});
r_68 = __nm_cat(t_67, &*{x_23});
}
r_69 = r_68;
}
r_93 = r_69;
} else {
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: u64;
let mut t_74: Arc<String>;
let mut t_75: Big;
let mut t_76: u8;
let mut r_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Big;
let mut t_86: u8;
let mut r_87: Arc<String>;
let mut t_88: Big;
let mut t_89: u8;
let mut r_90: Big;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
t_70 = Big::S(0i64);
t_71 = Big::S(1i64);
t_72 = __nm_bofu(((__nm_sblen(&*{x_23.as_str()})) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), Big::S(0i64))) | (((__nm_blt(t_72.clone(), t_70.clone())) | (__nm_blt(__nm_bsub(t_72.clone(), t_70.clone()), t_71.clone())))))))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: range out of bounds"});
} else {
}
t_73 = (((__nm_btos(t_70.clone())) as u64)).wrapping_add(((__nm_btos(t_71.clone())) as u64));
if ((((((__nm_sbound(&*{x_23.as_str()}, ((__nm_btos(t_70.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_23.as_str()}, t_73)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_74 = __nm_sslice(&*{x_23.as_str()}, ((__nm_btos(t_70)) as u64), ((__nm_btos(t_71)) as u64));
t_75 = Big::S(1i64);
t_76 = __nm_blt(t_75, x_24.clone());
if (t_76) != 0 {
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: u64;
let mut t_82: Arc<String>;
t_77 = Big::S(1i64);
t_78 = Big::S(1i64);
t_79 = __nm_bsub(x_24, t_78);
t_80 = __nm_bofu(((__nm_sblen(&*{x_23.as_str()})) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_79.clone(), Big::S(0i64))) | (((__nm_blt(t_80.clone(), t_77.clone())) | (__nm_blt(__nm_bsub(t_80.clone(), t_77.clone()), t_79.clone())))))))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: range out of bounds"});
} else {
}
t_81 = (((__nm_btos(t_77.clone())) as u64)).wrapping_add(((__nm_btos(t_79.clone())) as u64));
if ((((((__nm_sbound(&*{x_23.as_str()}, ((__nm_btos(t_77.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_23.as_str()}, t_81)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.f64.to_text", &*{"str.slice: not on character boundaries"});
} else {
}
t_82 = __nm_sslice(&*{x_23}, ((__nm_btos(t_77)) as u64), ((__nm_btos(t_79)) as u64));
r_83 = __nm_cat(__nm_t3a586aaa070548f1(), &*{t_82});
} else {
r_83 = __nm_t3776096e9733584b();
}
t_84 = __nm_cat(t_74, &*{r_83});
t_85 = Big::S(0i64);
t_86 = __nm_ble(t_85, x_27.clone());
if (t_86) != 0 {
r_87 = __nm_t4f2608efc90af241();
} else {
r_87 = __nm_t59f69f9fada5b901();
}
t_88 = Big::S(0i64);
t_89 = __nm_ble(t_88, x_27.clone());
if (t_89) != 0 {
r_90 = x_27;
} else {
r_90 = __nm_bneg(x_27);
}
t_91 = __nm_bdec(r_90);
t_92 = __nm_cat(r_87, &*{t_91});
r_93 = __nm_cat(t_84, &*{t_92});
}
r_94 = r_93;
return r_94;
}

struct __nm_Ks {
__nm_t26d43b9fdb031185: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t386a9d07ed3f99e2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a586aaa070548f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b8cd80840d11ba8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4f2608efc90af241: std::cell::RefCell<Option<Arc<String>>>,
__nm_t598ed82e6f03cede: std::cell::RefCell<Option<Arc<String>>>,
__nm_t59f69f9fada5b901: std::cell::RefCell<Option<Arc<String>>>,
__nm_t76fd7abd404ac2eb: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb0308ae34baf43b6: std::cell::RefCell<Option<Arc<String>>>,
k_std_f64_to_text_e02108a5_k6994566d: std::cell::RefCell<Option<Big>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_t26d43b9fdb031185: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t386a9d07ed3f99e2: std::cell::RefCell::new(None), __nm_t3a586aaa070548f1: std::cell::RefCell::new(None), __nm_t3b8cd80840d11ba8: std::cell::RefCell::new(None), __nm_t4f2608efc90af241: std::cell::RefCell::new(None), __nm_t598ed82e6f03cede: std::cell::RefCell::new(None), __nm_t59f69f9fada5b901: std::cell::RefCell::new(None), __nm_t76fd7abd404ac2eb: std::cell::RefCell::new(None), __nm_tb0308ae34baf43b6: std::cell::RefCell::new(None), k_std_f64_to_text_e02108a5_k6994566d: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_t26d43b9fdb031185() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t26d43b9fdb031185, || Arc::new(String::from("0.0")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t386a9d07ed3f99e2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t386a9d07ed3f99e2, || Arc::new(String::from("inf")))) }
#[inline]
fn __nm_t3a586aaa070548f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a586aaa070548f1, || Arc::new(String::from(".")))) }
#[inline]
fn __nm_t3b8cd80840d11ba8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b8cd80840d11ba8, || Arc::new(String::from("-")))) }
#[inline]
fn __nm_t4f2608efc90af241() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4f2608efc90af241, || Arc::new(String::from("e+")))) }
#[inline]
fn __nm_t598ed82e6f03cede() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t598ed82e6f03cede, || Arc::new(String::from("NaN")))) }
#[inline]
fn __nm_t59f69f9fada5b901() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t59f69f9fada5b901, || Arc::new(String::from("e-")))) }
#[inline]
fn __nm_t76fd7abd404ac2eb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t76fd7abd404ac2eb, || Arc::new(String::from("-inf")))) }
#[inline]
fn __nm_tb0308ae34baf43b6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb0308ae34baf43b6, || Arc::new(String::from("0.")))) }


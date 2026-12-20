# Записи 1928001–1929000

[По модулям](README.md) · [Предыдущий том](symbols-1928.md) · [Следующий том](symbols-1930.md)

<a id="sym-1928001"></a>

## llvm::PatternMatch::fneg_match::matchIfFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 892 · function

```
bool llvm::PatternMatch::fneg_match::matchIfFNeg(Value * LHS,Value * RHS)
```

AST · строки 892–896

```
893 Если (const auto *C = dyn_cast<ConstantFP>(LHS))
894   Возвращает C->isNegativeZeroValue() && L.match(RHS)
895 Возвращает false
```

<a id="sym-1928002"></a>

## llvm::PatternMatch::m_FNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 900 · function

```
fneg_match<LHS> llvm::PatternMatch::m_FNeg(const LHS & L)
```

AST · строки 900–902

```
901 Возвращает L
```

<a id="sym-1928003"></a>

## llvm::PatternMatch::br_match::br_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 910 · function

```
llvm::PatternMatch::br_match::br_match(BasicBlock * & Succ)
```

AST · строки 910–910

```
910 Инициализирует — : Succ(Succ)
910 Пустое тело функции.
```

<a id="sym-1928004"></a>

## llvm::PatternMatch::br_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 912 · function

```
bool llvm::PatternMatch::br_match::match(OpTy * V)
```

AST · строки 912–919

```
913 Если (auto *BI = dyn_cast<BranchInst>(V))
914   Если (BI->isUnconditional())
915     Записывает в Succ значение BI->getSuccessor(0)
916     Возвращает true
918 Возвращает false
```

<a id="sym-1928005"></a>

## llvm::PatternMatch::m_UnconditionalBr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 922 · function

```
br_match llvm::PatternMatch::m_UnconditionalBr(BasicBlock * & Succ)
```

Возвращает результат br_match с аргументами Succ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–922

```
922 Возвращает br_match(Succ)
```

<a id="sym-1928006"></a>

## llvm::PatternMatch::brc_match::brc_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 927 · function

```
llvm::PatternMatch::brc_match::brc_match(const Cond_t & C,BasicBlock * & t,BasicBlock * & f)
```

AST · строки 927–928

```
928 Инициализирует — : Cond(C), T(t), F(f)
928 Пустое тело функции.
```

<a id="sym-1928007"></a>

## llvm::PatternMatch::brc_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 930 · function

```
bool llvm::PatternMatch::brc_match::match(OpTy * V)
```

AST · строки 930–938

```
931 Если (auto *BI = dyn_cast<BranchInst>(V))
932   Если (BI->isConditional() && Cond.match(BI->getCondition()))
933     Записывает в T значение BI->getSuccessor(0)
934     Записывает в F значение BI->getSuccessor(1)
935     Возвращает true
937 Возвращает false
```

<a id="sym-1928008"></a>

## llvm::PatternMatch::m_Br

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 942 · function

```
brc_match<Cond_t> llvm::PatternMatch::m_Br(const Cond_t & C,BasicBlock * & T,BasicBlock * & F)
```

AST · строки 942–944

```
943 Возвращает brc_match<Cond_t>(C, T, F)
```

<a id="sym-1928009"></a>

## llvm::PatternMatch::MaxMin_match::MaxMin_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 955 · function

```
llvm::PatternMatch::MaxMin_match::MaxMin_match(const LHS_t & LHS,const RHS_t & RHS)
```

AST · строки 955–955

```
955 Инициализирует — : L(LHS), R(RHS)
955 Пустое тело функции.
```

<a id="sym-1928010"></a>

## llvm::PatternMatch::MaxMin_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 957 · function

```
bool llvm::PatternMatch::MaxMin_match::match(OpTy * V)
```

AST · строки 957–981

```
959 Объявляет — auto *SI = dyn_cast<SelectInst>(V);
960 Если (!SI)
961   Возвращает false
962 Объявляет — auto *Cmp = dyn_cast<CmpInst_t>(SI->getCondition());
963 Если (!Cmp)
964   Возвращает false
967 Объявляет — Value *TrueVal = SI->getTrueValue();
968 Объявляет — Value *FalseVal = SI->getFalseValue();
969 Объявляет — Value *LHS = Cmp->getOperand(0);
970 Объявляет — Value *RHS = Cmp->getOperand(1);
971 Если ((TrueVal != LHS || FalseVal != RHS) && (TrueVal != RHS || FalseVal != LHS))
973   Возвращает false
974 Объявляет — typename CmpInst_t::Predicate Pred = LHS == TrueVal ? Cmp->getPredicate() : Cmp->getSwappedPredicate();
977 Если (!Pred_t::match(Pred))
978   Возвращает false
980 Возвращает L.match(LHS) && R.match(RHS)
```

<a id="sym-1928011"></a>

## llvm::PatternMatch::smax_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 986 · function

```
bool llvm::PatternMatch::smax_pred_ty::match(ICmpInst::Predicate Pred)
```

AST · строки 986–988

```
987 Возвращает Pred == CmpInst::ICMP_SGT || Pred == CmpInst::ICMP_SGE
```

<a id="sym-1928012"></a>

## llvm::PatternMatch::smin_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 993 · function

```
bool llvm::PatternMatch::smin_pred_ty::match(ICmpInst::Predicate Pred)
```

AST · строки 993–995

```
994 Возвращает Pred == CmpInst::ICMP_SLT || Pred == CmpInst::ICMP_SLE
```

<a id="sym-1928013"></a>

## llvm::PatternMatch::umax_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1000 · function

```
bool llvm::PatternMatch::umax_pred_ty::match(ICmpInst::Predicate Pred)
```

AST · строки 1000–1002

```
1001 Возвращает Pred == CmpInst::ICMP_UGT || Pred == CmpInst::ICMP_UGE
```

<a id="sym-1928014"></a>

## llvm::PatternMatch::umin_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1007 · function

```
bool llvm::PatternMatch::umin_pred_ty::match(ICmpInst::Predicate Pred)
```

AST · строки 1007–1009

```
1008 Возвращает Pred == CmpInst::ICMP_ULT || Pred == CmpInst::ICMP_ULE
```

<a id="sym-1928015"></a>

## llvm::PatternMatch::ofmax_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1014 · function

```
bool llvm::PatternMatch::ofmax_pred_ty::match(FCmpInst::Predicate Pred)
```

AST · строки 1014–1016

```
1015 Возвращает Pred == CmpInst::FCMP_OGT || Pred == CmpInst::FCMP_OGE
```

<a id="sym-1928016"></a>

## llvm::PatternMatch::ofmin_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1021 · function

```
bool llvm::PatternMatch::ofmin_pred_ty::match(FCmpInst::Predicate Pred)
```

AST · строки 1021–1023

```
1022 Возвращает Pred == CmpInst::FCMP_OLT || Pred == CmpInst::FCMP_OLE
```

<a id="sym-1928017"></a>

## llvm::PatternMatch::ufmax_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1028 · function

```
bool llvm::PatternMatch::ufmax_pred_ty::match(FCmpInst::Predicate Pred)
```

AST · строки 1028–1030

```
1029 Возвращает Pred == CmpInst::FCMP_UGT || Pred == CmpInst::FCMP_UGE
```

<a id="sym-1928018"></a>

## llvm::PatternMatch::ufmin_pred_ty::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1035 · function

```
bool llvm::PatternMatch::ufmin_pred_ty::match(FCmpInst::Predicate Pred)
```

AST · строки 1035–1037

```
1036 Возвращает Pred == CmpInst::FCMP_ULT || Pred == CmpInst::FCMP_ULE
```

<a id="sym-1928019"></a>

## llvm::PatternMatch::m_SMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1041 · function

```
MaxMin_match<ICmpInst,LHS,RHS,smax_pred_ty> llvm::PatternMatch::m_SMax(const LHS & L,const RHS & R)
```

AST · строки 1041–1044

```
1043 Возвращает MaxMin_match<ICmpInst, LHS, RHS, smax_pred_ty>(L, R)
```

<a id="sym-1928020"></a>

## llvm::PatternMatch::m_SMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1047 · function

```
MaxMin_match<ICmpInst,LHS,RHS,smin_pred_ty> llvm::PatternMatch::m_SMin(const LHS & L,const RHS & R)
```

AST · строки 1047–1050

```
1049 Возвращает MaxMin_match<ICmpInst, LHS, RHS, smin_pred_ty>(L, R)
```

<a id="sym-1928021"></a>

## llvm::PatternMatch::m_UMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1053 · function

```
MaxMin_match<ICmpInst,LHS,RHS,umax_pred_ty> llvm::PatternMatch::m_UMax(const LHS & L,const RHS & R)
```

AST · строки 1053–1056

```
1055 Возвращает MaxMin_match<ICmpInst, LHS, RHS, umax_pred_ty>(L, R)
```

<a id="sym-1928022"></a>

## llvm::PatternMatch::m_UMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1059 · function

```
MaxMin_match<ICmpInst,LHS,RHS,umin_pred_ty> llvm::PatternMatch::m_UMin(const LHS & L,const RHS & R)
```

AST · строки 1059–1062

```
1061 Возвращает MaxMin_match<ICmpInst, LHS, RHS, umin_pred_ty>(L, R)
```

<a id="sym-1928023"></a>

## llvm::PatternMatch::m_OrdFMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1074 · function

```
MaxMin_match<FCmpInst,LHS,RHS,ofmax_pred_ty> llvm::PatternMatch::m_OrdFMax(const LHS & L,const RHS & R)
```

AST · строки 1074–1077

```
1076 Возвращает MaxMin_match<FCmpInst, LHS, RHS, ofmax_pred_ty>(L, R)
```

<a id="sym-1928024"></a>

## llvm::PatternMatch::m_OrdFMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1089 · function

```
MaxMin_match<FCmpInst,LHS,RHS,ofmin_pred_ty> llvm::PatternMatch::m_OrdFMin(const LHS & L,const RHS & R)
```

AST · строки 1089–1092

```
1091 Возвращает MaxMin_match<FCmpInst, LHS, RHS, ofmin_pred_ty>(L, R)
```

<a id="sym-1928025"></a>

## llvm::PatternMatch::m_UnordFMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1105 · function

```
MaxMin_match<FCmpInst,LHS,RHS,ufmax_pred_ty> llvm::PatternMatch::m_UnordFMax(const LHS & L,const RHS & R)
```

AST · строки 1105–1107

```
1106 Возвращает MaxMin_match<FCmpInst, LHS, RHS, ufmax_pred_ty>(L, R)
```

<a id="sym-1928026"></a>

## llvm::PatternMatch::UAddWithOverflow_match::UAddWithOverflow_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1119 · function

```
llvm::PatternMatch::UAddWithOverflow_match::UAddWithOverflow_match(const LHS_t & L,const RHS_t & R,const Sum_t & S)
```

AST · строки 1119–1120

```
1120 Инициализирует — : L(L), R(R), S(S)
1120 Пустое тело функции.
```

<a id="sym-1928027"></a>

## llvm::PatternMatch::UAddWithOverflow_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1122 · function

```
bool llvm::PatternMatch::UAddWithOverflow_match::match(OpTy * V)
```

AST · строки 1122–1142

```
1123 Объявляет — Value *ICmpLHS, *ICmpRHS;
1124 Объявляет — ICmpInst::Predicate Pred;
1125 Если (!m_ICmp(Pred, m_Value(ICmpLHS), m_Value(ICmpRHS)).match(V))
1126   Возвращает false
1128 Объявляет — Value *AddLHS, *AddRHS;
1129 Объявляет — auto AddExpr = m_Add(m_Value(AddLHS), m_Value(AddRHS));
1132 Если (Pred == ICmpInst::ICMP_ULT)
1133   Если (AddExpr.match(ICmpLHS) && (ICmpRHS == AddLHS || ICmpRHS == AddRHS))
1134     Возвращает L.match(AddLHS) && R.match(AddRHS) && S.match(ICmpLHS)
1137 Если (Pred == ICmpInst::ICMP_UGT)
1138   Если (AddExpr.match(ICmpRHS) && (ICmpLHS == AddLHS || ICmpLHS == AddRHS))
1139     Возвращает L.match(AddLHS) && R.match(AddRHS) && S.match(ICmpRHS)
1141 Возвращает false
```

<a id="sym-1928028"></a>

## llvm::PatternMatch::m_UAddWithOverflow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1151 · function

```
UAddWithOverflow_match<LHS_t,RHS_t,Sum_t> llvm::PatternMatch::m_UAddWithOverflow(const LHS_t & L,const RHS_t & R,const Sum_t & S)
```

AST · строки 1151–1153

```
1152 Возвращает UAddWithOverflow_match<LHS_t, RHS_t, Sum_t>(L, R, S)
```

<a id="sym-1928029"></a>

## llvm::PatternMatch::m_UnordFMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1166 · function

```
MaxMin_match<FCmpInst,LHS,RHS,ufmin_pred_ty> llvm::PatternMatch::m_UnordFMin(const LHS & L,const RHS & R)
```

AST · строки 1166–1168

```
1167 Возвращает MaxMin_match<FCmpInst, LHS, RHS, ufmin_pred_ty>(L, R)
```

<a id="sym-1928030"></a>

## llvm::PatternMatch::Argument_match::Argument_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1173 · function

```
llvm::PatternMatch::Argument_match::Argument_match(unsigned OpIdx,const Opnd_t & V)
```

AST · строки 1173–1173

```
1173 Инициализирует — : OpI(OpIdx), Val(V)
1173 Пустое тело функции.
```

<a id="sym-1928031"></a>

## llvm::PatternMatch::Argument_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1175 · function

```
bool llvm::PatternMatch::Argument_match::match(OpTy * V)
```

AST · строки 1175–1178

```
1176 Объявляет — CallSite CS(V);
1177 Возвращает CS.isCall() && Val.match(CS.getArgument(OpI))
```

<a id="sym-1928032"></a>

## llvm::PatternMatch::m_Argument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1183 · function

```
Argument_match<Opnd_t> llvm::PatternMatch::m_Argument(const Opnd_t & Op)
```

AST · строки 1183–1185

```
1184 Возвращает Argument_match<Opnd_t>(OpI, Op)
```

<a id="sym-1928033"></a>

## llvm::PatternMatch::IntrinsicID_match::IntrinsicID_match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1190 · function

```
llvm::PatternMatch::IntrinsicID_match::IntrinsicID_match(Intrinsic::ID IntrID)
```

AST · строки 1190–1190

```
1190 Инициализирует — : ID(IntrID)
1190 Пустое тело функции.
```

<a id="sym-1928034"></a>

## llvm::PatternMatch::IntrinsicID_match::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1192 · function

```
bool llvm::PatternMatch::IntrinsicID_match::match(OpTy * V)
```

AST · строки 1192–1197

```
1193 Если (const auto *CI = dyn_cast<CallInst>(V))
1194   Если (const auto *F = CI->getCalledFunction())
1195     Возвращает F->getIntrinsicID() == ID
1196 Возвращает false
```

<a id="sym-1928035"></a>

## llvm::PatternMatch::m_Intrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1229 · function

```
IntrinsicID_match llvm::PatternMatch::m_Intrinsic()
```

Возвращает результат IntrinsicID_match с аргументами IntrID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1231

```
1230 Возвращает IntrinsicID_match(IntrID)
```

<a id="sym-1928036"></a>

## llvm::PatternMatch::m_Intrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1234 · function

```
m_Intrinsic_Ty<T0>::Ty llvm::PatternMatch::m_Intrinsic(const T0 & Op0)
```

AST · строки 1234–1236

```
1235 Возвращает m_CombineAnd(m_Intrinsic<IntrID>(), m_Argument<0>(Op0))
```

<a id="sym-1928037"></a>

## llvm::PatternMatch::m_Intrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1239 · function

```
m_Intrinsic_Ty<T0,T1>::Ty llvm::PatternMatch::m_Intrinsic(const T0 & Op0,const T1 & Op1)
```

AST · строки 1239–1242

```
1241 Возвращает m_CombineAnd(m_Intrinsic<IntrID>(Op0), m_Argument<1>(Op1))
```

<a id="sym-1928038"></a>

## llvm::PatternMatch::m_Intrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1246 · function

```
m_Intrinsic_Ty<T0,T1,T2>::Ty llvm::PatternMatch::m_Intrinsic(const T0 & Op0,const T1 & Op1,const T2 & Op2)
```

AST · строки 1246–1248

```
1247 Возвращает m_CombineAnd(m_Intrinsic<IntrID>(Op0, Op1), m_Argument<2>(Op2))
```

<a id="sym-1928039"></a>

## llvm::PatternMatch::m_Intrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1253 · function

```
m_Intrinsic_Ty<T0,T1,T2,T3>::Ty llvm::PatternMatch::m_Intrinsic(const T0 & Op0,const T1 & Op1,const T2 & Op2,const T3 & Op3)
```

AST · строки 1253–1255

```
1254 Возвращает m_CombineAnd(m_Intrinsic<IntrID>(Op0, Op1, Op2), m_Argument<3>(Op3))
```

<a id="sym-1928040"></a>

## llvm::PatternMatch::m_BSwap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1259 · function

```
m_Intrinsic_Ty<Opnd0>::Ty llvm::PatternMatch::m_BSwap(const Opnd0 & Op0)
```

AST · строки 1259–1261

```
1260 Возвращает m_Intrinsic<Intrinsic::bswap>(Op0)
```

<a id="sym-1928041"></a>

## llvm::PatternMatch::m_FMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1264 · function

```
m_Intrinsic_Ty<Opnd0,Opnd1>::Ty llvm::PatternMatch::m_FMin(const Opnd0 & Op0,const Opnd1 & Op1)
```

AST · строки 1264–1267

```
1266 Возвращает m_Intrinsic<Intrinsic::minnum>(Op0, Op1)
```

<a id="sym-1928042"></a>

## llvm::PatternMatch::m_FMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PatternMatch.h, строка 1270 · function

```
m_Intrinsic_Ty<Opnd0,Opnd1>::Ty llvm::PatternMatch::m_FMax(const Opnd0 & Op0,const Opnd1 & Op1)
```

AST · строки 1270–1273

```
1272 Возвращает m_Intrinsic<Intrinsic::maxnum>(Op0, Op1)
```

<a id="sym-1928043"></a>

## llvm::PredIteratorCache::GetPreds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PredIteratorCache.h, строка 43 · function

```
BasicBlock ** llvm::PredIteratorCache::GetPreds(BasicBlock * BB)
```

AST · строки 43–56

```
44 Объявляет — BasicBlock **&Entry = BlockToPredsMap[BB];
45 Если (Entry)
46   Возвращает Entry
48 Объявляет — SmallVector<BasicBlock *, 32> PredCache(pred_begin(BB), pred_end(BB));
49 Вызывает PredCache.push_back(nullptr)
51 Записывает в BlockToPredCountMap[BB] значение PredCache.size() - 1
53 Записывает в Entry значение Memory.Allocate<BasicBlock *>(PredCache.size())
54 Вызывает std::copy(PredCache.begin(), PredCache.end(), Entry)
55 Возвращает Entry
```

<a id="sym-1928044"></a>

## llvm::PredIteratorCache::GetNumPreds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PredIteratorCache.h, строка 58 · function

```
unsigned llvm::PredIteratorCache::GetNumPreds(BasicBlock * BB)
```

AST · строки 58–61

```
59 Вызывает GetPreds(BB)
60 Возвращает BlockToPredCountMap[BB]
```

<a id="sym-1928045"></a>

## llvm::PredIteratorCache::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PredIteratorCache.h, строка 64 · function

```
size_t llvm::PredIteratorCache::size(BasicBlock * BB)
```

Возвращает результат GetNumPreds с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает GetNumPreds(BB)
```

<a id="sym-1928046"></a>

## llvm::PredIteratorCache::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PredIteratorCache.h, строка 65 · function

```
ArrayRef<BasicBlock * > llvm::PredIteratorCache::get(BasicBlock * BB)
```

AST · строки 65–67

```
66 Возвращает makeArrayRef(GetPreds(BB), GetNumPreds(BB))
```

<a id="sym-1928047"></a>

## llvm::PredIteratorCache::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/PredIteratorCache.h, строка 70 · function

```
void llvm::PredIteratorCache::clear()
```

AST · строки 70–74

```
71 Вызывает BlockToPredsMap.clear()
72 Вызывает BlockToPredCountMap.clear()
73 Вызывает Memory.Reset()
```

<a id="sym-1928048"></a>

## llvm::isStatepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 42 · prototype

```
bool llvm::isStatepoint(const ImmutableCallSite & CS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928049"></a>

## llvm::isStatepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 43 · prototype

```
bool llvm::isStatepoint(const Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928050"></a>

## llvm::isStatepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 44 · prototype

```
bool llvm::isStatepoint(const Value & V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928051"></a>

## llvm::isGCRelocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 46 · prototype

```
bool llvm::isGCRelocate(const Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928052"></a>

## llvm::isGCRelocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 47 · prototype

```
bool llvm::isGCRelocate(const ImmutableCallSite & CS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928053"></a>

## llvm::isGCResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 49 · prototype

```
bool llvm::isGCResult(const Value * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928054"></a>

## llvm::isGCResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 50 · prototype

```
bool llvm::isGCResult(const ImmutableCallSite & CS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928055"></a>

## llvm::StatepointBase::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 62 · prototype

```
void * llvm::StatepointBase::operator new(size_t,unsigned)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1928056"></a>

## llvm::StatepointBase::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 63 · prototype

```
void * llvm::StatepointBase::operator new(size_t s)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1928057"></a>

## llvm::StatepointBase::StatepointBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 66 · function

```
llvm::StatepointBase::StatepointBase(InstructionTy * I)
```

AST · строки 66–71

```
67 Если (isStatepoint(I))
68   Записывает в StatepointCS значение CallSiteTy(I)
69   Вызывает assert(StatepointCS && "isStatepoint implies CallSite")
```

<a id="sym-1928058"></a>

## llvm::StatepointBase::StatepointBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 72 · function

```
llvm::StatepointBase::StatepointBase(CallSiteTy CS)
```

AST · строки 72–75

```
73 Если (isStatepoint(CS))
74   Записывает в StatepointCS значение CS
```

<a id="sym-1928059"></a>

## llvm::StatepointBase::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 89 · function

```
llvm::StatepointBase::operator bool() const
```

Границы Ctags · строки 89–92

```
91 Возвращает (bool)StatepointCS
```

<a id="sym-1928060"></a>

## llvm::StatepointBase::getCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 95 · function

```
CallSiteTy llvm::StatepointBase::getCallSite() const
```

AST · строки 95–98

```
96 Вызывает assert(*this && "check validity first!")
97 Возвращает StatepointCS
```

<a id="sym-1928061"></a>

## llvm::StatepointBase::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 100 · function

```
uint64_t llvm::StatepointBase::getFlags() const
```

AST · строки 100–103

```
101 Возвращает cast<ConstantInt>(getCallSite().getArgument(FlagsPos)) ->getZExtValue()
```

<a id="sym-1928062"></a>

## llvm::StatepointBase::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 106 · function

```
uint64_t llvm::StatepointBase::getID() const
```

AST · строки 106–109

```
107 Объявляет — const Value *IDVal = getCallSite().getArgument(IDPos);
108 Возвращает cast<ConstantInt>(IDVal)->getZExtValue()
```

<a id="sym-1928063"></a>

## llvm::StatepointBase::getNumPatchBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 112 · function

```
uint32_t llvm::StatepointBase::getNumPatchBytes() const
```

AST · строки 112–118

```
113 Объявляет — const Value *NumPatchBytesVal = getCallSite().getArgument(NumPatchBytesPos);
114 Объявляет — uint64_t NumPatchBytes = cast<ConstantInt>(NumPatchBytesVal)->getZExtValue();
116 Вызывает assert(isInt<32>(NumPatchBytes) && "should fit in 32 bits!")
117 Возвращает NumPatchBytes
```

<a id="sym-1928064"></a>

## llvm::StatepointBase::getCalledValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 121 · function

```
ValueTy * llvm::StatepointBase::getCalledValue() const
```

AST · строки 121–123

```
122 Возвращает getCallSite().getArgument(CalledFunctionPos)
```

<a id="sym-1928065"></a>

## llvm::StatepointBase::getInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 125 · function

```
InstructionTy * llvm::StatepointBase::getInstruction() const
```

AST · строки 125–127

```
126 Возвращает getCallSite().getInstruction()
```

<a id="sym-1928066"></a>

## llvm::StatepointBase::getCalledFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 131 · function

```
FunTy * llvm::StatepointBase::getCalledFunction() const
```

AST · строки 131–133

```
132 Возвращает dyn_cast<Function>(getCalledValue())
```

<a id="sym-1928067"></a>

## llvm::StatepointBase::getCaller

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 136 · function

```
FunTy * llvm::StatepointBase::getCaller() const
```

AST · строки 136–136

```
136 Возвращает getCallSite().getCaller()
```

<a id="sym-1928068"></a>

## llvm::StatepointBase::doesNotThrow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 139 · function

```
bool llvm::StatepointBase::doesNotThrow() const
```

AST · строки 139–142

```
140 Объявляет — Function *F = getCalledFunction();
141 Возвращает getCallSite().doesNotThrow() || (F ? F->doesNotThrow() : false)
```

<a id="sym-1928069"></a>

## llvm::StatepointBase::getActualReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 146 · function

```
Type * llvm::StatepointBase::getActualReturnType() const
```

AST · строки 146–150

```
147 Объявляет — auto *FTy = cast<FunctionType>( cast<PointerType>(getCalledValue()->getType())->getElementType());
149 Возвращает FTy->getReturnType()
```

<a id="sym-1928070"></a>

## llvm::StatepointBase::getNumCallArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 153 · function

```
int llvm::StatepointBase::getNumCallArgs() const
```

AST · строки 153–156

```
154 Объявляет — const Value *NumCallArgsVal = getCallSite().getArgument(NumCallArgsPos);
155 Возвращает cast<ConstantInt>(NumCallArgsVal)->getZExtValue()
```

<a id="sym-1928071"></a>

## llvm::StatepointBase::arg_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 158 · function

```
size_t llvm::StatepointBase::arg_size() const
```

Возвращает результат getNumCallArgs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает getNumCallArgs()
```

<a id="sym-1928072"></a>

## llvm::StatepointBase::arg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 159 · function

```
CallSiteTy::arg_iterator llvm::StatepointBase::arg_begin() const
```

AST · строки 159–162

```
160 Вызывает assert(CallArgsBeginPos <= (int)getCallSite().arg_size())
161 Возвращает getCallSite().arg_begin() + CallArgsBeginPos
```

<a id="sym-1928073"></a>

## llvm::StatepointBase::arg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 163 · function

```
CallSiteTy::arg_iterator llvm::StatepointBase::arg_end() const
```

AST · строки 163–167

```
164 Объявляет — auto I = arg_begin() + arg_size();
165 Вызывает assert((getCallSite().arg_end() - I) >= 0)
166 Возвращает I
```

<a id="sym-1928074"></a>

## llvm::StatepointBase::getArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 169 · function

```
ValueTy * llvm::StatepointBase::getArgument(unsigned Index)
```

AST · строки 169–172

```
170 Вызывает assert(Index < arg_size() && "out of bounds!")
171 Возвращает *(arg_begin() + Index)
```

<a id="sym-1928075"></a>

## llvm::StatepointBase::call_args

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 175 · function

```
iterator_range<arg_iterator> llvm::StatepointBase::call_args() const
```

AST · строки 175–177

```
176 Возвращает iterator_range<arg_iterator>(arg_begin(), arg_end())
```

<a id="sym-1928076"></a>

## llvm::StatepointBase::paramHasAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 180 · function

```
bool llvm::StatepointBase::paramHasAttr(unsigned i,Attribute::AttrKind A) const
```

AST · строки 180–184

```
181 Объявляет — Function *F = getCalledFunction();
182 Возвращает getCallSite().paramHasAttr(i + CallArgsBeginPos, A) || (F ? F->getAttributes().hasAttribute(i, A) : false)
```

<a id="sym-1928077"></a>

## llvm::StatepointBase::getNumTotalGCTransitionArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 187 · function

```
int llvm::StatepointBase::getNumTotalGCTransitionArgs() const
```

AST · строки 187–190

```
188 Объявляет — const Value *NumGCTransitionArgs = *arg_end();
189 Возвращает cast<ConstantInt>(NumGCTransitionArgs)->getZExtValue()
```

<a id="sym-1928078"></a>

## llvm::StatepointBase::gc_transition_args_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 191 · function

```
CallSiteTy::arg_iterator llvm::StatepointBase::gc_transition_args_begin() const
```

AST · строки 191–195

```
192 Объявляет — auto I = arg_end() + 1;
193 Вызывает assert((getCallSite().arg_end() - I) >= 0)
194 Возвращает I
```

<a id="sym-1928079"></a>

## llvm::StatepointBase::gc_transition_args_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 196 · function

```
CallSiteTy::arg_iterator llvm::StatepointBase::gc_transition_args_end() const
```

AST · строки 196–200

```
197 Объявляет — auto I = gc_transition_args_begin() + getNumTotalGCTransitionArgs();
198 Вызывает assert((getCallSite().arg_end() - I) >= 0)
199 Возвращает I
```

<a id="sym-1928080"></a>

## llvm::StatepointBase::gc_transition_args

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 203 · function

```
iterator_range<arg_iterator> llvm::StatepointBase::gc_transition_args() const
```

AST · строки 203–206

```
204 Возвращает iterator_range<arg_iterator>(gc_transition_args_begin(), gc_transition_args_end())
```

<a id="sym-1928081"></a>

## llvm::StatepointBase::getNumTotalVMSArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 210 · function

```
int llvm::StatepointBase::getNumTotalVMSArgs() const
```

AST · строки 210–213

```
211 Объявляет — const Value *NumVMSArgs = *gc_transition_args_end();
212 Возвращает cast<ConstantInt>(NumVMSArgs)->getZExtValue()
```

<a id="sym-1928082"></a>

## llvm::StatepointBase::vm_state_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 215 · function

```
CallSiteTy::arg_iterator llvm::StatepointBase::vm_state_begin() const
```

AST · строки 215–219

```
216 Объявляет — auto I = gc_transition_args_end() + 1;
217 Вызывает assert((getCallSite().arg_end() - I) >= 0)
218 Возвращает I
```

<a id="sym-1928083"></a>

## llvm::StatepointBase::vm_state_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 220 · function

```
CallSiteTy::arg_iterator llvm::StatepointBase::vm_state_end() const
```

AST · строки 220–224

```
221 Объявляет — auto I = vm_state_begin() + getNumTotalVMSArgs();
222 Вызывает assert((getCallSite().arg_end() - I) >= 0)
223 Возвращает I
```

<a id="sym-1928084"></a>

## llvm::StatepointBase::vm_state_args

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 227 · function

```
iterator_range<arg_iterator> llvm::StatepointBase::vm_state_args() const
```

AST · строки 227–229

```
228 Возвращает iterator_range<arg_iterator>(vm_state_begin(), vm_state_end())
```

<a id="sym-1928085"></a>

## llvm::StatepointBase::gc_args_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 231 · function

```
CallSiteTy::arg_iterator llvm::StatepointBase::gc_args_begin() const
```

Возвращает результат vm_state_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–233

```
232 Возвращает vm_state_end()
```

<a id="sym-1928086"></a>

## llvm::StatepointBase::gc_args_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 234 · function

```
CallSiteTy::arg_iterator llvm::StatepointBase::gc_args_end() const
```

AST · строки 234–236

```
235 Возвращает getCallSite().arg_end()
```

<a id="sym-1928087"></a>

## llvm::StatepointBase::gc_args

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 239 · function

```
iterator_range<arg_iterator> llvm::StatepointBase::gc_args() const
```

AST · строки 239–241

```
240 Возвращает iterator_range<arg_iterator>(gc_args_begin(), gc_args_end())
```

<a id="sym-1928088"></a>

## llvm::StatepointBase::getRelocates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 247 · prototype

```
std::vector<GCRelocateOperands> llvm::StatepointBase::getRelocates() const
```

[Разбор связанной реализации](symbols-1929.md#sym-1928105)

Комментарий исходника

```
Get list of all gc reloactes linked to this statepoint
May contain several relocations for the same base/derived pair.
For example this could happen due to relocations on unwinding
path of invoke.
```

<a id="sym-1928089"></a>

## llvm::StatepointBase::getGCResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 252 · function

```
InstructionTy * llvm::StatepointBase::getGCResult() const
```

AST · строки 252–258

```
253 Перебор — for (auto *U : getInstruction()->users())
254   Если (isGCResult(U))
255     Возвращает cast<CallInst>(U)
257 Возвращает nullptr
```

<a id="sym-1928090"></a>

## llvm::StatepointBase::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 264 · function

```
void llvm::StatepointBase::verify()
```

AST · строки 264–277

```
265 Вызывает assert(getNumCallArgs() >= 0 && "number of arguments to actually callee can't be negative")
269 Операция — (void)arg_begin()
270 Операция — (void)arg_end()
271 Операция — (void)gc_transition_args_begin()
272 Операция — (void)gc_transition_args_end()
273 Операция — (void)vm_state_begin()
274 Операция — (void)vm_state_end()
275 Операция — (void)gc_args_begin()
276 Операция — (void)gc_args_end()
```

<a id="sym-1928091"></a>

## llvm::ImmutableStatepoint::ImmutableStatepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 290 · function

```
llvm::ImmutableStatepoint::ImmutableStatepoint(const Instruction * I)
```

AST · строки 290–290

```
290 Инициализирует — : Base(I)
290 Пустое тело функции.
```

<a id="sym-1928092"></a>

## llvm::ImmutableStatepoint::ImmutableStatepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 291 · function

```
llvm::ImmutableStatepoint::ImmutableStatepoint(ImmutableCallSite CS)
```

AST · строки 291–291

```
291 Инициализирует — : Base(CS)
291 Пустое тело функции.
```

<a id="sym-1928093"></a>

## llvm::Statepoint::Statepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 301 · function

```
llvm::Statepoint::Statepoint(Instruction * I)
```

AST · строки 301–301

```
301 Инициализирует — : Base(I)
301 Пустое тело функции.
```

<a id="sym-1928094"></a>

## llvm::Statepoint::Statepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 302 · function

```
llvm::Statepoint::Statepoint(CallSite CS)
```

AST · строки 302–302

```
302 Инициализирует — : Base(CS)
302 Пустое тело функции.
```

<a id="sym-1928095"></a>

## llvm::GCRelocateOperands::GCRelocateOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 312 · function

```
llvm::GCRelocateOperands::GCRelocateOperands(const User * U)
```

AST · строки 312–312

```
312 Инициализирует — : RelocateCS(U)
312 Вызывает assert(isGCRelocate(U))
```

<a id="sym-1928096"></a>

## llvm::GCRelocateOperands::GCRelocateOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 313 · function

```
llvm::GCRelocateOperands::GCRelocateOperands(const Instruction * inst)
```

AST · строки 313–315

```
313 Инициализирует — : RelocateCS(inst)
314 Вызывает assert(isGCRelocate(inst))
```

<a id="sym-1928097"></a>

## llvm::GCRelocateOperands::GCRelocateOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 316 · function

```
llvm::GCRelocateOperands::GCRelocateOperands(CallSite CS)
```

AST · строки 316–316

```
316 Инициализирует — : RelocateCS(CS)
316 Вызывает assert(isGCRelocate(CS))
```

<a id="sym-1928098"></a>

## llvm::GCRelocateOperands::isTiedToInvoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 320 · function

```
bool llvm::GCRelocateOperands::isTiedToInvoke() const
```

AST · строки 320–324

```
321 Объявляет — const Value *Token = RelocateCS.getArgument(0);
323 Возвращает isa<ExtractValueInst>(Token) || isa<InvokeInst>(Token)
```

<a id="sym-1928099"></a>

## llvm::GCRelocateOperands::getUnderlyingCallSite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 327 · function

```
ImmutableCallSite llvm::GCRelocateOperands::getUnderlyingCallSite()
```

AST · строки 327–327

```
327 Возвращает RelocateCS
```

<a id="sym-1928100"></a>

## llvm::GCRelocateOperands::getStatepoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 330 · function

```
const Instruction * llvm::GCRelocateOperands::getStatepoint()
```

AST · строки 330–349

```
331 Объявляет — const Value *Token = RelocateCS.getArgument(0);
335 Если (!isa<ExtractValueInst>(Token))
336   Возвращает cast<Instruction>(Token)
340 Объявляет — const BasicBlock *InvokeBB = cast<Instruction>(Token)->getParent()->getUniquePredecessor();
343 Вызывает assert(InvokeBB && "safepoints should have unique landingpads")
344 Вызывает assert(InvokeBB->getTerminator() && "safepoint block should be well formed")
346 Вызывает assert(isStatepoint(InvokeBB->getTerminator()))
348 Возвращает InvokeBB->getTerminator()
```

<a id="sym-1928101"></a>

## llvm::GCRelocateOperands::getBasePtrIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 354 · function

```
unsigned llvm::GCRelocateOperands::getBasePtrIndex()
```

AST · строки 354–356

```
355 Возвращает cast<ConstantInt>(RelocateCS.getArgument(1))->getZExtValue()
```

<a id="sym-1928102"></a>

## llvm::GCRelocateOperands::getDerivedPtrIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 360 · function

```
unsigned llvm::GCRelocateOperands::getDerivedPtrIndex()
```

AST · строки 360–362

```
361 Возвращает cast<ConstantInt>(RelocateCS.getArgument(2))->getZExtValue()
```

<a id="sym-1928103"></a>

## llvm::GCRelocateOperands::getBasePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 364 · function

```
Value * llvm::GCRelocateOperands::getBasePtr()
```

AST · строки 364–367

```
365 Объявляет — ImmutableCallSite CS(getStatepoint());
366 Возвращает *(CS.arg_begin() + getBasePtrIndex())
```

<a id="sym-1928104"></a>

## llvm::GCRelocateOperands::getDerivedPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 369 · function

```
Value * llvm::GCRelocateOperands::getDerivedPtr()
```

AST · строки 369–372

```
370 Объявляет — ImmutableCallSite CS(getStatepoint());
371 Возвращает *(CS.arg_begin() + getDerivedPtrIndex())
```

<a id="sym-1928105"></a>

## llvm::StatepointBase::getRelocates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Statepoint.h, строка 378 · function

```
std::vector<GCRelocateOperands> llvm::StatepointBase::getRelocates() const
```

AST · строки 378–411

```
381 Объявляет — std::vector<GCRelocateOperands> Result;
383 Объявляет — CallSiteTy StatepointCS = getCallSite();
388 Перебор — for (const User *U : getInstruction()->users())
389   Если (isGCRelocate(U))
390     Вызывает Result.push_back(GCRelocateOperands(U))
392 Если (!StatepointCS.isInvoke())
393   Возвращает Result
396 Объявляет — LandingPadInst *LandingPad = cast<InvokeInst>(getInstruction())->getLandingPadInst();
401 Перебор — for (const User *LandingPadUser : LandingPad->users())
402   Если (!isa<ExtractValueInst>(LandingPadUser))
403     Переходит к следующей итерации — continue;
406   Перебор — for (const User *U : LandingPadUser->users())
407     Если (isGCRelocate(U))
408       Вызывает Result.push_back(GCRelocateOperands(U))
410 Возвращает Result
```

<a id="sym-1928106"></a>

## llvm::SymbolTableListTraits::SymbolTableListTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 44 · function

```
llvm::SymbolTableListTraits::SymbolTableListTraits()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1928107"></a>

## llvm::SymbolTableListTraits::getListOwner

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 48 · function

```
ItemParentClass * llvm::SymbolTableListTraits::getListOwner()
```

AST с фрагментами · строки 48–54

```
49 Объявляет — size_t Offset(size_t(&((ItemParentClass*)nullptr->*ItemParentClass:: getSublistAccess(static_cast<ValueSubClass*>(nullptr)))));
51 Объявляет — iplist<ValueSubClass>* Anchor(static_cast<iplist<ValueSubClass>*>(this));
52 Возвращает reinterpret_cast<ItemParentClass*>(reinterpret_cast<char*>(Anchor)- Offset)
```

<a id="sym-1928108"></a>

## llvm::SymbolTableListTraits::getList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 56 · function

```
iplist<ValueSubClass> & llvm::SymbolTableListTraits::getList(ItemParentClass * Par)
```

Границы Ctags с фрагментами · строки 56–58

```
57 Возвращает Par->*(Par->getSublistAccess((ValueSubClass*)nullptr))
```

<a id="sym-1928109"></a>

## llvm::SymbolTableListTraits::getSymTab

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 60 · function

```
ValueSymbolTable * llvm::SymbolTableListTraits::getSymTab(ItemParentClass * Par)
```

AST · строки 60–62

```
61 Возвращает Par ? toPtr(Par->getValueSymbolTable()) : nullptr
```

<a id="sym-1928110"></a>

## llvm::SymbolTableListTraits::addNodeToList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 64 · prototype

```
void llvm::SymbolTableListTraits::addNodeToList(ValueSubClass * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928111"></a>

## llvm::SymbolTableListTraits::removeNodeFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 65 · prototype

```
void llvm::SymbolTableListTraits::removeNodeFromList(ValueSubClass * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928112"></a>

## llvm::SymbolTableListTraits::transferNodesFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 66 · prototype

```
void llvm::SymbolTableListTraits::transferNodesFromList(ilist_traits<ValueSubClass> & L2,ilist_iterator<ValueSubClass> first,ilist_iterator<ValueSubClass> last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928113"></a>

## llvm::SymbolTableListTraits::setSymTabObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 71 · prototype

```
void llvm::SymbolTableListTraits::setSymTabObject(TPtr *,TPtr)
```

Комментарий исходника

```
private:
```

<a id="sym-1928114"></a>

## llvm::SymbolTableListTraits::toPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 72 · function

```
ValueSymbolTable * llvm::SymbolTableListTraits::toPtr(ValueSymbolTable * P)
```

AST · строки 72–72

```
72 Возвращает P
```

<a id="sym-1928115"></a>

## llvm::SymbolTableListTraits::toPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/SymbolTableListTraits.h, строка 73 · function

```
ValueSymbolTable * llvm::SymbolTableListTraits::toPtr(ValueSymbolTable & R)
```

Применяет унарный оператор & к R и возвращает результат.

AST · строки 73–73

```
73 Возвращает &R
```

<a id="sym-1928116"></a>

## llvm::TrackingMDRef::TrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 33 · function

```
llvm::TrackingMDRef::TrackingMDRef()
```

AST · строки 33–33

```
33 Инициализирует — : MD(nullptr)
33 Пустое тело функции.
```

<a id="sym-1928117"></a>

## llvm::TrackingMDRef::TrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 34 · function

```
llvm::TrackingMDRef::TrackingMDRef(Metadata * MD)
```

AST · строки 34–34

```
34 Инициализирует — : MD(MD)
34 Вызывает track()
```

<a id="sym-1928118"></a>

## llvm::TrackingMDRef::TrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 36 · function

```
llvm::TrackingMDRef::TrackingMDRef(TrackingMDRef && X)
```

AST · строки 36–36

```
36 Инициализирует — : MD(X.MD)
36 Вызывает retrack(X)
```

<a id="sym-1928119"></a>

## llvm::TrackingMDRef::TrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 37 · function

```
llvm::TrackingMDRef::TrackingMDRef(const TrackingMDRef & X)
```

AST · строки 37–37

```
37 Инициализирует — : MD(X.MD)
37 Вызывает track()
```

<a id="sym-1928120"></a>

## llvm::TrackingMDRef::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 38 · function

```
TrackingMDRef & llvm::TrackingMDRef::operator =(TrackingMDRef && X)
```

Границы Ctags · строки 38–46

```
39 Если (&X == this)
40   Возвращает *this
42 Вызывает untrack()
43 Записывает в MD значение X.MD
44 Вызывает retrack(X)
45 Возвращает *this
```

<a id="sym-1928121"></a>

## llvm::TrackingMDRef::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 47 · function

```
TrackingMDRef & llvm::TrackingMDRef::operator =(const TrackingMDRef & X)
```

Границы Ctags · строки 47–55

```
48 Если (&X == this)
49   Возвращает *this
51 Вызывает untrack()
52 Записывает в MD значение X.MD
53 Вызывает track()
54 Возвращает *this
```

<a id="sym-1928122"></a>

## llvm::TrackingMDRef::~TrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 56 · function

```
llvm::TrackingMDRef::~TrackingMDRef()
```

Передаёт управление untrack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает untrack()
```

<a id="sym-1928123"></a>

## llvm::TrackingMDRef::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 58 · function

```
Metadata * llvm::TrackingMDRef::get() const
```

AST · строки 58–58

```
58 Возвращает MD
```

<a id="sym-1928124"></a>

## llvm::TrackingMDRef::operator Metadata*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 59 · function

```
llvm::TrackingMDRef::operator Metadata*() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–59

```
59 Возвращает get()
```

<a id="sym-1928125"></a>

## llvm::TrackingMDRef::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 60 · function

```
Metadata * llvm::TrackingMDRef::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает get()
```

<a id="sym-1928126"></a>

## llvm::TrackingMDRef::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 61 · function

```
Metadata & llvm::TrackingMDRef::operator *() const
```

Границы Ctags · строки 61–61

```
61 Возвращает *get()
```

<a id="sym-1928127"></a>

## llvm::TrackingMDRef::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 63 · function

```
void llvm::TrackingMDRef::reset()
```

AST · строки 63–66

```
64 Вызывает untrack()
65 Записывает в MD значение nullptr
```

<a id="sym-1928128"></a>

## llvm::TrackingMDRef::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 67 · function

```
void llvm::TrackingMDRef::reset(Metadata * MD)
```

AST · строки 67–71

```
68 Вызывает untrack()
69 Записывает в this->MD значение MD
70 Вызывает track()
```

<a id="sym-1928129"></a>

## llvm::TrackingMDRef::hasTrivialDestructor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 76 · function

```
bool llvm::TrackingMDRef::hasTrivialDestructor() const
```

AST · строки 76–78

```
77 Возвращает !MD || !MetadataTracking::isReplaceable(*MD)
```

<a id="sym-1928130"></a>

## llvm::TrackingMDRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 80 · function

```
bool llvm::TrackingMDRef::operator ==(const TrackingMDRef & X) const
```

Результат определяет оператор == для левого операнда MD и правого операнда X.MD.

AST · строки 80–80

```
80 Возвращает MD == X.MD
```

<a id="sym-1928131"></a>

## llvm::TrackingMDRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 81 · function

```
bool llvm::TrackingMDRef::operator !=(const TrackingMDRef & X) const
```

Результат определяет оператор != для левого операнда MD и правого операнда X.MD.

AST · строки 81–81

```
81 Возвращает MD != X.MD
```

<a id="sym-1928132"></a>

## llvm::TrackingMDRef::track

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 84 · function

```
void llvm::TrackingMDRef::track()
```

AST · строки 84–87

```
85 Если (MD)
86   Вызывает MetadataTracking::track(MD)
```

<a id="sym-1928133"></a>

## llvm::TrackingMDRef::untrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 88 · function

```
void llvm::TrackingMDRef::untrack()
```

AST · строки 88–91

```
89 Если (MD)
90   Вызывает MetadataTracking::untrack(MD)
```

<a id="sym-1928134"></a>

## llvm::TrackingMDRef::retrack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 92 · function

```
void llvm::TrackingMDRef::retrack(TrackingMDRef & X)
```

AST · строки 92–98

```
93 Вызывает assert(MD == X.MD && "Expected values to match")
94 Если (X.MD)
95   Вызывает MetadataTracking::retrack(X.MD, MD)
96   Записывает в X.MD значение nullptr
```

<a id="sym-1928135"></a>

## llvm::TypedTrackingMDRef::TypedTrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 109 · function

```
llvm::TypedTrackingMDRef::TypedTrackingMDRef()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1928136"></a>

## llvm::TypedTrackingMDRef::TypedTrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 110 · function

```
llvm::TypedTrackingMDRef::TypedTrackingMDRef(T * MD)
```

AST · строки 110–110

```
110 Инициализирует — : Ref(static_cast<Metadata *>(MD))
110 Пустое тело функции.
```

<a id="sym-1928137"></a>

## llvm::TypedTrackingMDRef::TypedTrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 112 · function

```
llvm::TypedTrackingMDRef::TypedTrackingMDRef(TypedTrackingMDRef && X)
```

AST · строки 112–112

```
112 Инициализирует — : Ref(std::move(X.Ref))
112 Пустое тело функции.
```

<a id="sym-1928138"></a>

## llvm::TypedTrackingMDRef::TypedTrackingMDRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 113 · function

```
llvm::TypedTrackingMDRef::TypedTrackingMDRef(const TypedTrackingMDRef & X)
```

AST · строки 113–113

```
113 Инициализирует — : Ref(X.Ref)
113 Пустое тело функции.
```

<a id="sym-1928139"></a>

## llvm::TypedTrackingMDRef::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 114 · function

```
TypedTrackingMDRef & llvm::TypedTrackingMDRef::operator =(TypedTrackingMDRef && X)
```

Границы Ctags · строки 114–117

```
115 Записывает в Ref значение std::move(X.Ref)
116 Возвращает *this
```

<a id="sym-1928140"></a>

## llvm::TypedTrackingMDRef::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 118 · function

```
TypedTrackingMDRef & llvm::TypedTrackingMDRef::operator =(const TypedTrackingMDRef & X)
```

Границы Ctags · строки 118–121

```
119 Записывает в Ref значение X.Ref
120 Возвращает *this
```

<a id="sym-1928141"></a>

## llvm::TypedTrackingMDRef::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 123 · function

```
T * llvm::TypedTrackingMDRef::get() const
```

AST · строки 123–123

```
123 Возвращает (T *)Ref.get()
```

<a id="sym-1928142"></a>

## llvm::TypedTrackingMDRef::operator T*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 124 · function

```
llvm::TypedTrackingMDRef::operator T*() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–124

```
124 Возвращает get()
```

<a id="sym-1928143"></a>

## llvm::TypedTrackingMDRef::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 125 · function

```
T * llvm::TypedTrackingMDRef::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает get()
```

<a id="sym-1928144"></a>

## llvm::TypedTrackingMDRef::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 126 · function

```
T & llvm::TypedTrackingMDRef::operator *() const
```

Границы Ctags · строки 126–126

```
126 Возвращает *get()
```

<a id="sym-1928145"></a>

## llvm::TypedTrackingMDRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 128 · function

```
bool llvm::TypedTrackingMDRef::operator ==(const TypedTrackingMDRef & X) const
```

Результат определяет оператор == для левого операнда Ref и правого операнда X.Ref.

AST · строки 128–128

```
128 Возвращает Ref == X.Ref
```

<a id="sym-1928146"></a>

## llvm::TypedTrackingMDRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 129 · function

```
bool llvm::TypedTrackingMDRef::operator !=(const TypedTrackingMDRef & X) const
```

Результат определяет оператор != для левого операнда Ref и правого операнда X.Ref.

AST · строки 129–129

```
129 Возвращает Ref != X.Ref
```

<a id="sym-1928147"></a>

## llvm::TypedTrackingMDRef::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 131 · function

```
void llvm::TypedTrackingMDRef::reset()
```

Передаёт управление Ref.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает Ref.reset()
```

<a id="sym-1928148"></a>

## llvm::TypedTrackingMDRef::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 132 · function

```
void llvm::TypedTrackingMDRef::reset(T * MD)
```

AST · строки 132–132

```
132 Вызывает Ref.reset(static_cast<Metadata *>(MD))
```

<a id="sym-1928149"></a>

## llvm::TypedTrackingMDRef::hasTrivialDestructor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 135 · function

```
bool llvm::TypedTrackingMDRef::hasTrivialDestructor() const
```

Возвращает результат Ref.hasTrivialDestructor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает Ref.hasTrivialDestructor()
```

<a id="sym-1928150"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 144 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(TrackingMDRef & MD)
```

Возвращает результат MD.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает MD.get()
```

<a id="sym-1928151"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 149 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const TrackingMDRef & MD)
```

Возвращает результат MD.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает MD.get()
```

<a id="sym-1928152"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 156 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(TypedTrackingMDRef<T> & MD)
```

Возвращает результат MD.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает MD.get()
```

<a id="sym-1928153"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TrackingMDRef.h, строка 163 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const TypedTrackingMDRef<T> & MD)
```

Возвращает результат MD.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает MD.get()
```

<a id="sym-1928154"></a>

## llvm::Type::Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 89 · function

```
llvm::Type::Type(LLVMContext & C,TypeID tid)
```

AST · строки 89–93

```
90 Инициализирует — : Context(C), IDAndSubclassData(0), NumContainedTys(0), ContainedTys(nullptr)
92 Вызывает setTypeID(tid)
```

<a id="sym-1928155"></a>

## llvm::Type::~Type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 94 · prototype

```
llvm::Type::~Type()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1928156"></a>

## llvm::Type::setTypeID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 96 · function

```
void llvm::Type::setTypeID(TypeID ID)
```

AST · строки 96–99

```
97 Записывает в IDAndSubclassData значение (ID & 0xFF) | (IDAndSubclassData & 0xFFFFFF00)
98 Вызывает assert(getTypeID() == ID && "TypeID data too large for field")
```

<a id="sym-1928157"></a>

## llvm::Type::getSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 101 · function

```
unsigned llvm::Type::getSubclassData() const
```

AST · строки 101–101

```
101 Возвращает IDAndSubclassData >> 8
```

<a id="sym-1928158"></a>

## llvm::Type::setSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 103 · function

```
void llvm::Type::setSubclassData(unsigned val)
```

AST · строки 103–107

```
104 Записывает в IDAndSubclassData значение (IDAndSubclassData & 0xFF) | (val << 8)
106 Вызывает assert(getSubclassData() == val && "Subclass data too large for field")
```

<a id="sym-1928159"></a>

## llvm::Type::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 121 · prototype

```
void llvm::Type::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928160"></a>

## llvm::Type::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 122 · prototype

```
LLVM_DUMP_METHOD void llvm::Type::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928161"></a>

## llvm::Type::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 125 · function

```
LLVMContext & llvm::Type::getContext() const
```

Границы Ctags · строки 125–125

```
125 Возвращает Context
```

<a id="sym-1928162"></a>

## llvm::Type::getTypeID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 134 · function

```
TypeID llvm::Type::getTypeID() const
```

AST · строки 134–134

```
134 Возвращает (TypeID)(IDAndSubclassData & 0xFF)
```

<a id="sym-1928163"></a>

## llvm::Type::isVoidTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 137 · function

```
bool llvm::Type::isVoidTy() const
```

AST · строки 137–137

```
137 Возвращает getTypeID() == VoidTyID
```

<a id="sym-1928164"></a>

## llvm::Type::isHalfTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 140 · function

```
bool llvm::Type::isHalfTy() const
```

AST · строки 140–140

```
140 Возвращает getTypeID() == HalfTyID
```

<a id="sym-1928165"></a>

## llvm::Type::isFloatTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 143 · function

```
bool llvm::Type::isFloatTy() const
```

AST · строки 143–143

```
143 Возвращает getTypeID() == FloatTyID
```

<a id="sym-1928166"></a>

## llvm::Type::isDoubleTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 146 · function

```
bool llvm::Type::isDoubleTy() const
```

AST · строки 146–146

```
146 Возвращает getTypeID() == DoubleTyID
```

<a id="sym-1928167"></a>

## llvm::Type::isX86_FP80Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 149 · function

```
bool llvm::Type::isX86_FP80Ty() const
```

AST · строки 149–149

```
149 Возвращает getTypeID() == X86_FP80TyID
```

<a id="sym-1928168"></a>

## llvm::Type::isFP128Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 152 · function

```
bool llvm::Type::isFP128Ty() const
```

AST · строки 152–152

```
152 Возвращает getTypeID() == FP128TyID
```

<a id="sym-1928169"></a>

## llvm::Type::isPPC_FP128Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 155 · function

```
bool llvm::Type::isPPC_FP128Ty() const
```

AST · строки 155–155

```
155 Возвращает getTypeID() == PPC_FP128TyID
```

<a id="sym-1928170"></a>

## llvm::Type::isFloatingPointTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 159 · function

```
bool llvm::Type::isFloatingPointTy() const
```

AST · строки 159–164

```
160 Возвращает getTypeID() == HalfTyID || getTypeID() == FloatTyID || getTypeID() == DoubleTyID || getTypeID() == X86_FP80TyID || getTypeID() == FP128TyID || getTypeID() == PPC_FP128TyID
```

<a id="sym-1928171"></a>

## llvm::Type::getFltSemantics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 166 · function

```
const fltSemantics & llvm::Type::getFltSemantics() const
```

Границы Ctags · строки 166–176

```
167 Выбор ветви — switch (getTypeID())
168   Ветка HalfTyID
168     Возвращает APFloat::IEEEhalf
169   Ветка FloatTyID
169     Возвращает APFloat::IEEEsingle
170   Ветка DoubleTyID
170     Возвращает APFloat::IEEEdouble
171   Ветка X86_FP80TyID
171     Возвращает APFloat::x87DoubleExtended
172   Ветка FP128TyID
172     Возвращает APFloat::IEEEquad
173   Ветка PPC_FP128TyID
173     Возвращает APFloat::PPCDoubleDouble
174   Ветка default
174     Вызывает llvm_unreachable("Invalid floating type")
```

<a id="sym-1928172"></a>

## llvm::Type::isX86_MMXTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 179 · function

```
bool llvm::Type::isX86_MMXTy() const
```

AST · строки 179–179

```
179 Возвращает getTypeID() == X86_MMXTyID
```

<a id="sym-1928173"></a>

## llvm::Type::isFPOrFPVectorTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 183 · function

```
bool llvm::Type::isFPOrFPVectorTy() const
```

AST · строки 183–183

```
183 Возвращает getScalarType()->isFloatingPointTy()
```

<a id="sym-1928174"></a>

## llvm::Type::isLabelTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 186 · function

```
bool llvm::Type::isLabelTy() const
```

AST · строки 186–186

```
186 Возвращает getTypeID() == LabelTyID
```

<a id="sym-1928175"></a>

## llvm::Type::isMetadataTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 189 · function

```
bool llvm::Type::isMetadataTy() const
```

AST · строки 189–189

```
189 Возвращает getTypeID() == MetadataTyID
```

<a id="sym-1928176"></a>

## llvm::Type::isIntegerTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 193 · function

```
bool llvm::Type::isIntegerTy() const
```

AST · строки 193–193

```
193 Возвращает getTypeID() == IntegerTyID
```

<a id="sym-1928177"></a>

## llvm::Type::isIntegerTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 196 · prototype

```
bool llvm::Type::isIntegerTy(unsigned Bitwidth) const
```

Комментарий исходника

```
isIntegerTy - Return true if this is an IntegerType of the given width.
```

<a id="sym-1928178"></a>

## llvm::Type::isIntOrIntVectorTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 201 · function

```
bool llvm::Type::isIntOrIntVectorTy() const
```

AST · строки 201–201

```
201 Возвращает getScalarType()->isIntegerTy()
```

<a id="sym-1928179"></a>

## llvm::Type::isFunctionTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 205 · function

```
bool llvm::Type::isFunctionTy() const
```

AST · строки 205–205

```
205 Возвращает getTypeID() == FunctionTyID
```

<a id="sym-1928180"></a>

## llvm::Type::isStructTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 209 · function

```
bool llvm::Type::isStructTy() const
```

AST · строки 209–209

```
209 Возвращает getTypeID() == StructTyID
```

<a id="sym-1928181"></a>

## llvm::Type::isArrayTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 213 · function

```
bool llvm::Type::isArrayTy() const
```

AST · строки 213–213

```
213 Возвращает getTypeID() == ArrayTyID
```

<a id="sym-1928182"></a>

## llvm::Type::isPointerTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 217 · function

```
bool llvm::Type::isPointerTy() const
```

AST · строки 217–217

```
217 Возвращает getTypeID() == PointerTyID
```

<a id="sym-1928183"></a>

## llvm::Type::isPtrOrPtrVectorTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 222 · function

```
bool llvm::Type::isPtrOrPtrVectorTy() const
```

AST · строки 222–222

```
222 Возвращает getScalarType()->isPointerTy()
```

<a id="sym-1928184"></a>

## llvm::Type::isVectorTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 226 · function

```
bool llvm::Type::isVectorTy() const
```

AST · строки 226–226

```
226 Возвращает getTypeID() == VectorTyID
```

<a id="sym-1928185"></a>

## llvm::Type::canLosslesslyBitCastTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 233 · prototype

```
bool llvm::Type::canLosslesslyBitCastTo(Type * Ty) const
```

Комментарий исходника

```
canLosslesslyBitCastTo - Return true if this type could be converted
with a lossless BitCast to type 'Ty'. For example, i8* to i32*. BitCasts
are valid for types of the same size only where no re-interpretation of
the bits is done.
@brief Determine if this type could be losslessly bitcast to Ty
```

<a id="sym-1928186"></a>

## llvm::Type::isEmptyTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 237 · prototype

```
bool llvm::Type::isEmptyTy() const
```

Комментарий исходника

```
isEmptyTy - Return true if this type is empty, that is, it has no
elements or all its elements are empty.
```

<a id="sym-1928187"></a>

## llvm::Type::isFirstClassType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 242 · function

```
bool llvm::Type::isFirstClassType() const
```

AST · строки 242–244

```
243 Возвращает getTypeID() != FunctionTyID && getTypeID() != VoidTyID
```

<a id="sym-1928188"></a>

## llvm::Type::isSingleValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 250 · function

```
bool llvm::Type::isSingleValueType() const
```

AST · строки 250–253

```
251 Возвращает isFloatingPointTy() || isX86_MMXTy() || isIntegerTy() || isPointerTy() || isVectorTy()
```

<a id="sym-1928189"></a>

## llvm::Type::isAggregateType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 260 · function

```
bool llvm::Type::isAggregateType() const
```

AST · строки 260–262

```
261 Возвращает getTypeID() == StructTyID || getTypeID() == ArrayTyID
```

<a id="sym-1928190"></a>

## llvm::Type::isSized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 268 · function

```
bool llvm::Type::isSized(SmallPtrSetImpl<const Type * > * Visited=nullptr) const
```

AST · строки 268–281

```
270 Если (getTypeID() == IntegerTyID || isFloatingPointTy() || getTypeID() == PointerTyID || getTypeID() == X86_MMXTyID)
273   Возвращает true
276 Если (getTypeID() != StructTyID && getTypeID() != ArrayTyID && getTypeID() != VectorTyID)
278   Возвращает false
280 Возвращает isSizedDerivedType(Visited)
```

<a id="sym-1928191"></a>

## llvm::Type::getPrimitiveSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 293 · prototype

```
unsigned llvm::Type::getPrimitiveSizeInBits() const
```

Комментарий исходника

```
getPrimitiveSizeInBits - Return the basic size of this type if it is a
primitive type.  These are fixed by LLVM and are not target dependent.
This will return zero if the type does not have a size or is not a
primitive type.

Note that this may not reflect the size of memory allocated for an
instance of the type or the number of bytes that are written when an
instance of the type is stored to memory. The DataLayout class provides
additional query functions to provide this information.
```

<a id="sym-1928192"></a>

## llvm::Type::getScalarSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 298 · prototype

```
unsigned llvm::Type::getScalarSizeInBits() const
```

Комментарий исходника

```
getScalarSizeInBits - If this is a vector type, return the
getPrimitiveSizeInBits value for the element type. Otherwise return the
getPrimitiveSizeInBits value for this type.
```

<a id="sym-1928193"></a>

## llvm::Type::getFPMantissaWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 303 · prototype

```
int llvm::Type::getFPMantissaWidth() const
```

Комментарий исходника

```
getFPMantissaWidth - Return the width of the mantissa of this type.  This
is only valid on floating point types.  If the FP type does not
have a stable mantissa (e.g. ppc long double), this method returns -1.
```

<a id="sym-1928194"></a>

## llvm::Type::getScalarType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 307 · prototype

```
const Type * llvm::Type::getScalarType() const
```

Употребления имени в той же области · [строка 183](symbols-1929.md#sym-1928173) · [строка 201](symbols-1929.md#sym-1928178) · [строка 222](symbols-1929.md#sym-1928183)

Комментарий исходника

```
getScalarType - If this is a vector type, return the element type,
otherwise return 'this'.
```

<a id="sym-1928195"></a>

## llvm::Type::getScalarType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 308 · prototype

```
Type * llvm::Type::getScalarType()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-1929.md#sym-1928173) · [строка 201](symbols-1929.md#sym-1928178) · [строка 222](symbols-1929.md#sym-1928183)

<a id="sym-1928196"></a>

## llvm::Type::subtype_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 314 · function

```
subtype_iterator llvm::Type::subtype_begin() const
```

AST · строки 314–314

```
314 Возвращает ContainedTys
```

<a id="sym-1928197"></a>

## llvm::Type::subtype_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 315 · function

```
subtype_iterator llvm::Type::subtype_end() const
```

AST · строки 315–315

```
315 Возвращает &ContainedTys[NumContainedTys]
```

<a id="sym-1928198"></a>

## llvm::Type::subtypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 316 · function

```
ArrayRef<Type * > llvm::Type::subtypes() const
```

AST · строки 316–318

```
317 Возвращает makeArrayRef(subtype_begin(), subtype_end())
```

<a id="sym-1928199"></a>

## llvm::Type::subtype_rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 321 · function

```
subtype_reverse_iterator llvm::Type::subtype_rbegin() const
```

AST · строки 321–323

```
322 Возвращает subtype_reverse_iterator(subtype_end())
```

<a id="sym-1928200"></a>

## llvm::Type::subtype_rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 324 · function

```
subtype_reverse_iterator llvm::Type::subtype_rend() const
```

AST · строки 324–326

```
325 Возвращает subtype_reverse_iterator(subtype_begin())
```

<a id="sym-1928201"></a>

## llvm::Type::getContainedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 332 · function

```
Type * llvm::Type::getContainedType(unsigned i) const
```

AST · строки 332–335

```
333 Вызывает assert(i < NumContainedTys && "Index out of range!")
334 Возвращает ContainedTys[i]
```

<a id="sym-1928202"></a>

## llvm::Type::getNumContainedTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 339 · function

```
unsigned llvm::Type::getNumContainedTypes() const
```

AST · строки 339–339

```
339 Возвращает NumContainedTys
```

<a id="sym-1928203"></a>

## llvm::Type::getIntegerBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 348 · prototype

```
unsigned llvm::Type::getIntegerBitWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928204"></a>

## llvm::Type::getFunctionParamType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 350 · prototype

```
Type * llvm::Type::getFunctionParamType(unsigned i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928205"></a>

## llvm::Type::getFunctionNumParams

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 351 · prototype

```
unsigned llvm::Type::getFunctionNumParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928206"></a>

## llvm::Type::isFunctionVarArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 352 · prototype

```
bool llvm::Type::isFunctionVarArg() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928207"></a>

## llvm::Type::getStructName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 354 · prototype

```
StringRef llvm::Type::getStructName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928208"></a>

## llvm::Type::getStructNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 355 · prototype

```
unsigned llvm::Type::getStructNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928209"></a>

## llvm::Type::getStructElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 356 · prototype

```
Type * llvm::Type::getStructElementType(unsigned N) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928210"></a>

## llvm::Type::getSequentialElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 358 · prototype

```
Type * llvm::Type::getSequentialElementType() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 361](symbols-1929.md#sym-1928212) · [строка 364](symbols-1929.md#sym-1928214) · [строка 366](symbols-1929.md#sym-1928215)

<a id="sym-1928211"></a>

## llvm::Type::getArrayNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 360 · prototype

```
uint64_t llvm::Type::getArrayNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928212"></a>

## llvm::Type::getArrayElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 361 · function

```
Type * llvm::Type::getArrayElementType() const
```

Возвращает результат getSequentialElementType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–361

```
361 Возвращает getSequentialElementType()
```

<a id="sym-1928213"></a>

## llvm::Type::getVectorNumElements

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 363 · prototype

```
unsigned llvm::Type::getVectorNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928214"></a>

## llvm::Type::getVectorElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 364 · function

```
Type * llvm::Type::getVectorElementType() const
```

Возвращает результат getSequentialElementType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–364

```
364 Возвращает getSequentialElementType()
```

<a id="sym-1928215"></a>

## llvm::Type::getPointerElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 366 · function

```
Type * llvm::Type::getPointerElementType() const
```

Возвращает результат getSequentialElementType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает getSequentialElementType()
```

<a id="sym-1928216"></a>

## llvm::Type::getPointerAddressSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 369 · prototype

```
unsigned llvm::Type::getPointerAddressSpace() const
```

Комментарий исходника

```
\brief Get the address space of this pointer or pointer vector type.
```

<a id="sym-1928217"></a>

## llvm::Type::getPrimitiveType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 377 · prototype

```
Type * llvm::Type::getPrimitiveType(LLVMContext & C,TypeID IDNumber)
```

Комментарий исходника

```
getPrimitiveType - Return a type based on an identifier.
```

<a id="sym-1928218"></a>

## llvm::Type::getVoidTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 382 · prototype

```
Type * llvm::Type::getVoidTy(LLVMContext & C)
```

Комментарий исходника

```
===--------------------------------------------------------------------===//
These are the builtin types that are always available.
```

<a id="sym-1928219"></a>

## llvm::Type::getLabelTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 383 · prototype

```
Type * llvm::Type::getLabelTy(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928220"></a>

## llvm::Type::getHalfTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 384 · prototype

```
Type * llvm::Type::getHalfTy(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928221"></a>

## llvm::Type::getFloatTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 385 · prototype

```
Type * llvm::Type::getFloatTy(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928222"></a>

## llvm::Type::getDoubleTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 386 · prototype

```
Type * llvm::Type::getDoubleTy(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928223"></a>

## llvm::Type::getMetadataTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 387 · prototype

```
Type * llvm::Type::getMetadataTy(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928224"></a>

## llvm::Type::getX86_FP80Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 388 · prototype

```
Type * llvm::Type::getX86_FP80Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928225"></a>

## llvm::Type::getFP128Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 389 · prototype

```
Type * llvm::Type::getFP128Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928226"></a>

## llvm::Type::getPPC_FP128Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 390 · prototype

```
Type * llvm::Type::getPPC_FP128Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928227"></a>

## llvm::Type::getX86_MMXTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 391 · prototype

```
Type * llvm::Type::getX86_MMXTy(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928228"></a>

## llvm::Type::getIntNTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 392 · prototype

```
IntegerType * llvm::Type::getIntNTy(LLVMContext & C,unsigned N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928229"></a>

## llvm::Type::getInt1Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 393 · prototype

```
IntegerType * llvm::Type::getInt1Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928230"></a>

## llvm::Type::getInt8Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 394 · prototype

```
IntegerType * llvm::Type::getInt8Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928231"></a>

## llvm::Type::getInt16Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 395 · prototype

```
IntegerType * llvm::Type::getInt16Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928232"></a>

## llvm::Type::getInt32Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 396 · prototype

```
IntegerType * llvm::Type::getInt32Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928233"></a>

## llvm::Type::getInt64Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 397 · prototype

```
IntegerType * llvm::Type::getInt64Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928234"></a>

## llvm::Type::getInt128Ty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 398 · prototype

```
IntegerType * llvm::Type::getInt128Ty(LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928235"></a>

## llvm::Type::getHalfPtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 404 · prototype

```
PointerType * llvm::Type::getHalfPtrTy(LLVMContext & C,unsigned AS=0)
```

Комментарий исходника

```
===--------------------------------------------------------------------===//
Convenience methods for getting pointer types with one of the above builtin
types as pointee.
```

<a id="sym-1928236"></a>

## llvm::Type::getFloatPtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 405 · prototype

```
PointerType * llvm::Type::getFloatPtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928237"></a>

## llvm::Type::getDoublePtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 406 · prototype

```
PointerType * llvm::Type::getDoublePtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928238"></a>

## llvm::Type::getX86_FP80PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 407 · prototype

```
PointerType * llvm::Type::getX86_FP80PtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928239"></a>

## llvm::Type::getFP128PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 408 · prototype

```
PointerType * llvm::Type::getFP128PtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928240"></a>

## llvm::Type::getPPC_FP128PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 409 · prototype

```
PointerType * llvm::Type::getPPC_FP128PtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928241"></a>

## llvm::Type::getX86_MMXPtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 410 · prototype

```
PointerType * llvm::Type::getX86_MMXPtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928242"></a>

## llvm::Type::getIntNPtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 411 · prototype

```
PointerType * llvm::Type::getIntNPtrTy(LLVMContext & C,unsigned N,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928243"></a>

## llvm::Type::getInt1PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 412 · prototype

```
PointerType * llvm::Type::getInt1PtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928244"></a>

## llvm::Type::getInt8PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 413 · prototype

```
PointerType * llvm::Type::getInt8PtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928245"></a>

## llvm::Type::getInt16PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 414 · prototype

```
PointerType * llvm::Type::getInt16PtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928246"></a>

## llvm::Type::getInt32PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 415 · prototype

```
PointerType * llvm::Type::getInt32PtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928247"></a>

## llvm::Type::getInt64PtrTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 416 · prototype

```
PointerType * llvm::Type::getInt64PtrTy(LLVMContext & C,unsigned AS=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928248"></a>

## llvm::Type::getPointerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 420 · prototype

```
PointerType * llvm::Type::getPointerTo(unsigned AddrSpace=0)
```

Комментарий исходника

```
getPointerTo - Return a pointer to the current type.  This is equivalent
to PointerType::get(Foo, AddrSpace).
```

<a id="sym-1928249"></a>

## llvm::Type::isSizedDerivedType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 426 · prototype

```
bool llvm::Type::isSizedDerivedType(SmallPtrSetImpl<const Type * > * Visited=nullptr) const
```

Комментарий исходника

```
isSizedDerivedType - Derived types like structures and arrays are sized
iff all of the members of the type are sized as well.  Since asking for
their size is relatively uncommon, move this operation out of line.
```

<a id="sym-1928250"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 430 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,Type & T)
```

Границы Ctags · строки 430–433

```
431 Вызывает T.print(OS)
432 Возвращает OS
```

<a id="sym-1928251"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 437 · function

```
bool llvm::isa_impl::doit(const Type & Ty)
```

AST · строки 437–439

```
438 Возвращает Ty.getTypeID() == Type::PointerTyID
```

<a id="sym-1928252"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 451 · function

```
NodeType * llvm::GraphTraits::getEntryNode(Type * T)
```

AST · строки 451–451

```
451 Возвращает T
```

<a id="sym-1928253"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 452 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->subtype_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–454

```
453 Возвращает N->subtype_begin()
```

<a id="sym-1928254"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 455 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->subtype_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–457

```
456 Возвращает N->subtype_end()
```

<a id="sym-1928255"></a>

## llvm::GraphTraits::getEntryNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 464 · function

```
NodeType * llvm::GraphTraits::getEntryNode(NodeType * T)
```

AST · строки 464–464

```
464 Возвращает T
```

<a id="sym-1928256"></a>

## llvm::GraphTraits::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 465 · function

```
ChildIteratorType llvm::GraphTraits::child_begin(NodeType * N)
```

Возвращает результат N->subtype_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–467

```
466 Возвращает N->subtype_begin()
```

<a id="sym-1928257"></a>

## llvm::GraphTraits::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 468 · function

```
ChildIteratorType llvm::GraphTraits::child_end(NodeType * N)
```

Возвращает результат N->subtype_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–470

```
469 Возвращает N->subtype_end()
```

<a id="sym-1928258"></a>

## llvm::DEFINE_ISA_CONVERSION_FUNCTIONS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 474 · function

```
llvm::DEFINE_ISA_CONVERSION_FUNCTIONS(Type,LLVMTypeRef)
```

Границы Ctags · строки 474–480

```
479 Возвращает reinterpret_cast<Type**>(Tys)
```

<a id="sym-1928259"></a>

## llvm::wrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Type.h, строка 482 · function

```
LLVMTypeRef * llvm::wrap(Type ** Tys)
```

AST · строки 482–484

```
483 Возвращает reinterpret_cast<LLVMTypeRef*>(const_cast<Type**>(Tys))
```

<a id="sym-1928260"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 114 · function

```
PointerType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 114–116

```
115 Возвращает PointerType::getUnqual(TypeBuilder<T,cross>::get(Context))
```

<a id="sym-1928261"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 125 · function

```
ArrayType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 125–127

```
126 Возвращает ArrayType::get(TypeBuilder<T, cross>::get(Context), N)
```

<a id="sym-1928262"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 132 · function

```
ArrayType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 132–134

```
133 Возвращает ArrayType::get(TypeBuilder<T, cross>::get(Context), 0)
```

<a id="sym-1928263"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 170 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(char)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928264"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 171 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(signed char)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928265"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 172 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928266"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 173 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(short)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928267"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 174 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928268"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 175 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(int)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928269"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 176 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928270"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 177 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(long)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928271"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 178 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928272"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 180 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(__int64)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928273"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 181 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(unsigned __int64)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928274"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 183 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(long long)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928275"></a>

## llvm::DEFINE_INTEGRAL_TYPEBUILDER

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 184 · prototype

```
llvm::DEFINE_INTEGRAL_TYPEBUILDER(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-414)

<a id="sym-1928276"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 191 · function

```
IntegerType * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат IntegerType::get с аргументами C, num_bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает IntegerType::get(C, num_bits)
```

<a id="sym-1928277"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 198 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getFloatTy с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–200

```
199 Возвращает Type::getFloatTy(C)
```

<a id="sym-1928278"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 206 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getDoubleTy с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает Type::getDoubleTy(C)
```

<a id="sym-1928279"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 214 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getFloatTy с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает Type::getFloatTy(C)
```

<a id="sym-1928280"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 218 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getDoubleTy с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает Type::getDoubleTy(C)
```

<a id="sym-1928281"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 222 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getX86_FP80Ty с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает Type::getX86_FP80Ty(C)
```

<a id="sym-1928282"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 226 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getFP128Ty с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает Type::getFP128Ty(C)
```

<a id="sym-1928283"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 230 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getPPC_FP128Ty с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает Type::getPPC_FP128Ty(C)
```

<a id="sym-1928284"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 234 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getX86_MMXTy с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает Type::getX86_MMXTy(C)
```

<a id="sym-1928285"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 239 · function

```
Type * llvm::TypeBuilder::get(LLVMContext & C)
```

Возвращает результат Type::getVoidTy с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–241

```
240 Возвращает Type::getVoidTy(C)
```

<a id="sym-1928286"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 257 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 257–259

```
258 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), false)
```

<a id="sym-1928287"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 263 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 263–269

```
264 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), };
267 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, false)
```

<a id="sym-1928288"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 274 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 274–281

```
275 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), TypeBuilder<A2, cross>::get(Context), };
279 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, false)
```

<a id="sym-1928289"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 286 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 286–294

```
287 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), TypeBuilder<A2, cross>::get(Context), TypeBuilder<A3, cross>::get(Context), };
292 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, false)
```

<a id="sym-1928290"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 301 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 301–310

```
302 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), TypeBuilder<A2, cross>::get(Context), TypeBuilder<A3, cross>::get(Context), TypeBuilder<A4, cross>::get(Context), };
308 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, false)
```

<a id="sym-1928291"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 317 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 317–327

```
318 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), TypeBuilder<A2, cross>::get(Context), TypeBuilder<A3, cross>::get(Context), TypeBuilder<A4, cross>::get(Context), TypeBuilder<A5, cross>::get(Context), };
325 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, false)
```

<a id="sym-1928292"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 332 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 332–334

```
333 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), true)
```

<a id="sym-1928293"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 339 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 339–344

```
340 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), };
343 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, true)
```

<a id="sym-1928294"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 349 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 349–356

```
350 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), TypeBuilder<A2, cross>::get(Context), };
354 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, true)
```

<a id="sym-1928295"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 361 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 361–369

```
362 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), TypeBuilder<A2, cross>::get(Context), TypeBuilder<A3, cross>::get(Context), };
367 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, true)
```

<a id="sym-1928296"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 376 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 376–385

```
377 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), TypeBuilder<A2, cross>::get(Context), TypeBuilder<A3, cross>::get(Context), TypeBuilder<A4, cross>::get(Context), };
383 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, true)
```

<a id="sym-1928297"></a>

## llvm::TypeBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeBuilder.h, строка 392 · function

```
FunctionType * llvm::TypeBuilder::get(LLVMContext & Context)
```

AST · строки 392–402

```
393 Объявляет — Type *params[] = { TypeBuilder<A1, cross>::get(Context), TypeBuilder<A2, cross>::get(Context), TypeBuilder<A3, cross>::get(Context), TypeBuilder<A4, cross>::get(Context), TypeBuilder<A5, cross>::get(Context), };
400 Возвращает FunctionType::get(TypeBuilder<R, cross>::get(Context), params, true)
```

<a id="sym-1928298"></a>

## llvm::TypeFinder::TypeFinder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 41 · function

```
llvm::TypeFinder::TypeFinder()
```

AST · строки 41–41

```
41 Инициализирует — : OnlyNamed(false)
41 Пустое тело функции.
```

<a id="sym-1928299"></a>

## llvm::TypeFinder::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 43 · prototype

```
void llvm::TypeFinder::run(const Module & M,bool onlyNamed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928300"></a>

## llvm::TypeFinder::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 44 · prototype

```
void llvm::TypeFinder::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928301"></a>

## llvm::TypeFinder::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 49 · function

```
iterator llvm::TypeFinder::begin()
```

Возвращает результат StructTypes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает StructTypes.begin()
```

<a id="sym-1928302"></a>

## llvm::TypeFinder::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 50 · function

```
iterator llvm::TypeFinder::end()
```

Возвращает результат StructTypes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает StructTypes.end()
```

<a id="sym-1928303"></a>

## llvm::TypeFinder::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 52 · function

```
const_iterator llvm::TypeFinder::begin() const
```

Возвращает результат StructTypes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает StructTypes.begin()
```

<a id="sym-1928304"></a>

## llvm::TypeFinder::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 53 · function

```
const_iterator llvm::TypeFinder::end() const
```

Возвращает результат StructTypes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает StructTypes.end()
```

<a id="sym-1928305"></a>

## llvm::TypeFinder::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 55 · function

```
bool llvm::TypeFinder::empty() const
```

Возвращает результат StructTypes.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает StructTypes.empty()
```

<a id="sym-1928306"></a>

## llvm::TypeFinder::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 56 · function

```
size_t llvm::TypeFinder::size() const
```

Возвращает результат StructTypes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает StructTypes.size()
```

<a id="sym-1928307"></a>

## llvm::TypeFinder::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 57 · function

```
iterator llvm::TypeFinder::erase(iterator I,iterator E)
```

Возвращает результат StructTypes.erase с аргументами I, E. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает StructTypes.erase(I, E)
```

<a id="sym-1928308"></a>

## llvm::TypeFinder::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 59 · function

```
StructType * & llvm::TypeFinder::operator [](unsigned Idx)
```

Возвращает результат индексирования StructTypes значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа StructTypes.

Границы Ctags · строки 59–59

```
59 Возвращает StructTypes[Idx]
```

<a id="sym-1928309"></a>

## llvm::TypeFinder::incorporateType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 64 · prototype

```
void llvm::TypeFinder::incorporateType(Type * Ty)
```

Комментарий исходника

```
incorporateType - This method adds the type to the list of used
structures if it's not in there already.
```

<a id="sym-1928310"></a>

## llvm::TypeFinder::incorporateValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 70 · prototype

```
void llvm::TypeFinder::incorporateValue(const Value * V)
```

Комментарий исходника

```
incorporateValue - This method is used to walk operand lists finding types
hiding in constant expressions and other operands that won't be walked in
other ways.  GlobalValues, basic blocks, instructions, and inst operands
are all explicitly enumerated.
```

<a id="sym-1928311"></a>

## llvm::TypeFinder::incorporateMDNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/TypeFinder.h, строка 74 · prototype

```
void llvm::TypeFinder::incorporateMDNode(const MDNode * V)
```

Комментарий исходника

```
incorporateMDNode - This method is used to walk the operands of an MDNode
to find types hiding within.
```

<a id="sym-1928312"></a>

## llvm::Use::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 63 · prototype

```
void llvm::Use::swap(Use & RHS)
```

Комментарий исходника

```
\brief Provide a fast substitute to std::swap<Use>
that also works with less standard-compliant compilers
```

<a id="sym-1928313"></a>

## llvm::Use::Use

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 66 · prototype

```
llvm::Use::Use(const Use & U)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1928314"></a>

## llvm::Use::~Use

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 69 · function

```
llvm::Use::~Use()
```

AST · строки 69–72

```
70 Если (Val)
71   Вызывает removeFromList()
```

<a id="sym-1928315"></a>

## llvm::Use::Use

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 75 · function

```
llvm::Use::Use(User * Parent)
```

AST · строки 75–75

```
75 Инициализирует — : Parent(Parent)
75 Пустое тело функции.
```

<a id="sym-1928316"></a>

## llvm::Use::operator Value*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 78 · function

```
llvm::Use::operator Value*() const
```

Границы Ctags · строки 78–78

```
78 Возвращает Val
```

<a id="sym-1928317"></a>

## llvm::Use::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 79 · function

```
Value * llvm::Use::get() const
```

AST · строки 79–79

```
79 Возвращает Val
```

<a id="sym-1928318"></a>

## llvm::Use::getUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 85 · function

```
User * llvm::Use::getUser() const
```

AST · строки 85–85

```
85 Возвращает Parent
```

<a id="sym-1928319"></a>

## llvm::Use::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 87 · prototype

```
void llvm::Use::set(Value * Val)
```

[Разбор связанной реализации](symbols-1929.md#sym-1928473)

<a id="sym-1928320"></a>

## llvm::Use::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 89 · function

```
Value * llvm::Use::operator =(Value * RHS)
```

AST · строки 89–92

```
90 Вызывает set(RHS)
91 Возвращает RHS
```

<a id="sym-1928321"></a>

## llvm::Use::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 93 · function

```
const Use & llvm::Use::operator =(const Use & RHS)
```

Границы Ctags · строки 93–96

```
94 Вызывает set(RHS.Val)
95 Возвращает *this
```

<a id="sym-1928322"></a>

## llvm::Use::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 98 · function

```
Value * llvm::Use::operator ->()
```

AST · строки 98–98

```
98 Возвращает Val
```

<a id="sym-1928323"></a>

## llvm::Use::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 99 · function

```
const Value * llvm::Use::operator ->() const
```

AST · строки 99–99

```
99 Возвращает Val
```

<a id="sym-1928324"></a>

## llvm::Use::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 101 · function

```
Use * llvm::Use::getNext() const
```

AST · строки 101–101

```
101 Возвращает Next
```

<a id="sym-1928325"></a>

## llvm::Use::getOperandNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 104 · prototype

```
unsigned llvm::Use::getOperandNo() const
```

Комментарий исходника

```
\brief Return the operand # of this use in its User.
```

<a id="sym-1928326"></a>

## llvm::Use::zap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 108 · prototype

```
void llvm::Use::zap(Use * Start,const Use * Stop,bool del=false)
```

Комментарий исходника

```
\brief Destroys Use operands when the number of operands of
a User changes.
```

<a id="sym-1928327"></a>

## llvm::Use::setPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 118 · function

```
void llvm::Use::setPrev(Use ** NewPrev)
```

Выполняет присваивание Prev из NewPrev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–118

```
118 Записывает в Prev значение NewPrev
```

<a id="sym-1928328"></a>

## llvm::Use::addToList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 120 · function

```
void llvm::Use::addToList(Use ** List)
```

AST · строки 120–126

```
121 Записывает в Next значение *List
122 Если (Next)
123   Вызывает Next->setPrev(&Next)
124 Вызывает setPrev(List)
125 Записывает в *List значение this
```

<a id="sym-1928329"></a>

## llvm::Use::removeFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 127 · function

```
void llvm::Use::removeFromList()
```

AST · строки 127–132

```
128 Объявляет — Use **StrippedPrev = Prev;
129 Записывает в *StrippedPrev значение Next
130 Если (Next)
131   Вызывает Next->setPrev(StrippedPrev)
```

<a id="sym-1928330"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 142 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(Use & Val)
```

Возвращает результат Val.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает Val.get()
```

<a id="sym-1928331"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Use.h, строка 146 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const Use & Val)
```

Возвращает результат Val.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает Val.get()
```

<a id="sym-1928332"></a>

## llvm::UseListOrder::UseListOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/UseListOrder.h, строка 34 · function

```
llvm::UseListOrder::UseListOrder(const Value * V,const Function * F,size_t ShuffleSize)
```

AST · строки 34–35

```
35 Инициализирует — : V(V), F(F), Shuffle(ShuffleSize)
35 Пустое тело функции.
```

<a id="sym-1928333"></a>

## llvm::UseListOrder::UseListOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/UseListOrder.h, строка 37 · function

```
llvm::UseListOrder::UseListOrder()
```

AST · строки 37–37

```
37 Инициализирует — : V(0), F(0)
37 Пустое тело функции.
```

<a id="sym-1928334"></a>

## llvm::UseListOrder::UseListOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/UseListOrder.h, строка 38 · function

```
llvm::UseListOrder::UseListOrder(UseListOrder && X)
```

AST · строки 38–39

```
39 Инициализирует — : V(X.V), F(X.F), Shuffle(std::move(X.Shuffle))
39 Пустое тело функции.
```

<a id="sym-1928335"></a>

## llvm::UseListOrder::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/UseListOrder.h, строка 40 · function

```
UseListOrder & llvm::UseListOrder::operator =(UseListOrder && X)
```

Границы Ctags · строки 40–45

```
41 Записывает в V значение X.V
42 Записывает в F значение X.F
43 Записывает в Shuffle значение std::move(X.Shuffle)
44 Возвращает *this
```

<a id="sym-1928336"></a>

## llvm::UseListOrder::UseListOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/UseListOrder.h, строка 48 · prototype

```
llvm::UseListOrder::UseListOrder(const UseListOrder & X)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1928337"></a>

## llvm::UseListOrder::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/UseListOrder.h, строка 49 · prototype

```
UseListOrder & llvm::UseListOrder::operator =(const UseListOrder & X)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1928338"></a>

## llvm::User::User

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 44 · prototype

```
llvm::User::User(const User &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1928339"></a>

## llvm::User::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 47 · prototype

```
void llvm::User::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928340"></a>

## llvm::User::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 54 · prototype

```
void * llvm::User::operator new(size_t Size)
```

Комментарий исходника

```
Allocate a User with an operand pointer co-allocated.

This is used for subclasses which need to allocate a variable number
of operands, ie, 'hung off uses'.
```

<a id="sym-1928341"></a>

## llvm::User::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 59 · prototype

```
void * llvm::User::operator new(size_t Size,unsigned Us)
```

Комментарий исходника

```
Allocate a User with the operands co-allocated.

This is used for subclasses which have a fixed number of operands.
```

<a id="sym-1928342"></a>

## llvm::User::User

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 61 · function

```
llvm::User::User(Type * ty,unsigned vty,Use * OpList,unsigned NumOps)
```

AST · строки 61–69

```
62 Инициализирует — : Value(ty, vty)
63 Вызывает assert(NumOps < (1u << NumUserOperandsBits) && "Too many operands")
64 Записывает в NumUserOperands значение NumOps
67 Вызывает assert((!HasHungOffUses || !getOperandList()) && "Error in initializing hung off uses for User")
```

<a id="sym-1928343"></a>

## llvm::User::allocHungoffUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 75 · prototype

```
void llvm::User::allocHungoffUses(unsigned N,bool IsPhi=false)
```

Комментарий исходника

```
\brief Allocate the array of Uses, followed by a pointer
(with bottom bit set) to the User.
\param IsPhi identifies callers which are phi nodes and which need
N BasicBlock* allocated along with N
```

<a id="sym-1928344"></a>

## llvm::User::growHungoffUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 79 · prototype

```
void llvm::User::growHungoffUses(unsigned N,bool IsPhi=false)
```

Комментарий исходника

```
\brief Grow the number of hung off uses.  Note that allocHungoffUses
should be called if there are no uses.
```

<a id="sym-1928345"></a>

## llvm::User::~User

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 82 · function

```
llvm::User::~User()
```

AST · строки 82–83

```
82 Пустое тело функции.
```

<a id="sym-1928346"></a>

## llvm::User::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 85 · prototype

```
void llvm::User::operator delete(void * Usr)
```

Комментарий исходника

```
\brief Free memory allocated for User and Use objects.
```

<a id="sym-1928347"></a>

## llvm::User::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 87 · prototype

```
void llvm::User::operator delete(void *,unsigned)
```

Комментарий исходника

```
\brief Placement delete - required by std, but never called.
```

<a id="sym-1928348"></a>

## llvm::User::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 90 · function

```
void llvm::User::operator delete(void *,unsigned,bool)
```

Передаёт управление llvm_unreachable с аргументами "Constructor throws?". Сам вызов записан как отдельная инструкция.

AST · строки 90–92

```
91 Вызывает llvm_unreachable("Constructor throws?")
```

<a id="sym-1928349"></a>

## llvm::User::OpFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 94 · function

```
Use & llvm::User::OpFrom(const U * that)
```

Границы Ctags · строки 94–98

```
95 Возвращает Idx < 0 ? OperandTraits<U>::op_end(const_cast<U*>(that))[Idx] : OperandTraits<U>::op_begin(const_cast<U*>(that))[Idx]
```

<a id="sym-1928350"></a>

## llvm::User::Op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 99 · function

```
Use & llvm::User::Op()
```

Границы Ctags · строки 99–101

```
100 Возвращает OpFrom<Idx>(this)
```

<a id="sym-1928351"></a>

## llvm::User::Op

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 102 · function

```
const Use & llvm::User::Op() const
```

Границы Ctags · строки 102–104

```
103 Возвращает OpFrom<Idx>(this)
```

<a id="sym-1928352"></a>

## llvm::User::getHungOffOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 106 · function

```
Use * & llvm::User::getHungOffOperands()
```

Границы Ctags · строки 106–106

```
106 Возвращает *(reinterpret_cast<Use **>(this) - 1)
```

<a id="sym-1928353"></a>

## llvm::User::getIntrusiveOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 108 · function

```
Use * llvm::User::getIntrusiveOperands()
```

AST · строки 108–110

```
109 Возвращает reinterpret_cast<Use *>(this) - NumUserOperands
```

<a id="sym-1928354"></a>

## llvm::User::setOperandList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 112 · function

```
void llvm::User::setOperandList(Use * NewList)
```

AST · строки 112–116

```
113 Вызывает assert(HasHungOffUses && "Setting operand list only required for hung off uses")
115 Записывает в getHungOffOperands() значение NewList
```

<a id="sym-1928355"></a>

## llvm::User::getOperandList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 118 · function

```
Use * llvm::User::getOperandList()
```

AST · строки 118–120

```
119 Возвращает HasHungOffUses ? getHungOffOperands() : getIntrusiveOperands()
```

<a id="sym-1928356"></a>

## llvm::User::getOperandList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 121 · function

```
const Use * llvm::User::getOperandList() const
```

AST · строки 121–123

```
122 Возвращает const_cast<User *>(this)->getOperandList()
```

<a id="sym-1928357"></a>

## llvm::User::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 124 · function

```
Value * llvm::User::getOperand(unsigned i) const
```

AST · строки 124–127

```
125 Вызывает assert(i < NumUserOperands && "getOperand() out of range!")
126 Возвращает getOperandList()[i]
```

<a id="sym-1928358"></a>

## llvm::User::setOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 128 · function

```
void llvm::User::setOperand(unsigned i,Value * Val)
```

AST · строки 128–134

```
129 Вызывает assert(i < NumUserOperands && "setOperand() out of range!")
130 Вызывает assert((!isa<Constant>((const Value*)this) || isa<GlobalValue>((const Value*)this)) && "Cannot mutate a constant with setOperand!")
133 Записывает в getOperandList()[i] значение Val
```

<a id="sym-1928359"></a>

## llvm::User::getOperandUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 135 · function

```
const Use & llvm::User::getOperandUse(unsigned i) const
```

Границы Ctags · строки 135–138

```
136 Вызывает assert(i < NumUserOperands && "getOperandUse() out of range!")
137 Возвращает getOperandList()[i]
```

<a id="sym-1928360"></a>

## llvm::User::getOperandUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 139 · function

```
Use & llvm::User::getOperandUse(unsigned i)
```

Границы Ctags · строки 139–142

```
140 Вызывает assert(i < NumUserOperands && "getOperandUse() out of range!")
141 Возвращает getOperandList()[i]
```

<a id="sym-1928361"></a>

## llvm::User::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 144 · function

```
unsigned llvm::User::getNumOperands() const
```

AST · строки 144–144

```
144 Возвращает NumUserOperands
```

<a id="sym-1928362"></a>

## llvm::User::setGlobalVariableNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 154 · function

```
void llvm::User::setGlobalVariableNumOperands(unsigned NumOps)
```

AST · строки 154–157

```
155 Вызывает assert(NumOps <= 1 && "GlobalVariable can only have 0 or 1 operands")
156 Записывает в NumUserOperands значение NumOps
```

<a id="sym-1928363"></a>

## llvm::User::setFunctionNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 167 · function

```
void llvm::User::setFunctionNumOperands(unsigned NumOps)
```

AST · строки 167–170

```
168 Вызывает assert(NumOps <= 1 && "Function can only have 0 or 1 operands")
169 Записывает в NumUserOperands значение NumOps
```

<a id="sym-1928364"></a>

## llvm::User::setNumHungOffUseOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 175 · function

```
void llvm::User::setNumHungOffUseOperands(unsigned NumOps)
```

AST · строки 175–179

```
176 Вызывает assert(HasHungOffUses && "Must have hung off uses to use this method")
177 Вызывает assert(NumOps < (1u << NumUserOperandsBits) && "Too many operands")
178 Записывает в NumUserOperands значение NumOps
```

<a id="sym-1928365"></a>

## llvm::User::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 189 · function

```
op_iterator llvm::User::op_begin()
```

Возвращает результат getOperandList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает getOperandList()
```

<a id="sym-1928366"></a>

## llvm::User::op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 190 · function

```
const_op_iterator llvm::User::op_begin() const
```

Возвращает результат getOperandList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает getOperandList()
```

<a id="sym-1928367"></a>

## llvm::User::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 191 · function

```
op_iterator llvm::User::op_end()
```

AST · строки 191–193

```
192 Возвращает getOperandList() + NumUserOperands
```

<a id="sym-1928368"></a>

## llvm::User::op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 194 · function

```
const_op_iterator llvm::User::op_end() const
```

AST · строки 194–196

```
195 Возвращает getOperandList() + NumUserOperands
```

<a id="sym-1928369"></a>

## llvm::User::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 197 · function

```
op_range llvm::User::operands()
```

AST · строки 197–199

```
198 Возвращает op_range(op_begin(), op_end())
```

<a id="sym-1928370"></a>

## llvm::User::operands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 200 · function

```
const_op_range llvm::User::operands() const
```

AST · строки 200–202

```
201 Возвращает const_op_range(op_begin(), op_end())
```

<a id="sym-1928371"></a>

## llvm::User::value_op_iterator::value_op_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 209 · function

```
llvm::User::value_op_iterator::value_op_iterator(Use * U=nullptr)
```

AST · строки 209–209

```
209 Инициализирует — : iterator_adaptor_base(U)
209 Пустое тело функции.
```

<a id="sym-1928372"></a>

## llvm::User::value_op_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 211 · function

```
Value * llvm::User::value_op_iterator::operator *() const
```

AST · строки 211–211

```
211 Возвращает *I
```

<a id="sym-1928373"></a>

## llvm::User::value_op_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 212 · function

```
Value * llvm::User::value_op_iterator::operator ->() const
```

AST с фрагментами · строки 212–212

```
212 Возвращает operator*()
```

<a id="sym-1928374"></a>

## llvm::User::value_op_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 215 · function

```
value_op_iterator llvm::User::value_op_begin()
```

AST · строки 215–217

```
216 Возвращает value_op_iterator(op_begin())
```

<a id="sym-1928375"></a>

## llvm::User::value_op_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 218 · function

```
value_op_iterator llvm::User::value_op_end()
```

AST · строки 218–220

```
219 Возвращает value_op_iterator(op_end())
```

<a id="sym-1928376"></a>

## llvm::User::operand_values

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 221 · function

```
iterator_range<value_op_iterator> llvm::User::operand_values()
```

AST · строки 221–223

```
222 Возвращает iterator_range<value_op_iterator>(value_op_begin(), value_op_end())
```

<a id="sym-1928377"></a>

## llvm::User::dropAllReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 233 · function

```
void llvm::User::dropAllReferences()
```

AST · строки 233–236

```
234 Перебор — for (Use &U : operands())
235   Вызывает U.set(nullptr)
```

<a id="sym-1928378"></a>

## llvm::User::replaceUsesOfWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 242 · prototype

```
void llvm::User::replaceUsesOfWith(Value * From,Value * To)
```

Комментарий исходника

```
\brief Replace uses of one Value with another.

Replaces all references to the "From" definition with references to the
"To" definition.
```

<a id="sym-1928379"></a>

## llvm::User::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 245 · function

```
bool llvm::User::classof(const Value * V)
```

AST · строки 245–247

```
246 Возвращает isa<Instruction>(V) || isa<Constant>(V)
```

<a id="sym-1928380"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 259 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(User::op_iterator & Val)
```

Возвращает результат Val->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–261

```
260 Возвращает Val->get()
```

<a id="sym-1928381"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 265 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(User::const_op_iterator & Val)
```

Возвращает результат Val->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–267

```
266 Возвращает Val->get()
```

<a id="sym-1928382"></a>

## llvm::UserThreadAlloc::UserThreadAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 273 · prototype

```
llvm::UserThreadAlloc::UserThreadAlloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928383"></a>

## llvm::UserThreadAlloc::~UserThreadAlloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/User.h, строка 274 · prototype

```
llvm::UserThreadAlloc::~UserThreadAlloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928384"></a>

## llvm::Value::use_iterator_impl::use_iterator_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 124 · function

```
llvm::Value::use_iterator_impl::use_iterator_impl(UseT * u)
```

AST · строки 124–124

```
124 Инициализирует — : U(u)
124 Пустое тело функции.
```

<a id="sym-1928385"></a>

## llvm::Value::use_iterator_impl::use_iterator_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 134 · function

```
llvm::Value::use_iterator_impl::use_iterator_impl()
```

AST · строки 134–134

```
134 Инициализирует — : U()
134 Пустое тело функции.
```

<a id="sym-1928386"></a>

## llvm::Value::use_iterator_impl::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 136 · function

```
bool llvm::Value::use_iterator_impl::operator ==(const use_iterator_impl & x) const
```

Результат определяет оператор == для левого операнда U и правого операнда x.U.

AST · строки 136–136

```
136 Возвращает U == x.U
```

<a id="sym-1928387"></a>

## llvm::Value::use_iterator_impl::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 137 · function

```
bool llvm::Value::use_iterator_impl::operator !=(const use_iterator_impl & x) const
```

AST · строки 137–137

```
137 Возвращает !operator==(x)
```

<a id="sym-1928388"></a>

## llvm::Value::use_iterator_impl::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 139 · function

```
use_iterator_impl & llvm::Value::use_iterator_impl::operator ++()
```

Границы Ctags · строки 139–143

```
140 Вызывает assert(U && "Cannot increment end iterator!")
141 Записывает в U значение U->getNext()
142 Возвращает *this
```

<a id="sym-1928389"></a>

## llvm::Value::use_iterator_impl::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 144 · function

```
use_iterator_impl llvm::Value::use_iterator_impl::operator ++(int)
```

AST · строки 144–148

```
145 Объявляет — auto tmp = *this;
146 Операция — ++*this
147 Возвращает tmp
```

<a id="sym-1928390"></a>

## llvm::Value::use_iterator_impl::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 150 · function

```
UseT & llvm::Value::use_iterator_impl::operator *() const
```

Границы Ctags · строки 150–153

```
151 Вызывает assert(U && "Cannot dereference end iterator!")
152 Возвращает *U
```

<a id="sym-1928391"></a>

## llvm::Value::use_iterator_impl::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 155 · function

```
UseT * llvm::Value::use_iterator_impl::operator ->() const
```

AST с фрагментами · строки 155–155

```
155 Возвращает &operator*()
```

<a id="sym-1928392"></a>

## llvm::Value::use_iterator_impl::operator use_iterator_impl<const UseT>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 157 · function

```
llvm::Value::use_iterator_impl::operator use_iterator_impl<const UseT>() const
```

Границы Ctags · строки 157–159

```
158 Возвращает use_iterator_impl<const UseT>(U)
```

<a id="sym-1928393"></a>

## llvm::Value::user_iterator_impl::user_iterator_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 165 · function

```
llvm::Value::user_iterator_impl::user_iterator_impl(Use * U)
```

AST · строки 165–165

```
165 Инициализирует — : UI(U)
165 Пустое тело функции.
```

<a id="sym-1928394"></a>

## llvm::Value::user_iterator_impl::user_iterator_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 175 · function

```
llvm::Value::user_iterator_impl::user_iterator_impl()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1928395"></a>

## llvm::Value::user_iterator_impl::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 177 · function

```
bool llvm::Value::user_iterator_impl::operator ==(const user_iterator_impl & x) const
```

Результат определяет оператор == для левого операнда UI и правого операнда x.UI.

AST · строки 177–177

```
177 Возвращает UI == x.UI
```

<a id="sym-1928396"></a>

## llvm::Value::user_iterator_impl::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 178 · function

```
bool llvm::Value::user_iterator_impl::operator !=(const user_iterator_impl & x) const
```

AST · строки 178–178

```
178 Возвращает !operator==(x)
```

<a id="sym-1928397"></a>

## llvm::Value::user_iterator_impl::atEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 181 · function

```
bool llvm::Value::user_iterator_impl::atEnd() const
```

AST · строки 181–181

```
181 Возвращает *this == user_iterator_impl()
```

<a id="sym-1928398"></a>

## llvm::Value::user_iterator_impl::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 183 · function

```
user_iterator_impl & llvm::Value::user_iterator_impl::operator ++()
```

Границы Ctags · строки 183–186

```
184 Операция — ++UI
185 Возвращает *this
```

<a id="sym-1928399"></a>

## llvm::Value::user_iterator_impl::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 187 · function

```
user_iterator_impl llvm::Value::user_iterator_impl::operator ++(int)
```

AST · строки 187–191

```
188 Объявляет — auto tmp = *this;
189 Операция — ++*this
190 Возвращает tmp
```

<a id="sym-1928400"></a>

## llvm::Value::user_iterator_impl::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 194 · function

```
UserTy * llvm::Value::user_iterator_impl::operator *() const
```

Возвращает результат UI->getUser без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает UI->getUser()
```

<a id="sym-1928401"></a>

## llvm::Value::user_iterator_impl::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 198 · function

```
UserTy * llvm::Value::user_iterator_impl::operator ->() const
```

AST с фрагментами · строки 198–198

```
198 Возвращает operator*()
```

<a id="sym-1928402"></a>

## llvm::Value::user_iterator_impl::operator user_iterator_impl<const UserTy>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 200 · function

```
llvm::Value::user_iterator_impl::operator user_iterator_impl<const UserTy>() const
```

Границы Ctags · строки 200–202

```
201 Возвращает user_iterator_impl<const UserTy>(*UI)
```

<a id="sym-1928403"></a>

## llvm::Value::user_iterator_impl::getUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 204 · function

```
Use & llvm::Value::user_iterator_impl::getUse() const
```

Границы Ctags · строки 204–204

```
204 Возвращает *UI
```

<a id="sym-1928404"></a>

## llvm::Value::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 207 · prototype

```
void llvm::Value::operator =(const Value &)
```

Явное объявление · строки 207–207

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1928405"></a>

## llvm::Value::Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 208 · prototype

```
llvm::Value::Value(const Value &)
```

Явное объявление · строки 208–208

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1928406"></a>

## llvm::Value::Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 211 · prototype

```
llvm::Value::Value(Type * Ty,unsigned scid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928407"></a>

## llvm::Value::~Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 213 · prototype

```
llvm::Value::~Value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928408"></a>

## llvm::Value::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 216 · prototype

```
void llvm::Value::dump() const
```

Комментарий исходника

```
\brief Support for debugging, callable in GDB: V->dump()
```

<a id="sym-1928409"></a>

## llvm::Value::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 220 · prototype

```
void llvm::Value::print(raw_ostream & O) const
```

Комментарий исходника

```
\brief Implement operator<< on Value.
@{
```

<a id="sym-1928410"></a>

## llvm::Value::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 221 · prototype

```
void llvm::Value::print(raw_ostream & O,ModuleSlotTracker & MST) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928411"></a>

## llvm::Value::printAsOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 231 · prototype

```
void llvm::Value::printAsOperand(raw_ostream & O,bool PrintType=true,const Module * M=nullptr) const
```

Комментарий исходника

```
\brief Print the name of this Value out to the specified raw_ostream.

This is useful when you just want to print 'int %reg126', not the
instruction that generated it. If you specify a Module for context, then
even constanst get pretty-printed; for example, the type of a null
pointer is printed symbolically.
@{
```

<a id="sym-1928412"></a>

## llvm::Value::printAsOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 233 · prototype

```
void llvm::Value::printAsOperand(raw_ostream & O,bool PrintType,ModuleSlotTracker & MST) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928413"></a>

## llvm::Value::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 238 · function

```
Type * llvm::Value::getType() const
```

AST · строки 238–238

```
238 Возвращает VTy
```

<a id="sym-1928414"></a>

## llvm::Value::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 241 · prototype

```
LLVMContext & llvm::Value::getContext() const
```

Комментарий исходника

```
\brief All values hold a context through their type.
```

<a id="sym-1928415"></a>

## llvm::Value::hasName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 244 · function

```
bool llvm::Value::hasName() const
```

AST · строки 244–244

```
244 Возвращает HasName
```

<a id="sym-1928416"></a>

## llvm::Value::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 245 · prototype

```
ValueName * llvm::Value::getValueName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1928417"></a>

## llvm::Value::setValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 246 · prototype

```
void llvm::Value::setValueName(ValueName * VN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928418"></a>

## llvm::Value::destroyValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 249 · prototype

```
void llvm::Value::destroyValueName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928419"></a>

## llvm::Value::setNameImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 250 · prototype

```
void llvm::Value::setNameImpl(const Twine & Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928420"></a>

## llvm::Value::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 257 · prototype

```
StringRef llvm::Value::getName() const
```

Комментарий исходника

```
\brief Return a constant reference to the value's name.

This is cheap and guaranteed to return the same reference as long as the
value is not modified.
```

<a id="sym-1928421"></a>

## llvm::Value::setName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 264 · prototype

```
void llvm::Value::setName(const Twine & Name)
```

Комментарий исходника

```
\brief Change the name of the value.

Choose a new unique name if the provided name is taken.

\param Name The new name; or "" if the value's name should be removed.
```

<a id="sym-1928422"></a>

## llvm::Value::takeName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 272 · prototype

```
void llvm::Value::takeName(Value * V)
```

Комментарий исходника

```
\brief Transfer the name from V to this value.

After taking V's name, sets V's name to empty.

\note It is an error to call V->takeName(V).
```

<a id="sym-1928423"></a>

## llvm::Value::replaceAllUsesWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 279 · prototype

```
void llvm::Value::replaceAllUsesWith(Value * V)
```

Комментарий исходника

```
\brief Change all uses of this to point to a new Value.

Go through the uses list for this definition and make each use point to
"V" instead of "this".  After this completes, 'this's use list is
guaranteed to be empty.
```

<a id="sym-1928424"></a>

## llvm::Value::replaceUsesOutsideBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 286 · prototype

```
void llvm::Value::replaceUsesOutsideBlock(Value * V,BasicBlock * BB)
```

Комментарий исходника

```
replaceUsesOutsideBlock - Go through the uses list for this definition and
make each use point to "V" instead of "this" when the use is outside the
block. 'This's use list is expected to have at least one element.
Unlike replaceAllUsesWith this function does not support basic block
values or constant users.
```

<a id="sym-1928425"></a>

## llvm::Value::use_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 291 · function

```
bool llvm::Value::use_empty() const
```

Результат определяет оператор == для левого операнда UseList и правого операнда nullptr.

AST · строки 291–291

```
291 Возвращает UseList == nullptr
```

<a id="sym-1928426"></a>

## llvm::Value::use_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 295 · function

```
use_iterator llvm::Value::use_begin()
```

Возвращает результат use_iterator с аргументами UseList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает use_iterator(UseList)
```

<a id="sym-1928427"></a>

## llvm::Value::use_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 296 · function

```
const_use_iterator llvm::Value::use_begin() const
```

Возвращает результат const_use_iterator с аргументами UseList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает const_use_iterator(UseList)
```

<a id="sym-1928428"></a>

## llvm::Value::use_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 297 · function

```
use_iterator llvm::Value::use_end()
```

Возвращает результат use_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает use_iterator()
```

<a id="sym-1928429"></a>

## llvm::Value::use_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 298 · function

```
const_use_iterator llvm::Value::use_end() const
```

Возвращает результат const_use_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает const_use_iterator()
```

<a id="sym-1928430"></a>

## llvm::Value::uses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 299 · function

```
iterator_range<use_iterator> llvm::Value::uses()
```

AST · строки 299–301

```
300 Возвращает iterator_range<use_iterator>(use_begin(), use_end())
```

<a id="sym-1928431"></a>

## llvm::Value::uses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 302 · function

```
iterator_range<const_use_iterator> llvm::Value::uses() const
```

AST · строки 302–304

```
303 Возвращает iterator_range<const_use_iterator>(use_begin(), use_end())
```

<a id="sym-1928432"></a>

## llvm::Value::user_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 306 · function

```
bool llvm::Value::user_empty() const
```

Результат определяет оператор == для левого операнда UseList и правого операнда nullptr.

AST · строки 306–306

```
306 Возвращает UseList == nullptr
```

<a id="sym-1928433"></a>

## llvm::Value::user_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 310 · function

```
user_iterator llvm::Value::user_begin()
```

Возвращает результат user_iterator с аргументами UseList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает user_iterator(UseList)
```

<a id="sym-1928434"></a>

## llvm::Value::user_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 311 · function

```
const_user_iterator llvm::Value::user_begin() const
```

Возвращает результат const_user_iterator с аргументами UseList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает const_user_iterator(UseList)
```

<a id="sym-1928435"></a>

## llvm::Value::user_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 312 · function

```
user_iterator llvm::Value::user_end()
```

Возвращает результат user_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает user_iterator()
```

<a id="sym-1928436"></a>

## llvm::Value::user_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 313 · function

```
const_user_iterator llvm::Value::user_end() const
```

Возвращает результат const_user_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает const_user_iterator()
```

<a id="sym-1928437"></a>

## llvm::Value::user_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 314 · function

```
User * llvm::Value::user_back()
```

AST · строки 314–314

```
314 Возвращает *user_begin()
```

<a id="sym-1928438"></a>

## llvm::Value::user_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 315 · function

```
const User * llvm::Value::user_back() const
```

AST · строки 315–315

```
315 Возвращает *user_begin()
```

<a id="sym-1928439"></a>

## llvm::Value::users

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 316 · function

```
iterator_range<user_iterator> llvm::Value::users()
```

AST · строки 316–318

```
317 Возвращает iterator_range<user_iterator>(user_begin(), user_end())
```

<a id="sym-1928440"></a>

## llvm::Value::users

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 319 · function

```
iterator_range<const_user_iterator> llvm::Value::users() const
```

AST · строки 319–321

```
320 Возвращает iterator_range<const_user_iterator>(user_begin(), user_end())
```

<a id="sym-1928441"></a>

## llvm::Value::hasOneUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 327 · function

```
bool llvm::Value::hasOneUse() const
```

AST · строки 327–331

```
328 Объявляет — const_use_iterator I = use_begin(), E = use_end();
329 Если (I == E)
329   Возвращает false
330 Возвращает ++I == E
```

<a id="sym-1928442"></a>

## llvm::Value::hasNUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 334 · prototype

```
bool llvm::Value::hasNUses(unsigned N) const
```

Комментарий исходника

```
\brief Return true if this Value has exactly N users.
```

<a id="sym-1928443"></a>

## llvm::Value::hasNUsesOrMore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 339 · prototype

```
bool llvm::Value::hasNUsesOrMore(unsigned N) const
```

Комментарий исходника

```
\brief Return true if this value has N users or more.

This is logically equivalent to getNumUses() >= N.
```

<a id="sym-1928444"></a>

## llvm::Value::isUsedInBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 342 · prototype

```
bool llvm::Value::isUsedInBasicBlock(const BasicBlock * BB) const
```

Комментарий исходника

```
\brief Check if this value is used in the specified basic block.
```

<a id="sym-1928445"></a>

## llvm::Value::getNumUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 348 · prototype

```
unsigned llvm::Value::getNumUses() const
```

Комментарий исходника

```
\brief This method computes the number of uses of this Value.

This is a linear time operation.  Use hasOneUse, hasNUses, or
hasNUsesOrMore to check for specific values.
```

<a id="sym-1928446"></a>

## llvm::Value::addUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 351 · function

```
void llvm::Value::addUse(Use & U)
```

Передаёт управление U.addToList с аргументами &UseList. Сам вызов записан как отдельная инструкция.

AST · строки 351–351

```
351 Вызывает U.addToList(&UseList)
```

<a id="sym-1928447"></a>

## llvm::Value::getValueID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 378 · function

```
unsigned llvm::Value::getValueID() const
```

AST · строки 378–380

```
379 Возвращает SubclassID
```

<a id="sym-1928448"></a>

## llvm::Value::getRawSubclassOptionalData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 385 · function

```
unsigned llvm::Value::getRawSubclassOptionalData() const
```

AST · строки 385–387

```
386 Возвращает SubclassOptionalData
```

<a id="sym-1928449"></a>

## llvm::Value::clearSubclassOptionalData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 390 · function

```
void llvm::Value::clearSubclassOptionalData()
```

Выполняет присваивание SubclassOptionalData из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–392

```
391 Записывает в SubclassOptionalData значение 0
```

<a id="sym-1928450"></a>

## llvm::Value::hasSameSubclassOptionalData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 395 · function

```
bool llvm::Value::hasSameSubclassOptionalData(const Value * V) const
```

Результат определяет оператор == для левого операнда SubclassOptionalData и правого операнда V->SubclassOptionalData.

AST · строки 395–397

```
396 Возвращает SubclassOptionalData == V->SubclassOptionalData
```

<a id="sym-1928451"></a>

## llvm::Value::intersectOptionalDataWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 400 · function

```
void llvm::Value::intersectOptionalDataWith(const Value * V)
```

AST · строки 400–402

```
401 Обновляет SubclassOptionalData операцией &= с V->SubclassOptionalData
```

<a id="sym-1928452"></a>

## llvm::Value::hasValueHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 405 · function

```
bool llvm::Value::hasValueHandle() const
```

AST · строки 405–405

```
405 Возвращает HasValueHandle
```

<a id="sym-1928453"></a>

## llvm::Value::isUsedByMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 408 · function

```
bool llvm::Value::isUsedByMetadata() const
```

AST · строки 408–408

```
408 Возвращает IsUsedByMD
```

<a id="sym-1928454"></a>

## llvm::Value::stripPointerCasts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 414 · prototype

```
Value * llvm::Value::stripPointerCasts()
```

Комментарий исходника

```
\brief Strip off pointer casts, all-zero GEPs, and aliases.

Returns the original uncasted value.  If this is called on a non-pointer
value, it returns 'this'.
```

<a id="sym-1928455"></a>

## llvm::Value::stripPointerCasts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 415 · function

```
const Value * llvm::Value::stripPointerCasts() const
```

AST · строки 415–417

```
416 Возвращает const_cast<Value*>(this)->stripPointerCasts()
```

<a id="sym-1928456"></a>

## llvm::Value::stripPointerCastsNoFollowAliases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 423 · prototype

```
Value * llvm::Value::stripPointerCastsNoFollowAliases()
```

Комментарий исходника

```
\brief Strip off pointer casts and all-zero GEPs.

Returns the original uncasted value.  If this is called on a non-pointer
value, it returns 'this'.
```

<a id="sym-1928457"></a>

## llvm::Value::stripPointerCastsNoFollowAliases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 424 · function

```
const Value * llvm::Value::stripPointerCastsNoFollowAliases() const
```

AST · строки 424–426

```
425 Возвращает const_cast<Value*>(this)->stripPointerCastsNoFollowAliases()
```

<a id="sym-1928458"></a>

## llvm::Value::stripInBoundsConstantOffsets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 432 · prototype

```
Value * llvm::Value::stripInBoundsConstantOffsets()
```

Комментарий исходника

```
\brief Strip off pointer casts and all-constant inbounds GEPs.

Returns the original pointer value.  If this is called on a non-pointer
value, it returns 'this'.
```

<a id="sym-1928459"></a>

## llvm::Value::stripInBoundsConstantOffsets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 433 · function

```
const Value * llvm::Value::stripInBoundsConstantOffsets() const
```

AST · строки 433–435

```
434 Возвращает const_cast<Value*>(this)->stripInBoundsConstantOffsets()
```

<a id="sym-1928460"></a>

## llvm::Value::stripAndAccumulateInBoundsConstantOffsets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 444 · prototype

```
Value * llvm::Value::stripAndAccumulateInBoundsConstantOffsets(const DataLayout & DL,APInt & Offset)
```

Комментарий исходника

```
\brief Accumulate offsets from \a stripInBoundsConstantOffsets().

Stores the resulting constant offset stripped into the APInt provided.
The provided APInt will be extended or truncated as needed to be the
correct bitwidth for an offset of this pointer type.

If this is called on a non-pointer value, it returns 'this'.
```

<a id="sym-1928461"></a>

## llvm::Value::stripAndAccumulateInBoundsConstantOffsets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 446 · function

```
const Value * llvm::Value::stripAndAccumulateInBoundsConstantOffsets(const DataLayout & DL,APInt & Offset) const
```

AST · строки 446–450

```
448 Возвращает const_cast<Value *>(this) ->stripAndAccumulateInBoundsConstantOffsets(DL, Offset)
```

<a id="sym-1928462"></a>

## llvm::Value::stripInBoundsOffsets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 456 · prototype

```
Value * llvm::Value::stripInBoundsOffsets()
```

Комментарий исходника

```
\brief Strip off pointer casts and inbounds GEPs.

Returns the original pointer value.  If this is called on a non-pointer
value, it returns 'this'.
```

<a id="sym-1928463"></a>

## llvm::Value::stripInBoundsOffsets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 457 · function

```
const Value * llvm::Value::stripInBoundsOffsets() const
```

AST · строки 457–459

```
458 Возвращает const_cast<Value*>(this)->stripInBoundsOffsets()
```

<a id="sym-1928464"></a>

## llvm::Value::DoPHITranslation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 467 · prototype

```
Value * llvm::Value::DoPHITranslation(const BasicBlock * CurBB,const BasicBlock * PredBB)
```

Комментарий исходника

```
\brief Translate PHI node to its predecessor from the given basic block.

If this value is a PHI node with CurBB as its parent, return the value in
the PHI node corresponding to PredBB.  If not, return ourself.  This is
useful if you want to know the value something has in a predecessor
block.
```

<a id="sym-1928465"></a>

## llvm::Value::DoPHITranslation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 469 · function

```
const Value * llvm::Value::DoPHITranslation(const BasicBlock * CurBB,const BasicBlock * PredBB) const
```

AST · строки 469–472

```
471 Возвращает const_cast<Value*>(this)->DoPHITranslation(CurBB, PredBB)
```

<a id="sym-1928466"></a>

## llvm::Value::mutateType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 487 · function

```
void llvm::Value::mutateType(Type * Ty)
```

Выполняет присваивание VTy из Ty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 487–489

```
488 Записывает в VTy значение Ty
```

<a id="sym-1928467"></a>

## llvm::Value::sortUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 495 · prototype

```
void llvm::Value::sortUseList(Compare Cmp)
```

[Разбор связанной реализации](symbols-1929.md#sym-1928474)

Комментарий исходника

```
\brief Sort the use-list.

Sorts the Value's use-list by Cmp using a stable mergesort.  Cmp is
expected to compare two \a Use references.
```

<a id="sym-1928468"></a>

## llvm::Value::reverseUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 498 · prototype

```
void llvm::Value::reverseUseList()
```

Комментарий исходника

```
\brief Reverse the use-list.
```

<a id="sym-1928469"></a>

## llvm::Value::mergeUseLists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 510 · function

```
Use * llvm::Value::mergeUseLists(Use * L,Use * R,Compare Cmp)
```

AST · строки 510–539

```
511 Объявляет — Use *Merged;
515 Объявляет — Use **Next = &Merged;
517 Цикл с условием — while (true)
518   Если (!L)
519     Записывает в *Next значение R
520     Выходит из ближайшего цикла или switch — break;
522   Если (!R)
523     Записывает в *Next значение L
524     Выходит из ближайшего цикла или switch — break;
526   Если (Cmp(*R, *L))
527     Записывает в *Next значение R
528     Записывает в Next значение &R->Next
529     Записывает в R значение R->Next
530   Иначе
531     Записывает в *Next значение L
532     Записывает в Next значение &L->Next
533     Записывает в L значение L->Next
538 Возвращает Merged
```

<a id="sym-1928470"></a>

## llvm::Value::getSubclassDataFromValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 550 · function

```
unsigned short llvm::Value::getSubclassDataFromValue() const
```

AST · строки 550–550

```
550 Возвращает SubclassData
```

<a id="sym-1928471"></a>

## llvm::Value::setValueSubclassData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 551 · function

```
void llvm::Value::setValueSubclassData(unsigned short D)
```

Выполняет присваивание SubclassData из D. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–551

```
551 Записывает в SubclassData значение D
```

<a id="sym-1928472"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 554 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const Value & V)
```

Границы Ctags · строки 554–557

```
555 Вызывает V.print(OS)
556 Возвращает OS
```

<a id="sym-1928473"></a>

## llvm::Use::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 559 · function

```
void llvm::Use::set(Value * V)
```

AST · строки 559–563

```
560 Если (Val)
560   Вызывает removeFromList()
561 Записывает в Val значение V
562 Если (V)
562   Вызывает V->addUse(*this)
```

<a id="sym-1928474"></a>

## llvm::Value::sortUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 565 · function

```
void llvm::Value::sortUseList(Compare Cmp)
```

AST · строки 565–630

```
566 Если (!UseList || !UseList->Next)
568   Завершает вызов без значения
575 Объявляет — const unsigned MaxSlots = 32;
576 Объявляет — Use *Slots[MaxSlots];
579 Объявляет — Use *Next = UseList->Next;
580 Записывает в UseList->Next значение nullptr
581 Объявляет — unsigned NumSlots = 1;
582 Записывает в Slots[0] значение UseList
585 Цикл с условием — while (Next->Next)
586   Объявляет — Use *Current = Next;
587   Записывает в Next значение Current->Next
590   Записывает в Current->Next значение nullptr
593   Объявляет — unsigned I;
594   Цикл — for (I = 0; I < NumSlots; ++I)
595     Если (!Slots[I])
596       Выходит из ближайшего цикла или switch — break;
602     Записывает в Current значение mergeUseLists(Slots[I], Current, Cmp)
603     Записывает в Slots[I] значение nullptr
606   Если (I == NumSlots)
607     Операция — ++NumSlots
608     Вызывает assert(NumSlots <= MaxSlots && "Use list bigger than 2^32")
612   Записывает в Slots[I] значение Current
616 Вызывает assert(Next && "Expected one more Use")
617 Вызывает assert(!Next->Next && "Expected only one Use")
618 Записывает в UseList значение Next
619 Цикл — for (unsigned I = 0; I < NumSlots; ++I)
620   Если (Slots[I])
623     Записывает в UseList значение mergeUseLists(Slots[I], UseList, Cmp)
626 Цикл — for (Use *I = UseList, **Prev = &UseList; I; I = I->Next)
627   Вызывает I->setPrev(Prev)
628   Записывает в Prev значение &I->Next
```

<a id="sym-1928475"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 659 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 659–662

```
660 Возвращает Val.getValueID() >= Value::ConstantFirstVal && Val.getValueID() <= Value::ConstantLastVal
```

<a id="sym-1928476"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 666 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 666–668

```
667 Возвращает Val.getValueID() == Value::ArgumentVal
```

<a id="sym-1928477"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 672 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 672–674

```
673 Возвращает Val.getValueID() == Value::InlineAsmVal
```

<a id="sym-1928478"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 678 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 678–680

```
679 Возвращает Val.getValueID() >= Value::InstructionVal
```

<a id="sym-1928479"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 684 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 684–686

```
685 Возвращает Val.getValueID() == Value::BasicBlockVal
```

<a id="sym-1928480"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 690 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 690–692

```
691 Возвращает Val.getValueID() == Value::FunctionVal
```

<a id="sym-1928481"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 696 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 696–698

```
697 Возвращает Val.getValueID() == Value::GlobalVariableVal
```

<a id="sym-1928482"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 702 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 702–704

```
703 Возвращает Val.getValueID() == Value::GlobalAliasVal
```

<a id="sym-1928483"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 708 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 708–710

```
709 Возвращает isa<GlobalObject>(Val) || isa<GlobalAlias>(Val)
```

<a id="sym-1928484"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 714 · function

```
bool llvm::isa_impl::doit(const Value & Val)
```

AST · строки 714–716

```
715 Возвращает isa<GlobalVariable>(Val) || isa<Function>(Val)
```

<a id="sym-1928485"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 724 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(PT P)
```

AST · строки 724–724

```
724 Возвращает P
```

<a id="sym-1928486"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 725 · function

```
PT llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 725–727

```
726 Возвращает static_cast<PT>(P)
```

<a id="sym-1928487"></a>

## llvm::DEFINE_ISA_CONVERSION_FUNCTIONS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 732 · function

```
llvm::DEFINE_ISA_CONVERSION_FUNCTIONS(Value,LLVMValueRef)
```

Границы Ctags · строки 732–738

```
737 Возвращает reinterpret_cast<Value**>(Vals)
```

<a id="sym-1928488"></a>

## llvm::unwrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 741 · function

```
T ** llvm::unwrap(LLVMValueRef * Vals,unsigned Length)
```

AST · строки 741–748

```
742 Ветка препроцессора — #ifdef DEBUG
743   Цикл — for (LLVMValueRef *I = Vals, *E = Vals + Length; I != E; ++I)
744     Вызывает cast<T>(*I)
746 Операция — (void)Length
747 Возвращает reinterpret_cast<T**>(Vals)
```

<a id="sym-1928489"></a>

## llvm::wrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Value.h, строка 750 · function

```
LLVMValueRef * llvm::wrap(const Value ** Vals)
```

AST · строки 750–752

```
751 Возвращает reinterpret_cast<LLVMValueRef*>(const_cast<Value**>(Vals))
```

<a id="sym-1928490"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 29 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(ValueHandleBase ** P)
```

AST · строки 29–29

```
29 Возвращает P
```

<a id="sym-1928491"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 30 · function

```
ValueHandleBase ** llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 30–32

```
31 Возвращает static_cast<ValueHandleBase**>(P)
```

<a id="sym-1928492"></a>

## llvm::ValueHandleBase::ValueHandleBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 61 · prototype

```
llvm::ValueHandleBase::ValueHandleBase(const ValueHandleBase &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1928493"></a>

## llvm::ValueHandleBase::ValueHandleBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 63 · function

```
llvm::ValueHandleBase::ValueHandleBase(HandleBaseKind Kind)
```

AST · строки 63–64

```
64 Инициализирует — : PrevPair(nullptr, Kind), Next(nullptr), V(nullptr)
64 Пустое тело функции.
```

<a id="sym-1928494"></a>

## llvm::ValueHandleBase::ValueHandleBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 65 · function

```
llvm::ValueHandleBase::ValueHandleBase(HandleBaseKind Kind,Value * V)
```

AST · строки 65–69

```
66 Инициализирует — : PrevPair(nullptr, Kind), Next(nullptr), V(V)
67 Если (isValid(V))
68   Вызывает AddToUseList()
```

<a id="sym-1928495"></a>

## llvm::ValueHandleBase::ValueHandleBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 70 · function

```
llvm::ValueHandleBase::ValueHandleBase(HandleBaseKind Kind,const ValueHandleBase & RHS)
```

AST · строки 70–74

```
71 Инициализирует — : PrevPair(nullptr, Kind), Next(nullptr), V(RHS.V)
72 Если (isValid(V))
73   Вызывает AddToExistingUseList(RHS.getPrevPtr())
```

<a id="sym-1928496"></a>

## llvm::ValueHandleBase::~ValueHandleBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 75 · function

```
llvm::ValueHandleBase::~ValueHandleBase()
```

AST · строки 75–78

```
76 Если (isValid(V))
77   Вызывает RemoveFromUseList()
```

<a id="sym-1928497"></a>

## llvm::ValueHandleBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 80 · function

```
Value * llvm::ValueHandleBase::operator =(Value * RHS)
```

AST · строки 80–86

```
81 Если (V == RHS)
81   Возвращает RHS
82 Если (isValid(V))
82   Вызывает RemoveFromUseList()
83 Записывает в V значение RHS
84 Если (isValid(V))
84   Вызывает AddToUseList()
85 Возвращает RHS
```

<a id="sym-1928498"></a>

## llvm::ValueHandleBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 88 · function

```
Value * llvm::ValueHandleBase::operator =(const ValueHandleBase & RHS)
```

AST · строки 88–94

```
89 Если (V == RHS.V)
89   Возвращает RHS.V
90 Если (isValid(V))
90   Вызывает RemoveFromUseList()
91 Записывает в V значение RHS.V
92 Если (isValid(V))
92   Вызывает AddToExistingUseList(RHS.getPrevPtr())
93 Возвращает V
```

<a id="sym-1928499"></a>

## llvm::ValueHandleBase::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 96 · function

```
Value * llvm::ValueHandleBase::operator ->() const
```

AST · строки 96–96

```
96 Возвращает V
```

<a id="sym-1928500"></a>

## llvm::ValueHandleBase::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 97 · function

```
Value & llvm::ValueHandleBase::operator *() const
```

Границы Ctags · строки 97–97

```
97 Возвращает *V
```

<a id="sym-1928501"></a>

## llvm::ValueHandleBase::getValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 100 · function

```
Value * llvm::ValueHandleBase::getValPtr() const
```

AST · строки 100–100

```
100 Возвращает V
```

<a id="sym-1928502"></a>

## llvm::ValueHandleBase::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 102 · function

```
bool llvm::ValueHandleBase::isValid(Value * V)
```

AST · строки 102–106

```
103 Возвращает V && V != DenseMapInfo<Value *>::getEmptyKey() && V != DenseMapInfo<Value *>::getTombstoneKey()
```

<a id="sym-1928503"></a>

## llvm::ValueHandleBase::ValueIsDeleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 110 · prototype

```
void llvm::ValueHandleBase::ValueIsDeleted(Value * V)
```

Комментарий исходника

```
Callbacks made from Value.
```

<a id="sym-1928504"></a>

## llvm::ValueHandleBase::ValueIsRAUWd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 111 · prototype

```
void llvm::ValueHandleBase::ValueIsRAUWd(Value * Old,Value * New)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928505"></a>

## llvm::ValueHandleBase::getPrevPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 115 · function

```
ValueHandleBase ** llvm::ValueHandleBase::getPrevPtr() const
```

Возвращает результат PrevPair.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает PrevPair.getPointer()
```

<a id="sym-1928506"></a>

## llvm::ValueHandleBase::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 116 · function

```
HandleBaseKind llvm::ValueHandleBase::getKind() const
```

Возвращает результат PrevPair.getInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает PrevPair.getInt()
```

<a id="sym-1928507"></a>

## llvm::ValueHandleBase::setPrevPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 117 · function

```
void llvm::ValueHandleBase::setPrevPtr(ValueHandleBase ** Ptr)
```

Передаёт управление PrevPair.setPointer с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает PrevPair.setPointer(Ptr)
```

<a id="sym-1928508"></a>

## llvm::ValueHandleBase::AddToExistingUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 123 · prototype

```
void llvm::ValueHandleBase::AddToExistingUseList(ValueHandleBase ** List)
```

Комментарий исходника

```
\brief Add this ValueHandle to the use list for V.

List is the address of either the head of the list or a Next node within
the existing use list.
```

<a id="sym-1928509"></a>

## llvm::ValueHandleBase::AddToExistingUseListAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 126 · prototype

```
void llvm::ValueHandleBase::AddToExistingUseListAfter(ValueHandleBase * Node)
```

Комментарий исходника

```
\brief Add this ValueHandle to the use list after Node.
```

<a id="sym-1928510"></a>

## llvm::ValueHandleBase::AddToUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 129 · prototype

```
void llvm::ValueHandleBase::AddToUseList()
```

Комментарий исходника

```
\brief Add this ValueHandle to the use list for V.
```

<a id="sym-1928511"></a>

## llvm::ValueHandleBase::RemoveFromUseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 131 · prototype

```
void llvm::ValueHandleBase::RemoveFromUseList()
```

Комментарий исходника

```
\brief Remove this ValueHandle from its current use list.
```

<a id="sym-1928512"></a>

## llvm::WeakVH::WeakVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 143 · function

```
llvm::WeakVH::WeakVH()
```

AST · строки 143–143

```
143 Инициализирует — : ValueHandleBase(Weak)
143 Пустое тело функции.
```

<a id="sym-1928513"></a>

## llvm::WeakVH::WeakVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 144 · function

```
llvm::WeakVH::WeakVH(Value * P)
```

AST · строки 144–144

```
144 Инициализирует — : ValueHandleBase(Weak, P)
144 Пустое тело функции.
```

<a id="sym-1928514"></a>

## llvm::WeakVH::WeakVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 145 · function

```
llvm::WeakVH::WeakVH(const WeakVH & RHS)
```

AST · строки 145–146

```
146 Инициализирует — : ValueHandleBase(Weak, RHS)
146 Пустое тело функции.
```

<a id="sym-1928515"></a>

## llvm::WeakVH::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 148 · prototype

```
WeakVH & llvm::WeakVH::operator =(const WeakVH & RHS)
```

Явное объявление · строки 148–148

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1928516"></a>

## llvm::WeakVH::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 150 · function

```
Value * llvm::WeakVH::operator =(Value * RHS)
```

AST · строки 150–152

```
151 Возвращает ValueHandleBase::operator=(RHS)
```

<a id="sym-1928517"></a>

## llvm::WeakVH::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 153 · function

```
Value * llvm::WeakVH::operator =(const ValueHandleBase & RHS)
```

AST · строки 153–155

```
154 Возвращает ValueHandleBase::operator=(RHS)
```

<a id="sym-1928518"></a>

## llvm::WeakVH::operator Value*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 157 · function

```
llvm::WeakVH::operator Value*() const
```

Возвращает результат getValPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 157–159

```
158 Возвращает getValPtr()
```

<a id="sym-1928519"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 166 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(WeakVH & WVH)
```

AST · строки 166–166

```
166 Возвращает WVH
```

<a id="sym-1928520"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 170 · function

```
SimpleType llvm::simplify_type::getSimplifiedValue(const WeakVH & WVH)
```

AST · строки 170–170

```
170 Возвращает WVH
```

<a id="sym-1928521"></a>

## llvm::AssertingVH::getRawValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 197 · function

```
Value * llvm::AssertingVH::getRawValPtr() const
```

Возвращает результат ValueHandleBase::getValPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает ValueHandleBase::getValPtr()
```

<a id="sym-1928522"></a>

## llvm::AssertingVH::setRawValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 198 · function

```
void llvm::AssertingVH::setRawValPtr(Value * P)
```

AST · строки 198–198

```
198 Вызывает ValueHandleBase::operator=(P)
```

<a id="sym-1928523"></a>

## llvm::AssertingVH::getRawValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 201 · function

```
Value * llvm::AssertingVH::getRawValPtr() const
```

AST · строки 201–201

```
201 Возвращает ThePtr
```

<a id="sym-1928524"></a>

## llvm::AssertingVH::setRawValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 202 · function

```
void llvm::AssertingVH::setRawValPtr(Value * P)
```

Выполняет присваивание ThePtr из P. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–202

```
202 Записывает в ThePtr значение P
```

<a id="sym-1928525"></a>

## llvm::AssertingVH::GetAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 205 · function

```
Value * llvm::AssertingVH::GetAsValue(Value * V)
```

AST · строки 205–205

```
205 Возвращает V
```

<a id="sym-1928526"></a>

## llvm::AssertingVH::GetAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 206 · function

```
Value * llvm::AssertingVH::GetAsValue(const Value * V)
```

AST · строки 206–206

```
206 Возвращает const_cast<Value*>(V)
```

<a id="sym-1928527"></a>

## llvm::AssertingVH::getValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 208 · function

```
ValueTy * llvm::AssertingVH::getValPtr() const
```

AST · строки 208–208

```
208 Возвращает static_cast<ValueTy *>(getRawValPtr())
```

<a id="sym-1928528"></a>

## llvm::AssertingVH::setValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 209 · function

```
void llvm::AssertingVH::setValPtr(ValueTy * P)
```

AST · строки 209–209

```
209 Вызывает setRawValPtr(GetAsValue(P))
```

<a id="sym-1928529"></a>

## llvm::AssertingVH::AssertingVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 213 · function

```
llvm::AssertingVH::AssertingVH()
```

AST · строки 213–213

```
213 Инициализирует — : ValueHandleBase(Assert)
213 Пустое тело функции.
```

<a id="sym-1928530"></a>

## llvm::AssertingVH::AssertingVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 214 · function

```
llvm::AssertingVH::AssertingVH(ValueTy * P)
```

AST · строки 214–214

```
214 Инициализирует — : ValueHandleBase(Assert, GetAsValue(P))
214 Пустое тело функции.
```

<a id="sym-1928531"></a>

## llvm::AssertingVH::AssertingVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 215 · function

```
llvm::AssertingVH::AssertingVH(const AssertingVH & RHS)
```

AST · строки 215–215

```
215 Инициализирует — : ValueHandleBase(Assert, RHS)
215 Пустое тело функции.
```

<a id="sym-1928532"></a>

## llvm::AssertingVH::operator ValueTy*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 222 · function

```
llvm::AssertingVH::operator ValueTy*() const
```

Возвращает результат getValPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 222–224

```
223 Возвращает getValPtr()
```

<a id="sym-1928533"></a>

## llvm::AssertingVH::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 226 · function

```
ValueTy * llvm::AssertingVH::operator =(ValueTy * RHS)
```

AST · строки 226–229

```
227 Вызывает setValPtr(RHS)
228 Возвращает getValPtr()
```

<a id="sym-1928534"></a>

## llvm::AssertingVH::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 230 · function

```
ValueTy * llvm::AssertingVH::operator =(const AssertingVH<ValueTy> & RHS)
```

AST · строки 230–233

```
231 Вызывает setValPtr(RHS.getValPtr())
232 Возвращает getValPtr()
```

<a id="sym-1928535"></a>

## llvm::AssertingVH::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 235 · function

```
ValueTy * llvm::AssertingVH::operator ->() const
```

Возвращает результат getValPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает getValPtr()
```

<a id="sym-1928536"></a>

## llvm::AssertingVH::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 236 · function

```
ValueTy & llvm::AssertingVH::operator *() const
```

Границы Ctags · строки 236–236

```
236 Возвращает *getValPtr()
```

<a id="sym-1928537"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 242 · function

```
AssertingVH<T> llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 242–246

```
243 Объявляет — AssertingVH<T> Res;
244 Вызывает Res.setRawValPtr(DenseMapInfo<Value *>::getEmptyKey())
245 Возвращает Res
```

<a id="sym-1928538"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 247 · function

```
AssertingVH<T> llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 247–251

```
248 Объявляет — AssertingVH<T> Res;
249 Вызывает Res.setRawValPtr(DenseMapInfo<Value *>::getTombstoneKey())
250 Возвращает Res
```

<a id="sym-1928539"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 252 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const AssertingVH<T> & Val)
```

AST · строки 252–254

```
253 Возвращает DenseMapInfo<Value *>::getHashValue(Val.getRawValPtr())
```

<a id="sym-1928540"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 255 · function

```
bool llvm::DenseMapInfo::isEqual(const AssertingVH<T> & LHS,const AssertingVH<T> & RHS)
```

AST · строки 255–258

```
256 Возвращает DenseMapInfo<Value *>::isEqual(LHS.getRawValPtr(), RHS.getRawValPtr())
```

<a id="sym-1928541"></a>

## llvm::TrackingVH::CheckValidity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 284 · function

```
void llvm::TrackingVH::CheckValidity() const
```

AST · строки 284–301

```
285 Объявляет — Value *VP = ValueHandleBase::getValPtr();
288 Если (!VP)
288   Завершает вызов без значения
293 Вызывает assert(ValueHandleBase::isValid(VP) && "Tracked Value was deleted!")
299 Вызывает assert(isa<ValueTy>(VP) && "Tracked Value was replaced by one with an invalid type!")
```

<a id="sym-1928542"></a>

## llvm::TrackingVH::getValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 303 · function

```
ValueTy * llvm::TrackingVH::getValPtr() const
```

AST · строки 303–306

```
304 Вызывает CheckValidity()
305 Возвращает (ValueTy*)ValueHandleBase::getValPtr()
```

<a id="sym-1928543"></a>

## llvm::TrackingVH::setValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 307 · function

```
void llvm::TrackingVH::setValPtr(ValueTy * P)
```

AST · строки 307–310

```
308 Вызывает CheckValidity()
309 Вызывает ValueHandleBase::operator=(GetAsValue(P))
```

<a id="sym-1928544"></a>

## llvm::TrackingVH::GetAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 314 · function

```
Value * llvm::TrackingVH::GetAsValue(Value * V)
```

AST · строки 314–314

```
314 Возвращает V
```

<a id="sym-1928545"></a>

## llvm::TrackingVH::GetAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 315 · function

```
Value * llvm::TrackingVH::GetAsValue(const Value * V)
```

AST · строки 315–315

```
315 Возвращает const_cast<Value*>(V)
```

<a id="sym-1928546"></a>

## llvm::TrackingVH::TrackingVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 318 · function

```
llvm::TrackingVH::TrackingVH()
```

AST · строки 318–318

```
318 Инициализирует — : ValueHandleBase(Tracking)
318 Пустое тело функции.
```

<a id="sym-1928547"></a>

## llvm::TrackingVH::TrackingVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 319 · function

```
llvm::TrackingVH::TrackingVH(ValueTy * P)
```

AST · строки 319–319

```
319 Инициализирует — : ValueHandleBase(Tracking, GetAsValue(P))
319 Пустое тело функции.
```

<a id="sym-1928548"></a>

## llvm::TrackingVH::TrackingVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 320 · function

```
llvm::TrackingVH::TrackingVH(const TrackingVH & RHS)
```

AST · строки 320–320

```
320 Инициализирует — : ValueHandleBase(Tracking, RHS)
320 Пустое тело функции.
```

<a id="sym-1928549"></a>

## llvm::TrackingVH::operator ValueTy*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 322 · function

```
llvm::TrackingVH::operator ValueTy*() const
```

Возвращает результат getValPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 322–324

```
323 Возвращает getValPtr()
```

<a id="sym-1928550"></a>

## llvm::TrackingVH::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 326 · function

```
ValueTy * llvm::TrackingVH::operator =(ValueTy * RHS)
```

AST · строки 326–329

```
327 Вызывает setValPtr(RHS)
328 Возвращает getValPtr()
```

<a id="sym-1928551"></a>

## llvm::TrackingVH::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 330 · function

```
ValueTy * llvm::TrackingVH::operator =(const TrackingVH<ValueTy> & RHS)
```

AST · строки 330–333

```
331 Вызывает setValPtr(RHS.getValPtr())
332 Возвращает getValPtr()
```

<a id="sym-1928552"></a>

## llvm::TrackingVH::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 335 · function

```
ValueTy * llvm::TrackingVH::operator ->() const
```

Возвращает результат getValPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает getValPtr()
```

<a id="sym-1928553"></a>

## llvm::TrackingVH::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 336 · function

```
ValueTy & llvm::TrackingVH::operator *() const
```

Границы Ctags · строки 336–336

```
336 Возвращает *getValPtr()
```

<a id="sym-1928554"></a>

## llvm::CallbackVH::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 348 · prototype

```
void llvm::CallbackVH::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928555"></a>

## llvm::CallbackVH::CallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 350 · function

```
llvm::CallbackVH::CallbackVH(const CallbackVH & RHS)
```

AST · строки 350–351

```
351 Инициализирует — : ValueHandleBase(Callback, RHS)
351 Пустое тело функции.
```

<a id="sym-1928556"></a>

## llvm::CallbackVH::~CallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 353 · function

```
llvm::CallbackVH::~CallbackVH()
```

AST · строки 353–353

```
353 Пустое тело функции.
```

<a id="sym-1928557"></a>

## llvm::CallbackVH::setValPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 355 · function

```
void llvm::CallbackVH::setValPtr(Value * P)
```

AST · строки 355–357

```
356 Вызывает ValueHandleBase::operator=(P)
```

<a id="sym-1928558"></a>

## llvm::CallbackVH::CallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 360 · function

```
llvm::CallbackVH::CallbackVH()
```

AST · строки 360–360

```
360 Инициализирует — : ValueHandleBase(Callback)
360 Пустое тело функции.
```

<a id="sym-1928559"></a>

## llvm::CallbackVH::CallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 361 · function

```
llvm::CallbackVH::CallbackVH(Value * P)
```

AST · строки 361–361

```
361 Инициализирует — : ValueHandleBase(Callback, P)
361 Пустое тело функции.
```

<a id="sym-1928560"></a>

## llvm::CallbackVH::operator Value*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 363 · function

```
llvm::CallbackVH::operator Value*() const
```

Возвращает результат getValPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 363–365

```
364 Возвращает getValPtr()
```

<a id="sym-1928561"></a>

## llvm::CallbackVH::deleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 377 · function

```
void llvm::CallbackVH::deleted()
```

Передаёт управление setValPtr с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 377–377

```
377 Вызывает setValPtr(nullptr)
```

<a id="sym-1928562"></a>

## llvm::CallbackVH::allUsesReplacedWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueHandle.h, строка 385 · function

```
void llvm::CallbackVH::allUsesReplacedWith(Value *)
```

AST · строки 385–385

```
385 Пустое тело функции.
```

<a id="sym-1928563"></a>

## llvm::ValueMapConfig::onRAUW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 66 · function

```
void llvm::ValueMapConfig::onRAUW(const ExtraDataT &,KeyT,KeyT)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1928564"></a>

## llvm::ValueMapConfig::onDelete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 68 · function

```
void llvm::ValueMapConfig::onDelete(const ExtraDataT &,KeyT)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1928565"></a>

## llvm::ValueMapConfig::getMutex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 75 · function

```
mutex_type * llvm::ValueMapConfig::getMutex(const ExtraDataT &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 75–75

```
75 Возвращает nullptr
```

<a id="sym-1928566"></a>

## llvm::ValueMap::ValueMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 89 · prototype

```
llvm::ValueMap::ValueMap(const ValueMap &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1928567"></a>

## llvm::ValueMap::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 90 · prototype

```
ValueMap & llvm::ValueMap::operator =(const ValueMap &)
```

Явное объявление · строки 90–90

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1928568"></a>

## llvm::ValueMap::ValueMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 97 · function

```
llvm::ValueMap::ValueMap(unsigned NumInitBuckets=64)
```

AST · строки 97–98

```
98 Инициализирует — : Map(NumInitBuckets), Data()
98 Пустое тело функции.
```

<a id="sym-1928569"></a>

## llvm::ValueMap::ValueMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 99 · function

```
llvm::ValueMap::ValueMap(const ExtraData & Data,unsigned NumInitBuckets=64)
```

AST · строки 99–100

```
100 Инициализирует — : Map(NumInitBuckets), Data(Data)
100 Пустое тело функции.
```

<a id="sym-1928570"></a>

## llvm::ValueMap::hasMD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 102 · function

```
bool llvm::ValueMap::hasMD() const
```

Возвращает результат bool с аргументами MDMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает bool(MDMap)
```

<a id="sym-1928571"></a>

## llvm::ValueMap::MD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 103 · function

```
MDMapT & llvm::ValueMap::MD()
```

Границы Ctags · строки 103–107

```
104 Если (!MDMap)
105   Вызывает MDMap.reset(new MDMapT)
106 Возвращает *MDMap
```

<a id="sym-1928572"></a>

## llvm::ValueMap::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 111 · function

```
iterator llvm::ValueMap::begin()
```

AST · строки 111–111

```
111 Возвращает iterator(Map.begin())
```

<a id="sym-1928573"></a>

## llvm::ValueMap::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 112 · function

```
iterator llvm::ValueMap::end()
```

AST · строки 112–112

```
112 Возвращает iterator(Map.end())
```

<a id="sym-1928574"></a>

## llvm::ValueMap::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 113 · function

```
const_iterator llvm::ValueMap::begin() const
```

AST · строки 113–113

```
113 Возвращает const_iterator(Map.begin())
```

<a id="sym-1928575"></a>

## llvm::ValueMap::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 114 · function

```
const_iterator llvm::ValueMap::end() const
```

AST · строки 114–114

```
114 Возвращает const_iterator(Map.end())
```

<a id="sym-1928576"></a>

## llvm::ValueMap::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 116 · function

```
bool llvm::ValueMap::empty() const
```

Возвращает результат Map.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает Map.empty()
```

<a id="sym-1928577"></a>

## llvm::ValueMap::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 117 · function

```
size_type llvm::ValueMap::size() const
```

Возвращает результат Map.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает Map.size()
```

<a id="sym-1928578"></a>

## llvm::ValueMap::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 120 · function

```
void llvm::ValueMap::resize(size_t Size)
```

Передаёт управление Map.resize с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает Map.resize(Size)
```

<a id="sym-1928579"></a>

## llvm::ValueMap::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 122 · function

```
void llvm::ValueMap::clear()
```

AST · строки 122–125

```
123 Вызывает Map.clear()
124 Вызывает MDMap.reset()
```

<a id="sym-1928580"></a>

## llvm::ValueMap::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 128 · function

```
size_type llvm::ValueMap::count(const KeyT & Val) const
```

AST · строки 128–130

```
129 Возвращает Map.find_as(Val) == Map.end() ? 0 : 1
```

<a id="sym-1928581"></a>

## llvm::ValueMap::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 132 · function

```
iterator llvm::ValueMap::find(const KeyT & Val)
```

AST · строки 132–134

```
133 Возвращает iterator(Map.find_as(Val))
```

<a id="sym-1928582"></a>

## llvm::ValueMap::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 135 · function

```
const_iterator llvm::ValueMap::find(const KeyT & Val) const
```

AST · строки 135–137

```
136 Возвращает const_iterator(Map.find_as(Val))
```

<a id="sym-1928583"></a>

## llvm::ValueMap::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 141 · function

```
ValueT llvm::ValueMap::lookup(const KeyT & Val) const
```

AST · строки 141–144

```
142 Объявляет — typename MapT::const_iterator I = Map.find_as(Val);
143 Возвращает I != Map.end() ? I->second : ValueT()
```

<a id="sym-1928584"></a>

## llvm::ValueMap::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 149 · function

```
std::pair<iterator,bool> llvm::ValueMap::insert(const std::pair<KeyT,ValueT> & KV)
```

AST · строки 149–152

```
150 Объявляет — auto MapResult = Map.insert(std::make_pair(Wrap(KV.first), KV.second));
151 Возвращает std::make_pair(iterator(MapResult.first), MapResult.second)
```

<a id="sym-1928585"></a>

## llvm::ValueMap::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 154 · function

```
std::pair<iterator,bool> llvm::ValueMap::insert(std::pair<KeyT,ValueT> && KV)
```

AST · строки 154–158

```
155 Объявляет — auto MapResult = Map.insert(std::make_pair(Wrap(KV.first), std::move(KV.second)));
157 Возвращает std::make_pair(iterator(MapResult.first), MapResult.second)
```

<a id="sym-1928586"></a>

## llvm::ValueMap::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 162 · function

```
void llvm::ValueMap::insert(InputIt I,InputIt E)
```

AST · строки 162–165

```
163 Цикл — for (; I != E; ++I)
164   Вызывает insert(*I)
```

<a id="sym-1928587"></a>

## llvm::ValueMap::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 168 · function

```
bool llvm::ValueMap::erase(const KeyT & Val)
```

AST · строки 168–175

```
169 Объявляет — typename MapT::iterator I = Map.find_as(Val);
170 Если (I == Map.end())
171   Возвращает false
173 Вызывает Map.erase(I)
174 Возвращает true
```

<a id="sym-1928588"></a>

## llvm::ValueMap::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 176 · function

```
void llvm::ValueMap::erase(iterator I)
```

AST · строки 176–178

```
177 Возвращает Map.erase(I.base())
```

<a id="sym-1928589"></a>

## llvm::ValueMap::FindAndConstruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 180 · function

```
value_type & llvm::ValueMap::FindAndConstruct(const KeyT & Key)
```

Границы Ctags · строки 180–182

```
181 Возвращает Map.FindAndConstruct(Wrap(Key))
```

<a id="sym-1928590"></a>

## llvm::ValueMap::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 184 · function

```
ValueT & llvm::ValueMap::operator [](const KeyT & Key)
```

Границы Ctags · строки 184–186

```
185 Возвращает Map[Wrap(Key)]
```

<a id="sym-1928591"></a>

## llvm::ValueMap::isPointerIntoBucketsArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 191 · function

```
bool llvm::ValueMap::isPointerIntoBucketsArray(const void * Ptr) const
```

Возвращает результат Map.isPointerIntoBucketsArray с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает Map.isPointerIntoBucketsArray(Ptr)
```

<a id="sym-1928592"></a>

## llvm::ValueMap::getPointerIntoBucketsArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 198 · function

```
const void * llvm::ValueMap::getPointerIntoBucketsArray() const
```

Возвращает результат Map.getPointerIntoBucketsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–200

```
199 Возвращает Map.getPointerIntoBucketsArray()
```

<a id="sym-1928593"></a>

## llvm::ValueMap::Wrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 206 · function

```
ValueMapCVH llvm::ValueMap::Wrap(KeyT key) const
```

AST · строки 206–212

```
211 Возвращает ValueMapCVH(key, const_cast<ValueMap*>(this))
```

<a id="sym-1928594"></a>

## llvm::ValueMapCallbackVH::ValueMapCallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 226 · function

```
llvm::ValueMapCallbackVH::ValueMapCallbackVH(KeyT Key,ValueMapT * Map)
```

AST · строки 226–228

```
227 Инициализирует — : CallbackVH(const_cast<Value*>(static_cast<const Value*>(Key))), Map(Map)
228 Пустое тело функции.
```

<a id="sym-1928595"></a>

## llvm::ValueMapCallbackVH::ValueMapCallbackVH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 231 · function

```
llvm::ValueMapCallbackVH::ValueMapCallbackVH(Value * V)
```

AST · строки 231–231

```
231 Инициализирует — : CallbackVH(V), Map(nullptr)
231 Пустое тело функции.
```

<a id="sym-1928596"></a>

## llvm::ValueMapCallbackVH::Unwrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 234 · function

```
KeyT llvm::ValueMapCallbackVH::Unwrap() const
```

AST · строки 234–234

```
234 Возвращает cast_or_null<KeySansPointerT>(getValPtr())
```

<a id="sym-1928597"></a>

## llvm::ValueMapCallbackVH::deleted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 236 · function

```
void llvm::ValueMapCallbackVH::deleted()
```

AST · строки 236–245

```
238 Объявляет — ValueMapCallbackVH Copy(*this);
239 Объявляет — typename Config::mutex_type *M = Config::getMutex(Copy.Map->Data);
240 Объявляет — unique_lock<typename Config::mutex_type> Guard;
241 Если (M)
242   Записывает в Guard значение unique_lock<typename Config::mutex_type>(*M)
243 Вызывает Config::onDelete(Copy.Map->Data, Copy.Unwrap())
244 Вызывает Copy.Map->Map.erase(Copy)
```

<a id="sym-1928598"></a>

## llvm::ValueMapCallbackVH::allUsesReplacedWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 246 · function

```
void llvm::ValueMapCallbackVH::allUsesReplacedWith(Value * new_key)
```

AST · строки 246–269

```
247 Вызывает assert(isa<KeySansPointerT>(new_key) && "Invalid RAUW on key of ValueMap<>")
250 Объявляет — ValueMapCallbackVH Copy(*this);
251 Объявляет — typename Config::mutex_type *M = Config::getMutex(Copy.Map->Data);
252 Объявляет — unique_lock<typename Config::mutex_type> Guard;
253 Если (M)
254   Записывает в Guard значение unique_lock<typename Config::mutex_type>(*M)
256 Объявляет — KeyT typed_new_key = cast<KeySansPointerT>(new_key);
258 Вызывает Config::onRAUW(Copy.Map->Data, Copy.Unwrap(), typed_new_key)
259 Если (Config::FollowRAUW)
260   Объявляет — typename ValueMapT::MapT::iterator I = Copy.Map->Map.find(Copy);
263   Если (I != Copy.Map->Map.end())
264     Объявляет — ValueT Target(std::move(I->second));
265     Вызывает Copy.Map->Map.erase(I)
266     Вызывает Copy.Map->insert(std::make_pair(typed_new_key, std::move(Target)))
```

<a id="sym-1928599"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 276 · function

```
VH llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 276–278

```
277 Возвращает VH(DenseMapInfo<Value *>::getEmptyKey())
```

<a id="sym-1928600"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 279 · function

```
VH llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 279–281

```
280 Возвращает VH(DenseMapInfo<Value *>::getTombstoneKey())
```

<a id="sym-1928601"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 282 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const VH & Val)
```

AST · строки 282–284

```
283 Возвращает DenseMapInfo<KeyT>::getHashValue(Val.Unwrap())
```

<a id="sym-1928602"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 285 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const KeyT & Val)
```

AST · строки 285–287

```
286 Возвращает DenseMapInfo<KeyT>::getHashValue(Val)
```

<a id="sym-1928603"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 288 · function

```
bool llvm::DenseMapInfo::isEqual(const VH & LHS,const VH & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 288–290

```
289 Возвращает LHS == RHS
```

<a id="sym-1928604"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 291 · function

```
bool llvm::DenseMapInfo::isEqual(const KeyT & LHS,const VH & RHS)
```

AST · строки 291–293

```
292 Возвращает LHS == RHS.getValPtr()
```

<a id="sym-1928605"></a>

## llvm::ValueMapIterator::ValueMapIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 309 · function

```
llvm::ValueMapIterator::ValueMapIterator()
```

AST · строки 309–309

```
309 Инициализирует — : I()
309 Пустое тело функции.
```

<a id="sym-1928606"></a>

## llvm::ValueMapIterator::ValueMapIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 311 · function

```
llvm::ValueMapIterator::ValueMapIterator(BaseT I)
```

AST · строки 311–311

```
311 Инициализирует — : I(I)
311 Пустое тело функции.
```

<a id="sym-1928607"></a>

## llvm::ValueMapIterator::base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 313 · function

```
BaseT llvm::ValueMapIterator::base() const
```

AST · строки 313–313

```
313 Возвращает I
```

<a id="sym-1928608"></a>

## llvm::ValueMapIterator::ValueTypeProxy::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 318 · function

```
ValueTypeProxy * llvm::ValueMapIterator::ValueTypeProxy::operator ->()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 318–318

```
318 Возвращает this
```

<a id="sym-1928609"></a>

## llvm::ValueMapIterator::ValueTypeProxy::operator std::pair<KeyT,ValueT>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 319 · function

```
llvm::ValueMapIterator::ValueTypeProxy::operator std::pair<KeyT,ValueT>() const
```

Возвращает результат std::make_pair с аргументами first, second. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 319–321

```
320 Возвращает std::make_pair(first, second)
```

<a id="sym-1928610"></a>

## llvm::ValueMapIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 324 · function

```
ValueTypeProxy llvm::ValueMapIterator::operator *() const
```

AST · строки 324–327

```
325 Объявляет — ValueTypeProxy Result = {I->first.Unwrap(), I->second};
326 Возвращает Result
```

<a id="sym-1928611"></a>

## llvm::ValueMapIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 329 · function

```
ValueTypeProxy llvm::ValueMapIterator::operator ->() const
```

AST с фрагментами · строки 329–331

```
330 Возвращает operator*()
```

<a id="sym-1928612"></a>

## llvm::ValueMapIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 333 · function

```
bool llvm::ValueMapIterator::operator ==(const ValueMapIterator & RHS) const
```

Результат определяет оператор == для левого операнда I и правого операнда RHS.I.

AST · строки 333–335

```
334 Возвращает I == RHS.I
```

<a id="sym-1928613"></a>

## llvm::ValueMapIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 336 · function

```
bool llvm::ValueMapIterator::operator !=(const ValueMapIterator & RHS) const
```

Результат определяет оператор != для левого операнда I и правого операнда RHS.I.

AST · строки 336–338

```
337 Возвращает I != RHS.I
```

<a id="sym-1928614"></a>

## llvm::ValueMapIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 340 · function

```
ValueMapIterator & llvm::ValueMapIterator::operator ++()
```

Границы Ctags · строки 340–343

```
341 Операция — ++I
342 Возвращает *this
```

<a id="sym-1928615"></a>

## llvm::ValueMapIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 344 · function

```
ValueMapIterator llvm::ValueMapIterator::operator ++(int)
```

AST · строки 344–346

```
345 Объявляет — ValueMapIterator tmp = *this;
345 Операция — ++*this
345 Возвращает tmp
```

<a id="sym-1928616"></a>

## llvm::ValueMapConstIterator::ValueMapConstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 361 · function

```
llvm::ValueMapConstIterator::ValueMapConstIterator()
```

AST · строки 361–361

```
361 Инициализирует — : I()
361 Пустое тело функции.
```

<a id="sym-1928617"></a>

## llvm::ValueMapConstIterator::ValueMapConstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 362 · function

```
llvm::ValueMapConstIterator::ValueMapConstIterator(BaseT I)
```

AST · строки 362–362

```
362 Инициализирует — : I(I)
362 Пустое тело функции.
```

<a id="sym-1928618"></a>

## llvm::ValueMapConstIterator::ValueMapConstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 363 · function

```
llvm::ValueMapConstIterator::ValueMapConstIterator(ValueMapIterator<DenseMapT,KeyT> Other)
```

AST · строки 363–364

```
364 Инициализирует — : I(Other.base())
364 Пустое тело функции.
```

<a id="sym-1928619"></a>

## llvm::ValueMapConstIterator::base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 366 · function

```
BaseT llvm::ValueMapConstIterator::base() const
```

AST · строки 366–366

```
366 Возвращает I
```

<a id="sym-1928620"></a>

## llvm::ValueMapConstIterator::ValueTypeProxy::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 371 · function

```
ValueTypeProxy * llvm::ValueMapConstIterator::ValueTypeProxy::operator ->()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 371–371

```
371 Возвращает this
```

<a id="sym-1928621"></a>

## llvm::ValueMapConstIterator::ValueTypeProxy::operator std::pair<KeyT,ValueT>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 372 · function

```
llvm::ValueMapConstIterator::ValueTypeProxy::operator std::pair<KeyT,ValueT>() const
```

Возвращает результат std::make_pair с аргументами first, second. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 372–374

```
373 Возвращает std::make_pair(first, second)
```

<a id="sym-1928622"></a>

## llvm::ValueMapConstIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 377 · function

```
ValueTypeProxy llvm::ValueMapConstIterator::operator *() const
```

AST · строки 377–380

```
378 Объявляет — ValueTypeProxy Result = {I->first.Unwrap(), I->second};
379 Возвращает Result
```

<a id="sym-1928623"></a>

## llvm::ValueMapConstIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 382 · function

```
ValueTypeProxy llvm::ValueMapConstIterator::operator ->() const
```

AST с фрагментами · строки 382–384

```
383 Возвращает operator*()
```

<a id="sym-1928624"></a>

## llvm::ValueMapConstIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 386 · function

```
bool llvm::ValueMapConstIterator::operator ==(const ValueMapConstIterator & RHS) const
```

Результат определяет оператор == для левого операнда I и правого операнда RHS.I.

AST · строки 386–388

```
387 Возвращает I == RHS.I
```

<a id="sym-1928625"></a>

## llvm::ValueMapConstIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 389 · function

```
bool llvm::ValueMapConstIterator::operator !=(const ValueMapConstIterator & RHS) const
```

Результат определяет оператор != для левого операнда I и правого операнда RHS.I.

AST · строки 389–391

```
390 Возвращает I != RHS.I
```

<a id="sym-1928626"></a>

## llvm::ValueMapConstIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 393 · function

```
ValueMapConstIterator & llvm::ValueMapConstIterator::operator ++()
```

Границы Ctags · строки 393–396

```
394 Операция — ++I
395 Возвращает *this
```

<a id="sym-1928627"></a>

## llvm::ValueMapConstIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueMap.h, строка 397 · function

```
ValueMapConstIterator llvm::ValueMapConstIterator::operator ++(int)
```

AST · строки 397–399

```
398 Объявляет — ValueMapConstIterator tmp = *this;
398 Операция — ++*this
398 Возвращает tmp
```

<a id="sym-1928628"></a>

## llvm::ValueSymbolTable::ValueSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 59 · function

```
llvm::ValueSymbolTable::ValueSymbolTable()
```

AST · строки 59–59

```
59 Инициализирует — : vmap(0), LastUnique(0)
59 Пустое тело функции.
```

<a id="sym-1928629"></a>

## llvm::ValueSymbolTable::~ValueSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 60 · prototype

```
llvm::ValueSymbolTable::~ValueSymbolTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928630"></a>

## llvm::ValueSymbolTable::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 71 · function

```
Value * llvm::ValueSymbolTable::lookup(StringRef Name) const
```

Возвращает результат vmap.lookup с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает vmap.lookup(Name)
```

<a id="sym-1928631"></a>

## llvm::ValueSymbolTable::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 75 · function

```
bool llvm::ValueSymbolTable::empty() const
```

Возвращает результат vmap.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает vmap.empty()
```

<a id="sym-1928632"></a>

## llvm::ValueSymbolTable::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 78 · function

```
unsigned llvm::ValueSymbolTable::size() const
```

AST · строки 78–78

```
78 Возвращает unsigned(vmap.size())
```

<a id="sym-1928633"></a>

## llvm::ValueSymbolTable::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 83 · prototype

```
void llvm::ValueSymbolTable::dump() const
```

Комментарий исходника

```
This function can be used from the debugger to display the
content of the symbol table while debugging.
@brief Print out symbol table on stderr
```

<a id="sym-1928634"></a>

## llvm::ValueSymbolTable::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 90 · function

```
iterator llvm::ValueSymbolTable::begin()
```

Возвращает результат vmap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает vmap.begin()
```

<a id="sym-1928635"></a>

## llvm::ValueSymbolTable::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 93 · function

```
const_iterator llvm::ValueSymbolTable::begin() const
```

Возвращает результат vmap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает vmap.begin()
```

<a id="sym-1928636"></a>

## llvm::ValueSymbolTable::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 96 · function

```
iterator llvm::ValueSymbolTable::end()
```

Возвращает результат vmap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает vmap.end()
```

<a id="sym-1928637"></a>

## llvm::ValueSymbolTable::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 99 · function

```
const_iterator llvm::ValueSymbolTable::end() const
```

Возвращает результат vmap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает vmap.end()
```

<a id="sym-1928638"></a>

## llvm::ValueSymbolTable::reinsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 109 · prototype

```
void llvm::ValueSymbolTable::reinsertValue(Value * V)
```

Комментарий исходника

```
This method adds the provided value \p N to the symbol table.  The Value
must have a name which is used to place the value in the symbol table.
If the inserted name conflicts, this renames the value.
@brief Add a named value to the symbol table
```

<a id="sym-1928639"></a>

## llvm::ValueSymbolTable::createValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 114 · prototype

```
ValueName * llvm::ValueSymbolTable::createValueName(StringRef Name,Value * V)
```

Комментарий исходника

```
createValueName - This method attempts to create a value name and insert
it into the symbol table with the specified name.  If it conflicts, it
auto-renames the name and returns that instead.
```

<a id="sym-1928640"></a>

## llvm::ValueSymbolTable::removeValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/ValueSymbolTable.h, строка 119 · prototype

```
void llvm::ValueSymbolTable::removeValueName(ValueName * V)
```

Комментарий исходника

```
This method removes a value from the symbol table.  It leaves the
ValueName attached to the value, but it is no longer inserted in the
symtab.
```

<a id="sym-1928641"></a>

## llvm::verifyFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Verifier.h, строка 42 · prototype

```
bool llvm::verifyFunction(const Function & F,raw_ostream * OS=nullptr)
```

Комментарий исходника

```
\brief Check a function for errors, useful for use when debugging a
pass.

If there are no errors, the function returns false. If an error is found,
a message describing the error is written to OS (if non-null) and true is
returned.
```

<a id="sym-1928642"></a>

## llvm::verifyModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Verifier.h, строка 49 · prototype

```
bool llvm::verifyModule(const Module & M,raw_ostream * OS=nullptr)
```

Комментарий исходника

```
\brief Check a module for errors.

If there are no errors, the function returns false. If an error is found,
a message describing the error is written to OS (if non-null) and true is
returned.
```

<a id="sym-1928643"></a>

## llvm::createVerifierPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Verifier.h, строка 61 · prototype

```
FunctionPass * llvm::createVerifierPass(bool FatalErrors=true)
```

Комментарий исходника

```
\brief Create a verifier pass.

Check a module or function for validity. This is essentially a pass wrapped
around the above verifyFunction and verifyModule routines and
functionality. When the pass detects a verification error it is always
printed to stderr, and by default they are fatal. You can override that by
passing \c false to \p FatalErrors.

Note that this creates a pass suitable for the legacy pass manager. It has
nothing to do with \c VerifierPass.
```

<a id="sym-1928644"></a>

## llvm::VerifierPass::VerifierPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Verifier.h, строка 67 · function

```
llvm::VerifierPass::VerifierPass(bool FatalErrors=true)
```

AST · строки 67–67

```
67 Инициализирует — : FatalErrors(FatalErrors)
67 Пустое тело функции.
```

<a id="sym-1928645"></a>

## llvm::VerifierPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Verifier.h, строка 69 · prototype

```
PreservedAnalyses llvm::VerifierPass::run(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928646"></a>

## llvm::VerifierPass::run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Verifier.h, строка 70 · prototype

```
PreservedAnalyses llvm::VerifierPass::run(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928647"></a>

## llvm::VerifierPass::name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IR/Verifier.h, строка 72 · function

```
StringRef llvm::VerifierPass::name()
```

AST · строки 72–72

```
72 Возвращает "VerifierPass"
```

<a id="sym-1928648"></a>

## llvm::getLazyIRFileModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IRReader/IRReader.h, строка 31 · prototype

```
std::unique_ptr<Module> llvm::getLazyIRFileModule(StringRef Filename,SMDiagnostic & Err,LLVMContext & Context)
```

Комментарий исходника

```
If the given file holds a bitcode image, return a Module
for it which does lazy deserialization of function bodies.  Otherwise,
attempt to parse it as LLVM Assembly and return a fully populated
Module.
```

<a id="sym-1928649"></a>

## llvm::parseIR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IRReader/IRReader.h, строка 38 · prototype

```
std::unique_ptr<Module> llvm::parseIR(MemoryBufferRef Buffer,SMDiagnostic & Err,LLVMContext & Context)
```

Комментарий исходника

```
If the given MemoryBuffer holds a bitcode image, return a Module
for it.  Otherwise, attempt to parse it as LLVM Assembly and return
a Module for it.
```

<a id="sym-1928650"></a>

## llvm::parseIRFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/IRReader/IRReader.h, строка 44 · prototype

```
std::unique_ptr<Module> llvm::parseIRFile(StringRef Filename,SMDiagnostic & Err,LLVMContext & Context)
```

Комментарий исходника

```
If the given file holds a bitcode image, return a Module for it.
Otherwise, attempt to parse it as LLVM Assembly and return a Module
for it.
```

<a id="sym-1928651"></a>

## llvm::initializeCore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 24 · prototype

```
void llvm::initializeCore(PassRegistry &)
```

Комментарий исходника

```
initializeCore - Initialize all passes linked into the
TransformUtils library.
```

<a id="sym-1928652"></a>

## llvm::initializeTransformUtils

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 28 · prototype

```
void llvm::initializeTransformUtils(PassRegistry &)
```

Комментарий исходника

```
initializeTransformUtils - Initialize all passes linked into the
TransformUtils library.
```

<a id="sym-1928653"></a>

## llvm::initializeScalarOpts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 32 · prototype

```
void llvm::initializeScalarOpts(PassRegistry &)
```

Комментарий исходника

```
initializeScalarOpts - Initialize all passes linked into the
ScalarOpts library.
```

<a id="sym-1928654"></a>

## llvm::initializeObjCARCOpts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 36 · prototype

```
void llvm::initializeObjCARCOpts(PassRegistry &)
```

Комментарий исходника

```
initializeObjCARCOpts - Initialize all passes linked into the ObjCARCOpts
library.
```

<a id="sym-1928655"></a>

## llvm::initializeVectorization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 40 · prototype

```
void llvm::initializeVectorization(PassRegistry &)
```

Комментарий исходника

```
initializeVectorization - Initialize all passes linked into the
Vectorize library.
```

<a id="sym-1928656"></a>

## llvm::initializeInstCombine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 44 · prototype

```
void llvm::initializeInstCombine(PassRegistry &)
```

Комментарий исходника

```
initializeInstCombine - Initialize all passes linked into the
InstCombine library.
```

<a id="sym-1928657"></a>

## llvm::initializeIPO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 47 · prototype

```
void llvm::initializeIPO(PassRegistry &)
```

Комментарий исходника

```
initializeIPO - Initialize all passes linked into the IPO library.
```

<a id="sym-1928658"></a>

## llvm::initializeInstrumentation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 51 · prototype

```
void llvm::initializeInstrumentation(PassRegistry &)
```

Комментарий исходника

```
initializeInstrumentation - Initialize all passes linked into the
Instrumentation library.
```

<a id="sym-1928659"></a>

## llvm::initializeAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 54 · prototype

```
void llvm::initializeAnalysis(PassRegistry &)
```

Комментарий исходника

```
initializeAnalysis - Initialize all passes linked into the Analysis library.
```

<a id="sym-1928660"></a>

## llvm::initializeIPA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 57 · prototype

```
void llvm::initializeIPA(PassRegistry &)
```

Комментарий исходника

```
initializeIPA - Initialize all passes linked into the IPA library.
```

<a id="sym-1928661"></a>

## llvm::initializeCodeGen

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 60 · prototype

```
void llvm::initializeCodeGen(PassRegistry &)
```

Комментарий исходника

```
initializeCodeGen - Initialize all passes linked into the CodeGen library.
```

<a id="sym-1928662"></a>

## llvm::initializeTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 63 · prototype

```
void llvm::initializeTarget(PassRegistry &)
```

Комментарий исходника

```
initializeCodeGen - Initialize all passes linked into the CodeGen library.
```

<a id="sym-1928663"></a>

## llvm::initializeAAEvalPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 65 · prototype

```
void llvm::initializeAAEvalPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928664"></a>

## llvm::initializeAddDiscriminatorsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 66 · prototype

```
void llvm::initializeAddDiscriminatorsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928665"></a>

## llvm::initializeADCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 67 · prototype

```
void llvm::initializeADCEPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928666"></a>

## llvm::initializeBDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 68 · prototype

```
void llvm::initializeBDCEPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928667"></a>

## llvm::initializeAliasAnalysisAnalysisGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 69 · prototype

```
void llvm::initializeAliasAnalysisAnalysisGroup(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928668"></a>

## llvm::initializeAliasAnalysisCounterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 70 · prototype

```
void llvm::initializeAliasAnalysisCounterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928669"></a>

## llvm::initializeAliasDebuggerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 71 · prototype

```
void llvm::initializeAliasDebuggerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928670"></a>

## llvm::initializeAliasSetPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 72 · prototype

```
void llvm::initializeAliasSetPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928671"></a>

## llvm::initializeAlwaysInlinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 73 · prototype

```
void llvm::initializeAlwaysInlinerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928672"></a>

## llvm::initializeOneShotAlwaysInlinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 74 · prototype

```
void llvm::initializeOneShotAlwaysInlinerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928673"></a>

## llvm::initializeArgPromotionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 75 · prototype

```
void llvm::initializeArgPromotionPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928674"></a>

## llvm::initializeAtomicExpandPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 76 · prototype

```
void llvm::initializeAtomicExpandPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928675"></a>

## llvm::initializeSampleProfileLoaderPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 77 · prototype

```
void llvm::initializeSampleProfileLoaderPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928676"></a>

## llvm::initializeAlignmentFromAssumptionsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 78 · prototype

```
void llvm::initializeAlignmentFromAssumptionsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928677"></a>

## llvm::initializeBarrierNoopPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 79 · prototype

```
void llvm::initializeBarrierNoopPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928678"></a>

## llvm::initializeBasicAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 80 · prototype

```
void llvm::initializeBasicAliasAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928679"></a>

## llvm::initializeCallGraphWrapperPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 81 · prototype

```
void llvm::initializeCallGraphWrapperPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928680"></a>

## llvm::initializeBlockExtractorPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 82 · prototype

```
void llvm::initializeBlockExtractorPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928681"></a>

## llvm::initializeBlockFrequencyInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 83 · prototype

```
void llvm::initializeBlockFrequencyInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928682"></a>

## llvm::initializeBoundsCheckingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 84 · prototype

```
void llvm::initializeBoundsCheckingPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928683"></a>

## llvm::initializeBranchFolderPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 85 · prototype

```
void llvm::initializeBranchFolderPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928684"></a>

## llvm::initializeBranchProbabilityInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 86 · prototype

```
void llvm::initializeBranchProbabilityInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928685"></a>

## llvm::initializeBreakCriticalEdgesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 87 · prototype

```
void llvm::initializeBreakCriticalEdgesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928686"></a>

## llvm::initializeCallGraphPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 88 · prototype

```
void llvm::initializeCallGraphPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928687"></a>

## llvm::initializeCallGraphViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 89 · prototype

```
void llvm::initializeCallGraphViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928688"></a>

## llvm::initializeCFGOnlyPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 90 · prototype

```
void llvm::initializeCFGOnlyPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928689"></a>

## llvm::initializeCFGOnlyViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 91 · prototype

```
void llvm::initializeCFGOnlyViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928690"></a>

## llvm::initializeCFGPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 92 · prototype

```
void llvm::initializeCFGPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928691"></a>

## llvm::initializeCFGSimplifyPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 93 · prototype

```
void llvm::initializeCFGSimplifyPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928692"></a>

## llvm::initializeCFLAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 94 · prototype

```
void llvm::initializeCFLAliasAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928693"></a>

## llvm::initializeForwardControlFlowIntegrityPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 95 · prototype

```
void llvm::initializeForwardControlFlowIntegrityPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928694"></a>

## llvm::initializeFlattenCFGPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 96 · prototype

```
void llvm::initializeFlattenCFGPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928695"></a>

## llvm::initializeStructurizeCFGPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 97 · prototype

```
void llvm::initializeStructurizeCFGPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928696"></a>

## llvm::initializeCFGViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 98 · prototype

```
void llvm::initializeCFGViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928697"></a>

## llvm::initializeConstantHoistingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 99 · prototype

```
void llvm::initializeConstantHoistingPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928698"></a>

## llvm::initializeCodeGenPreparePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 100 · prototype

```
void llvm::initializeCodeGenPreparePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928699"></a>

## llvm::initializeConstantMergePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 101 · prototype

```
void llvm::initializeConstantMergePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928700"></a>

## llvm::initializeConstantPropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 102 · prototype

```
void llvm::initializeConstantPropagationPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928701"></a>

## llvm::initializeMachineCopyPropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 103 · prototype

```
void llvm::initializeMachineCopyPropagationPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928702"></a>

## llvm::initializeCostModelAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 104 · prototype

```
void llvm::initializeCostModelAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928703"></a>

## llvm::initializeCorrelatedValuePropagationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 105 · prototype

```
void llvm::initializeCorrelatedValuePropagationPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928704"></a>

## llvm::initializeDAEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 106 · prototype

```
void llvm::initializeDAEPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928705"></a>

## llvm::initializeDAHPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 107 · prototype

```
void llvm::initializeDAHPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928706"></a>

## llvm::initializeDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 108 · prototype

```
void llvm::initializeDCEPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928707"></a>

## llvm::initializeDSEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 109 · prototype

```
void llvm::initializeDSEPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928708"></a>

## llvm::initializeDeadInstEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 110 · prototype

```
void llvm::initializeDeadInstEliminationPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928709"></a>

## llvm::initializeDeadMachineInstructionElimPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 111 · prototype

```
void llvm::initializeDeadMachineInstructionElimPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928710"></a>

## llvm::initializeDelinearizationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 112 · prototype

```
void llvm::initializeDelinearizationPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928711"></a>

## llvm::initializeDependenceAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 113 · prototype

```
void llvm::initializeDependenceAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928712"></a>

## llvm::initializeDivergenceAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 114 · prototype

```
void llvm::initializeDivergenceAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928713"></a>

## llvm::initializeDomOnlyPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 115 · prototype

```
void llvm::initializeDomOnlyPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928714"></a>

## llvm::initializeDomOnlyViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 116 · prototype

```
void llvm::initializeDomOnlyViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928715"></a>

## llvm::initializeDomPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 117 · prototype

```
void llvm::initializeDomPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928716"></a>

## llvm::initializeDomViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 118 · prototype

```
void llvm::initializeDomViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928717"></a>

## llvm::initializeDominanceFrontierPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 119 · prototype

```
void llvm::initializeDominanceFrontierPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928718"></a>

## llvm::initializeDominatorTreeWrapperPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 120 · prototype

```
void llvm::initializeDominatorTreeWrapperPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928719"></a>

## llvm::initializeEarlyIfConverterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 121 · prototype

```
void llvm::initializeEarlyIfConverterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928720"></a>

## llvm::initializeEdgeBundlesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 122 · prototype

```
void llvm::initializeEdgeBundlesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928721"></a>

## llvm::initializeExpandPostRAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 123 · prototype

```
void llvm::initializeExpandPostRAPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928722"></a>

## llvm::initializeGCOVProfilerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 124 · prototype

```
void llvm::initializeGCOVProfilerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928723"></a>

## llvm::initializeInstrProfilingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 125 · prototype

```
void llvm::initializeInstrProfilingPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928724"></a>

## llvm::initializeAddressSanitizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 126 · prototype

```
void llvm::initializeAddressSanitizerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928725"></a>

## llvm::initializeAddressSanitizerModulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 127 · prototype

```
void llvm::initializeAddressSanitizerModulePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928726"></a>

## llvm::initializeMemorySanitizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 128 · prototype

```
void llvm::initializeMemorySanitizerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928727"></a>

## llvm::initializeThreadSanitizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 129 · prototype

```
void llvm::initializeThreadSanitizerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928728"></a>

## llvm::initializeSanitizerCoverageModulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 130 · prototype

```
void llvm::initializeSanitizerCoverageModulePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928729"></a>

## llvm::initializeDataFlowSanitizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 131 · prototype

```
void llvm::initializeDataFlowSanitizerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928730"></a>

## llvm::initializeScalarizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 132 · prototype

```
void llvm::initializeScalarizerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928731"></a>

## llvm::initializeEarlyCSELegacyPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 133 · prototype

```
void llvm::initializeEarlyCSELegacyPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928732"></a>

## llvm::initializeEliminateAvailableExternallyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 134 · prototype

```
void llvm::initializeEliminateAvailableExternallyPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928733"></a>

## llvm::initializeExpandISelPseudosPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 135 · prototype

```
void llvm::initializeExpandISelPseudosPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928734"></a>

## llvm::initializeFunctionAttrsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 136 · prototype

```
void llvm::initializeFunctionAttrsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928735"></a>

## llvm::initializeGCMachineCodeAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 137 · prototype

```
void llvm::initializeGCMachineCodeAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928736"></a>

## llvm::initializeGCModuleInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 138 · prototype

```
void llvm::initializeGCModuleInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928737"></a>

## llvm::initializeGVNPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 139 · prototype

```
void llvm::initializeGVNPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928738"></a>

## llvm::initializeGlobalDCEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 140 · prototype

```
void llvm::initializeGlobalDCEPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928739"></a>

## llvm::initializeGlobalOptPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 141 · prototype

```
void llvm::initializeGlobalOptPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928740"></a>

## llvm::initializeGlobalsModRefPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 142 · prototype

```
void llvm::initializeGlobalsModRefPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928741"></a>

## llvm::initializeIPCPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 143 · prototype

```
void llvm::initializeIPCPPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928742"></a>

## llvm::initializeIPSCCPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 144 · prototype

```
void llvm::initializeIPSCCPPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928743"></a>

## llvm::initializeIVUsersPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 145 · prototype

```
void llvm::initializeIVUsersPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928744"></a>

## llvm::initializeIfConverterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 146 · prototype

```
void llvm::initializeIfConverterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928745"></a>

## llvm::initializeInductiveRangeCheckEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 147 · prototype

```
void llvm::initializeInductiveRangeCheckEliminationPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928746"></a>

## llvm::initializeIndVarSimplifyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 148 · prototype

```
void llvm::initializeIndVarSimplifyPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928747"></a>

## llvm::initializeInlineCostAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 149 · prototype

```
void llvm::initializeInlineCostAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928748"></a>

## llvm::initializeInstructionCombiningPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 150 · prototype

```
void llvm::initializeInstructionCombiningPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928749"></a>

## llvm::initializeInstCountPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 151 · prototype

```
void llvm::initializeInstCountPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928750"></a>

## llvm::initializeInstNamerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 152 · prototype

```
void llvm::initializeInstNamerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928751"></a>

## llvm::initializeInternalizePassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 153 · prototype

```
void llvm::initializeInternalizePassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928752"></a>

## llvm::initializeIntervalPartitionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 154 · prototype

```
void llvm::initializeIntervalPartitionPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928753"></a>

## llvm::initializeJumpThreadingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 155 · prototype

```
void llvm::initializeJumpThreadingPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928754"></a>

## llvm::initializeLCSSAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 156 · prototype

```
void llvm::initializeLCSSAPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928755"></a>

## llvm::initializeLICMPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 157 · prototype

```
void llvm::initializeLICMPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928756"></a>

## llvm::initializeLazyValueInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 158 · prototype

```
void llvm::initializeLazyValueInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928757"></a>

## llvm::initializeLibCallAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 159 · prototype

```
void llvm::initializeLibCallAliasAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928758"></a>

## llvm::initializeLintPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 160 · prototype

```
void llvm::initializeLintPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928759"></a>

## llvm::initializeLiveDebugVariablesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 161 · prototype

```
void llvm::initializeLiveDebugVariablesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928760"></a>

## llvm::initializeLiveIntervalsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 162 · prototype

```
void llvm::initializeLiveIntervalsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928761"></a>

## llvm::initializeLiveRegMatrixPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 163 · prototype

```
void llvm::initializeLiveRegMatrixPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928762"></a>

## llvm::initializeLiveStacksPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 164 · prototype

```
void llvm::initializeLiveStacksPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928763"></a>

## llvm::initializeLiveVariablesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 165 · prototype

```
void llvm::initializeLiveVariablesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928764"></a>

## llvm::initializeLoaderPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 166 · prototype

```
void llvm::initializeLoaderPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928765"></a>

## llvm::initializeLocalStackSlotPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 167 · prototype

```
void llvm::initializeLocalStackSlotPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928766"></a>

## llvm::initializeLoopDeletionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 168 · prototype

```
void llvm::initializeLoopDeletionPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928767"></a>

## llvm::initializeLoopExtractorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 169 · prototype

```
void llvm::initializeLoopExtractorPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928768"></a>

## llvm::initializeLoopInfoWrapperPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 170 · prototype

```
void llvm::initializeLoopInfoWrapperPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928769"></a>

## llvm::initializeLoopInterchangePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 171 · prototype

```
void llvm::initializeLoopInterchangePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928770"></a>

## llvm::initializeLoopInstSimplifyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 172 · prototype

```
void llvm::initializeLoopInstSimplifyPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928771"></a>

## llvm::initializeLoopRotatePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 173 · prototype

```
void llvm::initializeLoopRotatePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928772"></a>

## llvm::initializeLoopSimplifyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 174 · prototype

```
void llvm::initializeLoopSimplifyPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928773"></a>

## llvm::initializeLoopStrengthReducePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 175 · prototype

```
void llvm::initializeLoopStrengthReducePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928774"></a>

## llvm::initializeGlobalMergePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 176 · prototype

```
void llvm::initializeGlobalMergePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928775"></a>

## llvm::initializeLoopRerollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 177 · prototype

```
void llvm::initializeLoopRerollPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928776"></a>

## llvm::initializeLoopUnrollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 178 · prototype

```
void llvm::initializeLoopUnrollPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928777"></a>

## llvm::initializeLoopUnswitchPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 179 · prototype

```
void llvm::initializeLoopUnswitchPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928778"></a>

## llvm::initializeLoopIdiomRecognizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 180 · prototype

```
void llvm::initializeLoopIdiomRecognizePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928779"></a>

## llvm::initializeLowerAtomicPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 181 · prototype

```
void llvm::initializeLowerAtomicPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928780"></a>

## llvm::initializeLowerBitSetsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 182 · prototype

```
void llvm::initializeLowerBitSetsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928781"></a>

## llvm::initializeLowerExpectIntrinsicPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 183 · prototype

```
void llvm::initializeLowerExpectIntrinsicPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928782"></a>

## llvm::initializeLowerIntrinsicsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 184 · prototype

```
void llvm::initializeLowerIntrinsicsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928783"></a>

## llvm::initializeLowerInvokePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 185 · prototype

```
void llvm::initializeLowerInvokePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928784"></a>

## llvm::initializeLowerSwitchPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 186 · prototype

```
void llvm::initializeLowerSwitchPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928785"></a>

## llvm::initializeMachineBlockFrequencyInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 187 · prototype

```
void llvm::initializeMachineBlockFrequencyInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928786"></a>

## llvm::initializeMachineBlockPlacementPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 188 · prototype

```
void llvm::initializeMachineBlockPlacementPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928787"></a>

## llvm::initializeMachineBlockPlacementStatsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 189 · prototype

```
void llvm::initializeMachineBlockPlacementStatsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928788"></a>

## llvm::initializeMachineBranchProbabilityInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 190 · prototype

```
void llvm::initializeMachineBranchProbabilityInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928789"></a>

## llvm::initializeMachineCSEPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 191 · prototype

```
void llvm::initializeMachineCSEPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928790"></a>

## llvm::initializeImplicitNullChecksPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 192 · prototype

```
void llvm::initializeImplicitNullChecksPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928791"></a>

## llvm::initializeMachineDominatorTreePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 193 · prototype

```
void llvm::initializeMachineDominatorTreePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928792"></a>

## llvm::initializeMachineDominanceFrontierPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 194 · prototype

```
void llvm::initializeMachineDominanceFrontierPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928793"></a>

## llvm::initializeMachinePostDominatorTreePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 195 · prototype

```
void llvm::initializeMachinePostDominatorTreePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928794"></a>

## llvm::initializeMachineLICMPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 196 · prototype

```
void llvm::initializeMachineLICMPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928795"></a>

## llvm::initializeMachineLoopInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 197 · prototype

```
void llvm::initializeMachineLoopInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928796"></a>

## llvm::initializeMachineModuleInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 198 · prototype

```
void llvm::initializeMachineModuleInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928797"></a>

## llvm::initializeMachineRegionInfoPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 199 · prototype

```
void llvm::initializeMachineRegionInfoPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928798"></a>

## llvm::initializeMachineSchedulerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 200 · prototype

```
void llvm::initializeMachineSchedulerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928799"></a>

## llvm::initializeMachineSinkingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 201 · prototype

```
void llvm::initializeMachineSinkingPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928800"></a>

## llvm::initializeMachineTraceMetricsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 202 · prototype

```
void llvm::initializeMachineTraceMetricsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928801"></a>

## llvm::initializeMachineVerifierPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 203 · prototype

```
void llvm::initializeMachineVerifierPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928802"></a>

## llvm::initializeMemCpyOptPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 204 · prototype

```
void llvm::initializeMemCpyOptPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928803"></a>

## llvm::initializeMemDepPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 205 · prototype

```
void llvm::initializeMemDepPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928804"></a>

## llvm::initializeMemDerefPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 206 · prototype

```
void llvm::initializeMemDerefPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928805"></a>

## llvm::initializeMemoryDependenceAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 207 · prototype

```
void llvm::initializeMemoryDependenceAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928806"></a>

## llvm::initializeMergedLoadStoreMotionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 208 · prototype

```
void llvm::initializeMergedLoadStoreMotionPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928807"></a>

## llvm::initializeMetaRenamerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 209 · prototype

```
void llvm::initializeMetaRenamerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928808"></a>

## llvm::initializeMergeFunctionsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 210 · prototype

```
void llvm::initializeMergeFunctionsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928809"></a>

## llvm::initializeModuleDebugInfoPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 211 · prototype

```
void llvm::initializeModuleDebugInfoPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928810"></a>

## llvm::initializeNaryReassociatePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 212 · prototype

```
void llvm::initializeNaryReassociatePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928811"></a>

## llvm::initializeNoAAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 213 · prototype

```
void llvm::initializeNoAAPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928812"></a>

## llvm::initializeObjCARCAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 214 · prototype

```
void llvm::initializeObjCARCAliasAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928813"></a>

## llvm::initializeObjCARCAPElimPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 215 · prototype

```
void llvm::initializeObjCARCAPElimPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928814"></a>

## llvm::initializeObjCARCExpandPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 216 · prototype

```
void llvm::initializeObjCARCExpandPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928815"></a>

## llvm::initializeObjCARCContractPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 217 · prototype

```
void llvm::initializeObjCARCContractPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928816"></a>

## llvm::initializeObjCARCOptPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 218 · prototype

```
void llvm::initializeObjCARCOptPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928817"></a>

## llvm::initializePAEvalPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 219 · prototype

```
void llvm::initializePAEvalPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928818"></a>

## llvm::initializeOptimizePHIsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 220 · prototype

```
void llvm::initializeOptimizePHIsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928819"></a>

## llvm::initializePartiallyInlineLibCallsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 221 · prototype

```
void llvm::initializePartiallyInlineLibCallsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928820"></a>

## llvm::initializePEIPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 222 · prototype

```
void llvm::initializePEIPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928821"></a>

## llvm::initializePHIEliminationPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 223 · prototype

```
void llvm::initializePHIEliminationPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928822"></a>

## llvm::initializePartialInlinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 224 · prototype

```
void llvm::initializePartialInlinerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928823"></a>

## llvm::initializePeepholeOptimizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 225 · prototype

```
void llvm::initializePeepholeOptimizerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928824"></a>

## llvm::initializePostDomOnlyPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 226 · prototype

```
void llvm::initializePostDomOnlyPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928825"></a>

## llvm::initializePostDomOnlyViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 227 · prototype

```
void llvm::initializePostDomOnlyViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928826"></a>

## llvm::initializePostDomPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 228 · prototype

```
void llvm::initializePostDomPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928827"></a>

## llvm::initializePostDomViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 229 · prototype

```
void llvm::initializePostDomViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928828"></a>

## llvm::initializePostDominatorTreePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 230 · prototype

```
void llvm::initializePostDominatorTreePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928829"></a>

## llvm::initializePostRASchedulerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 231 · prototype

```
void llvm::initializePostRASchedulerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928830"></a>

## llvm::initializePostMachineSchedulerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 232 · prototype

```
void llvm::initializePostMachineSchedulerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928831"></a>

## llvm::initializePrintFunctionPassWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 233 · prototype

```
void llvm::initializePrintFunctionPassWrapperPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928832"></a>

## llvm::initializePrintModulePassWrapperPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 234 · prototype

```
void llvm::initializePrintModulePassWrapperPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928833"></a>

## llvm::initializePrintBasicBlockPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 235 · prototype

```
void llvm::initializePrintBasicBlockPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928834"></a>

## llvm::initializeProcessImplicitDefsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 236 · prototype

```
void llvm::initializeProcessImplicitDefsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928835"></a>

## llvm::initializePromotePassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 237 · prototype

```
void llvm::initializePromotePassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928836"></a>

## llvm::initializePruneEHPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 238 · prototype

```
void llvm::initializePruneEHPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928837"></a>

## llvm::initializeReassociatePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 239 · prototype

```
void llvm::initializeReassociatePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928838"></a>

## llvm::initializeRegToMemPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 240 · prototype

```
void llvm::initializeRegToMemPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928839"></a>

## llvm::initializeRegToMemHlslPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 241 · prototype

```
void llvm::initializeRegToMemHlslPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928840"></a>

## llvm::initializeRegionInfoPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 242 · prototype

```
void llvm::initializeRegionInfoPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928841"></a>

## llvm::initializeRegionOnlyPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 243 · prototype

```
void llvm::initializeRegionOnlyPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928842"></a>

## llvm::initializeRegionOnlyViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 244 · prototype

```
void llvm::initializeRegionOnlyViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928843"></a>

## llvm::initializeRegionPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 245 · prototype

```
void llvm::initializeRegionPrinterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928844"></a>

## llvm::initializeRegionViewerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 246 · prototype

```
void llvm::initializeRegionViewerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928845"></a>

## llvm::initializeRewriteStatepointsForGCPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 247 · prototype

```
void llvm::initializeRewriteStatepointsForGCPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928846"></a>

## llvm::initializeSafeStackPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 248 · prototype

```
void llvm::initializeSafeStackPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928847"></a>

## llvm::initializeSCCPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 249 · prototype

```
void llvm::initializeSCCPPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928848"></a>

## llvm::initializeSROAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 250 · prototype

```
void llvm::initializeSROAPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928849"></a>

## llvm::initializeSROA_DTPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 251 · prototype

```
void llvm::initializeSROA_DTPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928850"></a>

## llvm::initializeSROA_SSAUpPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 252 · prototype

```
void llvm::initializeSROA_SSAUpPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928851"></a>

## llvm::initializeHLExpandStoreIntrinsicsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 254 · prototype

```
void llvm::initializeHLExpandStoreIntrinsicsPass(PassRegistry &)
```

Комментарий исходника

```
HLSL Change Begins
```

<a id="sym-1928852"></a>

## llvm::initializeSROA_HLSLPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 255 · prototype

```
void llvm::initializeSROA_HLSLPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928853"></a>

## llvm::initializeSROA_DT_HLSLPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 256 · prototype

```
void llvm::initializeSROA_DT_HLSLPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928854"></a>

## llvm::initializeSROA_Parameter_HLSLPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 257 · prototype

```
void llvm::initializeSROA_Parameter_HLSLPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928855"></a>

## llvm::initializeLowerStaticGlobalIntoAllocaPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 258 · prototype

```
void llvm::initializeLowerStaticGlobalIntoAllocaPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928856"></a>

## llvm::initializeDynamicIndexingVectorToArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 259 · prototype

```
void llvm::initializeDynamicIndexingVectorToArrayPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928857"></a>

## llvm::initializeMultiDimArrayToOneDimArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 260 · prototype

```
void llvm::initializeMultiDimArrayToOneDimArrayPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928858"></a>

## llvm::initializeResourceToHandlePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 261 · prototype

```
void llvm::initializeResourceToHandlePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928859"></a>

## llvm::initializeLowerWaveMatTypePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 262 · prototype

```
void llvm::initializeLowerWaveMatTypePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928860"></a>

## llvm::initializeSROA_SSAUp_HLSLPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 263 · prototype

```
void llvm::initializeSROA_SSAUp_HLSLPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928861"></a>

## llvm::initializeHoistConstantArrayPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 264 · prototype

```
void llvm::initializeHoistConstantArrayPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928862"></a>

## llvm::initializeDxilLoopUnrollPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 265 · prototype

```
void llvm::initializeDxilLoopUnrollPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928863"></a>

## llvm::initializeDxilInsertNoopsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 266 · prototype

```
void llvm::initializeDxilInsertNoopsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928864"></a>

## llvm::initializeDxilFinalizeNoopsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 267 · prototype

```
void llvm::initializeDxilFinalizeNoopsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928865"></a>

## llvm::initializeDxilEliminateVectorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 268 · prototype

```
void llvm::initializeDxilEliminateVectorPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928866"></a>

## llvm::initializeDxilConditionalMem2RegPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 269 · prototype

```
void llvm::initializeDxilConditionalMem2RegPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928867"></a>

## llvm::initializeDxilFixConstArrayInitializerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 270 · prototype

```
void llvm::initializeDxilFixConstArrayInitializerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928868"></a>

## llvm::initializeDxilInsertPreservesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 271 · prototype

```
void llvm::initializeDxilInsertPreservesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928869"></a>

## llvm::initializeDxilReinsertNopsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 272 · prototype

```
void llvm::initializeDxilReinsertNopsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928870"></a>

## llvm::initializeDxilFinalizePreservesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 273 · prototype

```
void llvm::initializeDxilFinalizePreservesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928871"></a>

## llvm::initializeDxilPreserveToSelectPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 274 · prototype

```
void llvm::initializeDxilPreserveToSelectPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928872"></a>

## llvm::initializeDxilRemoveDeadBlocksPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 275 · prototype

```
void llvm::initializeDxilRemoveDeadBlocksPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928873"></a>

## llvm::initializeDxilRewriteOutputArgDebugInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 276 · prototype

```
void llvm::initializeDxilRewriteOutputArgDebugInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928874"></a>

## llvm::initializeScalarEvolutionAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 278 · prototype

```
void llvm::initializeScalarEvolutionAliasAnalysisPass(PassRegistry &)
```

Комментарий исходника

```
HLSL Change Ends
```

<a id="sym-1928875"></a>

## llvm::initializeScalarEvolutionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 279 · prototype

```
void llvm::initializeScalarEvolutionPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928876"></a>

## llvm::initializeShrinkWrapPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 280 · prototype

```
void llvm::initializeShrinkWrapPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928877"></a>

## llvm::initializeSimpleInlinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 281 · prototype

```
void llvm::initializeSimpleInlinerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928878"></a>

## llvm::initializeShadowStackGCLoweringPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 282 · prototype

```
void llvm::initializeShadowStackGCLoweringPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928879"></a>

## llvm::initializeRegisterCoalescerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 283 · prototype

```
void llvm::initializeRegisterCoalescerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928880"></a>

## llvm::initializeSingleLoopExtractorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 284 · prototype

```
void llvm::initializeSingleLoopExtractorPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928881"></a>

## llvm::initializeSinkingPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 285 · prototype

```
void llvm::initializeSinkingPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928882"></a>

## llvm::initializeSeparateConstOffsetFromGEPPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 286 · prototype

```
void llvm::initializeSeparateConstOffsetFromGEPPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928883"></a>

## llvm::initializeSlotIndexesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 287 · prototype

```
void llvm::initializeSlotIndexesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928884"></a>

## llvm::initializeSpillPlacementPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 288 · prototype

```
void llvm::initializeSpillPlacementPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928885"></a>

## llvm::initializeSpeculativeExecutionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 289 · prototype

```
void llvm::initializeSpeculativeExecutionPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928886"></a>

## llvm::initializeStackProtectorPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 290 · prototype

```
void llvm::initializeStackProtectorPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928887"></a>

## llvm::initializeStackColoringPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 291 · prototype

```
void llvm::initializeStackColoringPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928888"></a>

## llvm::initializeStackSlotColoringPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 292 · prototype

```
void llvm::initializeStackSlotColoringPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928889"></a>

## llvm::initializeStraightLineStrengthReducePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 293 · prototype

```
void llvm::initializeStraightLineStrengthReducePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928890"></a>

## llvm::initializeStripDeadDebugInfoPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 294 · prototype

```
void llvm::initializeStripDeadDebugInfoPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928891"></a>

## llvm::initializeStripDeadPrototypesPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 295 · prototype

```
void llvm::initializeStripDeadPrototypesPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928892"></a>

## llvm::initializeStripDebugDeclarePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 296 · prototype

```
void llvm::initializeStripDebugDeclarePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928893"></a>

## llvm::initializeStripNonDebugSymbolsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 297 · prototype

```
void llvm::initializeStripNonDebugSymbolsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928894"></a>

## llvm::initializeStripSymbolsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 298 · prototype

```
void llvm::initializeStripSymbolsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928895"></a>

## llvm::initializeTailCallElimPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 299 · prototype

```
void llvm::initializeTailCallElimPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928896"></a>

## llvm::initializeTailDuplicatePassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 300 · prototype

```
void llvm::initializeTailDuplicatePassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928897"></a>

## llvm::initializeTargetPassConfigPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 301 · prototype

```
void llvm::initializeTargetPassConfigPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928898"></a>

## llvm::initializeTargetTransformInfoWrapperPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 302 · prototype

```
void llvm::initializeTargetTransformInfoWrapperPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928899"></a>

## llvm::initializeTargetLibraryInfoWrapperPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 303 · prototype

```
void llvm::initializeTargetLibraryInfoWrapperPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928900"></a>

## llvm::initializeAssumptionCacheTrackerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 304 · prototype

```
void llvm::initializeAssumptionCacheTrackerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928901"></a>

## llvm::initializeTwoAddressInstructionPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 305 · prototype

```
void llvm::initializeTwoAddressInstructionPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928902"></a>

## llvm::initializeTypeBasedAliasAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 306 · prototype

```
void llvm::initializeTypeBasedAliasAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928903"></a>

## llvm::initializeScopedNoAliasAAPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 307 · prototype

```
void llvm::initializeScopedNoAliasAAPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928904"></a>

## llvm::initializeUnifyFunctionExitNodesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 308 · prototype

```
void llvm::initializeUnifyFunctionExitNodesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928905"></a>

## llvm::initializeUnreachableBlockElimPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 309 · prototype

```
void llvm::initializeUnreachableBlockElimPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928906"></a>

## llvm::initializeUnreachableMachineBlockElimPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 310 · prototype

```
void llvm::initializeUnreachableMachineBlockElimPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928907"></a>

## llvm::initializeVerifierLegacyPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 311 · prototype

```
void llvm::initializeVerifierLegacyPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928908"></a>

## llvm::initializeVirtRegMapPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 312 · prototype

```
void llvm::initializeVirtRegMapPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928909"></a>

## llvm::initializeVirtRegRewriterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 313 · prototype

```
void llvm::initializeVirtRegRewriterPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928910"></a>

## llvm::initializeInstSimplifierPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 314 · prototype

```
void llvm::initializeInstSimplifierPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928911"></a>

## llvm::initializeUnpackMachineBundlesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 315 · prototype

```
void llvm::initializeUnpackMachineBundlesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928912"></a>

## llvm::initializeFinalizeMachineBundlesPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 316 · prototype

```
void llvm::initializeFinalizeMachineBundlesPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928913"></a>

## llvm::initializeLoopAccessAnalysisPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 317 · prototype

```
void llvm::initializeLoopAccessAnalysisPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928914"></a>

## llvm::initializeLoopVectorizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 318 · prototype

```
void llvm::initializeLoopVectorizePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928915"></a>

## llvm::initializeSLPVectorizerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 319 · prototype

```
void llvm::initializeSLPVectorizerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928916"></a>

## llvm::initializeBBVectorizePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 320 · prototype

```
void llvm::initializeBBVectorizePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928917"></a>

## llvm::initializeMachineFunctionPrinterPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 321 · prototype

```
void llvm::initializeMachineFunctionPrinterPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928918"></a>

## llvm::initializeMIRPrintingPassPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 322 · prototype

```
void llvm::initializeMIRPrintingPassPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928919"></a>

## llvm::initializeStackMapLivenessPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 323 · prototype

```
void llvm::initializeStackMapLivenessPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928920"></a>

## llvm::initializeMachineCombinerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 324 · prototype

```
void llvm::initializeMachineCombinerPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928921"></a>

## llvm::initializeLoadCombinePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 325 · prototype

```
void llvm::initializeLoadCombinePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928922"></a>

## llvm::initializeRewriteSymbolsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 326 · prototype

```
void llvm::initializeRewriteSymbolsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928923"></a>

## llvm::initializeWinEHPreparePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 327 · prototype

```
void llvm::initializeWinEHPreparePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928924"></a>

## llvm::initializePlaceBackedgeSafepointsImplPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 328 · prototype

```
void llvm::initializePlaceBackedgeSafepointsImplPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928925"></a>

## llvm::initializePlaceSafepointsPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 329 · prototype

```
void llvm::initializePlaceSafepointsPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928926"></a>

## llvm::initializeDwarfEHPreparePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 330 · prototype

```
void llvm::initializeDwarfEHPreparePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928927"></a>

## llvm::initializeFloat2IntPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 331 · prototype

```
void llvm::initializeFloat2IntPass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928928"></a>

## llvm::initializeLoopDistributePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 332 · prototype

```
void llvm::initializeLoopDistributePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928929"></a>

## llvm::initializeSjLjEHPreparePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/InitializePasses.h, строка 333 · prototype

```
void llvm::initializeSjLjEHPreparePass(PassRegistry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928930"></a>

## llvm::LTOCodeGenerator::getVersionString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 62 · prototype

```
const char * llvm::LTOCodeGenerator::getVersionString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928931"></a>

## llvm::LTOCodeGenerator::LTOCodeGenerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 64 · prototype

```
llvm::LTOCodeGenerator::LTOCodeGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928932"></a>

## llvm::LTOCodeGenerator::LTOCodeGenerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 65 · prototype

```
llvm::LTOCodeGenerator::LTOCodeGenerator(std::unique_ptr<LLVMContext> Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928933"></a>

## llvm::LTOCodeGenerator::~LTOCodeGenerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 66 · prototype

```
llvm::LTOCodeGenerator::~LTOCodeGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928934"></a>

## llvm::LTOCodeGenerator::addModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 69 · prototype

```
bool llvm::LTOCodeGenerator::addModule(struct LTOModule *)
```

Комментарий исходника

```
Merge given module, return true on success.
```

<a id="sym-1928935"></a>

## llvm::LTOCodeGenerator::setModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 72 · prototype

```
void llvm::LTOCodeGenerator::setModule(struct LTOModule *)
```

Комментарий исходника

```
Set the destination module.
```

<a id="sym-1928936"></a>

## llvm::LTOCodeGenerator::setTargetOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 74 · prototype

```
void llvm::LTOCodeGenerator::setTargetOptions(TargetOptions options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928937"></a>

## llvm::LTOCodeGenerator::setDebugInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 75 · prototype

```
void llvm::LTOCodeGenerator::setDebugInfo(lto_debug_model)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928938"></a>

## llvm::LTOCodeGenerator::setCodePICModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 76 · prototype

```
void llvm::LTOCodeGenerator::setCodePICModel(lto_codegen_model)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928939"></a>

## llvm::LTOCodeGenerator::setCpu

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 78 · function

```
void llvm::LTOCodeGenerator::setCpu(const char * mCpu)
```

Выполняет присваивание MCpu из mCpu. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в MCpu значение mCpu
```

<a id="sym-1928940"></a>

## llvm::LTOCodeGenerator::setAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 79 · function

```
void llvm::LTOCodeGenerator::setAttr(const char * mAttr)
```

Выполняет присваивание MAttr из mAttr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в MAttr значение mAttr
```

<a id="sym-1928941"></a>

## llvm::LTOCodeGenerator::setOptLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 80 · function

```
void llvm::LTOCodeGenerator::setOptLevel(unsigned optLevel)
```

Выполняет присваивание OptLevel из optLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в OptLevel значение optLevel
```

<a id="sym-1928942"></a>

## llvm::LTOCodeGenerator::setShouldInternalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 82 · function

```
void llvm::LTOCodeGenerator::setShouldInternalize(bool Value)
```

Выполняет присваивание ShouldInternalize из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в ShouldInternalize значение Value
```

<a id="sym-1928943"></a>

## llvm::LTOCodeGenerator::setShouldEmbedUselists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 83 · function

```
void llvm::LTOCodeGenerator::setShouldEmbedUselists(bool Value)
```

Выполняет присваивание ShouldEmbedUselists из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в ShouldEmbedUselists значение Value
```

<a id="sym-1928944"></a>

## llvm::LTOCodeGenerator::addMustPreserveSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 85 · function

```
void llvm::LTOCodeGenerator::addMustPreserveSymbol(StringRef sym)
```

AST · строки 85–85

```
85 Записывает в MustPreserveSymbols[sym] значение 1
```

<a id="sym-1928945"></a>

## llvm::LTOCodeGenerator::setCodeGenDebugOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 91 · prototype

```
void llvm::LTOCodeGenerator::setCodeGenDebugOptions(const char * opts)
```

Комментарий исходника

```
To pass options to the driver and optimization passes. These options are
not necessarily for debugging purpose (The function name is misleading).
This function should be called before LTOCodeGenerator::compilexxx(),
and LTOCodeGenerator::writeMergedModules().
```

<a id="sym-1928946"></a>

## llvm::LTOCodeGenerator::parseCodeGenDebugOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 96 · prototype

```
void llvm::LTOCodeGenerator::parseCodeGenDebugOptions()
```

Комментарий исходника

```
Parse the options set in setCodeGenDebugOptions. Like
setCodeGenDebugOptions, this must be called before
LTOCodeGenerator::compilexxx() and LTOCodeGenerator::writeMergedModules()
```

<a id="sym-1928947"></a>

## llvm::LTOCodeGenerator::writeMergedModules

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 100 · prototype

```
bool llvm::LTOCodeGenerator::writeMergedModules(const char * path,std::string & errMsg)
```

Комментарий исходника

```
Write the merged module to the file specified by the given path.
Return true on success.
```

<a id="sym-1928948"></a>

## llvm::LTOCodeGenerator::compile_to_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 109 · prototype

```
bool llvm::LTOCodeGenerator::compile_to_file(const char ** name,bool disableInline,bool disableGVNLoadPRE,bool disableVectorization,std::string & errMsg)
```

Комментарий исходника

```
Compile the merged module into a *single* object file; the path to object
file is returned to the caller via argument "name". Return true on
success.

NOTE that it is up to the linker to remove the intermediate object file.
Do not try to remove the object file in LTOCodeGenerator's destructor
as we don't who (LTOCodeGenerator or the obj file) will last longer.
```

<a id="sym-1928949"></a>

## llvm::LTOCodeGenerator::compile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 120 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::LTOCodeGenerator::compile(bool disableInline,bool disableGVNLoadPRE,bool disableVectorization,std::string & errMsg)
```

Комментарий исходника

```
As with compile_to_file(), this function compiles the merged module into
single object file. Instead of returning the object-file-path to the caller
(linker), it brings the object to a buffer, and return the buffer to the
caller. This function should delete intermediate object file once its content
is brought to memory. Return NULL if the compilation was not successful.
```

<a id="sym-1928950"></a>

## llvm::LTOCodeGenerator::optimize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 126 · prototype

```
bool llvm::LTOCodeGenerator::optimize(bool disableInline,bool disableGVNLoadPRE,bool disableVectorization,std::string & errMsg)
```

Комментарий исходника

```
Optimizes the merged module. Returns true on success.
```

<a id="sym-1928951"></a>

## llvm::LTOCodeGenerator::compileOptimized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 134 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::LTOCodeGenerator::compileOptimized(std::string & errMsg)
```

Комментарий исходника

```
Compiles the merged optimized module into a single object file. It brings
the object to a buffer, and returns the buffer to the caller. Return NULL
if the compilation was not successful.
```

<a id="sym-1928952"></a>

## llvm::LTOCodeGenerator::setDiagnosticHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 136 · prototype

```
void llvm::LTOCodeGenerator::setDiagnosticHandler(lto_diagnostic_handler_t,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928953"></a>

## llvm::LTOCodeGenerator::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 138 · function

```
LLVMContext & llvm::LTOCodeGenerator::getContext()
```

Границы Ctags · строки 138–138

```
138 Возвращает Context
```

<a id="sym-1928954"></a>

## llvm::LTOCodeGenerator::initializeLTOPasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 141 · prototype

```
void llvm::LTOCodeGenerator::initializeLTOPasses()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928955"></a>

## llvm::LTOCodeGenerator::compileOptimized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 143 · prototype

```
bool llvm::LTOCodeGenerator::compileOptimized(raw_pwrite_stream & out,std::string & errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928956"></a>

## llvm::LTOCodeGenerator::compileOptimizedToFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 144 · prototype

```
bool llvm::LTOCodeGenerator::compileOptimizedToFile(const char ** name,std::string & errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928957"></a>

## llvm::LTOCodeGenerator::applyScopeRestrictions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 145 · prototype

```
void llvm::LTOCodeGenerator::applyScopeRestrictions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928958"></a>

## llvm::LTOCodeGenerator::applyRestriction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 146 · prototype

```
void llvm::LTOCodeGenerator::applyRestriction(GlobalValue & GV,ArrayRef<StringRef> Libcalls,std::vector<const char * > & MustPreserveList,SmallPtrSetImpl<GlobalValue * > & AsmUsed,Mangler & Mangler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928959"></a>

## llvm::LTOCodeGenerator::determineTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 150 · prototype

```
bool llvm::LTOCodeGenerator::determineTarget(std::string & errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928960"></a>

## llvm::LTOCodeGenerator::DiagnosticHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 152 · prototype

```
void llvm::LTOCodeGenerator::DiagnosticHandler(const DiagnosticInfo & DI,void * Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928961"></a>

## llvm::LTOCodeGenerator::DiagnosticHandler2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 154 · prototype

```
void llvm::LTOCodeGenerator::DiagnosticHandler2(const DiagnosticInfo & DI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928962"></a>

## llvm::LTOCodeGenerator::destroyMergedModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOCodeGenerator.h, строка 158 · prototype

```
void llvm::LTOCodeGenerator::destroyMergedModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928963"></a>

## llvm::LTOModule::LTOModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 61 · prototype

```
llvm::LTOModule::LTOModule(std::unique_ptr<object::IRObjectFile> Obj,TargetMachine * TM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928964"></a>

## llvm::LTOModule::LTOModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 62 · prototype

```
llvm::LTOModule::LTOModule(std::unique_ptr<object::IRObjectFile> Obj,TargetMachine * TM,std::unique_ptr<LLVMContext> Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928965"></a>

## llvm::LTOModule::~LTOModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 66 · prototype

```
llvm::LTOModule::~LTOModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1928966"></a>

## llvm::LTOModule::isBitcodeFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 69 · prototype

```
bool llvm::LTOModule::isBitcodeFile(const void * mem,size_t length)
```

Комментарий исходника

```
Returns 'true' if the file or memory contents is LLVM bitcode.
```

<a id="sym-1928967"></a>

## llvm::LTOModule::isBitcodeFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 70 · prototype

```
bool llvm::LTOModule::isBitcodeFile(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928968"></a>

## llvm::LTOModule::isBitcodeForTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 74 · prototype

```
bool llvm::LTOModule::isBitcodeForTarget(MemoryBuffer * memBuffer,StringRef triplePrefix)
```

Комментарий исходника

```
Returns 'true' if the memory buffer is LLVM bitcode for the specified
triple.
```

<a id="sym-1928969"></a>

## llvm::LTOModule::makeBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 79 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::LTOModule::makeBuffer(const void * mem,size_t length,StringRef name="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1928970"></a>

## llvm::LTOModule::createFromFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 89 · prototype

```
LTOModule * llvm::LTOModule::createFromFile(const char * path,TargetOptions options,std::string & errMsg)
```

Комментарий исходника

```
Create an LTOModule. N.B. These methods take ownership of the buffer. The
caller must have initialized the Targets, the TargetMCs, the AsmPrinters,
and the AsmParsers by calling:

InitializeAllTargets();
InitializeAllTargetMCs();
InitializeAllAsmPrinters();
InitializeAllAsmParsers();
```

<a id="sym-1928971"></a>

## llvm::LTOModule::createFromOpenFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 91 · prototype

```
LTOModule * llvm::LTOModule::createFromOpenFile(int fd,const char * path,size_t size,TargetOptions options,std::string & errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928972"></a>

## llvm::LTOModule::createFromOpenFileSlice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 94 · prototype

```
LTOModule * llvm::LTOModule::createFromOpenFileSlice(int fd,const char * path,size_t map_size,off_t offset,TargetOptions options,std::string & errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928973"></a>

## llvm::LTOModule::createFromBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 98 · prototype

```
LTOModule * llvm::LTOModule::createFromBuffer(const void * mem,size_t length,TargetOptions options,std::string & errMsg,StringRef path="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1928974"></a>

## llvm::LTOModule::createInLocalContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 102 · prototype

```
LTOModule * llvm::LTOModule::createInLocalContext(const void * mem,size_t length,TargetOptions options,std::string & errMsg,StringRef path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928975"></a>

## llvm::LTOModule::createInContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 105 · prototype

```
LTOModule * llvm::LTOModule::createInContext(const void * mem,size_t length,TargetOptions options,std::string & errMsg,StringRef path,LLVMContext * Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928976"></a>

## llvm::LTOModule::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 109 · function

```
const Module & llvm::LTOModule::getModule() const
```

Границы Ctags · строки 109–111

```
110 Возвращает const_cast<LTOModule*>(this)->getModule()
```

<a id="sym-1928977"></a>

## llvm::LTOModule::getModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 112 · function

```
Module & llvm::LTOModule::getModule()
```

Возвращает результат IRFile->getModule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–114

```
113 Возвращает IRFile->getModule()
```

<a id="sym-1928978"></a>

## llvm::LTOModule::getTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 117 · function

```
const std::string & llvm::LTOModule::getTargetTriple()
```

Границы Ctags · строки 117–119

```
118 Возвращает getModule().getTargetTriple()
```

<a id="sym-1928979"></a>

## llvm::LTOModule::setTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 122 · function

```
void llvm::LTOModule::setTargetTriple(StringRef Triple)
```

AST · строки 122–124

```
123 Вызывает getModule().setTargetTriple(Triple)
```

<a id="sym-1928980"></a>

## llvm::LTOModule::getSymbolCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 127 · function

```
uint32_t llvm::LTOModule::getSymbolCount()
```

Возвращает результат _symbols.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–129

```
128 Возвращает _symbols.size()
```

<a id="sym-1928981"></a>

## llvm::LTOModule::getSymbolAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 132 · function

```
lto_symbol_attributes llvm::LTOModule::getSymbolAttributes(uint32_t index)
```

AST · строки 132–136

```
133 Если (index < _symbols.size())
134   Возвращает lto_symbol_attributes(_symbols[index].attributes)
135 Возвращает lto_symbol_attributes(0)
```

<a id="sym-1928982"></a>

## llvm::LTOModule::getSymbolName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 139 · function

```
const char * llvm::LTOModule::getSymbolName(uint32_t index)
```

AST · строки 139–143

```
140 Если (index < _symbols.size())
141   Возвращает _symbols[index].name
142 Возвращает nullptr
```

<a id="sym-1928983"></a>

## llvm::LTOModule::getSymbolGV

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 145 · function

```
const GlobalValue * llvm::LTOModule::getSymbolGV(uint32_t index)
```

AST · строки 145–149

```
146 Если (index < _symbols.size())
147   Возвращает _symbols[index].symbol
148 Возвращает nullptr
```

<a id="sym-1928984"></a>

## llvm::LTOModule::getLinkerOpts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 151 · function

```
const char * llvm::LTOModule::getLinkerOpts()
```

Возвращает результат LinkerOpts.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–153

```
152 Возвращает LinkerOpts.c_str()
```

<a id="sym-1928985"></a>

## llvm::LTOModule::getAsmUndefinedRefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 155 · function

```
const std::vector<const char * > & llvm::LTOModule::getAsmUndefinedRefs()
```

Границы Ctags · строки 155–157

```
156 Возвращает _asm_undefines
```

<a id="sym-1928986"></a>

## llvm::LTOModule::parseMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 162 · prototype

```
void llvm::LTOModule::parseMetadata()
```

Комментарий исходника

```
Parse metadata from the module
FIXME: it only parses "Linker Options" metadata at the moment
```

<a id="sym-1928987"></a>

## llvm::LTOModule::parseSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 166 · prototype

```
bool llvm::LTOModule::parseSymbols(std::string & errMsg)
```

Комментарий исходника

```
Parse the symbols from the module and model-level ASM and add them to
either the defined or undefined lists.
```

<a id="sym-1928988"></a>

## llvm::LTOModule::addPotentialUndefinedSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 169 · prototype

```
void llvm::LTOModule::addPotentialUndefinedSymbol(const object::BasicSymbolRef & Sym,bool isFunc)
```

Комментарий исходника

```
Add a symbol which isn't defined just yet to a list to be resolved later.
```

<a id="sym-1928989"></a>

## llvm::LTOModule::addDefinedSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 173 · prototype

```
void llvm::LTOModule::addDefinedSymbol(const char * Name,const GlobalValue * def,bool isFunction)
```

Комментарий исходника

```
Add a defined symbol to the list.
```

<a id="sym-1928990"></a>

## llvm::LTOModule::addDefinedDataSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 177 · prototype

```
void llvm::LTOModule::addDefinedDataSymbol(const object::BasicSymbolRef & Sym)
```

Комментарий исходника

```
Add a data symbol as defined to the list.
```

<a id="sym-1928991"></a>

## llvm::LTOModule::addDefinedDataSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 178 · prototype

```
void llvm::LTOModule::addDefinedDataSymbol(const char * Name,const GlobalValue * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928992"></a>

## llvm::LTOModule::addDefinedFunctionSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 181 · prototype

```
void llvm::LTOModule::addDefinedFunctionSymbol(const object::BasicSymbolRef & Sym)
```

Комментарий исходника

```
Add a function symbol as defined to the list.
```

<a id="sym-1928993"></a>

## llvm::LTOModule::addDefinedFunctionSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 182 · prototype

```
void llvm::LTOModule::addDefinedFunctionSymbol(const char * Name,const Function * F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1928994"></a>

## llvm::LTOModule::addAsmGlobalSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 185 · prototype

```
void llvm::LTOModule::addAsmGlobalSymbol(const char *,lto_symbol_attributes scope)
```

Комментарий исходника

```
Add a global symbol from module-level ASM to the defined list.
```

<a id="sym-1928995"></a>

## llvm::LTOModule::addAsmGlobalSymbolUndef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 188 · prototype

```
void llvm::LTOModule::addAsmGlobalSymbolUndef(const char *)
```

Комментарий исходника

```
Add a global symbol from module-level ASM to the undefined list.
```

<a id="sym-1928996"></a>

## llvm::LTOModule::addObjCClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 191 · prototype

```
void llvm::LTOModule::addObjCClass(const GlobalVariable * clgv)
```

Комментарий исходника

```
Parse i386/ppc ObjC class data structure.
```

<a id="sym-1928997"></a>

## llvm::LTOModule::addObjCCategory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 194 · prototype

```
void llvm::LTOModule::addObjCCategory(const GlobalVariable * clgv)
```

Комментарий исходника

```
Parse i386/ppc ObjC category data structure.
```

<a id="sym-1928998"></a>

## llvm::LTOModule::addObjCClassRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 197 · prototype

```
void llvm::LTOModule::addObjCClassRef(const GlobalVariable * clgv)
```

Комментарий исходника

```
Parse i386/ppc ObjC class list data structure.
```

<a id="sym-1928999"></a>

## llvm::LTOModule::objcClassNameFromExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 200 · prototype

```
bool llvm::LTOModule::objcClassNameFromExpression(const Constant * c,std::string & name)
```

Комментарий исходника

```
Get string that the data pointer points to.
```

<a id="sym-1929000"></a>

## llvm::LTOModule::makeLTOModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/LTO/LTOModule.h, строка 203 · prototype

```
LTOModule * llvm::LTOModule::makeLTOModule(MemoryBufferRef Buffer,TargetOptions options,std::string & errMsg,LLVMContext * Context)
```

Комментарий исходника

```
Create an LTOModule (private version).
```


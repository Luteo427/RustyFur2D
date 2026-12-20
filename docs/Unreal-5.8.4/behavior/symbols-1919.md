# Записи 1918001–1919000

[По модулям](README.md) · [Предыдущий том](symbols-1918.md) · [Следующий том](symbols-1920.md)

<a id="sym-1918001"></a>

## llvm::BasicTTIImplBase::isTruncateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 142 · function

```
bool llvm::BasicTTIImplBase::isTruncateFree(Type * Ty1,Type * Ty2)
```

AST · строки 142–144

```
143 Возвращает getTLI()->isTruncateFree(Ty1, Ty2)
```

<a id="sym-1918002"></a>

## llvm::BasicTTIImplBase::isProfitableToHoist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 146 · function

```
bool llvm::BasicTTIImplBase::isProfitableToHoist(Instruction * I)
```

AST · строки 146–148

```
147 Возвращает getTLI()->isProfitableToHoist(I)
```

<a id="sym-1918003"></a>

## llvm::BasicTTIImplBase::isTypeLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 150 · function

```
bool llvm::BasicTTIImplBase::isTypeLegal(Type * Ty)
```

AST · строки 150–153

```
151 Объявляет — EVT VT = getTLI()->getValueType(DL, Ty);
152 Возвращает getTLI()->isTypeLegal(VT)
```

<a id="sym-1918004"></a>

## llvm::BasicTTIImplBase::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 155 · function

```
unsigned llvm::BasicTTIImplBase::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<const Value * > Arguments)
```

Возвращает результат BaseT::getIntrinsicCost с аргументами IID, RetTy, Arguments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает BaseT::getIntrinsicCost(IID, RetTy, Arguments)
```

<a id="sym-1918005"></a>

## llvm::BasicTTIImplBase::getIntrinsicCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 160 · function

```
unsigned llvm::BasicTTIImplBase::getIntrinsicCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<Type * > ParamTys)
```

AST · строки 160–175

```
162 Если (IID == Intrinsic::cttz)
163   Если (getTLI()->isCheapToSpeculateCttz())
164     Возвращает TargetTransformInfo::TCC_Basic
165   Возвращает TargetTransformInfo::TCC_Expensive
168 Если (IID == Intrinsic::ctlz)
169   Если (getTLI()->isCheapToSpeculateCtlz())
170     Возвращает TargetTransformInfo::TCC_Basic
171   Возвращает TargetTransformInfo::TCC_Expensive
174 Возвращает BaseT::getIntrinsicCost(IID, RetTy, ParamTys)
```

<a id="sym-1918006"></a>

## llvm::BasicTTIImplBase::getJumpBufAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 177 · function

```
unsigned llvm::BasicTTIImplBase::getJumpBufAlignment()
```

AST · строки 177–177

```
177 Возвращает getTLI()->getJumpBufAlignment()
```

<a id="sym-1918007"></a>

## llvm::BasicTTIImplBase::getJumpBufSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 179 · function

```
unsigned llvm::BasicTTIImplBase::getJumpBufSize()
```

AST · строки 179–179

```
179 Возвращает getTLI()->getJumpBufSize()
```

<a id="sym-1918008"></a>

## llvm::BasicTTIImplBase::shouldBuildLookupTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 181 · function

```
bool llvm::BasicTTIImplBase::shouldBuildLookupTables()
```

AST · строки 181–185

```
182 Объявляет — const TargetLoweringBase *TLI = getTLI();
183 Возвращает TLI->isOperationLegalOrCustom(ISD::BR_JT, MVT::Other) || TLI->isOperationLegalOrCustom(ISD::BRIND, MVT::Other)
```

<a id="sym-1918009"></a>

## llvm::BasicTTIImplBase::haveFastSqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 187 · function

```
bool llvm::BasicTTIImplBase::haveFastSqrt(Type * Ty)
```

AST · строки 187–192

```
188 Объявляет — const TargetLoweringBase *TLI = getTLI();
189 Объявляет — EVT VT = TLI->getValueType(DL, Ty);
190 Возвращает TLI->isTypeLegal(VT) && TLI->isOperationLegalOrCustom(ISD::FSQRT, VT)
```

<a id="sym-1918010"></a>

## llvm::BasicTTIImplBase::getFPOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 194 · function

```
unsigned llvm::BasicTTIImplBase::getFPOpCost(Type * Ty)
```

AST · строки 194–198

```
197 Возвращает TargetTransformInfo::TCC_Basic
```

<a id="sym-1918011"></a>

## llvm::BasicTTIImplBase::getOperationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 200 · function

```
unsigned llvm::BasicTTIImplBase::getOperationCost(unsigned Opcode,Type * Ty,Type * OpTy)
```

AST · строки 200–217

```
201 Объявляет — const TargetLoweringBase *TLI = getTLI();
202 Выбор ветви — switch (Opcode)
203   Ветка default
203     Выходит из ближайшего цикла или switch — break;
204   Ветка Instruction::Trunc
205     Если (TLI->isTruncateFree(OpTy, Ty))
206       Возвращает TargetTransformInfo::TCC_Free
207     Возвращает TargetTransformInfo::TCC_Basic
209   Ветка Instruction::ZExt
210     Если (TLI->isZExtFree(OpTy, Ty))
211       Возвращает TargetTransformInfo::TCC_Free
212     Возвращает TargetTransformInfo::TCC_Basic
216 Возвращает BaseT::getOperationCost(Opcode, Ty, OpTy)
```

<a id="sym-1918012"></a>

## llvm::BasicTTIImplBase::getUnrollingPreferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 219 · function

```
void llvm::BasicTTIImplBase::getUnrollingPreferences(Loop * L,TTI::UnrollingPreferences & UP)
```

AST · строки 219–272

```
243 Объявляет — unsigned MaxOps;
244 Объявляет — const TargetSubtargetInfo *ST = getST();
245 Если (PartialUnrollingThreshold.getNumOccurrences() > 0)
246   Записывает в MaxOps значение PartialUnrollingThreshold
247 Иначе
247   Если (ST->getSchedModel().LoopMicroOpBufferSize > 0)
248     Записывает в MaxOps значение ST->getSchedModel().LoopMicroOpBufferSize
249   Иначе
250     Завершает вызов без значения
253 Цикл — for (Loop::block_iterator I = L->block_begin(), E = L->block_end(); I != E; ++I)
255   Объявляет — BasicBlock *BB = *I;
257   Цикл — for (BasicBlock::iterator J = BB->begin(), JE = BB->end(); J != JE; ++J)
258     Если (isa<CallInst>(J) || isa<InvokeInst>(J))
259       Объявляет — ImmutableCallSite CS(J);
260       Если (const Function *F = CS.getCalledFunction())
261         Если (!static_cast<T *>(this)->isLoweredToCall(F))
262           Переходит к следующей итерации — continue;
265       Завершает вызов без значения
270 Записывает в UP.Partial значение UP.Runtime = true
271 Записывает в UP.PartialThreshold значение UP.PartialOptSizeThreshold = MaxOps
```

<a id="sym-1918013"></a>

## llvm::BasicTTIImplBase::getNumberOfRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 279 · function

```
unsigned llvm::BasicTTIImplBase::getNumberOfRegisters(bool Vector)
```

Выбирает возвращаемое выражение по условию Vector. При истинном условии вычисляется 0, при ложном — 1.

AST · строки 279–279

```
279 Возвращает Vector ? 0 : 1
```

<a id="sym-1918014"></a>

## llvm::BasicTTIImplBase::getRegisterBitWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 281 · function

```
unsigned llvm::BasicTTIImplBase::getRegisterBitWidth(bool Vector)
```

AST · строки 281–281

```
281 Возвращает 32
```

<a id="sym-1918015"></a>

## llvm::BasicTTIImplBase::getMaxInterleaveFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 283 · function

```
unsigned llvm::BasicTTIImplBase::getMaxInterleaveFactor(unsigned VF)
```

AST · строки 283–283

```
283 Возвращает 1
```

<a id="sym-1918016"></a>

## llvm::BasicTTIImplBase::getArithmeticInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 285 · function

```
unsigned llvm::BasicTTIImplBase::getArithmeticInstrCost(unsigned Opcode,Type * Ty,TTI::OperandValueKind Opd1Info=TTI::OK_AnyValue,TTI::OperandValueKind Opd2Info=TTI::OK_AnyValue,TTI::OperandValueProperties Opd1PropInfo=TTI::OP_None,TTI::OperandValueProperties Opd2PropInfo=TTI::OP_None)
```

AST · строки 285–332

```
292 Объявляет — const TargetLoweringBase *TLI = getTLI();
293 Объявляет — int ISD = TLI->InstructionOpcodeToISD(Opcode);
294 Вызывает assert(ISD && "Invalid opcode")
296 Объявляет — std::pair<unsigned, MVT> LT = TLI->getTypeLegalizationCost(DL, Ty);
298 Объявляет — bool IsFloat = Ty->getScalarType()->isFloatingPointTy();
301 Объявляет — unsigned OpCost = (IsFloat ? 2 : 1);
303 Если (TLI->isOperationLegalOrPromote(ISD, LT.second))
308   Если (LT.first > 1)
309     Возвращает LT.first * 2 * OpCost
310   Возвращает LT.first * 1 * OpCost
313 Если (!TLI->isOperationExpand(ISD, LT.second))
316   Возвращает LT.first * 2 * OpCost
320 Если (Ty->isVectorTy())
321   Объявляет — unsigned Num = Ty->getVectorNumElements();
322   Объявляет — unsigned Cost = static_cast<T *>(this) ->getArithmeticInstrCost(Opcode, Ty->getScalarType());
327   Возвращает getScalarizationOverhead(Ty, true, true) + Num * Cost
331 Возвращает OpCost
```

<a id="sym-1918017"></a>

## llvm::BasicTTIImplBase::getShuffleCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 334 · function

```
unsigned llvm::BasicTTIImplBase::getShuffleCost(TTI::ShuffleKind Kind,Type * Tp,int Index,Type * SubTp)
```

AST · строки 334–340

```
336 Если (Kind == TTI::SK_Alternate)
337   Возвращает getAltShuffleOverhead(Tp)
339 Возвращает 1
```

<a id="sym-1918018"></a>

## llvm::BasicTTIImplBase::getCastInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 342 · function

```
unsigned llvm::BasicTTIImplBase::getCastInstrCost(unsigned Opcode,Type * Dst,Type * Src)
```

AST · строки 342–433

```
343 Объявляет — const TargetLoweringBase *TLI = getTLI();
344 Объявляет — int ISD = TLI->InstructionOpcodeToISD(Opcode);
345 Вызывает assert(ISD && "Invalid opcode")
346 Объявляет — std::pair<unsigned, MVT> SrcLT = TLI->getTypeLegalizationCost(DL, Src);
347 Объявляет — std::pair<unsigned, MVT> DstLT = TLI->getTypeLegalizationCost(DL, Dst);
350 Если (SrcLT.first == DstLT.first && SrcLT.second.getSizeInBits() == DstLT.second.getSizeInBits())
354   Если (Opcode == Instruction::BitCast || Opcode == Instruction::Trunc)
355     Возвращает 0
358 Если (Opcode == Instruction::Trunc && TLI->isTruncateFree(SrcLT.second, DstLT.second))
360   Возвращает 0
362 Если (Opcode == Instruction::ZExt && TLI->isZExtFree(SrcLT.second, DstLT.second))
364   Возвращает 0
367 Если (SrcLT.first == DstLT.first && TLI->isOperationLegalOrPromote(ISD, DstLT.second))
369   Возвращает 1
372 Если (!Src->isVectorTy() && !Dst->isVectorTy())
375   Если (Opcode == Instruction::BitCast)
376     Возвращает 0
380   Если (!TLI->isOperationExpand(ISD, DstLT.second))
381     Возвращает 1
384   Возвращает 4
388 Если (Dst->isVectorTy() && Src->isVectorTy())
391   Если (SrcLT.first == DstLT.first && SrcLT.second.getSizeInBits() == DstLT.second.getSizeInBits())
395     Если (Opcode == Instruction::ZExt)
396       Возвращает 1
399     Если (Opcode == Instruction::SExt)
400       Возвращает 2
405     Если (!TLI->isOperationExpand(ISD, DstLT.second))
406       Возвращает SrcLT.first * 1
412   Объявляет — unsigned Num = Dst->getVectorNumElements();
413   Объявляет — unsigned Cost = static_cast<T *>(this)->getCastInstrCost( Opcode, Dst->getScalarType(), Src->getScalarType());
418   Возвращает getScalarizationOverhead(Dst, true, true) + Num * Cost
425 Если (Opcode == Instruction::BitCast)
427   Возвращает (Src->isVectorTy() ? getScalarizationOverhead(Src, false, true) : 0) + (Dst->isVectorTy() ? getScalarizationOverhead(Dst, true, false) : 0)
432 Вызывает llvm_unreachable("Unhandled cast")
```

<a id="sym-1918019"></a>

## llvm::BasicTTIImplBase::getCFInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 435 · function

```
unsigned llvm::BasicTTIImplBase::getCFInstrCost(unsigned Opcode)
```

AST · строки 435–438

```
437 Возвращает 0
```

<a id="sym-1918020"></a>

## llvm::BasicTTIImplBase::getCmpSelInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 440 · function

```
unsigned llvm::BasicTTIImplBase::getCmpSelInstrCost(unsigned Opcode,Type * ValTy,Type * CondTy)
```

AST · строки 440–476

```
441 Объявляет — const TargetLoweringBase *TLI = getTLI();
442 Объявляет — int ISD = TLI->InstructionOpcodeToISD(Opcode);
443 Вызывает assert(ISD && "Invalid opcode")
446 Если (ISD == ISD::SELECT)
447   Вызывает assert(CondTy && "CondTy must exist")
448   Если (CondTy->isVectorTy())
449     Записывает в ISD значение ISD::VSELECT
451 Объявляет — std::pair<unsigned, MVT> LT = TLI->getTypeLegalizationCost(DL, ValTy);
453 Если (!(ValTy->isVectorTy() && !LT.second.isVector()) && !TLI->isOperationExpand(ISD, LT.second))
457   Возвращает LT.first * 1
461 Если (ValTy->isVectorTy())
462   Объявляет — unsigned Num = ValTy->getVectorNumElements();
463   Если (CondTy)
464     Записывает в CondTy значение CondTy->getScalarType()
465   Объявляет — unsigned Cost = static_cast<T *>(this)->getCmpSelInstrCost( Opcode, ValTy->getScalarType(), CondTy);
471   Возвращает getScalarizationOverhead(ValTy, true, false) + Num * Cost
475 Возвращает 1
```

<a id="sym-1918021"></a>

## llvm::BasicTTIImplBase::getVectorInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 478 · function

```
unsigned llvm::BasicTTIImplBase::getVectorInstrCost(unsigned Opcode,Type * Val,unsigned Index)
```

AST · строки 478–483

```
479 Объявляет — std::pair<unsigned, MVT> LT = getTLI()->getTypeLegalizationCost(DL, Val->getScalarType());
482 Возвращает LT.first
```

<a id="sym-1918022"></a>

## llvm::BasicTTIImplBase::getMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 485 · function

```
unsigned llvm::BasicTTIImplBase::getMemoryOpCost(unsigned Opcode,Type * Src,unsigned Alignment,unsigned AddressSpace)
```

AST · строки 485–516

```
487 Вызывает assert(!Src->isVoidTy() && "Invalid type")
488 Объявляет — std::pair<unsigned, MVT> LT = getTLI()->getTypeLegalizationCost(DL, Src);
491 Объявляет — unsigned Cost = LT.first;
493 Если (Src->isVectorTy() && Src->getPrimitiveSizeInBits() < LT.second.getSizeInBits())
498   Объявляет — TargetLowering::LegalizeAction LA = TargetLowering::Expand;
499   Объявляет — EVT MemVT = getTLI()->getValueType(DL, Src, true);
500   Если (MemVT.isSimple() && MemVT != MVT::Other)
501     Если (Opcode == Instruction::Store)
502       Записывает в LA значение getTLI()->getTruncStoreAction(LT.second, MemVT.getSimpleVT())
503     Иначе
504       Записывает в LA значение getTLI()->getLoadExtAction(ISD::EXTLOAD, LT.second, MemVT)
507   Если (LA != TargetLowering::Legal && LA != TargetLowering::Custom)
510     Обновляет Cost операцией += с getScalarizationOverhead(Src, Opcode != Instruction::Store, Opcode == Instruction::Store)
515 Возвращает Cost
```

<a id="sym-1918023"></a>

## llvm::BasicTTIImplBase::getInterleavedMemoryOpCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 518 · function

```
unsigned llvm::BasicTTIImplBase::getInterleavedMemoryOpCost(unsigned Opcode,Type * VecTy,unsigned Factor,ArrayRef<unsigned> Indices,unsigned Alignment,unsigned AddressSpace)
```

AST · строки 518–583

```
523 Объявляет — VectorType *VT = dyn_cast<VectorType>(VecTy);
524 Вызывает assert(VT && "Expect a vector type for interleaved memory op")
526 Объявляет — unsigned NumElts = VT->getNumElements();
527 Вызывает assert(Factor > 1 && NumElts % Factor == 0 && "Invalid interleave factor")
529 Объявляет — unsigned NumSubElts = NumElts / Factor;
530 Объявляет — VectorType *SubVT = VectorType::get(VT->getElementType(), NumSubElts);
533 Объявляет — unsigned Cost = getMemoryOpCost(Opcode, VecTy, Alignment, AddressSpace);
536 Если (Opcode == Instruction::Load)
546   Вызывает assert(Indices.size() <= Factor && "Interleaved memory op has too many members")
548   Перебор — for (unsigned Index : Indices)
549     Вызывает assert(Index < Factor && "Invalid index for interleaved memory op")
552     Цикл — for (unsigned i = 0; i < NumSubElts; i++)
553       Обновляет Cost операцией += с getVectorInstrCost(Instruction::ExtractElement, VT, Index + i * Factor)
557   Объявляет — unsigned InsSubCost = 0;
558   Цикл — for (unsigned i = 0; i < NumSubElts; i++)
559     Обновляет InsSubCost операцией += с getVectorInstrCost(Instruction::InsertElement, SubVT, i)
561   Обновляет Cost операцией += с Indices.size() * InsSubCost
562 Иначе
572   Объявляет — unsigned ExtSubCost = 0;
573   Цикл — for (unsigned i = 0; i < NumSubElts; i++)
574     Обновляет ExtSubCost операцией += с getVectorInstrCost(Instruction::ExtractElement, SubVT, i)
576   Обновляет Cost операцией += с Factor * ExtSubCost
578   Цикл — for (unsigned i = 0; i < NumElts; i++)
579     Обновляет Cost операцией += с getVectorInstrCost(Instruction::InsertElement, VT, i)
582 Возвращает Cost
```

<a id="sym-1918024"></a>

## llvm::BasicTTIImplBase::getIntrinsicInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 585 · function

```
unsigned llvm::BasicTTIImplBase::getIntrinsicInstrCost(Intrinsic::ID IID,Type * RetTy,ArrayRef<Type * > Tys)
```

AST · строки 585–748

```
587 Объявляет — unsigned ISD = 0;
588 Выбор ветви — switch (IID)
589   Ветка default
591     Объявляет — unsigned ScalarizationCost = 0;
592     Объявляет — unsigned ScalarCalls = 1;
593     Объявляет — Type *ScalarRetTy = RetTy;
594     Если (RetTy->isVectorTy())
595       Записывает в ScalarizationCost значение getScalarizationOverhead(RetTy, true, false)
596       Записывает в ScalarCalls значение std::max(ScalarCalls, RetTy->getVectorNumElements())
597       Записывает в ScalarRetTy значение RetTy->getScalarType()
599     Объявляет — SmallVector<Type *, 4> ScalarTys;
600     Цикл — for (unsigned i = 0, ie = Tys.size(); i != ie; ++i)
601       Объявляет — Type *Ty = Tys[i];
602       Если (Ty->isVectorTy())
603         Обновляет ScalarizationCost операцией += с getScalarizationOverhead(Ty, false, true)
604         Записывает в ScalarCalls значение std::max(ScalarCalls, Ty->getVectorNumElements())
605         Записывает в Ty значение Ty->getScalarType()
607       Вызывает ScalarTys.push_back(Ty)
609     Если (ScalarCalls == 1)
610       Возвращает 1
612     Объявляет — unsigned ScalarCost = static_cast<T *>(this)->getIntrinsicInstrCost( IID, ScalarRetTy, ScalarTys);
615     Возвращает ScalarCalls * ScalarCost + ScalarizationCost
619   Ветка Intrinsic::sqrt
620     Записывает в ISD значение ISD::FSQRT
621     Выходит из ближайшего цикла или switch — break;
622   Ветка Intrinsic::sin
623     Записывает в ISD значение ISD::FSIN
624     Выходит из ближайшего цикла или switch — break;
625   Ветка Intrinsic::cos
626     Записывает в ISD значение ISD::FCOS
627     Выходит из ближайшего цикла или switch — break;
628   Ветка Intrinsic::exp
629     Записывает в ISD значение ISD::FEXP
630     Выходит из ближайшего цикла или switch — break;
631   Ветка Intrinsic::exp2
632     Записывает в ISD значение ISD::FEXP2
633     Выходит из ближайшего цикла или switch — break;
634   Ветка Intrinsic::log
635     Записывает в ISD значение ISD::FLOG
636     Выходит из ближайшего цикла или switch — break;
637   Ветка Intrinsic::log10
638     Записывает в ISD значение ISD::FLOG10
639     Выходит из ближайшего цикла или switch — break;
640   Ветка Intrinsic::log2
641     Записывает в ISD значение ISD::FLOG2
642     Выходит из ближайшего цикла или switch — break;
643   Ветка Intrinsic::fabs
644     Записывает в ISD значение ISD::FABS
645     Выходит из ближайшего цикла или switch — break;
646   Ветка Intrinsic::minnum
647     Записывает в ISD значение ISD::FMINNUM
648     Выходит из ближайшего цикла или switch — break;
649   Ветка Intrinsic::maxnum
650     Записывает в ISD значение ISD::FMAXNUM
651     Выходит из ближайшего цикла или switch — break;
652   Ветка Intrinsic::copysign
653     Записывает в ISD значение ISD::FCOPYSIGN
654     Выходит из ближайшего цикла или switch — break;
655   Ветка Intrinsic::floor
656     Записывает в ISD значение ISD::FFLOOR
657     Выходит из ближайшего цикла или switch — break;
658   Ветка Intrinsic::ceil
659     Записывает в ISD значение ISD::FCEIL
660     Выходит из ближайшего цикла или switch — break;
661   Ветка Intrinsic::trunc
662     Записывает в ISD значение ISD::FTRUNC
663     Выходит из ближайшего цикла или switch — break;
664   Ветка Intrinsic::nearbyint
665     Записывает в ISD значение ISD::FNEARBYINT
666     Выходит из ближайшего цикла или switch — break;
667   Ветка Intrinsic::rint
668     Записывает в ISD значение ISD::FRINT
669     Выходит из ближайшего цикла или switch — break;
670   Ветка Intrinsic::round
671     Записывает в ISD значение ISD::FROUND
672     Выходит из ближайшего цикла или switch — break;
673   Ветка Intrinsic::pow
674     Записывает в ISD значение ISD::FPOW
675     Выходит из ближайшего цикла или switch — break;
676   Ветка Intrinsic::fma
677     Записывает в ISD значение ISD::FMA
678     Выходит из ближайшего цикла или switch — break;
679   Ветка Intrinsic::fmuladd
680     Записывает в ISD значение ISD::FMA
681     Выходит из ближайшего цикла или switch — break;
683   Ветка Intrinsic::lifetime_start
684   Ветка Intrinsic::lifetime_end
685     Возвращает 0
686   Ветка Intrinsic::masked_store
687     Возвращает static_cast<T *>(this) ->getMaskedMemoryOpCost(Instruction::Store, Tys[0], 0, 0)
689   Ветка Intrinsic::masked_load
690     Возвращает static_cast<T *>(this) ->getMaskedMemoryOpCost(Instruction::Load, RetTy, 0, 0)
694 Объявляет — const TargetLoweringBase *TLI = getTLI();
695 Объявляет — std::pair<unsigned, MVT> LT = TLI->getTypeLegalizationCost(DL, RetTy);
697 Если (TLI->isOperationLegalOrPromote(ISD, LT.second))
702   Если (LT.first > 1)
703     Возвращает LT.first * 2
704   Возвращает LT.first * 1
707 Если (!TLI->isOperationExpand(ISD, LT.second))
710   Возвращает LT.first * 2
715 Если (IID == Intrinsic::fmuladd)
716   Возвращает static_cast<T *>(this) ->getArithmeticInstrCost(BinaryOperator::FMul, RetTy) + static_cast<T *>(this) ->getArithmeticInstrCost(BinaryOperator::FAdd, RetTy)
724 Если (RetTy->isVectorTy())
725   Объявляет — unsigned ScalarizationCost = getScalarizationOverhead(RetTy, true, false);
726   Объявляет — unsigned ScalarCalls = RetTy->getVectorNumElements();
727   Объявляет — SmallVector<Type *, 4> ScalarTys;
728   Цикл — for (unsigned i = 0, ie = Tys.size(); i != ie; ++i)
729     Объявляет — Type *Ty = Tys[i];
730     Если (Ty->isVectorTy())
731       Записывает в Ty значение Ty->getScalarType()
732     Вызывает ScalarTys.push_back(Ty)
734   Объявляет — unsigned ScalarCost = static_cast<T *>(this)->getIntrinsicInstrCost( IID, RetTy->getScalarType(), ScalarTys);
736   Цикл — for (unsigned i = 0, ie = Tys.size(); i != ie; ++i)
737     Если (Tys[i]->isVectorTy())
738       Обновляет ScalarizationCost операцией += с getScalarizationOverhead(Tys[i], false, true)
739       Записывает в ScalarCalls значение std::max(ScalarCalls, Tys[i]->getVectorNumElements())
743   Возвращает ScalarCalls * ScalarCost + ScalarizationCost
747 Возвращает 10
```

<a id="sym-1918025"></a>

## llvm::BasicTTIImplBase::getCallInstrCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 761 · function

```
unsigned llvm::BasicTTIImplBase::getCallInstrCost(Function * F,Type * RetTy,ArrayRef<Type * > Tys)
```

AST · строки 761–763

```
762 Возвращает 10
```

<a id="sym-1918026"></a>

## llvm::BasicTTIImplBase::getNumberOfParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 765 · function

```
unsigned llvm::BasicTTIImplBase::getNumberOfParts(Type * Tp)
```

AST · строки 765–768

```
766 Объявляет — std::pair<unsigned, MVT> LT = getTLI()->getTypeLegalizationCost(DL, Tp);
767 Возвращает LT.first
```

<a id="sym-1918027"></a>

## llvm::BasicTTIImplBase::getAddressComputationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 770 · function

```
unsigned llvm::BasicTTIImplBase::getAddressComputationCost(Type * Ty,bool IsComplex)
```

AST · строки 770–770

```
770 Возвращает 0
```

<a id="sym-1918028"></a>

## llvm::BasicTTIImplBase::getReductionCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 772 · function

```
unsigned llvm::BasicTTIImplBase::getReductionCost(unsigned Opcode,Type * Ty,bool IsPairwise)
```

AST · строки 772–785

```
773 Вызывает assert(Ty->isVectorTy() && "Expect a vector type")
774 Объявляет — unsigned NumVecElts = Ty->getVectorNumElements();
775 Объявляет — unsigned NumReduxLevels = Log2_32(NumVecElts);
776 Объявляет — unsigned ArithCost = NumReduxLevels * static_cast<T *>(this)->getArithmeticInstrCost(Opcode, Ty);
780 Объявляет — unsigned ShuffleCost = NumReduxLevels * (IsPairwise + 1) * static_cast<T *>(this) ->getShuffleCost(TTI::SK_ExtractSubvector, Ty, NumVecElts / 2, Ty);
784 Возвращает ShuffleCost + ArithCost + getScalarizationOverhead(Ty, false, true)
```

<a id="sym-1918029"></a>

## llvm::BasicTTIImpl::getST

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 799 · function

```
const TargetSubtargetInfo * llvm::BasicTTIImpl::getST() const
```

AST · строки 799–799

```
799 Возвращает ST
```

<a id="sym-1918030"></a>

## llvm::BasicTTIImpl::getTLI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 800 · function

```
const TargetLoweringBase * llvm::BasicTTIImpl::getTLI() const
```

AST · строки 800–800

```
800 Возвращает TLI
```

<a id="sym-1918031"></a>

## llvm::BasicTTIImpl::BasicTTIImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 803 · prototype

```
llvm::BasicTTIImpl::BasicTTIImpl(const TargetMachine * ST,Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918032"></a>

## llvm::BasicTTIImpl::BasicTTIImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 806 · function

```
llvm::BasicTTIImpl::BasicTTIImpl(const BasicTTIImpl & Arg)
```

AST · строки 806–807

```
807 Инициализирует — : BaseT(static_cast<const BaseT &>(Arg)), ST(Arg.ST), TLI(Arg.TLI)
807 Пустое тело функции.
```

<a id="sym-1918033"></a>

## llvm::BasicTTIImpl::BasicTTIImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/BasicTTIImpl.h, строка 808 · function

```
llvm::BasicTTIImpl::BasicTTIImpl(BasicTTIImpl && Arg)
```

AST · строки 808–810

```
809 Инициализирует — : BaseT(std::move(static_cast<BaseT &>(Arg))), ST(std::move(Arg.ST)), TLI(std::move(Arg.TLI))
810 Пустое тело функции.
```

<a id="sym-1918034"></a>

## llvm::normalizeSpillWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CalcSpillWeights.h, строка 35 · function

```
float llvm::normalizeSpillWeight(float UseDefFreq,unsigned Size,unsigned NumInstr)
```

AST · строки 35–43

```
42 Возвращает UseDefFreq / (Size + 25*SlotIndex::InstrDist)
```

<a id="sym-1918035"></a>

## llvm::VirtRegAuxInfo::VirtRegAuxInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CalcSpillWeights.h, строка 60 · function

```
llvm::VirtRegAuxInfo::VirtRegAuxInfo(MachineFunction & mf,LiveIntervals & lis,const MachineLoopInfo & loops,const MachineBlockFrequencyInfo & mbfi,NormalizingFn norm=normalizeSpillWeight)
```

AST · строки 60–64

```
64 Инициализирует — : MF(mf), LIS(lis), Loops(loops), MBFI(mbfi), normalize(norm)
64 Пустое тело функции.
```

<a id="sym-1918036"></a>

## llvm::VirtRegAuxInfo::calculateSpillWeightAndHint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CalcSpillWeights.h, строка 67 · prototype

```
void llvm::VirtRegAuxInfo::calculateSpillWeightAndHint(LiveInterval & li)
```

Комментарий исходника

```
\brief (re)compute li's spill weight and allocation hint.
```

<a id="sym-1918037"></a>

## llvm::calculateSpillWeightsAndHints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CalcSpillWeights.h, строка 72 · prototype

```
void llvm::calculateSpillWeightsAndHints(LiveIntervals & LIS,MachineFunction & MF,const MachineLoopInfo & MLI,const MachineBlockFrequencyInfo & MBFI,VirtRegAuxInfo::NormalizingFn norm=normalizeSpillWeight)
```

Комментарий исходника

```
\brief Compute spill weights and allocation hints for all virtual register
live intervals.
```

<a id="sym-1918038"></a>

## llvm::CCValAssign::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 77 · function

```
CCValAssign llvm::CCValAssign::getReg(unsigned ValNo,MVT ValVT,unsigned RegNo,MVT LocVT,LocInfo HTP)
```

AST · строки 77–89

```
80 Объявляет — CCValAssign Ret;
81 Записывает в Ret.ValNo значение ValNo
82 Записывает в Ret.Loc значение RegNo
83 Записывает в Ret.isMem значение false
84 Записывает в Ret.isCustom значение false
85 Записывает в Ret.HTP значение HTP
86 Записывает в Ret.ValVT значение ValVT
87 Записывает в Ret.LocVT значение LocVT
88 Возвращает Ret
```

<a id="sym-1918039"></a>

## llvm::CCValAssign::getCustomReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 91 · function

```
CCValAssign llvm::CCValAssign::getCustomReg(unsigned ValNo,MVT ValVT,unsigned RegNo,MVT LocVT,LocInfo HTP)
```

AST · строки 91–98

```
94 Объявляет — CCValAssign Ret;
95 Записывает в Ret значение getReg(ValNo, ValVT, RegNo, LocVT, HTP)
96 Записывает в Ret.isCustom значение true
97 Возвращает Ret
```

<a id="sym-1918040"></a>

## llvm::CCValAssign::getMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 100 · function

```
CCValAssign llvm::CCValAssign::getMem(unsigned ValNo,MVT ValVT,unsigned Offset,MVT LocVT,LocInfo HTP)
```

AST · строки 100–112

```
103 Объявляет — CCValAssign Ret;
104 Записывает в Ret.ValNo значение ValNo
105 Записывает в Ret.Loc значение Offset
106 Записывает в Ret.isMem значение true
107 Записывает в Ret.isCustom значение false
108 Записывает в Ret.HTP значение HTP
109 Записывает в Ret.ValVT значение ValVT
110 Записывает в Ret.LocVT значение LocVT
111 Возвращает Ret
```

<a id="sym-1918041"></a>

## llvm::CCValAssign::getCustomMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 114 · function

```
CCValAssign llvm::CCValAssign::getCustomMem(unsigned ValNo,MVT ValVT,unsigned Offset,MVT LocVT,LocInfo HTP)
```

AST · строки 114–121

```
117 Объявляет — CCValAssign Ret;
118 Записывает в Ret значение getMem(ValNo, ValVT, Offset, LocVT, HTP)
119 Записывает в Ret.isCustom значение true
120 Возвращает Ret
```

<a id="sym-1918042"></a>

## llvm::CCValAssign::getPending

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 125 · function

```
CCValAssign llvm::CCValAssign::getPending(unsigned ValNo,MVT ValVT,MVT LocVT,LocInfo HTP,unsigned ExtraInfo=0)
```

Возвращает результат getReg с аргументами ValNo, ValVT, ExtraInfo, LocVT, HTP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает getReg(ValNo, ValVT, ExtraInfo, LocVT, HTP)
```

<a id="sym-1918043"></a>

## llvm::CCValAssign::convertToReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 130 · function

```
void llvm::CCValAssign::convertToReg(unsigned RegNo)
```

AST · строки 130–133

```
131 Записывает в Loc значение RegNo
132 Записывает в isMem значение false
```

<a id="sym-1918044"></a>

## llvm::CCValAssign::convertToMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 135 · function

```
void llvm::CCValAssign::convertToMem(unsigned Offset)
```

AST · строки 135–138

```
136 Записывает в Loc значение Offset
137 Записывает в isMem значение true
```

<a id="sym-1918045"></a>

## llvm::CCValAssign::getValNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 140 · function

```
unsigned llvm::CCValAssign::getValNo() const
```

AST · строки 140–140

```
140 Возвращает ValNo
```

<a id="sym-1918046"></a>

## llvm::CCValAssign::getValVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 141 · function

```
MVT llvm::CCValAssign::getValVT() const
```

AST · строки 141–141

```
141 Возвращает ValVT
```

<a id="sym-1918047"></a>

## llvm::CCValAssign::isRegLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 143 · function

```
bool llvm::CCValAssign::isRegLoc() const
```

Возвращает результат применения оператора ! к isMem.

AST · строки 143–143

```
143 Возвращает !isMem
```

<a id="sym-1918048"></a>

## llvm::CCValAssign::isMemLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 144 · function

```
bool llvm::CCValAssign::isMemLoc() const
```

AST · строки 144–144

```
144 Возвращает isMem
```

<a id="sym-1918049"></a>

## llvm::CCValAssign::needsCustom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 146 · function

```
bool llvm::CCValAssign::needsCustom() const
```

AST · строки 146–146

```
146 Возвращает isCustom
```

<a id="sym-1918050"></a>

## llvm::CCValAssign::getLocReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 148 · function

```
unsigned llvm::CCValAssign::getLocReg() const
```

AST · строки 148–148

```
148 Вызывает assert(isRegLoc())
148 Возвращает Loc
```

<a id="sym-1918051"></a>

## llvm::CCValAssign::getLocMemOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 149 · function

```
unsigned llvm::CCValAssign::getLocMemOffset() const
```

AST · строки 149–149

```
149 Вызывает assert(isMemLoc())
149 Возвращает Loc
```

<a id="sym-1918052"></a>

## llvm::CCValAssign::getExtraInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 150 · function

```
unsigned llvm::CCValAssign::getExtraInfo() const
```

AST · строки 150–150

```
150 Возвращает Loc
```

<a id="sym-1918053"></a>

## llvm::CCValAssign::getLocVT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 151 · function

```
MVT llvm::CCValAssign::getLocVT() const
```

AST · строки 151–151

```
151 Возвращает LocVT
```

<a id="sym-1918054"></a>

## llvm::CCValAssign::getLocInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 153 · function

```
LocInfo llvm::CCValAssign::getLocInfo() const
```

AST · строки 153–153

```
153 Возвращает HTP
```

<a id="sym-1918055"></a>

## llvm::CCValAssign::isExtInLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 154 · function

```
bool llvm::CCValAssign::isExtInLoc() const
```

AST · строки 154–156

```
155 Возвращает (HTP == AExt || HTP == SExt || HTP == ZExt)
```

<a id="sym-1918056"></a>

## llvm::CCValAssign::isUpperBitsInLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 158 · function

```
bool llvm::CCValAssign::isUpperBitsInLoc() const
```

AST · строки 158–160

```
159 Возвращает HTP == AExtUpper || HTP == SExtUpper || HTP == ZExtUpper
```

<a id="sym-1918057"></a>

## llvm::ForwardedRegister::ForwardedRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 166 · function

```
llvm::ForwardedRegister::ForwardedRegister(unsigned VReg,MCPhysReg PReg,MVT VT)
```

AST · строки 166–167

```
167 Инициализирует — : VReg(VReg), PReg(PReg), VT(VT)
167 Пустое тело функции.
```

<a id="sym-1918058"></a>

## llvm::CCState::ByValInfo::ByValInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 237 · function

```
llvm::CCState::ByValInfo::ByValInfo(unsigned B,unsigned E,bool IsWaste=false)
```

AST · строки 237–238

```
237 Инициализирует — : Begin(B), End(E), Waste(IsWaste)
238 Пустое тело функции.
```

<a id="sym-1918059"></a>

## llvm::CCState::CCState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 261 · prototype

```
llvm::CCState::CCState(CallingConv::ID CC,bool isVarArg,MachineFunction & MF,SmallVectorImpl<CCValAssign> & locs,LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918060"></a>

## llvm::CCState::addLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 264 · function

```
void llvm::CCState::addLoc(const CCValAssign & V)
```

Передаёт управление Locs.push_back с аргументами V. Сам вызов записан как отдельная инструкция.

AST · строки 264–266

```
265 Вызывает Locs.push_back(V)
```

<a id="sym-1918061"></a>

## llvm::CCState::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 268 · function

```
LLVMContext & llvm::CCState::getContext() const
```

Границы Ctags · строки 268–268

```
268 Возвращает Context
```

<a id="sym-1918062"></a>

## llvm::CCState::getMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 269 · function

```
MachineFunction & llvm::CCState::getMachineFunction() const
```

Границы Ctags · строки 269–269

```
269 Возвращает MF
```

<a id="sym-1918063"></a>

## llvm::CCState::getCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 270 · function

```
CallingConv::ID llvm::CCState::getCallingConv() const
```

AST · строки 270–270

```
270 Возвращает CallingConv
```

<a id="sym-1918064"></a>

## llvm::CCState::isVarArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 271 · function

```
bool llvm::CCState::isVarArg() const
```

AST · строки 271–271

```
271 Возвращает IsVarArg
```

<a id="sym-1918065"></a>

## llvm::CCState::getNextStackOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 273 · function

```
unsigned llvm::CCState::getNextStackOffset() const
```

AST · строки 273–273

```
273 Возвращает StackOffset
```

<a id="sym-1918066"></a>

## llvm::CCState::isAllocated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 277 · function

```
bool llvm::CCState::isAllocated(unsigned Reg) const
```

AST · строки 277–279

```
278 Возвращает UsedRegs[Reg/32] & (1 << (Reg&31))
```

<a id="sym-1918067"></a>

## llvm::CCState::AnalyzeFormalArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 283 · prototype

```
void llvm::CCState::AnalyzeFormalArguments(const SmallVectorImpl<ISD::InputArg> & Ins,CCAssignFn Fn)
```

Комментарий исходника

```
AnalyzeFormalArguments - Analyze an array of argument values,
incorporating info about the formals into this state.
```

<a id="sym-1918068"></a>

## llvm::CCState::AnalyzeReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 288 · prototype

```
void llvm::CCState::AnalyzeReturn(const SmallVectorImpl<ISD::OutputArg> & Outs,CCAssignFn Fn)
```

Комментарий исходника

```
AnalyzeReturn - Analyze the returned values of a return,
incorporating info about the result values into this state.
```

<a id="sym-1918069"></a>

## llvm::CCState::CheckReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 294 · prototype

```
bool llvm::CCState::CheckReturn(const SmallVectorImpl<ISD::OutputArg> & ArgsFlags,CCAssignFn Fn)
```

Комментарий исходника

```
CheckReturn - Analyze the return values of a function, returning
true if the return can be performed without sret-demotion, and
false otherwise.
```

<a id="sym-1918070"></a>

## llvm::CCState::AnalyzeCallOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 299 · prototype

```
void llvm::CCState::AnalyzeCallOperands(const SmallVectorImpl<ISD::OutputArg> & Outs,CCAssignFn Fn)
```

Комментарий исходника

```
AnalyzeCallOperands - Analyze the outgoing arguments to a call,
incorporating info about the passed values into this state.
```

<a id="sym-1918071"></a>

## llvm::CCState::AnalyzeCallOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 304 · prototype

```
void llvm::CCState::AnalyzeCallOperands(SmallVectorImpl<MVT> & ArgVTs,SmallVectorImpl<ISD::ArgFlagsTy> & Flags,CCAssignFn Fn)
```

Комментарий исходника

```
AnalyzeCallOperands - Same as above except it takes vectors of types
and argument flags.
```

<a id="sym-1918072"></a>

## llvm::CCState::AnalyzeCallResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 310 · prototype

```
void llvm::CCState::AnalyzeCallResult(const SmallVectorImpl<ISD::InputArg> & Ins,CCAssignFn Fn)
```

Комментарий исходника

```
AnalyzeCallResult - Analyze the return values of a call,
incorporating info about the passed values into this state.
```

<a id="sym-1918073"></a>

## llvm::CCState::AnalyzeCallResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 315 · prototype

```
void llvm::CCState::AnalyzeCallResult(MVT VT,CCAssignFn Fn)
```

Комментарий исходника

```
AnalyzeCallResult - Same as above except it's specialized for calls which
produce a single value.
```

<a id="sym-1918074"></a>

## llvm::CCState::getFirstUnallocated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 319 · function

```
unsigned llvm::CCState::getFirstUnallocated(ArrayRef<MCPhysReg> Regs) const
```

AST · строки 319–324

```
320 Цикл — for (unsigned i = 0; i < Regs.size(); ++i)
321   Если (!isAllocated(Regs[i]))
322     Возвращает i
323 Возвращает Regs.size()
```

<a id="sym-1918075"></a>

## llvm::CCState::AllocateReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 329 · function

```
unsigned llvm::CCState::AllocateReg(unsigned Reg)
```

AST · строки 329–333

```
330 Если (isAllocated(Reg))
330   Возвращает 0
331 Вызывает MarkAllocated(Reg)
332 Возвращает Reg
```

<a id="sym-1918076"></a>

## llvm::CCState::AllocateReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 336 · function

```
unsigned llvm::CCState::AllocateReg(unsigned Reg,unsigned ShadowReg)
```

AST · строки 336–341

```
337 Если (isAllocated(Reg))
337   Возвращает 0
338 Вызывает MarkAllocated(Reg)
339 Вызывает MarkAllocated(ShadowReg)
340 Возвращает Reg
```

<a id="sym-1918077"></a>

## llvm::CCState::AllocateReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 346 · function

```
unsigned llvm::CCState::AllocateReg(ArrayRef<MCPhysReg> Regs)
```

AST · строки 346–355

```
347 Объявляет — unsigned FirstUnalloc = getFirstUnallocated(Regs);
348 Если (FirstUnalloc == Regs.size())
349   Возвращает 0
352 Объявляет — unsigned Reg = Regs[FirstUnalloc];
353 Вызывает MarkAllocated(Reg)
354 Возвращает Reg
```

<a id="sym-1918078"></a>

## llvm::CCState::AllocateRegBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 360 · function

```
unsigned llvm::CCState::AllocateRegBlock(ArrayRef<uint16_t> Regs,unsigned RegsRequired)
```

AST · строки 360–384

```
361 Если (RegsRequired > Regs.size())
362   Возвращает 0
364 Цикл — for (unsigned StartIdx = 0; StartIdx <= Regs.size() - RegsRequired; ++StartIdx)
366   Объявляет — bool BlockAvailable = true;
368   Цикл — for (unsigned BlockIdx = 0; BlockIdx < RegsRequired; ++BlockIdx)
369     Если (isAllocated(Regs[StartIdx + BlockIdx]))
370       Записывает в BlockAvailable значение false
371       Выходит из ближайшего цикла или switch — break;
374   Если (BlockAvailable)
376     Цикл — for (unsigned BlockIdx = 0; BlockIdx < RegsRequired; ++BlockIdx)
377       Вызывает MarkAllocated(Regs[StartIdx + BlockIdx])
379     Возвращает Regs[StartIdx]
383 Возвращает 0
```

<a id="sym-1918079"></a>

## llvm::CCState::AllocateReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 387 · function

```
unsigned llvm::CCState::AllocateReg(ArrayRef<MCPhysReg> Regs,const MCPhysReg * ShadowRegs)
```

AST · строки 387–397

```
388 Объявляет — unsigned FirstUnalloc = getFirstUnallocated(Regs);
389 Если (FirstUnalloc == Regs.size())
390   Возвращает 0
393 Объявляет — unsigned Reg = Regs[FirstUnalloc], ShadowReg = ShadowRegs[FirstUnalloc];
394 Вызывает MarkAllocated(Reg)
395 Вызывает MarkAllocated(ShadowReg)
396 Возвращает Reg
```

<a id="sym-1918080"></a>

## llvm::CCState::AllocateStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 401 · function

```
unsigned llvm::CCState::AllocateStack(unsigned Size,unsigned Align)
```

AST · строки 401–408

```
402 Вызывает assert(Align && ((Align - 1) & Align) == 0)
403 Записывает в StackOffset значение ((StackOffset + Align - 1) & ~(Align - 1))
404 Объявляет — unsigned Result = StackOffset;
405 Обновляет StackOffset операцией += с Size
406 Вызывает MF.getFrameInfo()->ensureMaxAlignment(Align)
407 Возвращает Result
```

<a id="sym-1918081"></a>

## llvm::CCState::AllocateStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 411 · function

```
unsigned llvm::CCState::AllocateStack(unsigned Size,unsigned Align,unsigned ShadowReg)
```

AST · строки 411–414

```
412 Вызывает MarkAllocated(ShadowReg)
413 Возвращает AllocateStack(Size, Align)
```

<a id="sym-1918082"></a>

## llvm::CCState::AllocateStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 418 · function

```
unsigned llvm::CCState::AllocateStack(unsigned Size,unsigned Align,ArrayRef<MCPhysReg> ShadowRegs)
```

AST · строки 418–423

```
420 Цикл — for (unsigned i = 0; i < ShadowRegs.size(); ++i)
421   Вызывает MarkAllocated(ShadowRegs[i])
422 Возвращает AllocateStack(Size, Align)
```

<a id="sym-1918083"></a>

## llvm::CCState::HandleByVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 428 · prototype

```
void llvm::CCState::HandleByVal(unsigned ValNo,MVT ValVT,MVT LocVT,CCValAssign::LocInfo LocInfo,int MinSize,int MinAlign,ISD::ArgFlagsTy ArgFlags)
```

Комментарий исходника

```
HandleByVal - Allocate a stack slot large enough to pass an argument by
value. The size and alignment information of the argument is encoded in its
parameter attribute.
```

<a id="sym-1918084"></a>

## llvm::CCState::getInRegsParamsCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 434 · function

```
unsigned llvm::CCState::getInRegsParamsCount() const
```

Возвращает результат ByValRegs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает ByValRegs.size()
```

<a id="sym-1918085"></a>

## llvm::CCState::getInRegsParamsProcessed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 437 · function

```
unsigned llvm::CCState::getInRegsParamsProcessed() const
```

AST · строки 437–437

```
437 Возвращает InRegsParamsProcessed
```

<a id="sym-1918086"></a>

## llvm::CCState::getInRegsParamInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 441 · function

```
void llvm::CCState::getInRegsParamInfo(unsigned InRegsParamRecordIndex,unsigned & BeginReg,unsigned & EndReg) const
```

AST · строки 441–449

```
443 Вызывает assert(InRegsParamRecordIndex < ByValRegs.size() && "Wrong ByVal parameter index")
446 Объявляет — const ByValInfo& info = ByValRegs[InRegsParamRecordIndex];
447 Записывает в BeginReg значение info.Begin
448 Записывает в EndReg значение info.End
```

<a id="sym-1918087"></a>

## llvm::CCState::addInRegsParamInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 452 · function

```
void llvm::CCState::addInRegsParamInfo(unsigned RegBegin,unsigned RegEnd)
```

AST · строки 452–454

```
453 Вызывает ByValRegs.push_back(ByValInfo(RegBegin, RegEnd))
```

<a id="sym-1918088"></a>

## llvm::CCState::nextInRegsParam

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 459 · function

```
bool llvm::CCState::nextInRegsParam()
```

AST · строки 459–464

```
460 Объявляет — unsigned e = ByValRegs.size();
461 Если (InRegsParamsProcessed < e)
462   Операция — ++InRegsParamsProcessed
463 Возвращает InRegsParamsProcessed < e
```

<a id="sym-1918089"></a>

## llvm::CCState::clearByValRegsInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 467 · function

```
void llvm::CCState::clearByValRegsInfo()
```

AST · строки 467–470

```
468 Записывает в InRegsParamsProcessed значение 0
469 Вызывает ByValRegs.clear()
```

<a id="sym-1918090"></a>

## llvm::CCState::rewindByValRegsInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 473 · function

```
void llvm::CCState::rewindByValRegsInfo()
```

Выполняет присваивание InRegsParamsProcessed из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 473–475

```
474 Записывает в InRegsParamsProcessed значение 0
```

<a id="sym-1918091"></a>

## llvm::CCState::getCallOrPrologue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 477 · function

```
ParmContext llvm::CCState::getCallOrPrologue() const
```

AST · строки 477–477

```
477 Возвращает CallOrPrologue
```

<a id="sym-1918092"></a>

## llvm::CCState::getPendingLocs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 480 · function

```
SmallVectorImpl<llvm::CCValAssign> & llvm::CCState::getPendingLocs()
```

Границы Ctags · строки 480–482

```
481 Возвращает PendingLocs
```

<a id="sym-1918093"></a>

## llvm::CCState::getRemainingRegParmsForType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 488 · prototype

```
void llvm::CCState::getRemainingRegParmsForType(SmallVectorImpl<MCPhysReg> & Regs,MVT VT,CCAssignFn Fn)
```

Комментарий исходника

```
Compute the remaining unused register parameters that would be used for
the given value type. This is useful when varargs are passed in the
registers that normal prototyped parameters would be passed in, or for
implementing perfect forwarding.
```

<a id="sym-1918094"></a>

## llvm::CCState::analyzeMustTailForwardedRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 493 · prototype

```
void llvm::CCState::analyzeMustTailForwardedRegisters(SmallVectorImpl<ForwardedRegister> & Forwards,ArrayRef<MVT> RegParmTypes,CCAssignFn Fn)
```

Комментарий исходника

```
Compute the set of registers that need to be preserved and forwarded to
any musttail calls.
```

<a id="sym-1918095"></a>

## llvm::CCState::MarkAllocated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CallingConvLower.h, строка 499 · prototype

```
void llvm::CCState::MarkAllocated(unsigned Reg)
```

Комментарий исходника

```
MarkAllocated - Mark a register and all of its aliases as allocated.
```

<a id="sym-1918096"></a>

## cl::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CommandFlags.h, строка 91 · prototype

```
cl::opt<TargetMachine::CodeGenFileType> FileType ("filetype",,cl::desc ("Choose a file type (not all types are supported by all targets):"),cl::values (clEnumValN (TargetMachine::CGFT_AssemblyFile,"asm","Emit an assembly ('.s') file"),clEnumValN (TargetMachine::CGFT_ObjectFile,"obj","Emit a native object ('.o') file"),clEnumValN (TargetMachine::CGFT_Null,"null","Emit nothing, for performance testing"),clEnumValEnd)) cl::init(TargetMachine::CGFT_AssemblyFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918097"></a>

## InitTargetOptionsFromCodeGenFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CommandFlags.h, строка 243 · function

```
TargetOptions InitTargetOptionsFromCodeGenFlags()
```

AST · строки 243–270

```
244 Объявляет — TargetOptions Options;
245 Записывает в Options.LessPreciseFPMADOption значение EnableFPMAD
246 Записывает в Options.AllowFPOpFusion значение FuseFPOps
247 Записывает в Options.Reciprocals значение TargetRecip(ReciprocalOps)
248 Записывает в Options.UnsafeFPMath значение EnableUnsafeFPMath
249 Записывает в Options.NoInfsFPMath значение EnableNoInfsFPMath
250 Записывает в Options.NoNaNsFPMath значение EnableNoNaNsFPMath
251 Записывает в Options.HonorSignDependentRoundingFPMathOption значение EnableHonorSignDependentRoundingFPMath
253 Если (FloatABIForCalls != FloatABI::Default)
254   Записывает в Options.FloatABIType значение FloatABIForCalls
255 Записывает в Options.NoZerosInBSS значение DontPlaceZerosInBSS
256 Записывает в Options.GuaranteedTailCallOpt значение EnableGuaranteedTailCallOpt
257 Записывает в Options.StackAlignmentOverride значение OverrideStackAlignment
258 Записывает в Options.PositionIndependentExecutable значение EnablePIE
259 Записывает в Options.UseInitArray значение !UseCtors
260 Записывает в Options.DataSections значение DataSections
261 Записывает в Options.FunctionSections значение FunctionSections
262 Записывает в Options.UniqueSectionNames значение UniqueSectionNames
264 Записывает в Options.MCOptions значение InitMCTargetOptionsFromFlags()
265 Записывает в Options.JTType значение JTableType
267 Записывает в Options.ThreadModel значение TMModel
269 Возвращает Options
```

<a id="sym-1918098"></a>

## getCPUStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CommandFlags.h, строка 272 · function

```
std::string getCPUStr()
```

AST · строки 272–280

```
276 Если (MCPU == "native")
277   Возвращает sys::getHostCPUName()
279 Возвращает MCPU
```

<a id="sym-1918099"></a>

## getFeaturesStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CommandFlags.h, строка 282 · function

```
std::string getFeaturesStr()
```

AST · строки 282–304

```
283 Ветка препроцессора — #if 1 // HLSL Change Starts
284   Возвращает std::string()
285   Ветка препроцессора — #else // HLSL Change Ends
286     Объявляет — SubtargetFeatures Features;
292     Если (MCPU == "native")
293       Объявляет — StringMap<bool> HostFeatures;
294       Если (sys::getHostCPUFeatures(HostFeatures))
295         Перебор — for (auto &F : HostFeatures)
296           Вызывает Features.AddFeature(F.first(), F.second)
299     Цикл — for (unsigned i = 0; i != MAttrs.size(); ++i)
300       Вызывает Features.AddFeature(MAttrs[i])
302     Возвращает Features.getString()
```

<a id="sym-1918100"></a>

## setFunctionAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/CommandFlags.h, строка 308 · function

```
void setFunctionAttributes(StringRef CPU,StringRef Features,Module & M)
```

AST · строки 308–346

```
310 Перебор — for (auto &F : M)
311   Объявляет — auto &Ctx = F.getContext();
312   Объявляет — AttributeSet Attrs = F.getAttributes(), NewAttrs;
314   Если (!CPU.empty())
315     Записывает в NewAttrs значение NewAttrs.addAttribute(Ctx, AttributeSet::FunctionIndex, "target-cpu", CPU)
318   Если (!Features.empty())
319     Записывает в NewAttrs значение NewAttrs.addAttribute(Ctx, AttributeSet::FunctionIndex, "target-features", Features)
322   Если (DisableFPElim.getNumOccurrences() > 0)
323     Записывает в NewAttrs значение NewAttrs.addAttribute(Ctx, AttributeSet::FunctionIndex, "no-frame-pointer-elim", DisableFPElim ? "true" : "false")
327   Если (DisableTailCalls.getNumOccurrences() > 0)
328     Записывает в NewAttrs значение NewAttrs.addAttribute(Ctx, AttributeSet::FunctionIndex, "disable-tail-calls", toStringRef(DisableTailCalls))
332   Если (TrapFuncName.getNumOccurrences() > 0)
333     Перебор — for (auto &B : F)
334       Перебор — for (auto &I : B)
335         Если (auto *Call = dyn_cast<CallInst>(&I))
336           Если (const auto *F = Call->getCalledFunction())
337             Если (F->getIntrinsicID() == Intrinsic::debugtrap || F->getIntrinsicID() == Intrinsic::trap)
339               Вызывает Call->addAttribute(llvm::AttributeSet::FunctionIndex, "trap-func-name", TrapFuncName)
343   Записывает в NewAttrs значение Attrs.addAttributes(Ctx, AttributeSet::FunctionIndex, NewAttrs)
344   Вызывает F.setAttributes(NewAttrs)
```

<a id="sym-1918101"></a>

## llvm::DFAPacketizer::ReadTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 55 · prototype

```
void llvm::DFAPacketizer::ReadTable(unsigned int state)
```

Комментарий исходника

```
ReadTable - Read the DFA transition table and update CachedTable.
```

<a id="sym-1918102"></a>

## llvm::DFAPacketizer::DFAPacketizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 58 · prototype

```
llvm::DFAPacketizer::DFAPacketizer(const InstrItineraryData * I,const int (* SIT)[2],const unsigned * SET)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918103"></a>

## llvm::DFAPacketizer::clearResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 62 · function

```
void llvm::DFAPacketizer::clearResources()
```

Выполняет присваивание CurrentState из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–64

```
63 Записывает в CurrentState значение 0
```

<a id="sym-1918104"></a>

## llvm::DFAPacketizer::canReserveResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 68 · prototype

```
bool llvm::DFAPacketizer::canReserveResources(const llvm::MCInstrDesc * MID)
```

Комментарий исходника

```
canReserveResources - Check if the resources occupied by a MCInstrDesc
are available in the current state.
```

<a id="sym-1918105"></a>

## llvm::DFAPacketizer::reserveResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 72 · prototype

```
void llvm::DFAPacketizer::reserveResources(const llvm::MCInstrDesc * MID)
```

Комментарий исходника

```
reserveResources - Reserve the resources occupied by a MCInstrDesc and
change the current state to reflect that change.
```

<a id="sym-1918106"></a>

## llvm::DFAPacketizer::canReserveResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 76 · prototype

```
bool llvm::DFAPacketizer::canReserveResources(llvm::MachineInstr * MI)
```

Комментарий исходника

```
canReserveResources - Check if the resources occupied by a machine
instruction are available in the current state.
```

<a id="sym-1918107"></a>

## llvm::DFAPacketizer::reserveResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 80 · prototype

```
void llvm::DFAPacketizer::reserveResources(llvm::MachineInstr * MI)
```

Комментарий исходника

```
reserveResources - Reserve the resources occupied by a machine
instruction and change the current state to reflect that change.
```

<a id="sym-1918108"></a>

## llvm::DFAPacketizer::getInstrItins

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 82 · function

```
const InstrItineraryData * llvm::DFAPacketizer::getInstrItins() const
```

AST · строки 82–82

```
82 Возвращает InstrItins
```

<a id="sym-1918109"></a>

## llvm::VLIWPacketizerList::VLIWPacketizerList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 109 · prototype

```
llvm::VLIWPacketizerList::VLIWPacketizerList(MachineFunction & MF,MachineLoopInfo & MLI,bool IsPostRA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918110"></a>

## llvm::VLIWPacketizerList::~VLIWPacketizerList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 111 · prototype

```
llvm::VLIWPacketizerList::~VLIWPacketizerList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918111"></a>

## llvm::VLIWPacketizerList::PacketizeMIs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 114 · prototype

```
void llvm::VLIWPacketizerList::PacketizeMIs(MachineBasicBlock * MBB,MachineBasicBlock::iterator BeginItr,MachineBasicBlock::iterator EndItr)
```

Комментарий исходника

```
PacketizeMIs - Implement this API in the backend to bundle instructions.
```

<a id="sym-1918112"></a>

## llvm::VLIWPacketizerList::getResourceTracker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 119 · function

```
DFAPacketizer * llvm::VLIWPacketizerList::getResourceTracker()
```

AST · строки 119–119

```
119 Возвращает ResourceTracker
```

<a id="sym-1918113"></a>

## llvm::VLIWPacketizerList::addToPacket

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 122 · function

```
MachineBasicBlock::iterator llvm::VLIWPacketizerList::addToPacket(MachineInstr * MI)
```

AST · строки 122–127

```
123 Объявляет — MachineBasicBlock::iterator MII = MI;
124 Вызывает CurrentPacketMIs.push_back(MI)
125 Вызывает ResourceTracker->reserveResources(MI)
126 Возвращает MII
```

<a id="sym-1918114"></a>

## llvm::VLIWPacketizerList::endPacket

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 130 · prototype

```
void llvm::VLIWPacketizerList::endPacket(MachineBasicBlock * MBB,MachineInstr * MI)
```

Комментарий исходника

```
endPacket - End the current packet.
```

<a id="sym-1918115"></a>

## llvm::VLIWPacketizerList::initPacketizerState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 135 · function

```
void llvm::VLIWPacketizerList::initPacketizerState()
```

AST · строки 135–135

```
135 Завершает вызов без значения
```

<a id="sym-1918116"></a>

## llvm::VLIWPacketizerList::ignorePseudoInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 138 · function

```
bool llvm::VLIWPacketizerList::ignorePseudoInstruction(MachineInstr * I,MachineBasicBlock * MBB)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–141

```
140 Возвращает false
```

<a id="sym-1918117"></a>

## llvm::VLIWPacketizerList::isSoloInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 145 · function

```
bool llvm::VLIWPacketizerList::isSoloInstruction(MachineInstr * MI)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–147

```
146 Возвращает true
```

<a id="sym-1918118"></a>

## llvm::VLIWPacketizerList::isLegalToPacketizeTogether

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 151 · function

```
bool llvm::VLIWPacketizerList::isLegalToPacketizeTogether(SUnit * SUI,SUnit * SUJ)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–153

```
152 Возвращает false
```

<a id="sym-1918119"></a>

## llvm::VLIWPacketizerList::isLegalToPruneDependencies

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DFAPacketizer.h, строка 157 · function

```
bool llvm::VLIWPacketizerList::isLegalToPruneDependencies(SUnit * SUI,SUnit * SUJ)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–159

```
158 Возвращает false
```

<a id="sym-1918120"></a>

## llvm::DIEAbbrevData::DIEAbbrevData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 45 · function

```
llvm::DIEAbbrevData::DIEAbbrevData(dwarf::Attribute A,dwarf::Form F)
```

AST · строки 45–45

```
45 Инициализирует — : Attribute(A), Form(F)
45 Пустое тело функции.
```

<a id="sym-1918121"></a>

## llvm::DIEAbbrevData::getAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 48 · function

```
dwarf::Attribute llvm::DIEAbbrevData::getAttribute() const
```

AST · строки 48–48

```
48 Возвращает Attribute
```

<a id="sym-1918122"></a>

## llvm::DIEAbbrevData::getForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 49 · function

```
dwarf::Form llvm::DIEAbbrevData::getForm() const
```

AST · строки 49–49

```
49 Возвращает Form
```

<a id="sym-1918123"></a>

## llvm::DIEAbbrevData::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 53 · prototype

```
void llvm::DIEAbbrevData::Profile(FoldingSetNodeID & ID) const
```

Комментарий исходника

```
Profile - Used to gather unique data for the abbreviation folding set.
```

<a id="sym-1918124"></a>

## llvm::DIEAbbrev::DIEAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 79 · function

```
llvm::DIEAbbrev::DIEAbbrev(dwarf::Tag T,bool C)
```

AST · строки 79–79

```
79 Инициализирует — : Tag(T), Children(C), Data()
79 Пустое тело функции.
```

<a id="sym-1918125"></a>

## llvm::DIEAbbrev::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 82 · function

```
dwarf::Tag llvm::DIEAbbrev::getTag() const
```

AST · строки 82–82

```
82 Возвращает Tag
```

<a id="sym-1918126"></a>

## llvm::DIEAbbrev::getNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 83 · function

```
unsigned llvm::DIEAbbrev::getNumber() const
```

AST · строки 83–83

```
83 Возвращает Number
```

<a id="sym-1918127"></a>

## llvm::DIEAbbrev::hasChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 84 · function

```
bool llvm::DIEAbbrev::hasChildren() const
```

AST · строки 84–84

```
84 Возвращает Children
```

<a id="sym-1918128"></a>

## llvm::DIEAbbrev::getData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 85 · function

```
const SmallVectorImpl<DIEAbbrevData> & llvm::DIEAbbrev::getData() const
```

Границы Ctags · строки 85–85

```
85 Возвращает Data
```

<a id="sym-1918129"></a>

## llvm::DIEAbbrev::setChildrenFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 86 · function

```
void llvm::DIEAbbrev::setChildrenFlag(bool hasChild)
```

Выполняет присваивание Children из hasChild. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в Children значение hasChild
```

<a id="sym-1918130"></a>

## llvm::DIEAbbrev::setNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 87 · function

```
void llvm::DIEAbbrev::setNumber(unsigned N)
```

Выполняет присваивание Number из N. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в Number значение N
```

<a id="sym-1918131"></a>

## llvm::DIEAbbrev::AddAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 91 · function

```
void llvm::DIEAbbrev::AddAttribute(dwarf::Attribute Attribute,dwarf::Form Form)
```

AST · строки 91–93

```
92 Вызывает Data.push_back(DIEAbbrevData(Attribute, Form))
```

<a id="sym-1918132"></a>

## llvm::DIEAbbrev::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 97 · prototype

```
void llvm::DIEAbbrev::Profile(FoldingSetNodeID & ID) const
```

Комментарий исходника

```
Profile - Used to gather unique data for the abbreviation folding set.
```

<a id="sym-1918133"></a>

## llvm::DIEAbbrev::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 101 · prototype

```
void llvm::DIEAbbrev::Emit(const AsmPrinter * AP) const
```

Комментарий исходника

```
Emit - Print the abbreviation using the specified asm printer.
```

<a id="sym-1918134"></a>

## llvm::DIEAbbrev::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 104 · prototype

```
void llvm::DIEAbbrev::print(raw_ostream & O)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918135"></a>

## llvm::DIEAbbrev::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 105 · prototype

```
void llvm::DIEAbbrev::dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918136"></a>

## llvm::DIEInteger::DIEInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 116 · function

```
llvm::DIEInteger::DIEInteger(uint64_t I)
```

AST · строки 116–116

```
116 Инициализирует — : Integer(I)
116 Пустое тело функции.
```

<a id="sym-1918137"></a>

## llvm::DIEInteger::BestForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 120 · function

```
dwarf::Form llvm::DIEInteger::BestForm(bool IsSigned,uint64_t Int)
```

AST · строки 120–138

```
121 Если (IsSigned)
122   Объявляет — const int64_t SignedInt = Int;
123   Если ((char)Int == SignedInt)
124     Возвращает dwarf::DW_FORM_data1
125   Если ((short)Int == SignedInt)
126     Возвращает dwarf::DW_FORM_data2
127   Если ((int)Int == SignedInt)
128     Возвращает dwarf::DW_FORM_data4
129 Иначе
130   Если ((unsigned char)Int == Int)
131     Возвращает dwarf::DW_FORM_data1
132   Если ((unsigned short)Int == Int)
133     Возвращает dwarf::DW_FORM_data2
134   Если ((unsigned int)Int == Int)
135     Возвращает dwarf::DW_FORM_data4
137 Возвращает dwarf::DW_FORM_data8
```

<a id="sym-1918138"></a>

## llvm::DIEInteger::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 140 · function

```
uint64_t llvm::DIEInteger::getValue() const
```

AST · строки 140–140

```
140 Возвращает Integer
```

<a id="sym-1918139"></a>

## llvm::DIEInteger::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 141 · function

```
void llvm::DIEInteger::setValue(uint64_t Val)
```

Выполняет присваивание Integer из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в Integer значение Val
```

<a id="sym-1918140"></a>

## llvm::DIEInteger::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 143 · prototype

```
void llvm::DIEInteger::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918141"></a>

## llvm::DIEInteger::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 144 · prototype

```
unsigned llvm::DIEInteger::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918142"></a>

## llvm::DIEInteger::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 147 · prototype

```
void llvm::DIEInteger::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918143"></a>

## llvm::DIEExpr::DIEExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 158 · function

```
llvm::DIEExpr::DIEExpr(const MCExpr * E)
```

AST · строки 158–158

```
158 Инициализирует — : Expr(E)
158 Пустое тело функции.
```

<a id="sym-1918144"></a>

## llvm::DIEExpr::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 162 · function

```
const MCExpr * llvm::DIEExpr::getValue() const
```

AST · строки 162–162

```
162 Возвращает Expr
```

<a id="sym-1918145"></a>

## llvm::DIEExpr::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 164 · prototype

```
void llvm::DIEExpr::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918146"></a>

## llvm::DIEExpr::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 165 · prototype

```
unsigned llvm::DIEExpr::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918147"></a>

## llvm::DIEExpr::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 168 · prototype

```
void llvm::DIEExpr::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918148"></a>

## llvm::DIELabel::DIELabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 179 · function

```
llvm::DIELabel::DIELabel(const MCSymbol * L)
```

AST · строки 179–179

```
179 Инициализирует — : Label(L)
179 Пустое тело функции.
```

<a id="sym-1918149"></a>

## llvm::DIELabel::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 183 · function

```
const MCSymbol * llvm::DIELabel::getValue() const
```

AST · строки 183–183

```
183 Возвращает Label
```

<a id="sym-1918150"></a>

## llvm::DIELabel::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 185 · prototype

```
void llvm::DIELabel::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918151"></a>

## llvm::DIELabel::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 186 · prototype

```
unsigned llvm::DIELabel::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918152"></a>

## llvm::DIELabel::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 189 · prototype

```
void llvm::DIELabel::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918153"></a>

## llvm::DIEDelta::DIEDelta

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 201 · function

```
llvm::DIEDelta::DIEDelta(const MCSymbol * Hi,const MCSymbol * Lo)
```

AST · строки 201–201

```
201 Инициализирует — : LabelHi(Hi), LabelLo(Lo)
201 Пустое тело функции.
```

<a id="sym-1918154"></a>

## llvm::DIEDelta::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 203 · prototype

```
void llvm::DIEDelta::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918155"></a>

## llvm::DIEDelta::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 204 · prototype

```
unsigned llvm::DIEDelta::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918156"></a>

## llvm::DIEDelta::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 207 · prototype

```
void llvm::DIEDelta::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918157"></a>

## llvm::DIEString::DIEString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 218 · function

```
llvm::DIEString::DIEString(DwarfStringPoolEntryRef S)
```

AST · строки 218–218

```
218 Инициализирует — : S(S)
218 Пустое тело функции.
```

<a id="sym-1918158"></a>

## llvm::DIEString::getString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 221 · function

```
StringRef llvm::DIEString::getString() const
```

Возвращает результат S.getString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает S.getString()
```

<a id="sym-1918159"></a>

## llvm::DIEString::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 223 · prototype

```
void llvm::DIEString::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918160"></a>

## llvm::DIEString::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 224 · prototype

```
unsigned llvm::DIEString::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918161"></a>

## llvm::DIEString::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 227 · prototype

```
void llvm::DIEString::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918162"></a>

## llvm::DIEEntry::DIEEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 239 · prototype

```
llvm::DIEEntry::DIEEntry()
```

Явное объявление · строки 239–239

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1918163"></a>

## llvm::DIEEntry::DIEEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 242 · function

```
llvm::DIEEntry::DIEEntry(DIE & E)
```

AST · строки 242–242

```
242 Инициализирует — : Entry(&E)
242 Пустое тело функции.
```

<a id="sym-1918164"></a>

## llvm::DIEEntry::getEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 244 · function

```
DIE & llvm::DIEEntry::getEntry() const
```

Границы Ctags · строки 244–244

```
244 Возвращает *Entry
```

<a id="sym-1918165"></a>

## llvm::DIEEntry::getRefAddrSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 247 · prototype

```
unsigned llvm::DIEEntry::getRefAddrSize(const AsmPrinter * AP)
```

Комментарий исходника

```
Returns size of a ref_addr entry.
```

<a id="sym-1918166"></a>

## llvm::DIEEntry::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 249 · prototype

```
void llvm::DIEEntry::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918167"></a>

## llvm::DIEEntry::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 250 · function

```
unsigned llvm::DIEEntry::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

AST · строки 250–253

```
251 Возвращает Form == dwarf::DW_FORM_ref_addr ? getRefAddrSize(AP) : sizeof(int32_t)
```

<a id="sym-1918168"></a>

## llvm::DIEEntry::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 256 · prototype

```
void llvm::DIEEntry::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918169"></a>

## llvm::DIETypeSignature::DIETypeSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 265 · prototype

```
llvm::DIETypeSignature::DIETypeSignature()
```

Явное объявление · строки 265–265

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1918170"></a>

## llvm::DIETypeSignature::DIETypeSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 268 · function

```
llvm::DIETypeSignature::DIETypeSignature(const DwarfTypeUnit & Unit)
```

AST · строки 268–268

```
268 Инициализирует — : Unit(&Unit)
268 Пустое тело функции.
```

<a id="sym-1918171"></a>

## llvm::DIETypeSignature::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 270 · prototype

```
void llvm::DIETypeSignature::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918172"></a>

## llvm::DIETypeSignature::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 271 · function

```
unsigned llvm::DIETypeSignature::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

AST · строки 271–274

```
272 Вызывает assert(Form == dwarf::DW_FORM_ref_sig8)
273 Возвращает 8
```

<a id="sym-1918173"></a>

## llvm::DIETypeSignature::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 277 · prototype

```
void llvm::DIETypeSignature::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918174"></a>

## llvm::DIELocList::DIELocList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 290 · function

```
llvm::DIELocList::DIELocList(size_t I)
```

AST · строки 290–290

```
290 Инициализирует — : Index(I)
290 Пустое тело функции.
```

<a id="sym-1918175"></a>

## llvm::DIELocList::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 293 · function

```
size_t llvm::DIELocList::getValue() const
```

AST · строки 293–293

```
293 Возвращает Index
```

<a id="sym-1918176"></a>

## llvm::DIELocList::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 295 · prototype

```
void llvm::DIELocList::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918177"></a>

## llvm::DIELocList::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 296 · prototype

```
unsigned llvm::DIELocList::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918178"></a>

## llvm::DIELocList::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 299 · prototype

```
void llvm::DIELocList::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918179"></a>

## llvm::DIEValue::construct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 338 · function

```
void llvm::DIEValue::construct(T V)
```

AST · строки 338–343

```
339 Операция — static_assert(std::is_standard_layout<T>::value || std::is_pointer<T>::value, "Expected standard layout or pointer");
342 Операция — new (reinterpret_cast<void *>(Val.buffer)) T(V)
```

<a id="sym-1918180"></a>

## llvm::DIEValue::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 345 · function

```
T * llvm::DIEValue::get()
```

AST · строки 345–345

```
345 Возвращает reinterpret_cast<T *>(Val.buffer)
```

<a id="sym-1918181"></a>

## llvm::DIEValue::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 346 · function

```
const T * llvm::DIEValue::get() const
```

AST · строки 346–348

```
347 Возвращает reinterpret_cast<const T *>(Val.buffer)
```

<a id="sym-1918182"></a>

## llvm::DIEValue::destruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 349 · function

```
void llvm::DIEValue::destruct()
```

AST · строки 349–349

```
349 Вызывает get<T>()->~T()
```

<a id="sym-1918183"></a>

## llvm::DIEValue::destroyVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 356 · function

```
void llvm::DIEValue::destroyVal()
```

AST · строки 356–370

```
357 Выбор ветви — switch (Ty)
358   Ветка isNone
359     Завершает вызов без значения
360   Операция — #define HANDLE_DIEVALUE_SMALL(T) \ case is##T: \ destruct<DIE##T>();
363   Завершает вызов без значения
364   Операция — #define HANDLE_DIEVALUE_LARGE(T) \ case is##T: \ destruct<const DIE##T *>();
367   Завершает вызов без значения
368   Операция — #include "llvm/CodeGen/DIEValue.def"
```

<a id="sym-1918184"></a>

## llvm::DIEValue::copyVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 377 · function

```
void llvm::DIEValue::copyVal(const DIEValue & X)
```

AST · строки 377–391

```
378 Выбор ветви — switch (Ty)
379   Ветка isNone
380     Завершает вызов без значения
381   Операция — #define HANDLE_DIEVALUE_SMALL(T) \ case is##T: \ construct<DIE##T>(*X.get<DIE##T>()); \ return;
385   Операция — #define HANDLE_DIEVALUE_LARGE(T) \ case is##T: \ construct<const DIE##T *>(*X.get<const DIE##T *>()); \ return;
389   Операция — #include "llvm/CodeGen/DIEValue.def"
```

<a id="sym-1918185"></a>

## llvm::DIEValue::DIEValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 394 · prototype

```
llvm::DIEValue::DIEValue()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1918186"></a>

## llvm::DIEValue::DIEValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 395 · function

```
llvm::DIEValue::DIEValue(const DIEValue & X)
```

AST · строки 395–397

```
395 Инициализирует — : Ty(X.Ty), Attribute(X.Attribute), Form(X.Form)
396 Вызывает copyVal(X)
```

<a id="sym-1918187"></a>

## llvm::DIEValue::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 398 · function

```
DIEValue & llvm::DIEValue::operator =(const DIEValue & X)
```

Границы Ctags · строки 398–405

```
399 Вызывает destroyVal()
400 Записывает в Ty значение X.Ty
401 Записывает в Attribute значение X.Attribute
402 Записывает в Form значение X.Form
403 Вызывает copyVal(X)
404 Возвращает *this
```

<a id="sym-1918188"></a>

## llvm::DIEValue::~DIEValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 406 · function

```
llvm::DIEValue::~DIEValue()
```

Передаёт управление destroyVal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 406–406

```
406 Вызывает destroyVal()
```

<a id="sym-1918189"></a>

## llvm::DIEValue::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 422 · function

```
Type llvm::DIEValue::getType() const
```

AST · строки 422–422

```
422 Возвращает Ty
```

<a id="sym-1918190"></a>

## llvm::DIEValue::getAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 423 · function

```
dwarf::Attribute llvm::DIEValue::getAttribute() const
```

AST · строки 423–423

```
423 Возвращает Attribute
```

<a id="sym-1918191"></a>

## llvm::DIEValue::getForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 424 · function

```
dwarf::Form llvm::DIEValue::getForm() const
```

AST · строки 424–424

```
424 Возвращает Form
```

<a id="sym-1918192"></a>

## llvm::DIEValue::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 425 · function

```
llvm::DIEValue::operator bool() const
```

Границы Ctags · строки 425–425

```
425 Возвращает Ty
```

<a id="sym-1918193"></a>

## llvm::DIEValue::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 441 · prototype

```
void llvm::DIEValue::EmitValue(const AsmPrinter * AP) const
```

Комментарий исходника

```
EmitValue - Emit value via the Dwarf writer.
```

<a id="sym-1918194"></a>

## llvm::DIEValue::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 445 · prototype

```
unsigned llvm::DIEValue::SizeOf(const AsmPrinter * AP) const
```

Комментарий исходника

```
SizeOf - Return the size of a value in bytes.
```

<a id="sym-1918195"></a>

## llvm::DIEValue::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 448 · prototype

```
void llvm::DIEValue::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918196"></a>

## llvm::DIEValue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 449 · prototype

```
void llvm::DIEValue::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918197"></a>

## llvm::IntrusiveBackListNode::IntrusiveBackListNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 455 · function

```
llvm::IntrusiveBackListNode::IntrusiveBackListNode()
```

AST · строки 455–455

```
455 Инициализирует — : Next(this, true)
455 Пустое тело функции.
```

<a id="sym-1918198"></a>

## llvm::IntrusiveBackListNode::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 457 · function

```
IntrusiveBackListNode * llvm::IntrusiveBackListNode::getNext() const
```

AST · строки 457–459

```
458 Возвращает Next.getInt() ? nullptr : Next.getPointer()
```

<a id="sym-1918199"></a>

## llvm::IntrusiveBackListBase::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 466 · function

```
bool llvm::IntrusiveBackListBase::empty() const
```

Возвращает результат применения оператора ! к Last.

AST · строки 466–466

```
466 Возвращает !Last
```

<a id="sym-1918200"></a>

## llvm::IntrusiveBackListBase::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 467 · function

```
void llvm::IntrusiveBackListBase::push_back(Node & N)
```

AST · строки 467–476

```
468 Вызывает assert(N.Next.getPointer() == &N && "Expected unlinked node")
469 Вызывает assert(N.Next.getInt() && "Expected unlinked node")
471 Если (Last)
472   Записывает в N.Next значение Last->Next
473   Вызывает Last->Next.setPointerAndInt(&N, false)
475 Записывает в Last значение &N
```

<a id="sym-1918201"></a>

## llvm::IntrusiveBackList::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 482 · function

```
void llvm::IntrusiveBackList::push_back(T & N)
```

Передаёт управление IntrusiveBackListBase::push_back с аргументами N. Сам вызов записан как отдельная инструкция.

AST · строки 482–482

```
482 Вызывает IntrusiveBackListBase::push_back(N)
```

<a id="sym-1918202"></a>

## llvm::IntrusiveBackList::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 483 · function

```
T & llvm::IntrusiveBackList::back()
```

Границы Ctags · строки 483–483

```
483 Возвращает *static_cast<T *>(Last)
```

<a id="sym-1918203"></a>

## llvm::IntrusiveBackList::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 484 · function

```
const T & llvm::IntrusiveBackList::back() const
```

Границы Ctags · строки 484–484

```
484 Возвращает *static_cast<T *>(Last)
```

<a id="sym-1918204"></a>

## llvm::IntrusiveBackList::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 493 · prototype

```
llvm::IntrusiveBackList::iterator::iterator()
```

Явное объявление · строки 493–493

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1918205"></a>

## llvm::IntrusiveBackList::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 494 · function

```
llvm::IntrusiveBackList::iterator::iterator(T * N)
```

AST · строки 494–494

```
494 Инициализирует — : N(N)
494 Пустое тело функции.
```

<a id="sym-1918206"></a>

## llvm::IntrusiveBackList::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 496 · function

```
iterator & llvm::IntrusiveBackList::iterator::operator ++()
```

Границы Ctags · строки 496–499

```
497 Записывает в N значение N->getNext()
498 Возвращает *this
```

<a id="sym-1918207"></a>

## llvm::IntrusiveBackList::iterator::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 501 · function

```
llvm::IntrusiveBackList::iterator::operator bool() const
```

Границы Ctags · строки 501–501

```
501 Возвращает N
```

<a id="sym-1918208"></a>

## llvm::IntrusiveBackList::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 502 · function

```
T & llvm::IntrusiveBackList::iterator::operator *() const
```

Границы Ctags · строки 502–502

```
502 Возвращает *static_cast<T *>(N)
```

<a id="sym-1918209"></a>

## llvm::IntrusiveBackList::iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 504 · function

```
bool llvm::IntrusiveBackList::iterator::operator ==(const iterator & X) const
```

Результат определяет оператор == для левого операнда N и правого операнда X.N.

AST · строки 504–504

```
504 Возвращает N == X.N
```

<a id="sym-1918210"></a>

## llvm::IntrusiveBackList::iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 505 · function

```
bool llvm::IntrusiveBackList::iterator::operator !=(const iterator & X) const
```

Результат определяет оператор != для левого операнда N и правого операнда X.N.

AST · строки 505–505

```
505 Возвращает N != X.N
```

<a id="sym-1918211"></a>

## llvm::IntrusiveBackList::const_iterator::const_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 514 · prototype

```
llvm::IntrusiveBackList::const_iterator::const_iterator()
```

Явное объявление · строки 514–514

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1918212"></a>

## llvm::IntrusiveBackList::const_iterator::const_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 516 · function

```
llvm::IntrusiveBackList::const_iterator::const_iterator(typename IntrusiveBackList<T>::iterator X)
```

AST · строки 516–516

```
516 Инициализирует — : N(X.N)
516 Пустое тело функции.
```

<a id="sym-1918213"></a>

## llvm::IntrusiveBackList::const_iterator::const_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 517 · function

```
llvm::IntrusiveBackList::const_iterator::const_iterator(const T * N)
```

AST · строки 517–517

```
517 Инициализирует — : N(N)
517 Пустое тело функции.
```

<a id="sym-1918214"></a>

## llvm::IntrusiveBackList::const_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 519 · function

```
const_iterator & llvm::IntrusiveBackList::const_iterator::operator ++()
```

Границы Ctags · строки 519–522

```
520 Записывает в N значение N->getNext()
521 Возвращает *this
```

<a id="sym-1918215"></a>

## llvm::IntrusiveBackList::const_iterator::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 524 · function

```
llvm::IntrusiveBackList::const_iterator::operator bool() const
```

Границы Ctags · строки 524–524

```
524 Возвращает N
```

<a id="sym-1918216"></a>

## llvm::IntrusiveBackList::const_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 525 · function

```
const T & llvm::IntrusiveBackList::const_iterator::operator *() const
```

Границы Ctags · строки 525–525

```
525 Возвращает *static_cast<const T *>(N)
```

<a id="sym-1918217"></a>

## llvm::IntrusiveBackList::const_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 527 · function

```
bool llvm::IntrusiveBackList::const_iterator::operator ==(const const_iterator & X) const
```

Результат определяет оператор == для левого операнда N и правого операнда X.N.

AST · строки 527–527

```
527 Возвращает N == X.N
```

<a id="sym-1918218"></a>

## llvm::IntrusiveBackList::const_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 528 · function

```
bool llvm::IntrusiveBackList::const_iterator::operator !=(const const_iterator & X) const
```

Результат определяет оператор != для левого операнда N и правого операнда X.N.

AST · строки 528–528

```
528 Возвращает N != X.N
```

<a id="sym-1918219"></a>

## llvm::IntrusiveBackList::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 531 · function

```
iterator llvm::IntrusiveBackList::begin()
```

AST · строки 531–533

```
532 Возвращает Last ? iterator(static_cast<T *>(Last->Next.getPointer())) : end()
```

<a id="sym-1918220"></a>

## llvm::IntrusiveBackList::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 534 · function

```
const_iterator llvm::IntrusiveBackList::begin() const
```

AST · строки 534–536

```
535 Возвращает const_cast<IntrusiveBackList *>(this)->begin()
```

<a id="sym-1918221"></a>

## llvm::IntrusiveBackList::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 537 · function

```
iterator llvm::IntrusiveBackList::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает iterator()
```

<a id="sym-1918222"></a>

## llvm::IntrusiveBackList::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 538 · function

```
const_iterator llvm::IntrusiveBackList::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–538

```
538 Возвращает const_iterator()
```

<a id="sym-1918223"></a>

## llvm::IntrusiveBackList::toIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 540 · function

```
iterator llvm::IntrusiveBackList::toIterator(T & N)
```

Возвращает результат iterator с аргументами &N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–540

```
540 Возвращает iterator(&N)
```

<a id="sym-1918224"></a>

## llvm::IntrusiveBackList::toIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 541 · function

```
const_iterator llvm::IntrusiveBackList::toIterator(const T & N)
```

Возвращает результат const_iterator с аргументами &N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–541

```
541 Возвращает const_iterator(&N)
```

<a id="sym-1918225"></a>

## llvm::DIEValueList::Node::Node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 562 · function

```
llvm::DIEValueList::Node::Node(DIEValue V)
```

AST · строки 562–562

```
562 Инициализирует — : V(V)
562 Пустое тело функции.
```

<a id="sym-1918226"></a>

## llvm::DIEValueList::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 569 · function

```
bool llvm::DIEValueList::empty() const
```

Возвращает результат List.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает List.empty()
```

<a id="sym-1918227"></a>

## llvm::DIEValueList::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 581 · prototype

```
llvm::DIEValueList::iterator::iterator()
```

Явное объявление · строки 581–581

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1918228"></a>

## llvm::DIEValueList::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 582 · function

```
llvm::DIEValueList::iterator::iterator(ListTy::iterator X)
```

AST · строки 582–582

```
582 Инициализирует — : iterator_adaptor(X)
582 Пустое тело функции.
```

<a id="sym-1918229"></a>

## llvm::DIEValueList::iterator::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 584 · function

```
llvm::DIEValueList::iterator::operator bool() const
```

Границы Ctags · строки 584–584

```
584 Возвращает bool(wrapped())
```

<a id="sym-1918230"></a>

## llvm::DIEValueList::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 585 · function

```
DIEValue & llvm::DIEValueList::iterator::operator *() const
```

Границы Ctags · строки 585–585

```
585 Возвращает wrapped()->V
```

<a id="sym-1918231"></a>

## llvm::DIEValueList::const_iterator::const_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 597 · prototype

```
llvm::DIEValueList::const_iterator::const_iterator()
```

Явное объявление · строки 597–597

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1918232"></a>

## llvm::DIEValueList::const_iterator::const_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 598 · function

```
llvm::DIEValueList::const_iterator::const_iterator(DIEValueList::iterator X)
```

AST · строки 598–598

```
598 Инициализирует — : iterator_adaptor(X.wrapped())
598 Пустое тело функции.
```

<a id="sym-1918233"></a>

## llvm::DIEValueList::const_iterator::const_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 599 · function

```
llvm::DIEValueList::const_iterator::const_iterator(ListTy::const_iterator X)
```

AST · строки 599–599

```
599 Инициализирует — : iterator_adaptor(X)
599 Пустое тело функции.
```

<a id="sym-1918234"></a>

## llvm::DIEValueList::const_iterator::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 601 · function

```
llvm::DIEValueList::const_iterator::operator bool() const
```

Границы Ctags · строки 601–601

```
601 Возвращает bool(wrapped())
```

<a id="sym-1918235"></a>

## llvm::DIEValueList::const_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 602 · function

```
const DIEValue & llvm::DIEValueList::const_iterator::operator *() const
```

Границы Ctags · строки 602–602

```
602 Возвращает wrapped()->V
```

<a id="sym-1918236"></a>

## llvm::DIEValueList::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 605 · function

```
iterator llvm::DIEValueList::insert(BumpPtrAllocator & Alloc,DIEValue V)
```

AST · строки 605–608

```
606 Вызывает List.push_back(*new (Alloc) Node(V))
607 Возвращает iterator(ListTy::toIterator(List.back()))
```

<a id="sym-1918237"></a>

## llvm::DIEValueList::emplace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 610 · function

```
iterator llvm::DIEValueList::emplace(BumpPtrAllocator & Alloc,Ts &&...Args)
```

AST · строки 610–612

```
611 Возвращает insert(Alloc, DIEValue(std::forward<Ts>(Args)...))
```

<a id="sym-1918238"></a>

## llvm::DIEValueList::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 614 · function

```
iterator llvm::DIEValueList::begin()
```

AST · строки 614–614

```
614 Возвращает iterator(List.begin())
```

<a id="sym-1918239"></a>

## llvm::DIEValueList::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 615 · function

```
iterator llvm::DIEValueList::end()
```

AST · строки 615–615

```
615 Возвращает iterator(List.end())
```

<a id="sym-1918240"></a>

## llvm::DIEValueList::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 616 · function

```
const_iterator llvm::DIEValueList::begin() const
```

AST · строки 616–616

```
616 Возвращает const_iterator(List.begin())
```

<a id="sym-1918241"></a>

## llvm::DIEValueList::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 617 · function

```
const_iterator llvm::DIEValueList::end() const
```

AST · строки 617–617

```
617 Возвращает const_iterator(List.end())
```

<a id="sym-1918242"></a>

## llvm::DIE::DIE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 651 · function

```
llvm::DIE::DIE()
```

AST · строки 651–651

```
651 Инициализирует — : Offset(0), Size(0)
651 Пустое тело функции.
```

<a id="sym-1918243"></a>

## llvm::DIE::DIE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 654 · function

```
llvm::DIE::DIE(dwarf::Tag Tag)
```

AST · строки 654–654

```
654 Инициализирует — : Offset(0), Size(0), Tag(Tag)
654 Пустое тело функции.
```

<a id="sym-1918244"></a>

## llvm::DIE::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 657 · function

```
DIE * llvm::DIE::get(BumpPtrAllocator & Alloc,dwarf::Tag Tag)
```

AST · строки 657–659

```
658 Возвращает new (Alloc) DIE(Tag)
```

<a id="sym-1918245"></a>

## llvm::DIE::getAbbrevNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 662 · function

```
unsigned llvm::DIE::getAbbrevNumber() const
```

AST · строки 662–662

```
662 Возвращает AbbrevNumber
```

<a id="sym-1918246"></a>

## llvm::DIE::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 663 · function

```
dwarf::Tag llvm::DIE::getTag() const
```

AST · строки 663–663

```
663 Возвращает Tag
```

<a id="sym-1918247"></a>

## llvm::DIE::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 664 · function

```
unsigned llvm::DIE::getOffset() const
```

AST · строки 664–664

```
664 Возвращает Offset
```

<a id="sym-1918248"></a>

## llvm::DIE::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 665 · function

```
unsigned llvm::DIE::getSize() const
```

AST · строки 665–665

```
665 Возвращает Size
```

<a id="sym-1918249"></a>

## llvm::DIE::hasChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 666 · function

```
bool llvm::DIE::hasChildren() const
```

AST · строки 666–666

```
666 Возвращает !Children.empty()
```

<a id="sym-1918250"></a>

## llvm::DIE::children

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 673 · function

```
child_range llvm::DIE::children()
```

AST · строки 673–675

```
674 Возвращает llvm::make_range(Children.begin(), Children.end())
```

<a id="sym-1918251"></a>

## llvm::DIE::children

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 676 · function

```
const_child_range llvm::DIE::children() const
```

AST · строки 676–678

```
677 Возвращает llvm::make_range(Children.begin(), Children.end())
```

<a id="sym-1918252"></a>

## llvm::DIE::values

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 683 · function

```
value_range llvm::DIE::values()
```

AST · строки 683–685

```
684 Возвращает llvm::make_range(Values.begin(), Values.end())
```

<a id="sym-1918253"></a>

## llvm::DIE::values

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 690 · function

```
const_value_range llvm::DIE::values() const
```

AST · строки 690–692

```
691 Возвращает llvm::make_range(Values.begin(), Values.end())
```

<a id="sym-1918254"></a>

## llvm::DIE::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 694 · function

```
DIE * llvm::DIE::getParent() const
```

AST · строки 694–694

```
694 Возвращает Parent
```

<a id="sym-1918255"></a>

## llvm::DIE::generateAbbrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 700 · prototype

```
DIEAbbrev llvm::DIE::generateAbbrev() const
```

Комментарий исходника

```
Generate the abbreviation for this DIE.

Calculate the abbreviation for this, which should be uniqued and
eventually used to call \a setAbbrevNumber().
```

<a id="sym-1918256"></a>

## llvm::DIE::setAbbrevNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 703 · function

```
void llvm::DIE::setAbbrevNumber(unsigned I)
```

Выполняет присваивание AbbrevNumber из I. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 703–703

```
703 Записывает в AbbrevNumber значение I
```

<a id="sym-1918257"></a>

## llvm::DIE::getUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 707 · prototype

```
const DIE * llvm::DIE::getUnit() const
```

Комментарий исходника

```
Climb up the parent chain to get the compile or type unit DIE this DIE
belongs to.
```

<a id="sym-1918258"></a>

## llvm::DIE::getUnitOrNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 710 · prototype

```
const DIE * llvm::DIE::getUnitOrNull() const
```

Комментарий исходника

```
Similar to getUnit, returns null when DIE is not added to an
owner yet.
```

<a id="sym-1918259"></a>

## llvm::DIE::setOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 711 · function

```
void llvm::DIE::setOffset(unsigned O)
```

Выполняет присваивание Offset из O. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 711–711

```
711 Записывает в Offset значение O
```

<a id="sym-1918260"></a>

## llvm::DIE::setSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 712 · function

```
void llvm::DIE::setSize(unsigned S)
```

Выполняет присваивание Size из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 712–712

```
712 Записывает в Size значение S
```

<a id="sym-1918261"></a>

## llvm::DIE::addValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 716 · function

```
value_iterator llvm::DIE::addValue(BumpPtrAllocator & Alloc,DIEValue Value)
```

Возвращает результат Values.insert с аргументами Alloc, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–718

```
717 Возвращает Values.insert(Alloc, Value)
```

<a id="sym-1918262"></a>

## llvm::DIE::addValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 720 · function

```
value_iterator llvm::DIE::addValue(BumpPtrAllocator & Alloc,dwarf::Attribute Attribute,dwarf::Form Form,T && Value)
```

AST · строки 720–723

```
722 Возвращает Values.emplace(Alloc, Attribute, Form, std::forward<T>(Value))
```

<a id="sym-1918263"></a>

## llvm::DIE::addChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 726 · function

```
DIE & llvm::DIE::addChild(DIE * Child)
```

Границы Ctags · строки 726–731

```
727 Вызывает assert(!Child->getParent() && "Child should be orphaned")
728 Записывает в Child->Parent значение this
729 Вызывает Children.push_back(*Child)
730 Возвращает Children.back()
```

<a id="sym-1918264"></a>

## llvm::DIE::findAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 737 · prototype

```
DIEValue llvm::DIE::findAttribute(dwarf::Attribute Attribute) const
```

Комментарий исходника

```
Find a value in the DIE with the attribute given.

Returns a default-constructed DIEValue (where \a DIEValue::getType()
gives \a DIEValue::isNone) if no such attribute exists.
```

<a id="sym-1918265"></a>

## llvm::DIE::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 740 · prototype

```
void llvm::DIE::print(raw_ostream & O,unsigned IndentCount=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918266"></a>

## llvm::DIE::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 741 · prototype

```
void llvm::DIE::dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918267"></a>

## llvm::DIELoc::DIELoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 752 · function

```
llvm::DIELoc::DIELoc()
```

AST · строки 752–752

```
752 Инициализирует — : Size(0)
752 Пустое тело функции.
```

<a id="sym-1918268"></a>

## llvm::DIELoc::ComputeSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 756 · prototype

```
unsigned llvm::DIELoc::ComputeSize(const AsmPrinter * AP) const
```

Комментарий исходника

```
ComputeSize - Calculate the size of the location expression.
```

<a id="sym-1918269"></a>

## llvm::DIELoc::BestForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 760 · function

```
dwarf::Form llvm::DIELoc::BestForm(unsigned DwarfVersion) const
```

AST · строки 760–771

```
761 Если (DwarfVersion > 3)
762   Возвращает dwarf::DW_FORM_exprloc
764 Если ((unsigned char)Size == Size)
765   Возвращает dwarf::DW_FORM_block1
766 Если ((unsigned short)Size == Size)
767   Возвращает dwarf::DW_FORM_block2
768 Если ((unsigned int)Size == Size)
769   Возвращает dwarf::DW_FORM_block4
770 Возвращает dwarf::DW_FORM_block
```

<a id="sym-1918270"></a>

## llvm::DIELoc::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 773 · prototype

```
void llvm::DIELoc::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918271"></a>

## llvm::DIELoc::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 774 · prototype

```
unsigned llvm::DIELoc::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918272"></a>

## llvm::DIELoc::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 777 · prototype

```
void llvm::DIELoc::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918273"></a>

## llvm::DIEBlock::DIEBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 788 · function

```
llvm::DIEBlock::DIEBlock()
```

AST · строки 788–788

```
788 Инициализирует — : Size(0)
788 Пустое тело функции.
```

<a id="sym-1918274"></a>

## llvm::DIEBlock::ComputeSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 792 · prototype

```
unsigned llvm::DIEBlock::ComputeSize(const AsmPrinter * AP) const
```

Комментарий исходника

```
ComputeSize - Calculate the size of the location expression.
```

<a id="sym-1918275"></a>

## llvm::DIEBlock::BestForm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 796 · function

```
dwarf::Form llvm::DIEBlock::BestForm() const
```

AST · строки 796–804

```
797 Если ((unsigned char)Size == Size)
798   Возвращает dwarf::DW_FORM_block1
799 Если ((unsigned short)Size == Size)
800   Возвращает dwarf::DW_FORM_block2
801 Если ((unsigned int)Size == Size)
802   Возвращает dwarf::DW_FORM_block4
803 Возвращает dwarf::DW_FORM_block
```

<a id="sym-1918276"></a>

## llvm::DIEBlock::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 806 · prototype

```
void llvm::DIEBlock::EmitValue(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918277"></a>

## llvm::DIEBlock::SizeOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 807 · prototype

```
unsigned llvm::DIEBlock::SizeOf(const AsmPrinter * AP,dwarf::Form Form) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918278"></a>

## llvm::DIEBlock::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DIE.h, строка 810 · prototype

```
void llvm::DIEBlock::print(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918279"></a>

## llvm::DwarfStringPoolEntryRef::DwarfStringPoolEntryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 31 · prototype

```
llvm::DwarfStringPoolEntryRef::DwarfStringPoolEntryRef()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1918280"></a>

## llvm::DwarfStringPoolEntryRef::DwarfStringPoolEntryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 32 · function

```
llvm::DwarfStringPoolEntryRef::DwarfStringPoolEntryRef(const StringMapEntry<DwarfStringPoolEntry> & I)
```

AST · строки 32–34

```
34 Инициализирует — : I(&I)
34 Пустое тело функции.
```

<a id="sym-1918281"></a>

## llvm::DwarfStringPoolEntryRef::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 36 · function

```
llvm::DwarfStringPoolEntryRef::operator bool() const
```

Границы Ctags · строки 36–36

```
36 Возвращает I
```

<a id="sym-1918282"></a>

## llvm::DwarfStringPoolEntryRef::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 37 · function

```
MCSymbol * llvm::DwarfStringPoolEntryRef::getSymbol() const
```

AST · строки 37–40

```
38 Вызывает assert(I->second.Symbol && "No symbol available!")
39 Возвращает I->second.Symbol
```

<a id="sym-1918283"></a>

## llvm::DwarfStringPoolEntryRef::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 41 · function

```
unsigned llvm::DwarfStringPoolEntryRef::getOffset() const
```

AST · строки 41–41

```
41 Возвращает I->second.Offset
```

<a id="sym-1918284"></a>

## llvm::DwarfStringPoolEntryRef::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 42 · function

```
unsigned llvm::DwarfStringPoolEntryRef::getIndex() const
```

AST · строки 42–42

```
42 Возвращает I->second.Index
```

<a id="sym-1918285"></a>

## llvm::DwarfStringPoolEntryRef::getString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 43 · function

```
StringRef llvm::DwarfStringPoolEntryRef::getString() const
```

Возвращает результат I->first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает I->first()
```

<a id="sym-1918286"></a>

## llvm::DwarfStringPoolEntryRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 45 · function

```
bool llvm::DwarfStringPoolEntryRef::operator ==(const DwarfStringPoolEntryRef & X) const
```

Результат определяет оператор == для левого операнда I и правого операнда X.I.

AST · строки 45–45

```
45 Возвращает I == X.I
```

<a id="sym-1918287"></a>

## llvm::DwarfStringPoolEntryRef::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/DwarfStringPoolEntry.h, строка 46 · function

```
bool llvm::DwarfStringPoolEntryRef::operator !=(const DwarfStringPoolEntryRef & X) const
```

Результат определяет оператор != для левого операнда I и правого операнда X.I.

AST · строки 46–46

```
46 Возвращает I != X.I
```

<a id="sym-1918288"></a>

## llvm::EdgeBundles::EdgeBundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/EdgeBundles.h, строка 39 · function

```
llvm::EdgeBundles::EdgeBundles()
```

AST · строки 39–39

```
39 Инициализирует — : MachineFunctionPass(ID)
39 Пустое тело функции.
```

<a id="sym-1918289"></a>

## llvm::EdgeBundles::getBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/EdgeBundles.h, строка 43 · function

```
unsigned llvm::EdgeBundles::getBundle(unsigned N,bool Out) const
```

AST · строки 43–43

```
43 Возвращает EC[2 * N + Out]
```

<a id="sym-1918290"></a>

## llvm::EdgeBundles::getNumBundles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/EdgeBundles.h, строка 46 · function

```
unsigned llvm::EdgeBundles::getNumBundles() const
```

Возвращает результат EC.getNumClasses без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает EC.getNumClasses()
```

<a id="sym-1918291"></a>

## llvm::EdgeBundles::getBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/EdgeBundles.h, строка 49 · function

```
ArrayRef<unsigned> llvm::EdgeBundles::getBlocks(unsigned Bundle) const
```

Возвращает результат индексирования Blocks значением Bundle. Проверка допустимости индекса внутри оператора [] зависит от типа Blocks.

AST · строки 49–49

```
49 Возвращает Blocks[Bundle]
```

<a id="sym-1918292"></a>

## llvm::EdgeBundles::getMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/EdgeBundles.h, строка 52 · function

```
const MachineFunction * llvm::EdgeBundles::getMachineFunction() const
```

AST · строки 52–52

```
52 Возвращает MF
```

<a id="sym-1918293"></a>

## llvm::EdgeBundles::view

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/EdgeBundles.h, строка 55 · prototype

```
void llvm::EdgeBundles::view() const
```

Комментарий исходника

```
view - Visualize the annotated bipartite CFG with Graphviz.
```

<a id="sym-1918294"></a>

## llvm::EdgeBundles::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/EdgeBundles.h, строка 58 · prototype

```
bool llvm::EdgeBundles::runOnMachineFunction(MachineFunction &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918295"></a>

## llvm::EdgeBundles::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/EdgeBundles.h, строка 59 · prototype

```
void llvm::EdgeBundles::getAnalysisUsage(AnalysisUsage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918296"></a>

## llvm::FastISel::ArgListEntry::ArgListEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 45 · function

```
llvm::FastISel::ArgListEntry::ArgListEntry()
```

AST · строки 45–48

```
46 Инициализирует — : Val(nullptr), Ty(nullptr), IsSExt(false), IsZExt(false), IsInReg(false), IsSRet(false), IsNest(false), IsByVal(false), IsInAlloca(false), IsReturned(false), Alignment(0)
48 Пустое тело функции.
```

<a id="sym-1918297"></a>

## llvm::FastISel::ArgListEntry::setAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 52 · prototype

```
void llvm::FastISel::ArgListEntry::setAttributes(ImmutableCallSite * CS,unsigned AttrIdx)
```

Комментарий исходника

```
\brief Set CallLoweringInfo attribute flags based on a call instruction
and called function attributes.
```

<a id="sym-1918298"></a>

## llvm::FastISel::CallLoweringInfo::CallLoweringInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 87 · function

```
llvm::FastISel::CallLoweringInfo::CallLoweringInfo()
```

AST · строки 87–92

```
88 Инициализирует — : RetTy(nullptr), RetSExt(false), RetZExt(false), IsVarArg(false), IsInReg(false), DoesNotReturn(false), IsReturnValueUsed(true), IsTailCall(false), NumFixedArgs(-1), CallConv(CallingConv::C), Callee(nullptr), Symbol(nullptr), CS(nullptr), Call(nullptr), ResultReg(0), NumResultRegs(0), IsPatchPoint(false)
92 Пустое тело функции.
```

<a id="sym-1918299"></a>

## llvm::FastISel::CallLoweringInfo::setCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 94 · function

```
CallLoweringInfo & llvm::FastISel::CallLoweringInfo::setCallee(Type * ResultTy,FunctionType * FuncTy,const Value * Target,ArgListTy && ArgsList,ImmutableCallSite & Call)
```

Границы Ctags · строки 94–114

```
97 Записывает в RetTy значение ResultTy
98 Записывает в Callee значение Target
100 Записывает в IsInReg значение Call.paramHasAttr(0, Attribute::InReg)
101 Записывает в DoesNotReturn значение Call.doesNotReturn()
102 Записывает в IsVarArg значение FuncTy->isVarArg()
103 Записывает в IsReturnValueUsed значение !Call.getInstruction()->use_empty()
104 Записывает в RetSExt значение Call.paramHasAttr(0, Attribute::SExt)
105 Записывает в RetZExt значение Call.paramHasAttr(0, Attribute::ZExt)
107 Записывает в CallConv значение Call.getCallingConv()
108 Записывает в Args значение std::move(ArgsList)
109 Записывает в NumFixedArgs значение FuncTy->getNumParams()
111 Записывает в CS значение &Call
113 Возвращает *this
```

<a id="sym-1918300"></a>

## llvm::FastISel::CallLoweringInfo::setCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 116 · function

```
CallLoweringInfo & llvm::FastISel::CallLoweringInfo::setCallee(Type * ResultTy,FunctionType * FuncTy,MCSymbol * Target,ArgListTy && ArgsList,ImmutableCallSite & Call,unsigned FixedArgs=~0U)
```

Границы Ctags · строки 116–138

```
120 Записывает в RetTy значение ResultTy
121 Записывает в Callee значение Call.getCalledValue()
122 Записывает в Symbol значение Target
124 Записывает в IsInReg значение Call.paramHasAttr(0, Attribute::InReg)
125 Записывает в DoesNotReturn значение Call.doesNotReturn()
126 Записывает в IsVarArg значение FuncTy->isVarArg()
127 Записывает в IsReturnValueUsed значение !Call.getInstruction()->use_empty()
128 Записывает в RetSExt значение Call.paramHasAttr(0, Attribute::SExt)
129 Записывает в RetZExt значение Call.paramHasAttr(0, Attribute::ZExt)
131 Записывает в CallConv значение Call.getCallingConv()
132 Записывает в Args значение std::move(ArgsList)
133 Записывает в NumFixedArgs значение (FixedArgs == ~0U) ? FuncTy->getNumParams() : FixedArgs
135 Записывает в CS значение &Call
137 Возвращает *this
```

<a id="sym-1918301"></a>

## llvm::FastISel::CallLoweringInfo::setCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 140 · function

```
CallLoweringInfo & llvm::FastISel::CallLoweringInfo::setCallee(CallingConv::ID CC,Type * ResultTy,const Value * Target,ArgListTy && ArgsList,unsigned FixedArgs=~0U)
```

Границы Ctags · строки 140–149

```
143 Записывает в RetTy значение ResultTy
144 Записывает в Callee значение Target
145 Записывает в CallConv значение CC
146 Записывает в Args значение std::move(ArgsList)
147 Записывает в NumFixedArgs значение (FixedArgs == ~0U) ? Args.size() : FixedArgs
148 Возвращает *this
```

<a id="sym-1918302"></a>

## llvm::FastISel::CallLoweringInfo::setCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 151 · prototype

```
CallLoweringInfo & llvm::FastISel::CallLoweringInfo::setCallee(const DataLayout & DL,MCContext & Ctx,CallingConv::ID CC,Type * ResultTy,const char * Target,ArgListTy && ArgsList,unsigned FixedArgs=~0U)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918303"></a>

## llvm::FastISel::CallLoweringInfo::setCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 156 · function

```
CallLoweringInfo & llvm::FastISel::CallLoweringInfo::setCallee(CallingConv::ID CC,Type * ResultTy,MCSymbol * Target,ArgListTy && ArgsList,unsigned FixedArgs=~0U)
```

Границы Ctags · строки 156–165

```
159 Записывает в RetTy значение ResultTy
160 Записывает в Symbol значение Target
161 Записывает в CallConv значение CC
162 Записывает в Args значение std::move(ArgsList)
163 Записывает в NumFixedArgs значение (FixedArgs == ~0U) ? Args.size() : FixedArgs
164 Возвращает *this
```

<a id="sym-1918304"></a>

## llvm::FastISel::CallLoweringInfo::setTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 167 · function

```
CallLoweringInfo & llvm::FastISel::CallLoweringInfo::setTailCall(bool Value=true)
```

Границы Ctags · строки 167–170

```
168 Записывает в IsTailCall значение Value
169 Возвращает *this
```

<a id="sym-1918305"></a>

## llvm::FastISel::CallLoweringInfo::setIsPatchPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 172 · function

```
CallLoweringInfo & llvm::FastISel::CallLoweringInfo::setIsPatchPoint(bool Value=true)
```

Границы Ctags · строки 172–175

```
173 Записывает в IsPatchPoint значение Value
174 Возвращает *this
```

<a id="sym-1918306"></a>

## llvm::FastISel::CallLoweringInfo::getArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 177 · function

```
ArgListTy & llvm::FastISel::CallLoweringInfo::getArgs()
```

Границы Ctags · строки 177–177

```
177 Возвращает Args
```

<a id="sym-1918307"></a>

## llvm::FastISel::CallLoweringInfo::clearOuts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 179 · function

```
void llvm::FastISel::CallLoweringInfo::clearOuts()
```

AST · строки 179–183

```
180 Вызывает OutVals.clear()
181 Вызывает OutFlags.clear()
182 Вызывает OutRegs.clear()
```

<a id="sym-1918308"></a>

## llvm::FastISel::CallLoweringInfo::clearIns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 185 · function

```
void llvm::FastISel::CallLoweringInfo::clearIns()
```

AST · строки 185–188

```
186 Вызывает Ins.clear()
187 Вызывает InRegs.clear()
```

<a id="sym-1918309"></a>

## llvm::FastISel::getLastLocalValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 221 · function

```
MachineInstr * llvm::FastISel::getLastLocalValue()
```

AST · строки 221–221

```
221 Возвращает LastLocalValue
```

<a id="sym-1918310"></a>

## llvm::FastISel::setLastLocalValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 225 · function

```
void llvm::FastISel::setLastLocalValue(MachineInstr * I)
```

AST · строки 225–228

```
226 Записывает в EmitStartPt значение I
227 Записывает в LastLocalValue значение I
```

<a id="sym-1918311"></a>

## llvm::FastISel::startNewBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 232 · prototype

```
void llvm::FastISel::startNewBlock()
```

Комментарий исходника

```
\brief Set the current block to which generated machine instructions will
be appended, and clear the local CSE map.
```

<a id="sym-1918312"></a>

## llvm::FastISel::getCurDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 235 · function

```
DebugLoc llvm::FastISel::getCurDebugLoc() const
```

AST · строки 235–235

```
235 Возвращает DbgLoc
```

<a id="sym-1918313"></a>

## llvm::FastISel::lowerArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 240 · prototype

```
bool llvm::FastISel::lowerArguments()
```

Комментарий исходника

```
\brief Do "fast" instruction selection for function arguments and append
the machine instructions to the current block. Returns true when
successful.
```

<a id="sym-1918314"></a>

## llvm::FastISel::selectInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 245 · prototype

```
bool llvm::FastISel::selectInstruction(const Instruction * I)
```

Комментарий исходника

```
\brief Do "fast" instruction selection for the given LLVM IR instruction
and append the generated machine instructions to the current block.
Returns true if selection was successful.
```

<a id="sym-1918315"></a>

## llvm::FastISel::selectOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 250 · prototype

```
bool llvm::FastISel::selectOperator(const User * I,unsigned Opcode)
```

Комментарий исходника

```
\brief Do "fast" instruction selection for the given LLVM IR operator
(Instruction or ConstantExpr), and append generated machine instructions
to the current block. Return true if selection was successful.
```

<a id="sym-1918316"></a>

## llvm::FastISel::getRegForValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 254 · prototype

```
unsigned llvm::FastISel::getRegForValue(const Value * V)
```

Комментарий исходника

```
\brief Create a virtual register and arrange for it to be assigned the
value for the given LLVM value.
```

<a id="sym-1918317"></a>

## llvm::FastISel::lookUpRegForValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 259 · prototype

```
unsigned llvm::FastISel::lookUpRegForValue(const Value * V)
```

Комментарий исходника

```
\brief Look up the value to see if its value is already cached in a
register. It may be defined by instructions across blocks or defined
locally.
```

<a id="sym-1918318"></a>

## llvm::FastISel::getRegForGEPIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 263 · prototype

```
std::pair<unsigned,bool> llvm::FastISel::getRegForGEPIndex(const Value * V)
```

Комментарий исходника

```
\brief This is a wrapper around getRegForValue that also takes care of
truncating or sign-extending the given getelementptr index value.
```

<a id="sym-1918319"></a>

## llvm::FastISel::tryToFoldLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 277 · prototype

```
bool llvm::FastISel::tryToFoldLoad(const LoadInst * LI,const Instruction * FoldInst)
```

Комментарий исходника

```
\brief We're checking to see if we can fold \p LI into \p FoldInst. Note
that we could have a sequence where multiple LLVM IR instructions are
folded into the same machineinstr.  For example we could have:

A: x = load i32 *P
B: y = icmp A, 42
C: br y, ...

In this scenario, \p LI is "A", and \p FoldInst is "C".  We know about "B"
(and any other folded instructions) because it is between A and C.

If we succeed folding, return true.
```

<a id="sym-1918320"></a>

## llvm::FastISel::tryToFoldLoadIntoMI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 285 · function

```
bool llvm::FastISel::tryToFoldLoadIntoMI(MachineInstr *,unsigned,const LoadInst *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 285–288

```
287 Возвращает false
```

<a id="sym-1918321"></a>

## llvm::FastISel::recomputeInsertPt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 292 · prototype

```
void llvm::FastISel::recomputeInsertPt()
```

Комментарий исходника

```
\brief Reset InsertPt to prepare for inserting instructions into the
current block.
```

<a id="sym-1918322"></a>

## llvm::FastISel::removeDeadCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 295 · prototype

```
void llvm::FastISel::removeDeadCode(MachineBasicBlock::iterator I,MachineBasicBlock::iterator E)
```

Комментарий исходника

```
\brief Remove all dead instructions between the I and E.
```

<a id="sym-1918323"></a>

## llvm::FastISel::enterLocalValueArea

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 305 · prototype

```
SavePoint llvm::FastISel::enterLocalValueArea()
```

Комментарий исходника

```
\brief Prepare InsertPt to begin inserting instructions into the local
value area and return the old insert position.
```

<a id="sym-1918324"></a>

## llvm::FastISel::leaveLocalValueArea

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 308 · prototype

```
void llvm::FastISel::leaveLocalValueArea(SavePoint Old)
```

Комментарий исходника

```
\brief Reset InsertPt to the given old insert position.
```

<a id="sym-1918325"></a>

## llvm::FastISel::~FastISel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 310 · prototype

```
llvm::FastISel::~FastISel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918326"></a>

## llvm::FastISel::FastISel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 313 · prototype

```
llvm::FastISel::FastISel(FunctionLoweringInfo & FuncInfo,const TargetLibraryInfo * LibInfo,bool SkipTargetIndependentISel=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918327"></a>

## llvm::FastISel::fastSelectInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 321 · prototype

```
bool llvm::FastISel::fastSelectInstruction(const Instruction * I)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1918328"></a>

## llvm::FastISel::fastLowerArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 325 · prototype

```
bool llvm::FastISel::fastLowerArguments()
```

Комментарий исходника

```
\brief This method is called by target-independent code to do target-
specific argument lowering. It returns true if it was successful.
```

<a id="sym-1918329"></a>

## llvm::FastISel::fastLowerCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 329 · prototype

```
bool llvm::FastISel::fastLowerCall(CallLoweringInfo & CLI)
```

Комментарий исходника

```
\brief This method is called by target-independent code to do target-
specific call lowering. It returns true if it was successful.
```

<a id="sym-1918330"></a>

## llvm::FastISel::fastLowerIntrinsicCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 333 · prototype

```
bool llvm::FastISel::fastLowerIntrinsicCall(const IntrinsicInst * II)
```

Комментарий исходника

```
\brief This method is called by target-independent code to do target-
specific intrinsic lowering. It returns true if it was successful.
```

<a id="sym-1918331"></a>

## llvm::FastISel::fastEmit_

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 337 · prototype

```
unsigned llvm::FastISel::fastEmit_(MVT VT,MVT RetVT,unsigned Opcode)
```

Комментарий исходника

```
\brief This method is called by target-independent code to request that an
instruction with the given type and opcode be emitted.
```

<a id="sym-1918332"></a>

## llvm::FastISel::fastEmit_r

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 341 · prototype

```
unsigned llvm::FastISel::fastEmit_r(MVT VT,MVT RetVT,unsigned Opcode,unsigned Op0,bool Op0IsKill)
```

Комментарий исходника

```
\brief This method is called by target-independent code to request that an
instruction with the given type, opcode, and register operand be emitted.
```

<a id="sym-1918333"></a>

## llvm::FastISel::fastEmit_rr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 346 · prototype

```
unsigned llvm::FastISel::fastEmit_rr(MVT VT,MVT RetVT,unsigned Opcode,unsigned Op0,bool Op0IsKill,unsigned Op1,bool Op1IsKill)
```

Комментарий исходника

```
\brief This method is called by target-independent code to request that an
instruction with the given type, opcode, and register operands be emitted.
```

<a id="sym-1918334"></a>

## llvm::FastISel::fastEmit_ri

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 352 · prototype

```
unsigned llvm::FastISel::fastEmit_ri(MVT VT,MVT RetVT,unsigned Opcode,unsigned Op0,bool Op0IsKill,uint64_t Imm)
```

Комментарий исходника

```
\brief This method is called by target-independent code to request that an
instruction with the given type, opcode, and register and immediate
operands be emitted.
```

<a id="sym-1918335"></a>

## llvm::FastISel::fastEmit_rf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 358 · prototype

```
unsigned llvm::FastISel::fastEmit_rf(MVT VT,MVT RetVT,unsigned Opcode,unsigned Op0,bool Op0IsKill,const ConstantFP * FPImm)
```

Комментарий исходника

```
\brief This method is called by target-independent code to request that an
instruction with the given type, opcode, and register and floating-point
immediate operands be emitted.
```

<a id="sym-1918336"></a>

## llvm::FastISel::fastEmit_rri

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 364 · prototype

```
unsigned llvm::FastISel::fastEmit_rri(MVT VT,MVT RetVT,unsigned Opcode,unsigned Op0,bool Op0IsKill,unsigned Op1,bool Op1IsKill,uint64_t Imm)
```

Комментарий исходника

```
\brief This method is called by target-independent code to request that an
instruction with the given type, opcode, and register and immediate
operands be emitted.
```

<a id="sym-1918337"></a>

## llvm::FastISel::fastEmit_ri_

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 373 · prototype

```
unsigned llvm::FastISel::fastEmit_ri_(MVT VT,unsigned Opcode,unsigned Op0,bool Op0IsKill,uint64_t Imm,MVT ImmType)
```

Комментарий исходника

```
\brief This method is a wrapper of fastEmit_ri.

It first tries to emit an instruction with an immediate operand using
fastEmit_ri.  If that fails, it materializes the immediate into a register
and try fastEmit_rr instead.
```

<a id="sym-1918338"></a>

## llvm::FastISel::fastEmit_i

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 378 · prototype

```
unsigned llvm::FastISel::fastEmit_i(MVT VT,MVT RetVT,unsigned Opcode,uint64_t Imm)
```

Комментарий исходника

```
\brief This method is called by target-independent code to request that an
instruction with the given type, opcode, and immediate operand be emitted.
```

<a id="sym-1918339"></a>

## llvm::FastISel::fastEmit_f

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 383 · prototype

```
unsigned llvm::FastISel::fastEmit_f(MVT VT,MVT RetVT,unsigned Opcode,const ConstantFP * FPImm)
```

Комментарий исходника

```
\brief This method is called by target-independent code to request that an
instruction with the given type, opcode, and floating-point immediate
operand be emitted.
```

<a id="sym-1918340"></a>

## llvm::FastISel::fastEmitInst_

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 388 · prototype

```
unsigned llvm::FastISel::fastEmitInst_(unsigned MachineInstOpcode,const TargetRegisterClass * RC)
```

Комментарий исходника

```
\brief Emit a MachineInstr with no operands and a result register in the
given register class.
```

<a id="sym-1918341"></a>

## llvm::FastISel::fastEmitInst_r

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 393 · prototype

```
unsigned llvm::FastISel::fastEmitInst_r(unsigned MachineInstOpcode,const TargetRegisterClass * RC,unsigned Op0,bool Op0IsKill)
```

Комментарий исходника

```
\brief Emit a MachineInstr with one register operand and a result register
in the given register class.
```

<a id="sym-1918342"></a>

## llvm::FastISel::fastEmitInst_rr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 399 · prototype

```
unsigned llvm::FastISel::fastEmitInst_rr(unsigned MachineInstOpcode,const TargetRegisterClass * RC,unsigned Op0,bool Op0IsKill,unsigned Op1,bool Op1IsKill)
```

Комментарий исходника

```
\brief Emit a MachineInstr with two register operands and a result
register in the given register class.
```

<a id="sym-1918343"></a>

## llvm::FastISel::fastEmitInst_rrr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 405 · prototype

```
unsigned llvm::FastISel::fastEmitInst_rrr(unsigned MachineInstOpcode,const TargetRegisterClass * RC,unsigned Op0,bool Op0IsKill,unsigned Op1,bool Op1IsKill,unsigned Op2,bool Op2IsKill)
```

Комментарий исходника

```
\brief Emit a MachineInstr with three register operands and a result
register in the given register class.
```

<a id="sym-1918344"></a>

## llvm::FastISel::fastEmitInst_ri

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 412 · prototype

```
unsigned llvm::FastISel::fastEmitInst_ri(unsigned MachineInstOpcode,const TargetRegisterClass * RC,unsigned Op0,bool Op0IsKill,uint64_t Imm)
```

Комментарий исходника

```
\brief Emit a MachineInstr with a register operand, an immediate, and a
result register in the given register class.
```

<a id="sym-1918345"></a>

## llvm::FastISel::fastEmitInst_rii

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 418 · prototype

```
unsigned llvm::FastISel::fastEmitInst_rii(unsigned MachineInstOpcode,const TargetRegisterClass * RC,unsigned Op0,bool Op0IsKill,uint64_t Imm1,uint64_t Imm2)
```

Комментарий исходника

```
\brief Emit a MachineInstr with one register operand and two immediate
operands.
```

<a id="sym-1918346"></a>

## llvm::FastISel::fastEmitInst_rf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 424 · prototype

```
unsigned llvm::FastISel::fastEmitInst_rf(unsigned MachineInstOpcode,const TargetRegisterClass * RC,unsigned Op0,bool Op0IsKill,const ConstantFP * FPImm)
```

Комментарий исходника

```
\brief Emit a MachineInstr with two register operands and a result
register in the given register class.
```

<a id="sym-1918347"></a>

## llvm::FastISel::fastEmitInst_rri

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 430 · prototype

```
unsigned llvm::FastISel::fastEmitInst_rri(unsigned MachineInstOpcode,const TargetRegisterClass * RC,unsigned Op0,bool Op0IsKill,unsigned Op1,bool Op1IsKill,uint64_t Imm)
```

Комментарий исходника

```
\brief Emit a MachineInstr with two register operands, an immediate, and a
result register in the given register class.
```

<a id="sym-1918348"></a>

## llvm::FastISel::fastEmitInst_rrii

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 437 · prototype

```
unsigned llvm::FastISel::fastEmitInst_rrii(unsigned MachineInstOpcode,const TargetRegisterClass * RC,unsigned Op0,bool Op0IsKill,unsigned Op1,bool Op1IsKill,uint64_t Imm1,uint64_t Imm2)
```

Комментарий исходника

```
\brief Emit a MachineInstr with two register operands, two immediates
operands, and a result register in the given register class.
```

<a id="sym-1918349"></a>

## llvm::FastISel::fastEmitInst_i

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 444 · prototype

```
unsigned llvm::FastISel::fastEmitInst_i(unsigned MachineInstrOpcode,const TargetRegisterClass * RC,uint64_t Imm)
```

Комментарий исходника

```
\brief Emit a MachineInstr with a single immediate operand, and a result
register in the given register class.
```

<a id="sym-1918350"></a>

## llvm::FastISel::fastEmitInst_ii

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 448 · prototype

```
unsigned llvm::FastISel::fastEmitInst_ii(unsigned MachineInstrOpcode,const TargetRegisterClass * RC,uint64_t Imm1,uint64_t Imm2)
```

Комментарий исходника

```
\brief Emit a MachineInstr with a two immediate operands.
```

<a id="sym-1918351"></a>

## llvm::FastISel::fastEmitInst_extractsubreg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 454 · prototype

```
unsigned llvm::FastISel::fastEmitInst_extractsubreg(MVT RetVT,unsigned Op0,bool Op0IsKill,uint32_t Idx)
```

Комментарий исходника

```
\brief Emit a MachineInstr for an extract_subreg from a specified index of
a superregister to a specified type.
```

<a id="sym-1918352"></a>

## llvm::FastISel::fastEmitZExtFromI1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 459 · prototype

```
unsigned llvm::FastISel::fastEmitZExtFromI1(MVT VT,unsigned Op0,bool Op0IsKill)
```

Комментарий исходника

```
\brief Emit MachineInstrs to compute the value of Op with all but the
least significant bit set to zero.
```

<a id="sym-1918353"></a>

## llvm::FastISel::fastEmitBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 463 · prototype

```
void llvm::FastISel::fastEmitBranch(MachineBasicBlock * MBB,DebugLoc DL)
```

Комментарий исходника

```
\brief Emit an unconditional branch to the given block, unless it is the
immediate (fall-through) successor, and update the CFG.
```

<a id="sym-1918354"></a>

## llvm::FastISel::updateValueMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 472 · prototype

```
void llvm::FastISel::updateValueMap(const Value * I,unsigned Reg,unsigned NumRegs=1)
```

Комментарий исходника

```
\brief Update the value map to include the new mapping for this
instruction, or insert an extra copy to get the result in a previous
determined register.

NOTE: This is only necessary because we might select a block that uses a
value before we select the block that defines the value. It might be
possible to fix this by selecting blocks in reverse postorder.
```

<a id="sym-1918355"></a>

## llvm::FastISel::createResultReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 474 · prototype

```
unsigned llvm::FastISel::createResultReg(const TargetRegisterClass * RC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918356"></a>

## llvm::FastISel::constrainOperandRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 479 · prototype

```
unsigned llvm::FastISel::constrainOperandRegClass(const MCInstrDesc & II,unsigned Op,unsigned OpNum)
```

Комментарий исходника

```
\brief Try to constrain Op so that it is usable by argument OpNum of the
provided MCInstrDesc. If this fails, create a new virtual register in the
correct class and COPY the value there.
```

<a id="sym-1918357"></a>

## llvm::FastISel::fastMaterializeConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 484 · function

```
unsigned llvm::FastISel::fastMaterializeConstant(const Constant * C)
```

AST · строки 484–484

```
484 Возвращает 0
```

<a id="sym-1918358"></a>

## llvm::FastISel::fastMaterializeAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 487 · function

```
unsigned llvm::FastISel::fastMaterializeAlloca(const AllocaInst * C)
```

AST · строки 487–487

```
487 Возвращает 0
```

<a id="sym-1918359"></a>

## llvm::FastISel::fastMaterializeFloatZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 491 · function

```
unsigned llvm::FastISel::fastMaterializeFloatZero(const ConstantFP * CF)
```

AST · строки 491–493

```
492 Возвращает 0
```

<a id="sym-1918360"></a>

## llvm::FastISel::canFoldAddIntoGEP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 502 · prototype

```
bool llvm::FastISel::canFoldAddIntoGEP(const User * GEP,const Value * Add)
```

Комментарий исходника

```
\brief Check if \c Add is an add that can be safely folded into \c GEP.

\c Add can be folded into \c GEP if:
- \c Add is an add,
- \c Add's size matches \c GEP's,
- \c Add is in the same basic block as \c GEP, and
- \c Add has a constant operand.
```

<a id="sym-1918361"></a>

## llvm::FastISel::hasTrivialKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 505 · prototype

```
bool llvm::FastISel::hasTrivialKill(const Value * V)
```

Комментарий исходника

```
\brief Test whether the given value has exactly one use.
```

<a id="sym-1918362"></a>

## llvm::FastISel::createMachineMemOperandFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 508 · prototype

```
MachineMemOperand * llvm::FastISel::createMachineMemOperandFor(const Instruction * I) const
```

Комментарий исходника

```
\brief Create a machine mem operand from the given instruction.
```

<a id="sym-1918363"></a>

## llvm::FastISel::optimizeCmpPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 510 · prototype

```
CmpInst::Predicate llvm::FastISel::optimizeCmpPredicate(const CmpInst * CI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918364"></a>

## llvm::FastISel::lowerCallTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 512 · prototype

```
bool llvm::FastISel::lowerCallTo(const CallInst * CI,MCSymbol * Symbol,unsigned NumArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918365"></a>

## llvm::FastISel::lowerCallTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 513 · prototype

```
bool llvm::FastISel::lowerCallTo(const CallInst * CI,const char * SymbolName,unsigned NumArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918366"></a>

## llvm::FastISel::lowerCallTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 515 · prototype

```
bool llvm::FastISel::lowerCallTo(CallLoweringInfo & CLI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918367"></a>

## llvm::FastISel::isCommutativeIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 517 · function

```
bool llvm::FastISel::isCommutativeIntrinsic(IntrinsicInst const * II)
```

AST · строки 517–527

```
518 Выбор ветви — switch (II->getIntrinsicID())
519   Ветка Intrinsic::sadd_with_overflow
520   Ветка Intrinsic::uadd_with_overflow
521   Ветка Intrinsic::smul_with_overflow
522   Ветка Intrinsic::umul_with_overflow
523     Возвращает true
524   Ветка default
525     Возвращает false
```

<a id="sym-1918368"></a>

## llvm::FastISel::lowerCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 530 · prototype

```
bool llvm::FastISel::lowerCall(const CallInst * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918369"></a>

## llvm::FastISel::selectBinaryOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 533 · prototype

```
bool llvm::FastISel::selectBinaryOp(const User * I,unsigned ISDOpcode)
```

Комментарий исходника

```
\brief Select and emit code for a binary operator instruction, which has
an opcode which directly corresponds to the given ISD opcode.
```

<a id="sym-1918370"></a>

## llvm::FastISel::selectFNeg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 534 · prototype

```
bool llvm::FastISel::selectFNeg(const User * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918371"></a>

## llvm::FastISel::selectGetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 535 · prototype

```
bool llvm::FastISel::selectGetElementPtr(const User * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918372"></a>

## llvm::FastISel::selectStackmap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 536 · prototype

```
bool llvm::FastISel::selectStackmap(const CallInst * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918373"></a>

## llvm::FastISel::selectPatchpoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 537 · prototype

```
bool llvm::FastISel::selectPatchpoint(const CallInst * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918374"></a>

## llvm::FastISel::selectCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 538 · prototype

```
bool llvm::FastISel::selectCall(const User * Call)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918375"></a>

## llvm::FastISel::selectIntrinsicCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 539 · prototype

```
bool llvm::FastISel::selectIntrinsicCall(const IntrinsicInst * II)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918376"></a>

## llvm::FastISel::selectBitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 540 · prototype

```
bool llvm::FastISel::selectBitCast(const User * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918377"></a>

## llvm::FastISel::selectCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 541 · prototype

```
bool llvm::FastISel::selectCast(const User * I,unsigned Opcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918378"></a>

## llvm::FastISel::selectExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 542 · prototype

```
bool llvm::FastISel::selectExtractValue(const User * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918379"></a>

## llvm::FastISel::selectInsertValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 543 · prototype

```
bool llvm::FastISel::selectInsertValue(const User * I)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918380"></a>

## llvm::FastISel::handlePHINodesInSuccessorBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 553 · prototype

```
bool llvm::FastISel::handlePHINodesInSuccessorBlocks(const BasicBlock * LLVMBB)
```

Комментарий исходника

```
\brief Handle PHI nodes in successor blocks.

Emit code to ensure constants are copied into registers when needed.
Remember the virtual registers that need to be added to the Machine PHI
nodes as input.  We cannot just directly add them, because expansion might
result in multiple MBB's for one BB.  As such, the start of the BB might
correspond to a different MBB than the end.
```

<a id="sym-1918381"></a>

## llvm::FastISel::materializeConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 557 · prototype

```
unsigned llvm::FastISel::materializeConstant(const Value * V,MVT VT)
```

Комментарий исходника

```
\brief Helper for materializeRegForValue to materialize a constant in a
target-independent way.
```

<a id="sym-1918382"></a>

## llvm::FastISel::materializeRegForValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 562 · prototype

```
unsigned llvm::FastISel::materializeRegForValue(const Value * V,MVT VT)
```

Комментарий исходника

```
\brief Helper for getRegForVale. This function is called when the value
isn't already available in a register and must be materialized with new
instructions.
```

<a id="sym-1918383"></a>

## llvm::FastISel::flushLocalValueMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 567 · prototype

```
void llvm::FastISel::flushLocalValueMap()
```

Комментарий исходника

```
\brief Clears LocalValueMap and moves the area for the new local variables
to the beginning of the block. It helps to avoid spilling cached variables
across heavy instructions like calls.
```

<a id="sym-1918384"></a>

## llvm::FastISel::addStackMapLiveVars

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 574 · prototype

```
bool llvm::FastISel::addStackMapLiveVars(SmallVectorImpl<MachineOperand> & Ops,const CallInst * CI,unsigned StartIdx)
```

Комментарий исходника

```
\brief Add a stackmap or patchpoint intrinsic call's live variable
operands to a stackmap or patchpoint machine instruction.
```

<a id="sym-1918385"></a>

## llvm::FastISel::lowerCallOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FastISel.h, строка 576 · prototype

```
bool llvm::FastISel::lowerCallOperands(const CallInst * CI,unsigned ArgIdx,unsigned NumArgs,const Value * Callee,bool ForceRetVoidTy,CallLoweringInfo & CLI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918386"></a>

## llvm::FaultMaps::faultTypeToString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 32 · prototype

```
const char * llvm::FaultMaps::faultTypeToString(FaultKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918387"></a>

## llvm::FaultMaps::FaultMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 34 · prototype

```
llvm::FaultMaps::FaultMaps(AsmPrinter & AP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918388"></a>

## llvm::FaultMaps::recordFaultingOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 36 · prototype

```
void llvm::FaultMaps::recordFaultingOp(FaultKind FaultTy,const MCSymbol * HandlerLabel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918389"></a>

## llvm::FaultMaps::serializeToFaultMapSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 37 · prototype

```
void llvm::FaultMaps::serializeToFaultMapSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918390"></a>

## llvm::FaultMaps::FaultInfo::FaultInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 47 · function

```
llvm::FaultMaps::FaultInfo::FaultInfo()
```

AST · строки 47–49

```
48 Инициализирует — : Kind(FaultKindMax), FaultingOffsetExpr(nullptr), HandlerOffsetExpr(nullptr)
49 Пустое тело функции.
```

<a id="sym-1918391"></a>

## llvm::FaultMaps::FaultInfo::FaultInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 51 · function

```
llvm::FaultMaps::FaultInfo::FaultInfo(FaultMaps::FaultKind Kind,const MCExpr * FaultingOffset,const MCExpr * HandlerOffset)
```

AST · строки 51–54

```
53 Инициализирует — : Kind(Kind), FaultingOffsetExpr(FaultingOffset), HandlerOffsetExpr(HandlerOffset)
54 Пустое тело функции.
```

<a id="sym-1918392"></a>

## llvm::FaultMaps::MCSymbolComparator::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 62 · function

```
bool llvm::FaultMaps::MCSymbolComparator::operator ()(const MCSymbol * LHS,const MCSymbol * RHS) const
```

AST · строки 62–64

```
63 Возвращает LHS->getName() < RHS->getName()
```

<a id="sym-1918393"></a>

## llvm::FaultMaps::emitFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 71 · prototype

```
void llvm::FaultMaps::emitFunctionInfo(const MCSymbol * FnLabel,const FunctionFaultInfos & FFI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918394"></a>

## llvm::FaultMapParser::read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 99 · function

```
T llvm::FaultMapParser::read(const uint8_t * P,const uint8_t * E)
```

AST · строки 99–102

```
100 Вызывает assert(P + sizeof(T) <= E && "out of bounds read!")
101 Возвращает support::endian::read<T, support::little, 1>(P)
```

<a id="sym-1918395"></a>

## llvm::FaultMapParser::FunctionFaultInfoAccessor::FunctionFaultInfoAccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 124 · function

```
llvm::FaultMapParser::FunctionFaultInfoAccessor::FunctionFaultInfoAccessor(const uint8_t * P,const uint8_t * E)
```

AST · строки 124–125

```
125 Инициализирует — : P(P), E(E)
125 Пустое тело функции.
```

<a id="sym-1918396"></a>

## llvm::FaultMapParser::FunctionFaultInfoAccessor::getFaultKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 127 · function

```
FaultKindType llvm::FaultMapParser::FunctionFaultInfoAccessor::getFaultKind() const
```

AST · строки 127–129

```
128 Возвращает read<FaultKindType>(P + FaultKindOffset, E)
```

<a id="sym-1918397"></a>

## llvm::FaultMapParser::FunctionFaultInfoAccessor::getFaultingPCOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 131 · function

```
FaultingPCOffsetType llvm::FaultMapParser::FunctionFaultInfoAccessor::getFaultingPCOffset() const
```

AST · строки 131–133

```
132 Возвращает read<FaultingPCOffsetType>(P + FaultingPCOffsetOffset, E)
```

<a id="sym-1918398"></a>

## llvm::FaultMapParser::FunctionFaultInfoAccessor::getHandlerPCOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 135 · function

```
HandlerPCOffsetType llvm::FaultMapParser::FunctionFaultInfoAccessor::getHandlerPCOffset() const
```

AST · строки 135–137

```
136 Возвращает read<HandlerPCOffsetType>(P + HandlerPCOffsetOffset, E)
```

<a id="sym-1918399"></a>

## llvm::FaultMapParser::FunctionInfoAccessor::FunctionInfoAccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 161 · function

```
llvm::FaultMapParser::FunctionInfoAccessor::FunctionInfoAccessor()
```

AST · строки 161–161

```
161 Инициализирует — : P(nullptr), E(nullptr)
161 Пустое тело функции.
```

<a id="sym-1918400"></a>

## llvm::FaultMapParser::FunctionInfoAccessor::FunctionInfoAccessor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 163 · function

```
llvm::FaultMapParser::FunctionInfoAccessor::FunctionInfoAccessor(const uint8_t * P,const uint8_t * E)
```

AST · строки 163–164

```
164 Инициализирует — : P(P), E(E)
164 Пустое тело функции.
```

<a id="sym-1918401"></a>

## llvm::FaultMapParser::FunctionInfoAccessor::getFunctionAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 166 · function

```
FunctionAddrType llvm::FaultMapParser::FunctionInfoAccessor::getFunctionAddr() const
```

AST · строки 166–168

```
167 Возвращает read<FunctionAddrType>(P + FunctionAddrOffset, E)
```

<a id="sym-1918402"></a>

## llvm::FaultMapParser::FunctionInfoAccessor::getNumFaultingPCs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 170 · function

```
NumFaultingPCsType llvm::FaultMapParser::FunctionInfoAccessor::getNumFaultingPCs() const
```

AST · строки 170–172

```
171 Возвращает read<NumFaultingPCsType>(P + NumFaultingPCsOffset, E)
```

<a id="sym-1918403"></a>

## llvm::FaultMapParser::FunctionInfoAccessor::getFunctionFaultInfoAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 174 · function

```
FunctionFaultInfoAccessor llvm::FaultMapParser::FunctionInfoAccessor::getFunctionFaultInfoAt(uint32_t Index) const
```

AST · строки 174–179

```
175 Вызывает assert(Index < getNumFaultingPCs() && "index out of bounds!")
176 Объявляет — const uint8_t *Begin = P + FunctionFaultInfosOffset + FunctionFaultInfoAccessor::Size * Index;
178 Возвращает FunctionFaultInfoAccessor(Begin, E)
```

<a id="sym-1918404"></a>

## llvm::FaultMapParser::FunctionInfoAccessor::getNextFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 181 · function

```
FunctionInfoAccessor llvm::FaultMapParser::FunctionInfoAccessor::getNextFunctionInfo() const
```

AST · строки 181–188

```
182 Объявляет — size_t MySize = FunctionInfoHeaderSize + getNumFaultingPCs() * FunctionFaultInfoAccessor::Size;
185 Объявляет — const uint8_t *Begin = P + MySize;
186 Вызывает assert(Begin < E && "out of bounds!")
187 Возвращает FunctionInfoAccessor(Begin, E)
```

<a id="sym-1918405"></a>

## llvm::FaultMapParser::FaultMapParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 191 · function

```
llvm::FaultMapParser::FaultMapParser(const uint8_t * Begin,const uint8_t * End)
```

AST · строки 191–192

```
192 Инициализирует — : P(Begin), E(End)
192 Пустое тело функции.
```

<a id="sym-1918406"></a>

## llvm::FaultMapParser::getFaultMapVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 194 · function

```
FaultMapVersionType llvm::FaultMapParser::getFaultMapVersion() const
```

AST · строки 194–198

```
195 Объявляет — auto Version = read<FaultMapVersionType>(P + FaultMapVersionOffset, E);
196 Вызывает assert(Version == 1 && "only version 1 supported!")
197 Возвращает Version
```

<a id="sym-1918407"></a>

## llvm::FaultMapParser::getNumFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 200 · function

```
NumFunctionsType llvm::FaultMapParser::getNumFunctions() const
```

AST · строки 200–202

```
201 Возвращает read<NumFunctionsType>(P + NumFunctionsOffset, E)
```

<a id="sym-1918408"></a>

## llvm::FaultMapParser::getFirstFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 204 · function

```
FunctionInfoAccessor llvm::FaultMapParser::getFirstFunctionInfo() const
```

AST · строки 204–207

```
205 Объявляет — const uint8_t *Begin = P + FunctionInfosOffset;
206 Возвращает FunctionInfoAccessor(Begin, E)
```

<a id="sym-1918409"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 211 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const FaultMapParser::FunctionFaultInfoAccessor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918410"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 213 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const FaultMapParser::FunctionInfoAccessor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918411"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FaultMaps.h, строка 216 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const FaultMapParser &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918412"></a>

## llvm::FunctionLoweringInfo::LiveOutInfo::LiveOutInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 123 · function

```
llvm::FunctionLoweringInfo::LiveOutInfo::LiveOutInfo()
```

AST · строки 123–124

```
123 Инициализирует — : NumSignBits(0), IsValid(true), KnownOne(1, 0), KnownZero(1, 0)
124 Пустое тело функции.
```

<a id="sym-1918413"></a>

## llvm::FunctionLoweringInfo::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 150 · prototype

```
void llvm::FunctionLoweringInfo::set(const Function & Fn,MachineFunction & MF,SelectionDAG * DAG)
```

Комментарий исходника

```
set - Initialize this FunctionLoweringInfo with the given Function
and its associated MachineFunction.
```

<a id="sym-1918414"></a>

## llvm::FunctionLoweringInfo::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 155 · prototype

```
void llvm::FunctionLoweringInfo::clear()
```

Комментарий исходника

```
clear - Clear out all the function-specific state. This returns this
FunctionLoweringInfo to an empty state, ready to be used for a
different function.
```

<a id="sym-1918415"></a>

## llvm::FunctionLoweringInfo::isExportedInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 159 · function

```
bool llvm::FunctionLoweringInfo::isExportedInst(const Value * V)
```

Возвращает результат ValueMap.count с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–161

```
160 Возвращает ValueMap.count(V)
```

<a id="sym-1918416"></a>

## llvm::FunctionLoweringInfo::CreateReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 163 · prototype

```
unsigned llvm::FunctionLoweringInfo::CreateReg(MVT VT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918417"></a>

## llvm::FunctionLoweringInfo::CreateRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 165 · prototype

```
unsigned llvm::FunctionLoweringInfo::CreateRegs(Type * Ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918418"></a>

## llvm::FunctionLoweringInfo::InitializeRegForValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 167 · function

```
unsigned llvm::FunctionLoweringInfo::InitializeRegForValue(const Value * V)
```

AST · строки 167–171

```
168 Объявляет — unsigned &R = ValueMap[V];
169 Вызывает assert(R == 0 && "Already initialized this value register!")
170 Возвращает R = CreateRegs(V->getType())
```

<a id="sym-1918419"></a>

## llvm::FunctionLoweringInfo::GetLiveOutRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 175 · function

```
const LiveOutInfo * llvm::FunctionLoweringInfo::GetLiveOutRegInfo(unsigned Reg)
```

AST · строки 175–184

```
176 Если (!LiveOutRegInfo.inBounds(Reg))
177   Возвращает nullptr
179 Объявляет — const LiveOutInfo *LOI = &LiveOutRegInfo[Reg];
180 Если (!LOI->IsValid)
181   Возвращает nullptr
183 Возвращает LOI
```

<a id="sym-1918420"></a>

## llvm::FunctionLoweringInfo::GetLiveOutRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 191 · prototype

```
const LiveOutInfo * llvm::FunctionLoweringInfo::GetLiveOutRegInfo(unsigned Reg,unsigned BitWidth)
```

Комментарий исходника

```
GetLiveOutRegInfo - Gets LiveOutInfo for a register, returning NULL if the
register is a PHI destination and the PHI's LiveOutInfo is not valid. If
the register's LiveOutInfo is for a smaller bit width, it is extended to
the larger bit width by zero extension. The bit width must be no smaller
than the LiveOutInfo's existing bit width.
```

<a id="sym-1918421"></a>

## llvm::FunctionLoweringInfo::AddLiveOutRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 194 · function

```
void llvm::FunctionLoweringInfo::AddLiveOutRegInfo(unsigned Reg,unsigned NumSignBits,const APInt & KnownZero,const APInt & KnownOne)
```

AST · строки 194–205

```
197 Если (NumSignBits == 1 && KnownZero == 0 && KnownOne == 0)
198   Завершает вызов без значения
200 Вызывает LiveOutRegInfo.grow(Reg)
201 Объявляет — LiveOutInfo &LOI = LiveOutRegInfo[Reg];
202 Записывает в LOI.NumSignBits значение NumSignBits
203 Записывает в LOI.KnownOne значение KnownOne
204 Записывает в LOI.KnownZero значение KnownZero
```

<a id="sym-1918422"></a>

## llvm::FunctionLoweringInfo::ComputePHILiveOutRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 209 · prototype

```
void llvm::FunctionLoweringInfo::ComputePHILiveOutRegInfo(const PHINode *)
```

Комментарий исходника

```
ComputePHILiveOutRegInfo - Compute LiveOutInfo for a PHI's destination
register based on the LiveOutInfo of its operands.
```

<a id="sym-1918423"></a>

## llvm::FunctionLoweringInfo::InvalidatePHILiveOutRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 213 · function

```
void llvm::FunctionLoweringInfo::InvalidatePHILiveOutRegInfo(const PHINode * PN)
```

AST · строки 213–225

```
215 Объявляет — DenseMap<const Value*, unsigned>::const_iterator It = ValueMap.find(PN);
216 Если (It == ValueMap.end())
217   Завершает вызов без значения
219 Объявляет — unsigned Reg = It->second;
220 Если (Reg == 0)
221   Завершает вызов без значения
223 Вызывает LiveOutRegInfo.grow(Reg)
224 Записывает в LiveOutRegInfo[Reg].IsValid значение false
```

<a id="sym-1918424"></a>

## llvm::FunctionLoweringInfo::setArgumentFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 229 · prototype

```
void llvm::FunctionLoweringInfo::setArgumentFrameIndex(const Argument * A,int FI)
```

Комментарий исходника

```
setArgumentFrameIndex - Record frame index for the byval
argument.
```

<a id="sym-1918425"></a>

## llvm::FunctionLoweringInfo::getArgumentFrameIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 232 · prototype

```
int llvm::FunctionLoweringInfo::getArgumentFrameIndex(const Argument * A)
```

Комментарий исходника

```
getArgumentFrameIndex - Get frame index for the byval argument.
```

<a id="sym-1918426"></a>

## llvm::FunctionLoweringInfo::addSEHHandlersForLPads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 235 · prototype

```
void llvm::FunctionLoweringInfo::addSEHHandlersForLPads(ArrayRef<const LandingPadInst * > LPads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918427"></a>

## llvm::ComputeUsesVAFloatArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 246 · prototype

```
void llvm::ComputeUsesVAFloatArgument(const CallInst & I,MachineModuleInfo * MMI)
```

Комментарий исходника

```
ComputeUsesVAFloatArgument - Determine if any floating-point values are
being passed to this variadic function, and set the MachineModuleInfo's
usesVAFloatArgument flag if so. This flag is used to emit an undefined
reference to _fltused on Windows, which will link in MSVCRT's
floating-point support.
```

<a id="sym-1918428"></a>

## llvm::AddLandingPadInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/FunctionLoweringInfo.h, строка 250 · prototype

```
void llvm::AddLandingPadInfo(const LandingPadInst & I,MachineModuleInfo & MMI,MachineBasicBlock * MBB)
```

Комментарий исходника

```
AddLandingPadInfo - Extract the exception handling information from the
landingpad instruction and add them to the specified machine module info.
```

<a id="sym-1918429"></a>

## llvm::GCPoint::GCPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 56 · function

```
llvm::GCPoint::GCPoint(GC::PointKind K,MCSymbol * L,DebugLoc DL)
```

AST · строки 56–57

```
57 Инициализирует — : Kind(K), Label(L), Loc(DL)
57 Пустое тело функции.
```

<a id="sym-1918430"></a>

## llvm::GCRoot::GCRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 68 · function

```
llvm::GCRoot::GCRoot(int N,const Constant * MD)
```

AST · строки 68–68

```
68 Инициализирует — : Num(N), StackOffset(-1), Metadata(MD)
68 Пустое тело функции.
```

<a id="sym-1918431"></a>

## llvm::GCFunctionInfo::GCFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 97 · prototype

```
llvm::GCFunctionInfo::GCFunctionInfo(const Function & F,GCStrategy & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918432"></a>

## llvm::GCFunctionInfo::~GCFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 98 · prototype

```
llvm::GCFunctionInfo::~GCFunctionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918433"></a>

## llvm::GCFunctionInfo::getFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 102 · function

```
const Function & llvm::GCFunctionInfo::getFunction() const
```

Границы Ctags · строки 102–102

```
102 Возвращает F
```

<a id="sym-1918434"></a>

## llvm::GCFunctionInfo::getStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 106 · function

```
GCStrategy & llvm::GCFunctionInfo::getStrategy()
```

Границы Ctags · строки 106–106

```
106 Возвращает S
```

<a id="sym-1918435"></a>

## llvm::GCFunctionInfo::addStackRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 111 · function

```
void llvm::GCFunctionInfo::addStackRoot(int Num,const Constant * Metadata)
```

AST · строки 111–113

```
112 Вызывает Roots.push_back(GCRoot(Num, Metadata))
```

<a id="sym-1918436"></a>

## llvm::GCFunctionInfo::removeStackRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 116 · function

```
roots_iterator llvm::GCFunctionInfo::removeStackRoot(roots_iterator position)
```

Возвращает результат Roots.erase с аргументами position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает Roots.erase(position)
```

<a id="sym-1918437"></a>

## llvm::GCFunctionInfo::addSafePoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 123 · function

```
void llvm::GCFunctionInfo::addSafePoint(GC::PointKind Kind,MCSymbol * Label,DebugLoc DL)
```

Передаёт управление SafePoints.emplace_back с аргументами Kind, Label, DL. Сам вызов записан как отдельная инструкция.

AST · строки 123–125

```
124 Вызывает SafePoints.emplace_back(Kind, Label, DL)
```

<a id="sym-1918438"></a>

## llvm::GCFunctionInfo::getFrameSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 129 · function

```
uint64_t llvm::GCFunctionInfo::getFrameSize() const
```

AST · строки 129–129

```
129 Возвращает FrameSize
```

<a id="sym-1918439"></a>

## llvm::GCFunctionInfo::setFrameSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 130 · function

```
void llvm::GCFunctionInfo::setFrameSize(uint64_t S)
```

Выполняет присваивание FrameSize из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в FrameSize значение S
```

<a id="sym-1918440"></a>

## llvm::GCFunctionInfo::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 134 · function

```
iterator llvm::GCFunctionInfo::begin()
```

Возвращает результат SafePoints.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает SafePoints.begin()
```

<a id="sym-1918441"></a>

## llvm::GCFunctionInfo::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 135 · function

```
iterator llvm::GCFunctionInfo::end()
```

Возвращает результат SafePoints.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает SafePoints.end()
```

<a id="sym-1918442"></a>

## llvm::GCFunctionInfo::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 136 · function

```
size_t llvm::GCFunctionInfo::size() const
```

Возвращает результат SafePoints.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает SafePoints.size()
```

<a id="sym-1918443"></a>

## llvm::GCFunctionInfo::roots_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 140 · function

```
roots_iterator llvm::GCFunctionInfo::roots_begin()
```

Возвращает результат Roots.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает Roots.begin()
```

<a id="sym-1918444"></a>

## llvm::GCFunctionInfo::roots_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 141 · function

```
roots_iterator llvm::GCFunctionInfo::roots_end()
```

Возвращает результат Roots.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает Roots.end()
```

<a id="sym-1918445"></a>

## llvm::GCFunctionInfo::roots_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 142 · function

```
size_t llvm::GCFunctionInfo::roots_size() const
```

Возвращает результат Roots.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает Roots.size()
```

<a id="sym-1918446"></a>

## llvm::GCFunctionInfo::live_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 146 · function

```
live_iterator llvm::GCFunctionInfo::live_begin(const iterator & p)
```

Возвращает результат roots_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает roots_begin()
```

<a id="sym-1918447"></a>

## llvm::GCFunctionInfo::live_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 147 · function

```
live_iterator llvm::GCFunctionInfo::live_end(const iterator & p)
```

Возвращает результат roots_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает roots_end()
```

<a id="sym-1918448"></a>

## llvm::GCFunctionInfo::live_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 148 · function

```
size_t llvm::GCFunctionInfo::live_size(const iterator & p) const
```

Возвращает результат roots_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает roots_size()
```

<a id="sym-1918449"></a>

## llvm::GCModuleInfo::getGCStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 164 · prototype

```
GCStrategy * llvm::GCModuleInfo::getGCStrategy(const StringRef Name)
```

Комментарий исходника

```
Lookup the GCStrategy object associated with the given gc name.
Objects are owned internally; No caller should attempt to delete the
returned objects.
```

<a id="sym-1918450"></a>

## llvm::GCModuleInfo::funcinfo_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 170 · function

```
FuncInfoVec::iterator llvm::GCModuleInfo::funcinfo_begin()
```

Возвращает результат Functions.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает Functions.begin()
```

<a id="sym-1918451"></a>

## llvm::GCModuleInfo::funcinfo_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 171 · function

```
FuncInfoVec::iterator llvm::GCModuleInfo::funcinfo_end()
```

Возвращает результат Functions.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает Functions.end()
```

<a id="sym-1918452"></a>

## llvm::GCModuleInfo::GCModuleInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 187 · prototype

```
llvm::GCModuleInfo::GCModuleInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918453"></a>

## llvm::GCModuleInfo::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 192 · prototype

```
void llvm::GCModuleInfo::clear()
```

Комментарий исходника

```
clear - Resets the pass. Any pass, which uses GCModuleInfo, should
call it in doFinalization().
```

<a id="sym-1918454"></a>

## llvm::GCModuleInfo::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 196 · function

```
iterator llvm::GCModuleInfo::begin() const
```

Возвращает результат GCStrategyList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает GCStrategyList.begin()
```

<a id="sym-1918455"></a>

## llvm::GCModuleInfo::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 197 · function

```
iterator llvm::GCModuleInfo::end() const
```

Возвращает результат GCStrategyList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает GCStrategyList.end()
```

<a id="sym-1918456"></a>

## llvm::GCModuleInfo::getFunctionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadata.h, строка 202 · prototype

```
GCFunctionInfo & llvm::GCModuleInfo::getFunctionInfo(const Function & F)
```

Комментарий исходника

```
get - Look up function metadata.  This is currently assumed
have the side effect of initializing the associated GCStrategy.  That
will soon change.
```

<a id="sym-1918457"></a>

## llvm::GCMetadataPrinter::GCMetadataPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadataPrinter.h, строка 44 · prototype

```
llvm::GCMetadataPrinter::GCMetadataPrinter()
```

Комментарий исходника

```
May only be subclassed.
```

<a id="sym-1918458"></a>

## llvm::GCMetadataPrinter::GCMetadataPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadataPrinter.h, строка 47 · prototype

```
llvm::GCMetadataPrinter::GCMetadataPrinter(const GCMetadataPrinter &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1918459"></a>

## llvm::GCMetadataPrinter::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadataPrinter.h, строка 48 · prototype

```
GCMetadataPrinter & llvm::GCMetadataPrinter::operator =(const GCMetadataPrinter &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1918460"></a>

## llvm::GCMetadataPrinter::getStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadataPrinter.h, строка 51 · function

```
GCStrategy & llvm::GCMetadataPrinter::getStrategy()
```

Границы Ctags · строки 51–51

```
51 Возвращает *S
```

<a id="sym-1918461"></a>

## llvm::GCMetadataPrinter::beginAssembly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadataPrinter.h, строка 55 · function

```
void llvm::GCMetadataPrinter::beginAssembly(Module & M,GCModuleInfo & Info,AsmPrinter & AP)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1918462"></a>

## llvm::GCMetadataPrinter::finishAssembly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadataPrinter.h, строка 58 · function

```
void llvm::GCMetadataPrinter::finishAssembly(Module & M,GCModuleInfo & Info,AsmPrinter & AP)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1918463"></a>

## llvm::GCMetadataPrinter::~GCMetadataPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCMetadataPrinter.h, строка 60 · prototype

```
llvm::GCMetadataPrinter::~GCMetadataPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918464"></a>

## llvm::GCStrategy::GCStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 96 · prototype

```
llvm::GCStrategy::GCStrategy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918465"></a>

## llvm::GCStrategy::~GCStrategy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 97 · function

```
llvm::GCStrategy::~GCStrategy()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1918466"></a>

## llvm::GCStrategy::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 101 · function

```
const std::string & llvm::GCStrategy::getName() const
```

Границы Ctags · строки 101–101

```
101 Возвращает Name
```

<a id="sym-1918467"></a>

## llvm::GCStrategy::customWriteBarrier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 106 · function

```
bool llvm::GCStrategy::customWriteBarrier() const
```

AST · строки 106–106

```
106 Возвращает CustomWriteBarriers
```

<a id="sym-1918468"></a>

## llvm::GCStrategy::customReadBarrier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 111 · function

```
bool llvm::GCStrategy::customReadBarrier() const
```

AST · строки 111–111

```
111 Возвращает CustomReadBarriers
```

<a id="sym-1918469"></a>

## llvm::GCStrategy::useStatepoints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 115 · function

```
bool llvm::GCStrategy::useStatepoints() const
```

AST · строки 115–115

```
115 Возвращает UseStatepoints
```

<a id="sym-1918470"></a>

## llvm::GCStrategy::isGCManagedPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 124 · function

```
Optional<bool> llvm::GCStrategy::isGCManagedPointer(const Value * V) const
```

Эта реализация явно возвращает None.

AST · строки 124–126

```
125 Возвращает None
```

<a id="sym-1918471"></a>

## llvm::GCStrategy::needsSafePoints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 137 · function

```
bool llvm::GCStrategy::needsSafePoints() const
```

Результат определяет оператор != для левого операнда NeededSafePoints и правого операнда 0.

AST · строки 137–137

```
137 Возвращает NeededSafePoints != 0
```

<a id="sym-1918472"></a>

## llvm::GCStrategy::needsSafePoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 141 · function

```
bool llvm::GCStrategy::needsSafePoint(GC::PointKind Kind) const
```

AST · строки 141–143

```
142 Возвращает (NeededSafePoints & 1 << Kind) != 0
```

<a id="sym-1918473"></a>

## llvm::GCStrategy::customRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 148 · function

```
bool llvm::GCStrategy::customRoots() const
```

AST · строки 148–148

```
148 Возвращает CustomRoots
```

<a id="sym-1918474"></a>

## llvm::GCStrategy::initializeRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 153 · function

```
bool llvm::GCStrategy::initializeRoots() const
```

AST · строки 153–153

```
153 Возвращает InitRoots
```

<a id="sym-1918475"></a>

## llvm::GCStrategy::usesMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCStrategy.h, строка 159 · function

```
bool llvm::GCStrategy::usesMetadata() const
```

AST · строки 159–159

```
159 Возвращает UsesMetadata
```

<a id="sym-1918476"></a>

## llvm::linkCoreCLRGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCs.h, строка 25 · prototype

```
void llvm::linkCoreCLRGC()
```

Комментарий исходника

```
Creates a CoreCLR-compatible garbage collector.
```

<a id="sym-1918477"></a>

## llvm::linkOcamlGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCs.h, строка 28 · prototype

```
void llvm::linkOcamlGC()
```

Комментарий исходника

```
Creates an ocaml-compatible garbage collector.
```

<a id="sym-1918478"></a>

## llvm::linkOcamlGCPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCs.h, строка 31 · prototype

```
void llvm::linkOcamlGCPrinter()
```

Комментарий исходника

```
Creates an ocaml-compatible metadata printer.
```

<a id="sym-1918479"></a>

## llvm::linkErlangGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCs.h, строка 34 · prototype

```
void llvm::linkErlangGC()
```

Комментарий исходника

```
Creates an erlang-compatible garbage collector.
```

<a id="sym-1918480"></a>

## llvm::linkErlangGCPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCs.h, строка 37 · prototype

```
void llvm::linkErlangGCPrinter()
```

Комментарий исходника

```
Creates an erlang-compatible metadata printer.
```

<a id="sym-1918481"></a>

## llvm::linkShadowStackGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCs.h, строка 41 · prototype

```
void llvm::linkShadowStackGC()
```

Комментарий исходника

```
Creates a shadow stack garbage collector. This collector requires no code
generator support.
```

<a id="sym-1918482"></a>

## llvm::linkStatepointExampleGC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/GCs.h, строка 43 · prototype

```
void llvm::linkStatepointExampleGC()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-1919.md#sym-1918553)

<a id="sym-1918483"></a>

## llvm::ISD::getExtForLoadExtType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 788 · prototype

```
NodeType llvm::ISD::getExtForLoadExtType(bool IsFP,LoadExtType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918484"></a>

## llvm::ISD::isSignedIntSetCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 837 · function

```
bool llvm::ISD::isSignedIntSetCC(CondCode Code)
```

AST · строки 837–839

```
838 Возвращает Code == SETGT || Code == SETGE || Code == SETLT || Code == SETLE
```

<a id="sym-1918485"></a>

## llvm::ISD::isUnsignedIntSetCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 843 · function

```
bool llvm::ISD::isUnsignedIntSetCC(CondCode Code)
```

AST · строки 843–845

```
844 Возвращает Code == SETUGT || Code == SETUGE || Code == SETULT || Code == SETULE
```

<a id="sym-1918486"></a>

## llvm::ISD::isTrueWhenEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 850 · function

```
bool llvm::ISD::isTrueWhenEqual(CondCode Cond)
```

AST · строки 850–852

```
851 Возвращает ((int)Cond & 1) != 0
```

<a id="sym-1918487"></a>

## llvm::ISD::getUnorderedFlavor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 858 · function

```
unsigned llvm::ISD::getUnorderedFlavor(CondCode Cond)
```

AST · строки 858–860

```
859 Возвращает ((int)Cond >> 3) & 3
```

<a id="sym-1918488"></a>

## llvm::ISD::getSetCCInverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 864 · prototype

```
CondCode llvm::ISD::getSetCCInverse(CondCode Operation,bool isInteger)
```

Комментарий исходника

```
getSetCCInverse - Return the operation corresponding to !(X op Y), where
'op' is a valid SetCC operation.
```

<a id="sym-1918489"></a>

## llvm::ISD::getSetCCSwappedOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 868 · prototype

```
CondCode llvm::ISD::getSetCCSwappedOperands(CondCode Operation)
```

Комментарий исходника

```
getSetCCSwappedOperands - Return the operation corresponding to (Y op X)
when given the operation for (X op Y).
```

<a id="sym-1918490"></a>

## llvm::ISD::getSetCCOrOperation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 874 · prototype

```
CondCode llvm::ISD::getSetCCOrOperation(CondCode Op1,CondCode Op2,bool isInteger)
```

Комментарий исходника

```
getSetCCOrOperation - Return the result of a logical OR between different
comparisons of identical values: ((X op1 Y) | (X op2 Y)).  This
function returns SETCC_INVALID if it is not possible to represent the
resultant comparison.
```

<a id="sym-1918491"></a>

## llvm::ISD::getSetCCAndOperation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/ISDOpcodes.h, строка 880 · prototype

```
CondCode llvm::ISD::getSetCCAndOperation(CondCode Op1,CondCode Op2,bool isInteger)
```

Комментарий исходника

```
getSetCCAndOperation - Return the result of a logical AND between
different comparisons of identical values: ((X op1 Y) & (X op2 Y)).  This
function returns SETCC_INVALID if it is not possible to represent the
resultant comparison.
```

<a id="sym-1918492"></a>

## llvm::IntrinsicLowering::IntrinsicLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/IntrinsicLowering.h, строка 32 · function

```
llvm::IntrinsicLowering::IntrinsicLowering(const DataLayout & DL)
```

AST · строки 32–33

```
32 Инициализирует — : DL(DL), Warned(false)
33 Пустое тело функции.
```

<a id="sym-1918493"></a>

## llvm::IntrinsicLowering::AddPrototypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/IntrinsicLowering.h, строка 38 · prototype

```
void llvm::IntrinsicLowering::AddPrototypes(Module & M)
```

Комментарий исходника

```
AddPrototypes - This method, if called, causes all of the prototypes
that might be needed by an intrinsic lowering implementation to be
inserted into the module specified.
```

<a id="sym-1918494"></a>

## llvm::IntrinsicLowering::LowerIntrinsicCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/IntrinsicLowering.h, строка 50 · prototype

```
void llvm::IntrinsicLowering::LowerIntrinsicCall(CallInst * CI)
```

Комментарий исходника

```
LowerIntrinsicCall - This method replaces a call with the LLVM function
which should be used to implement the specified intrinsic function call.
If an intrinsic function must be implemented by the code generator
(such as va_start), this function should print a message and abort.

Otherwise, if an intrinsic function call can be lowered, the code to
implement it (often a call to a non-intrinsic function) is inserted
_after_ the call instruction and the call is deleted.  The caller must
be capable of handling this kind of change.
```

<a id="sym-1918495"></a>

## llvm::IntrinsicLowering::LowerToByteSwap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/IntrinsicLowering.h, строка 55 · prototype

```
bool llvm::IntrinsicLowering::LowerToByteSwap(CallInst * CI)
```

Комментарий исходника

```
LowerToByteSwap - Replace a call instruction into a call to bswap
intrinsic. Return false if it has determined the call is not a
simple integer bswap.
```

<a id="sym-1918496"></a>

## llvm::latency_sort::latency_sort

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 27 · function

```
llvm::latency_sort::latency_sort(LatencyPriorityQueue * pq)
```

AST · строки 27–27

```
27 Инициализирует — : PQ(pq)
27 Пустое тело функции.
```

<a id="sym-1918497"></a>

## llvm::latency_sort::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 29 · prototype

```
bool llvm::latency_sort::operator ()(const SUnit * left,const SUnit * right) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918498"></a>

## llvm::LatencyPriorityQueue::LatencyPriorityQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 47 · function

```
llvm::LatencyPriorityQueue::LatencyPriorityQueue()
```

AST · строки 47–48

```
47 Инициализирует — : Picker(this)
47 Пустое тело функции.
```

<a id="sym-1918499"></a>

## llvm::LatencyPriorityQueue::isBottomUp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 50 · function

```
bool llvm::LatencyPriorityQueue::isBottomUp() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1918500"></a>

## llvm::LatencyPriorityQueue::initNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 52 · function

```
void llvm::LatencyPriorityQueue::initNodes(std::vector<SUnit> & sunits)
```

AST · строки 52–55

```
53 Записывает в SUnits значение &sunits
54 Вызывает NumNodesSolelyBlocking.resize(SUnits->size(), 0)
```

<a id="sym-1918501"></a>

## llvm::LatencyPriorityQueue::addNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 57 · function

```
void llvm::LatencyPriorityQueue::addNode(const SUnit * SU)
```

AST · строки 57–59

```
58 Вызывает NumNodesSolelyBlocking.resize(SUnits->size(), 0)
```

<a id="sym-1918502"></a>

## llvm::LatencyPriorityQueue::updateNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 61 · function

```
void llvm::LatencyPriorityQueue::updateNode(const SUnit * SU)
```

AST · строки 61–62

```
61 Пустое тело функции.
```

<a id="sym-1918503"></a>

## llvm::LatencyPriorityQueue::releaseState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 64 · function

```
void llvm::LatencyPriorityQueue::releaseState()
```

Выполняет присваивание SUnits из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–66

```
65 Записывает в SUnits значение nullptr
```

<a id="sym-1918504"></a>

## llvm::LatencyPriorityQueue::getLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 68 · function

```
unsigned llvm::LatencyPriorityQueue::getLatency(unsigned NodeNum) const
```

AST · строки 68–71

```
69 Вызывает assert(NodeNum < (*SUnits).size())
70 Возвращает (*SUnits)[NodeNum].getHeight()
```

<a id="sym-1918505"></a>

## llvm::LatencyPriorityQueue::getNumSolelyBlockNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 73 · function

```
unsigned llvm::LatencyPriorityQueue::getNumSolelyBlockNodes(unsigned NodeNum) const
```

AST · строки 73–76

```
74 Вызывает assert(NodeNum < NumNodesSolelyBlocking.size())
75 Возвращает NumNodesSolelyBlocking[NodeNum]
```

<a id="sym-1918506"></a>

## llvm::LatencyPriorityQueue::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 78 · function

```
bool llvm::LatencyPriorityQueue::empty() const
```

Возвращает результат Queue.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает Queue.empty()
```

<a id="sym-1918507"></a>

## llvm::LatencyPriorityQueue::push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 80 · prototype

```
void llvm::LatencyPriorityQueue::push(SUnit * U)
```

[Одноимённые определения макроса](macros.md#macro-2337)

<a id="sym-1918508"></a>

## llvm::LatencyPriorityQueue::pop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 82 · prototype

```
SUnit * llvm::LatencyPriorityQueue::pop()
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-1918509"></a>

## llvm::LatencyPriorityQueue::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 84 · prototype

```
void llvm::LatencyPriorityQueue::remove(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918510"></a>

## llvm::LatencyPriorityQueue::scheduledNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 90 · prototype

```
void llvm::LatencyPriorityQueue::scheduledNode(SUnit * Node)
```

Комментарий исходника

```
scheduledNode - As nodes are scheduled, we look to see if there are any
successor nodes that have a single unscheduled predecessor.  If so, that
single predecessor has a higher priority, since scheduling it will make
the node available.
```

<a id="sym-1918511"></a>

## llvm::LatencyPriorityQueue::AdjustPriorityOfUnscheduledPreds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 93 · prototype

```
void llvm::LatencyPriorityQueue::AdjustPriorityOfUnscheduledPreds(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918512"></a>

## llvm::LatencyPriorityQueue::getSingleUnscheduledPred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LatencyPriorityQueue.h, строка 94 · prototype

```
SUnit * llvm::LatencyPriorityQueue::getSingleUnscheduledPred(SUnit * SU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918513"></a>

## llvm::LexicalScope::LexicalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 48 · function

```
llvm::LexicalScope::LexicalScope(LexicalScope * P,const DILocalScope * D,const DILocation * I,bool A)
```

AST · строки 48–56

```
50 Инициализирует — : Parent(P), Desc(D), InlinedAtLocation(I), AbstractScope(A), LastInsn(nullptr), FirstInsn(nullptr), DFSIn(0), DFSOut(0)
52 Вызывает assert((!D || D->isResolved()) && "Expected resolved node")
53 Вызывает assert((!I || I->isResolved()) && "Expected resolved node")
54 Если (Parent)
55   Вызывает Parent->addChild(this)
```

<a id="sym-1918514"></a>

## llvm::LexicalScope::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 59 · function

```
LexicalScope * llvm::LexicalScope::getParent() const
```

AST · строки 59–59

```
59 Возвращает Parent
```

<a id="sym-1918515"></a>

## llvm::LexicalScope::getDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 60 · function

```
const MDNode * llvm::LexicalScope::getDesc() const
```

AST · строки 60–60

```
60 Возвращает Desc
```

<a id="sym-1918516"></a>

## llvm::LexicalScope::getInlinedAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 61 · function

```
const DILocation * llvm::LexicalScope::getInlinedAt() const
```

AST · строки 61–61

```
61 Возвращает InlinedAtLocation
```

<a id="sym-1918517"></a>

## llvm::LexicalScope::getScopeNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 62 · function

```
const DILocalScope * llvm::LexicalScope::getScopeNode() const
```

AST · строки 62–62

```
62 Возвращает Desc
```

<a id="sym-1918518"></a>

## llvm::LexicalScope::isAbstractScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 63 · function

```
bool llvm::LexicalScope::isAbstractScope() const
```

AST · строки 63–63

```
63 Возвращает AbstractScope
```

<a id="sym-1918519"></a>

## llvm::LexicalScope::getChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 64 · function

```
SmallVectorImpl<LexicalScope * > & llvm::LexicalScope::getChildren()
```

Границы Ctags · строки 64–64

```
64 Возвращает Children
```

<a id="sym-1918520"></a>

## llvm::LexicalScope::getRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 65 · function

```
SmallVectorImpl<InsnRange> & llvm::LexicalScope::getRanges()
```

Границы Ctags · строки 65–65

```
65 Возвращает Ranges
```

<a id="sym-1918521"></a>

## llvm::LexicalScope::addChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 68 · function

```
void llvm::LexicalScope::addChild(LexicalScope * S)
```

Передаёт управление Children.push_back с аргументами S. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает Children.push_back(S)
```

<a id="sym-1918522"></a>

## llvm::LexicalScope::openInsnRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 71 · function

```
void llvm::LexicalScope::openInsnRange(const MachineInstr * MI)
```

AST · строки 71–77

```
72 Если (!FirstInsn)
73   Записывает в FirstInsn значение MI
75 Если (Parent)
76   Вызывает Parent->openInsnRange(MI)
```

<a id="sym-1918523"></a>

## llvm::LexicalScope::extendInsnRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 81 · function

```
void llvm::LexicalScope::extendInsnRange(const MachineInstr * MI)
```

AST · строки 81–86

```
82 Вызывает assert(FirstInsn && "MI Range is not open!")
83 Записывает в LastInsn значение MI
84 Если (Parent)
85   Вызывает Parent->extendInsnRange(MI)
```

<a id="sym-1918524"></a>

## llvm::LexicalScope::closeInsnRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 91 · function

```
void llvm::LexicalScope::closeInsnRange(LexicalScope * NewScope=nullptr)
```

AST · строки 91–100

```
92 Вызывает assert(LastInsn && "Last insn missing!")
93 Вызывает Ranges.push_back(InsnRange(FirstInsn, LastInsn))
94 Записывает в FirstInsn значение nullptr
95 Записывает в LastInsn значение nullptr
98 Если (Parent && (!NewScope || !Parent->dominates(NewScope)))
99   Вызывает Parent->closeInsnRange(NewScope)
```

<a id="sym-1918525"></a>

## llvm::LexicalScope::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 103 · function

```
bool llvm::LexicalScope::dominates(const LexicalScope * S) const
```

AST · строки 103–109

```
104 Если (S == this)
105   Возвращает true
106 Если (DFSIn < S->getDFSIn() && DFSOut > S->getDFSOut())
107   Возвращает true
108 Возвращает false
```

<a id="sym-1918526"></a>

## llvm::LexicalScope::getDFSOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 112 · function

```
unsigned llvm::LexicalScope::getDFSOut() const
```

AST · строки 112–112

```
112 Возвращает DFSOut
```

<a id="sym-1918527"></a>

## llvm::LexicalScope::setDFSOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 113 · function

```
void llvm::LexicalScope::setDFSOut(unsigned O)
```

Выполняет присваивание DFSOut из O. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в DFSOut значение O
```

<a id="sym-1918528"></a>

## llvm::LexicalScope::getDFSIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 114 · function

```
unsigned llvm::LexicalScope::getDFSIn() const
```

AST · строки 114–114

```
114 Возвращает DFSIn
```

<a id="sym-1918529"></a>

## llvm::LexicalScope::setDFSIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 115 · function

```
void llvm::LexicalScope::setDFSIn(unsigned I)
```

Выполняет присваивание DFSIn из I. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–115

```
115 Записывает в DFSIn значение I
```

<a id="sym-1918530"></a>

## llvm::LexicalScope::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 118 · prototype

```
void llvm::LexicalScope::dump(unsigned Indent=0) const
```

Комментарий исходника

```
dump - print lexical scope.
```

<a id="sym-1918531"></a>

## llvm::LexicalScopes::LexicalScopes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 142 · function

```
llvm::LexicalScopes::LexicalScopes()
```

AST · строки 142–142

```
142 Инициализирует — : MF(nullptr), CurrentFnLexicalScope(nullptr)
142 Пустое тело функции.
```

<a id="sym-1918532"></a>

## llvm::LexicalScopes::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 146 · prototype

```
void llvm::LexicalScopes::initialize(const MachineFunction &)
```

Комментарий исходника

```
initialize - Scan machine function and constuct lexical scope nest, resets
the instance if necessary.
```

<a id="sym-1918533"></a>

## llvm::LexicalScopes::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 149 · prototype

```
void llvm::LexicalScopes::reset()
```

Комментарий исходника

```
releaseMemory - release memory.
```

<a id="sym-1918534"></a>

## llvm::LexicalScopes::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 152 · function

```
bool llvm::LexicalScopes::empty()
```

Результат определяет оператор == для левого операнда CurrentFnLexicalScope и правого операнда nullptr.

AST · строки 152–152

```
152 Возвращает CurrentFnLexicalScope == nullptr
```

<a id="sym-1918535"></a>

## llvm::LexicalScopes::getCurrentFunctionScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 155 · function

```
LexicalScope * llvm::LexicalScopes::getCurrentFunctionScope() const
```

AST · строки 155–157

```
156 Возвращает CurrentFnLexicalScope
```

<a id="sym-1918536"></a>

## llvm::LexicalScopes::getMachineBasicBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 162 · prototype

```
void llvm::LexicalScopes::getMachineBasicBlocks(const DILocation * DL,SmallPtrSetImpl<const MachineBasicBlock * > & MBBs)
```

Комментарий исходника

```
getMachineBasicBlocks - Populate given set using machine basic blocks
which have machine instructions that belong to lexical scope identified by
DebugLoc.
```

<a id="sym-1918537"></a>

## llvm::LexicalScopes::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 167 · prototype

```
bool llvm::LexicalScopes::dominates(const DILocation * DL,MachineBasicBlock * MBB)
```

Комментарий исходника

```
dominates - Return true if DebugLoc's lexical scope dominates at least one
machine instruction's lexical scope in a given machine basic block.
```

<a id="sym-1918538"></a>

## llvm::LexicalScopes::findLexicalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 171 · prototype

```
LexicalScope * llvm::LexicalScopes::findLexicalScope(const DILocation * DL)
```

Комментарий исходника

```
findLexicalScope - Find lexical scope, either regular or inlined, for the
given DebugLoc. Return NULL if not found.
```

<a id="sym-1918539"></a>

## llvm::LexicalScopes::getAbstractScopesList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 174 · function

```
ArrayRef<LexicalScope * > llvm::LexicalScopes::getAbstractScopesList() const
```

AST · строки 174–176

```
175 Возвращает AbstractScopesList
```

<a id="sym-1918540"></a>

## llvm::LexicalScopes::findAbstractScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 179 · function

```
LexicalScope * llvm::LexicalScopes::findAbstractScope(const DILocalScope * N)
```

AST · строки 179–182

```
180 Объявляет — auto I = AbstractScopeMap.find(N);
181 Возвращает I != AbstractScopeMap.end() ? &I->second : nullptr
```

<a id="sym-1918541"></a>

## llvm::LexicalScopes::findInlinedScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 185 · function

```
LexicalScope * llvm::LexicalScopes::findInlinedScope(const DILocalScope * N,const DILocation * IA)
```

AST · строки 185–188

```
186 Объявляет — auto I = InlinedLexicalScopeMap.find(std::make_pair(N, IA));
187 Возвращает I != InlinedLexicalScopeMap.end() ? &I->second : nullptr
```

<a id="sym-1918542"></a>

## llvm::LexicalScopes::findLexicalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 191 · function

```
LexicalScope * llvm::LexicalScopes::findLexicalScope(const DILocalScope * N)
```

AST · строки 191–194

```
192 Объявляет — auto I = LexicalScopeMap.find(N);
193 Возвращает I != LexicalScopeMap.end() ? &I->second : nullptr
```

<a id="sym-1918543"></a>

## llvm::LexicalScopes::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 197 · prototype

```
void llvm::LexicalScopes::dump()
```

Комментарий исходника

```
dump - Print data structures to dbgs().
```

<a id="sym-1918544"></a>

## llvm::LexicalScopes::getOrCreateAbstractScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 200 · prototype

```
LexicalScope * llvm::LexicalScopes::getOrCreateAbstractScope(const DILocalScope * Scope)
```

Комментарий исходника

```
getOrCreateAbstractScope - Find or create an abstract lexical scope.
```

<a id="sym-1918545"></a>

## llvm::LexicalScopes::getOrCreateLexicalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 205 · prototype

```
LexicalScope * llvm::LexicalScopes::getOrCreateLexicalScope(const DILocalScope * Scope,const DILocation * IA=nullptr)
```

Комментарий исходника

```
getOrCreateLexicalScope - Find lexical scope for the given Scope/IA. If
not available then create new lexical scope.
```

<a id="sym-1918546"></a>

## llvm::LexicalScopes::getOrCreateLexicalScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 207 · function

```
LexicalScope * llvm::LexicalScopes::getOrCreateLexicalScope(const DILocation * DL)
```

AST · строки 207–210

```
208 Возвращает DL ? getOrCreateLexicalScope(DL->getScope(), DL->getInlinedAt()) : nullptr
```

<a id="sym-1918547"></a>

## llvm::LexicalScopes::getOrCreateRegularScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 213 · prototype

```
LexicalScope * llvm::LexicalScopes::getOrCreateRegularScope(const DILocalScope * Scope)
```

Комментарий исходника

```
getOrCreateRegularScope - Find or create a regular lexical scope.
```

<a id="sym-1918548"></a>

## llvm::LexicalScopes::getOrCreateInlinedScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 216 · prototype

```
LexicalScope * llvm::LexicalScopes::getOrCreateInlinedScope(const DILocalScope * Scope,const DILocation * InlinedAt)
```

Комментарий исходника

```
getOrCreateInlinedScope - Find or create an inlined lexical scope.
```

<a id="sym-1918549"></a>

## llvm::LexicalScopes::extractLexicalScopes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 221 · prototype

```
void llvm::LexicalScopes::extractLexicalScopes(SmallVectorImpl<InsnRange> & MIRanges,DenseMap<const MachineInstr *,LexicalScope * > & M)
```

Комментарий исходника

```
extractLexicalScopes - Extract instruction ranges for each lexical scopes
for the given machine function.
```

<a id="sym-1918550"></a>

## llvm::LexicalScopes::constructScopeNest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 223 · prototype

```
void llvm::LexicalScopes::constructScopeNest(LexicalScope * Scope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918551"></a>

## llvm::LexicalScopes::assignInstructionRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LexicalScopes.h, строка 225 · prototype

```
void llvm::LexicalScopes::assignInstructionRanges(SmallVectorImpl<InsnRange> & MIRanges,DenseMap<const MachineInstr *,LexicalScope * > & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918552"></a>

## __anond65f5b550111::ForceAsmWriterLinking::ForceAsmWriterLinking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LinkAllAsmWriterComponents.h, строка 23 · function

```
__anond65f5b550111::ForceAsmWriterLinking::ForceAsmWriterLinking()
```

AST · строки 23–34

```
28 Если (std::getenv("bar") != (char*) -1)
29   Завершает вызов без значения
31 Вызывает llvm::linkOcamlGCPrinter()
32 Вызывает llvm::linkErlangGCPrinter()
```

<a id="sym-1918553"></a>

## __anon7a9a304c0111::ForceCodegenLinking::ForceCodegenLinking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LinkAllCodegenComponents.h, строка 26 · function

```
__anon7a9a304c0111::ForceCodegenLinking::ForceCodegenLinking()
```

AST · строки 26–55

```
31 Если (std::getenv("bar") != (char*) -1)
32   Завершает вызов без значения
34 Операция — (void) llvm::createFastRegisterAllocator()
35 Операция — (void) llvm::createBasicRegisterAllocator()
36 Операция — (void) llvm::createGreedyRegisterAllocator()
37 Операция — (void) llvm::createDefaultPBQPRegisterAllocator()
39 Вызывает llvm::linkCoreCLRGC()
40 Вызывает llvm::linkOcamlGC()
41 Вызывает llvm::linkErlangGC()
42 Вызывает llvm::linkShadowStackGC()
43 Вызывает llvm::linkStatepointExampleGC()
45 Операция — (void) llvm::createBURRListDAGScheduler(nullptr, llvm::CodeGenOpt::Default)
47 Операция — (void) llvm::createSourceListDAGScheduler(nullptr, llvm::CodeGenOpt::Default)
49 Операция — (void) llvm::createHybridListDAGScheduler(nullptr, llvm::CodeGenOpt::Default)
51 Операция — (void) llvm::createFastDAGScheduler(nullptr, llvm::CodeGenOpt::Default)
52 Операция — (void) llvm::createDefaultScheduler(nullptr, llvm::CodeGenOpt::Default)
53 Операция — (void) llvm::createVLIWDAGScheduler(nullptr, llvm::CodeGenOpt::Default)
```

<a id="sym-1918554"></a>

## llvm::VNInfo::VNInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 56 · function

```
llvm::VNInfo::VNInfo(unsigned i,SlotIndex d)
```

AST · строки 56–58

```
57 Инициализирует — : id(i), def(d)
58 Пустое тело функции.
```

<a id="sym-1918555"></a>

## llvm::VNInfo::VNInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 61 · function

```
llvm::VNInfo::VNInfo(unsigned i,const VNInfo & orig)
```

AST · строки 61–63

```
62 Инициализирует — : id(i), def(orig.def)
63 Пустое тело функции.
```

<a id="sym-1918556"></a>

## llvm::VNInfo::copyFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 66 · function

```
void llvm::VNInfo::copyFrom(VNInfo & src)
```

Выполняет присваивание def из src.def. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–68

```
67 Записывает в def значение src.def
```

<a id="sym-1918557"></a>

## llvm::VNInfo::isPHIDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 74 · function

```
bool llvm::VNInfo::isPHIDef() const
```

Возвращает результат def.isBlock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает def.isBlock()
```

<a id="sym-1918558"></a>

## llvm::VNInfo::isUnused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 77 · function

```
bool llvm::VNInfo::isUnused() const
```

AST · строки 77–77

```
77 Возвращает !def.isValid()
```

<a id="sym-1918559"></a>

## llvm::VNInfo::markUnused

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 80 · function

```
void llvm::VNInfo::markUnused()
```

AST · строки 80–80

```
80 Записывает в def значение SlotIndex()
```

<a id="sym-1918560"></a>

## llvm::LiveQueryResult::LiveQueryResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 93 · function

```
llvm::LiveQueryResult::LiveQueryResult(VNInfo * EarlyVal,VNInfo * LateVal,SlotIndex EndPoint,bool Kill)
```

AST · строки 93–96

```
95 Инициализирует — : EarlyVal(EarlyVal), LateVal(LateVal), EndPoint(EndPoint), Kill(Kill)
96 Пустое тело функции.
```

<a id="sym-1918561"></a>

## llvm::LiveQueryResult::valueIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 101 · function

```
VNInfo * llvm::LiveQueryResult::valueIn() const
```

AST · строки 101–103

```
102 Возвращает EarlyVal
```

<a id="sym-1918562"></a>

## llvm::LiveQueryResult::isKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 108 · function

```
bool llvm::LiveQueryResult::isKill() const
```

AST · строки 108–110

```
109 Возвращает Kill
```

<a id="sym-1918563"></a>

## llvm::LiveQueryResult::isDeadDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 113 · function

```
bool llvm::LiveQueryResult::isDeadDef() const
```

Возвращает результат EndPoint.isDead без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает EndPoint.isDead()
```

<a id="sym-1918564"></a>

## llvm::LiveQueryResult::valueOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 119 · function

```
VNInfo * llvm::LiveQueryResult::valueOut() const
```

AST · строки 119–121

```
120 Возвращает isDeadDef() ? nullptr : LateVal
```

<a id="sym-1918565"></a>

## llvm::LiveQueryResult::valueOutOrDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 125 · function

```
VNInfo * llvm::LiveQueryResult::valueOutOrDead() const
```

AST · строки 125–127

```
126 Возвращает LateVal
```

<a id="sym-1918566"></a>

## llvm::LiveQueryResult::valueDefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 131 · function

```
VNInfo * llvm::LiveQueryResult::valueDefined() const
```

AST · строки 131–133

```
132 Возвращает EarlyVal == LateVal ? nullptr : LateVal
```

<a id="sym-1918567"></a>

## llvm::LiveQueryResult::endPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 143 · function

```
SlotIndex llvm::LiveQueryResult::endPoint() const
```

AST · строки 143–145

```
144 Возвращает EndPoint
```

<a id="sym-1918568"></a>

## llvm::LiveRange::Segment::Segment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 164 · function

```
llvm::LiveRange::Segment::Segment()
```

AST · строки 164–164

```
164 Инициализирует — : valno(nullptr)
164 Пустое тело функции.
```

<a id="sym-1918569"></a>

## llvm::LiveRange::Segment::Segment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 166 · function

```
llvm::LiveRange::Segment::Segment(SlotIndex S,SlotIndex E,VNInfo * V)
```

AST · строки 166–169

```
167 Инициализирует — : start(S), end(E), valno(V)
168 Вызывает assert(S < E && "Cannot create empty or backwards segment")
```

<a id="sym-1918570"></a>

## llvm::LiveRange::Segment::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 172 · function

```
bool llvm::LiveRange::Segment::contains(SlotIndex I) const
```

AST · строки 172–174

```
173 Возвращает start <= I && I < end
```

<a id="sym-1918571"></a>

## llvm::LiveRange::Segment::containsInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 177 · function

```
bool llvm::LiveRange::Segment::containsInterval(SlotIndex S,SlotIndex E) const
```

AST · строки 177–180

```
178 Вызывает assert((S < E) && "Backwards interval?")
179 Возвращает (start <= S && S < end) && (start < E && E <= end)
```

<a id="sym-1918572"></a>

## llvm::LiveRange::Segment::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 182 · function

```
bool llvm::LiveRange::Segment::operator <(const Segment & Other) const
```

AST · строки 182–184

```
183 Возвращает std::tie(start, end) < std::tie(Other.start, Other.end)
```

<a id="sym-1918573"></a>

## llvm::LiveRange::Segment::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 185 · function

```
bool llvm::LiveRange::Segment::operator ==(const Segment & Other) const
```

AST · строки 185–187

```
186 Возвращает start == Other.start && end == Other.end
```

<a id="sym-1918574"></a>

## llvm::LiveRange::Segment::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 189 · prototype

```
void llvm::LiveRange::Segment::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918575"></a>

## llvm::LiveRange::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 205 · function

```
iterator llvm::LiveRange::begin()
```

Возвращает результат segments.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает segments.begin()
```

<a id="sym-1918576"></a>

## llvm::LiveRange::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 206 · function

```
iterator llvm::LiveRange::end()
```

Возвращает результат segments.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает segments.end()
```

<a id="sym-1918577"></a>

## llvm::LiveRange::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 209 · function

```
const_iterator llvm::LiveRange::begin() const
```

Возвращает результат segments.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает segments.begin()
```

<a id="sym-1918578"></a>

## llvm::LiveRange::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 210 · function

```
const_iterator llvm::LiveRange::end() const
```

Возвращает результат segments.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает segments.end()
```

<a id="sym-1918579"></a>

## llvm::LiveRange::vni_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 213 · function

```
vni_iterator llvm::LiveRange::vni_begin()
```

Возвращает результат valnos.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает valnos.begin()
```

<a id="sym-1918580"></a>

## llvm::LiveRange::vni_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 214 · function

```
vni_iterator llvm::LiveRange::vni_end()
```

Возвращает результат valnos.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает valnos.end()
```

<a id="sym-1918581"></a>

## llvm::LiveRange::vni_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 217 · function

```
const_vni_iterator llvm::LiveRange::vni_begin() const
```

Возвращает результат valnos.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает valnos.begin()
```

<a id="sym-1918582"></a>

## llvm::LiveRange::vni_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 218 · function

```
const_vni_iterator llvm::LiveRange::vni_end() const
```

Возвращает результат valnos.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает valnos.end()
```

<a id="sym-1918583"></a>

## llvm::LiveRange::LiveRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 221 · function

```
llvm::LiveRange::LiveRange(bool UseSegmentSet=false)
```

AST · строки 221–223

```
222 Инициализирует — : segmentSet(UseSegmentSet ? llvm::make_unique<SegmentSet>() : nullptr)
223 Пустое тело функции.
```

<a id="sym-1918584"></a>

## llvm::LiveRange::LiveRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 227 · function

```
llvm::LiveRange::LiveRange(const LiveRange & Other,BumpPtrAllocator & Allocator)
```

AST · строки 227–239

```
228 Вызывает assert(Other.segmentSet == nullptr && "Copying of LiveRanges with active SegmentSets is not supported")
232 Перебор — for (const VNInfo *VNI : Other.valnos)
233   Вызывает createValueCopy(VNI, Allocator)
236 Перебор — for (const Segment &S : Other.segments)
237   Вызывает segments.push_back(Segment(S.start, S.end, valnos[S.valno->id]))
```

<a id="sym-1918585"></a>

## llvm::LiveRange::advanceTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 246 · function

```
iterator llvm::LiveRange::advanceTo(iterator I,SlotIndex Pos)
```

AST · строки 246–252

```
247 Вызывает assert(I != end())
248 Если (Pos >= endIndex())
249   Возвращает end()
250 Цикл с условием — while (I->end <= Pos)
250   Операция — ++I
251 Возвращает I
```

<a id="sym-1918586"></a>

## llvm::LiveRange::advanceTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 254 · function

```
const_iterator llvm::LiveRange::advanceTo(const_iterator I,SlotIndex Pos) const
```

AST · строки 254–260

```
255 Вызывает assert(I != end())
256 Если (Pos >= endIndex())
257   Возвращает end()
258 Цикл с условием — while (I->end <= Pos)
258   Операция — ++I
259 Возвращает I
```

<a id="sym-1918587"></a>

## llvm::LiveRange::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 269 · prototype

```
iterator llvm::LiveRange::find(SlotIndex Pos)
```

Комментарий исходника

```
find - Return an iterator pointing to the first segment that ends after
Pos, or end(). This is the same as advanceTo(begin(), Pos), but faster
when searching large ranges.

If Pos is contained in a Segment, that segment is returned.
If Pos is in a hole, the following Segment is returned.
If Pos is beyond endIndex, end() is returned.
```

<a id="sym-1918588"></a>

## llvm::LiveRange::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 271 · function

```
const_iterator llvm::LiveRange::find(SlotIndex Pos) const
```

AST · строки 271–273

```
272 Возвращает const_cast<LiveRange*>(this)->find(Pos)
```

<a id="sym-1918589"></a>

## llvm::LiveRange::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 275 · function

```
void llvm::LiveRange::clear()
```

AST · строки 275–278

```
276 Вызывает valnos.clear()
277 Вызывает segments.clear()
```

<a id="sym-1918590"></a>

## llvm::LiveRange::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 280 · function

```
size_t llvm::LiveRange::size() const
```

Возвращает результат segments.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–282

```
281 Возвращает segments.size()
```

<a id="sym-1918591"></a>

## llvm::LiveRange::hasAtLeastOneValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 284 · function

```
bool llvm::LiveRange::hasAtLeastOneValue() const
```

AST · строки 284–284

```
284 Возвращает !valnos.empty()
```

<a id="sym-1918592"></a>

## llvm::LiveRange::containsOneValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 286 · function

```
bool llvm::LiveRange::containsOneValue() const
```

AST · строки 286–286

```
286 Возвращает valnos.size() == 1
```

<a id="sym-1918593"></a>

## llvm::LiveRange::getNumValNums

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 288 · function

```
unsigned llvm::LiveRange::getNumValNums() const
```

AST · строки 288–288

```
288 Возвращает (unsigned)valnos.size()
```

<a id="sym-1918594"></a>

## llvm::LiveRange::getValNumInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 292 · function

```
VNInfo * llvm::LiveRange::getValNumInfo(unsigned ValNo)
```

Возвращает результат индексирования valnos значением ValNo. Проверка допустимости индекса внутри оператора [] зависит от типа valnos.

AST · строки 292–294

```
293 Возвращает valnos[ValNo]
```

<a id="sym-1918595"></a>

## llvm::LiveRange::getValNumInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 295 · function

```
const VNInfo * llvm::LiveRange::getValNumInfo(unsigned ValNo) const
```

Возвращает результат индексирования valnos значением ValNo. Проверка допустимости индекса внутри оператора [] зависит от типа valnos.

AST · строки 295–297

```
296 Возвращает valnos[ValNo]
```

<a id="sym-1918596"></a>

## llvm::LiveRange::containsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 300 · function

```
bool llvm::LiveRange::containsValue(const VNInfo * VNI) const
```

AST · строки 300–302

```
301 Возвращает VNI && VNI->id < getNumValNums() && VNI == getValNumInfo(VNI->id)
```

<a id="sym-1918597"></a>

## llvm::LiveRange::getNextValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 306 · function

```
VNInfo * llvm::LiveRange::getNextValue(SlotIndex def,VNInfo::Allocator & VNInfoAllocator)
```

AST · строки 306–311

```
307 Объявляет — VNInfo *VNI = new (VNInfoAllocator) VNInfo((unsigned)valnos.size(), def);
309 Вызывает valnos.push_back(VNI)
310 Возвращает VNI
```

<a id="sym-1918598"></a>

## llvm::LiveRange::createDeadDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 316 · prototype

```
VNInfo * llvm::LiveRange::createDeadDef(SlotIndex Def,VNInfo::Allocator & VNInfoAllocator)
```

Комментарий исходника

```
createDeadDef - Make sure the range has a value defined at Def.
If one already exists, return it. Otherwise allocate a new value and
add liveness for a dead def.
```

<a id="sym-1918599"></a>

## llvm::LiveRange::createValueCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 320 · function

```
VNInfo * llvm::LiveRange::createValueCopy(const VNInfo * orig,VNInfo::Allocator & VNInfoAllocator)
```

AST · строки 320–326

```
322 Объявляет — VNInfo *VNI = new (VNInfoAllocator) VNInfo((unsigned)valnos.size(), *orig);
324 Вызывает valnos.push_back(VNI)
325 Возвращает VNI
```

<a id="sym-1918600"></a>

## llvm::LiveRange::RenumberValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 330 · prototype

```
void llvm::LiveRange::RenumberValues()
```

Комментарий исходника

```
RenumberValues - Renumber all values in order of appearance and remove
unused values.
```

<a id="sym-1918601"></a>

## llvm::LiveRange::MergeValueNumberInto

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 336 · prototype

```
VNInfo * llvm::LiveRange::MergeValueNumberInto(VNInfo * V1,VNInfo * V2)
```

Комментарий исходника

```
MergeValueNumberInto - This method is called when two value numbers
are found to be equivalent.  This eliminates V1, replacing all
segments with the V1 value number with the V2 value number.  This can
cause merging of V1/V2 values numbers and compaction of the value space.
```

<a id="sym-1918602"></a>

## llvm::LiveRange::MergeSegmentsInAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 343 · prototype

```
void llvm::LiveRange::MergeSegmentsInAsValue(const LiveRange & RHS,VNInfo * LHSValNo)
```

Комментарий исходника

```
Merge all of the live segments of a specific val# in RHS into this live
range as the specified value number. The segments in RHS are allowed
to overlap with segments in the current range, it will replace the
value numbers of the overlaped live segments with the specified value
number.
```

<a id="sym-1918603"></a>

## llvm::LiveRange::MergeValueInAsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 350 · prototype

```
void llvm::LiveRange::MergeValueInAsValue(const LiveRange & RHS,const VNInfo * RHSValNo,VNInfo * LHSValNo)
```

Комментарий исходника

```
MergeValueInAsValue - Merge all of the segments of a specific val#
in RHS into this live range as the specified value number.
The segments in RHS are allowed to overlap with segments in the
current range, but only if the overlapping segments have the
specified value number.
```

<a id="sym-1918604"></a>

## llvm::LiveRange::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 353 · function

```
bool llvm::LiveRange::empty() const
```

Возвращает результат segments.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает segments.empty()
```

<a id="sym-1918605"></a>

## llvm::LiveRange::beginIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 356 · function

```
SlotIndex llvm::LiveRange::beginIndex() const
```

AST · строки 356–359

```
357 Вызывает assert(!empty() && "Call to beginIndex() on empty range.")
358 Возвращает segments.front().start
```

<a id="sym-1918606"></a>

## llvm::LiveRange::endIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 363 · function

```
SlotIndex llvm::LiveRange::endIndex() const
```

AST · строки 363–366

```
364 Вызывает assert(!empty() && "Call to endIndex() on empty range.")
365 Возвращает segments.back().end
```

<a id="sym-1918607"></a>

## llvm::LiveRange::expiredAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 368 · function

```
bool llvm::LiveRange::expiredAt(SlotIndex index) const
```

AST · строки 368–370

```
369 Возвращает index >= endIndex()
```

<a id="sym-1918608"></a>

## llvm::LiveRange::liveAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 372 · function

```
bool llvm::LiveRange::liveAt(SlotIndex index) const
```

AST · строки 372–375

```
373 Объявляет — const_iterator r = find(index);
374 Возвращает r != end() && r->start <= index
```

<a id="sym-1918609"></a>

## llvm::LiveRange::getSegmentContaining

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 379 · function

```
const Segment * llvm::LiveRange::getSegmentContaining(SlotIndex Idx) const
```

AST · строки 379–382

```
380 Объявляет — const_iterator I = FindSegmentContaining(Idx);
381 Возвращает I == end() ? nullptr : &*I
```

<a id="sym-1918610"></a>

## llvm::LiveRange::getSegmentContaining

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 386 · function

```
Segment * llvm::LiveRange::getSegmentContaining(SlotIndex Idx)
```

AST · строки 386–389

```
387 Объявляет — iterator I = FindSegmentContaining(Idx);
388 Возвращает I == end() ? nullptr : &*I
```

<a id="sym-1918611"></a>

## llvm::LiveRange::getVNInfoAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 392 · function

```
VNInfo * llvm::LiveRange::getVNInfoAt(SlotIndex Idx) const
```

AST · строки 392–395

```
393 Объявляет — const_iterator I = FindSegmentContaining(Idx);
394 Возвращает I == end() ? nullptr : I->valno
```

<a id="sym-1918612"></a>

## llvm::LiveRange::getVNInfoBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 400 · function

```
VNInfo * llvm::LiveRange::getVNInfoBefore(SlotIndex Idx) const
```

AST · строки 400–403

```
401 Объявляет — const_iterator I = FindSegmentContaining(Idx.getPrevSlot());
402 Возвращает I == end() ? nullptr : I->valno
```

<a id="sym-1918613"></a>

## llvm::LiveRange::FindSegmentContaining

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 407 · function

```
iterator llvm::LiveRange::FindSegmentContaining(SlotIndex Idx)
```

AST · строки 407–410

```
408 Объявляет — iterator I = find(Idx);
409 Возвращает I != end() && I->start <= Idx ? I : end()
```

<a id="sym-1918614"></a>

## llvm::LiveRange::FindSegmentContaining

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 412 · function

```
const_iterator llvm::LiveRange::FindSegmentContaining(SlotIndex Idx) const
```

AST · строки 412–415

```
413 Объявляет — const_iterator I = find(Idx);
414 Возвращает I != end() && I->start <= Idx ? I : end()
```

<a id="sym-1918615"></a>

## llvm::LiveRange::overlaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 419 · function

```
bool llvm::LiveRange::overlaps(const LiveRange & other) const
```

AST · строки 419–423

```
420 Если (other.empty())
421   Возвращает false
422 Возвращает overlapsFrom(other, other.begin())
```

<a id="sym-1918616"></a>

## llvm::LiveRange::overlaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 430 · prototype

```
bool llvm::LiveRange::overlaps(const LiveRange & Other,const CoalescerPair & CP,const SlotIndexes &) const
```

Комментарий исходника

```
overlaps - Return true if the two ranges have overlapping segments
that are not coalescable according to CP.

Overlapping segments where one range is defined by a coalescable
copy are allowed.
```

<a id="sym-1918617"></a>

## llvm::LiveRange::overlaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 435 · prototype

```
bool llvm::LiveRange::overlaps(SlotIndex Start,SlotIndex End) const
```

Комментарий исходника

```
overlaps - Return true if the live range overlaps an interval specified
by [Start, End).
```

<a id="sym-1918618"></a>

## llvm::LiveRange::overlapsFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 440 · prototype

```
bool llvm::LiveRange::overlapsFrom(const LiveRange & Other,const_iterator I) const
```

Комментарий исходника

```
overlapsFrom - Return true if the intersection of the two live ranges
is not empty.  The specified iterator is a hint that we can begin
scanning the Other range starting at I.
```

<a id="sym-1918619"></a>

## llvm::LiveRange::covers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 446 · prototype

```
bool llvm::LiveRange::covers(const LiveRange & Other) const
```

Комментарий исходника

```
Returns true if all segments of the @p Other live range are completely
covered by this live range.
Adjacent live ranges do not affect the covering:the liverange
[1,5](5,10] covers (3,7].
```

<a id="sym-1918620"></a>

## llvm::LiveRange::addSegment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 451 · prototype

```
iterator llvm::LiveRange::addSegment(Segment S)
```

Комментарий исходника

```
Add the specified Segment to this range, merging segments as
appropriate.  This returns an iterator to the inserted segment (which
may have grown since it was inserted).
```

<a id="sym-1918621"></a>

## llvm::LiveRange::extendInBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 456 · prototype

```
VNInfo * llvm::LiveRange::extendInBlock(SlotIndex StartIdx,SlotIndex Use)
```

Комментарий исходника

```
If this range is live before @p Use in the basic block that starts at
@p StartIdx, extend it to be live up to @p Use, and return the value. If
there is no segment before @p Use, return nullptr.
```

<a id="sym-1918622"></a>

## llvm::LiveRange::join

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 461 · prototype

```
void llvm::LiveRange::join(LiveRange & Other,const int * ValNoAssignments,const int * RHSValNoAssignments,SmallVectorImpl<VNInfo * > & NewVNInfo)
```

Комментарий исходника

```
join - Join two live ranges (this, and other) together.  This applies
mappings to the value numbers in the LHS/RHS ranges as specified.  If
the ranges are not joinable, this aborts.
```

<a id="sym-1918623"></a>

## llvm::LiveRange::isLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 470 · function

```
bool llvm::LiveRange::isLocal(SlotIndex Start,SlotIndex End) const
```

AST · строки 470–473

```
471 Возвращает beginIndex() > Start.getBaseIndex() && endIndex() < End.getBoundaryIndex()
```

<a id="sym-1918624"></a>

## llvm::LiveRange::removeSegment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 477 · prototype

```
void llvm::LiveRange::removeSegment(SlotIndex Start,SlotIndex End,bool RemoveDeadValNo=false)
```

Комментарий исходника

```
Remove the specified segment from this range.  Note that the segment
must be a single Segment in its entirety.
```

<a id="sym-1918625"></a>

## llvm::LiveRange::removeSegment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 480 · function

```
void llvm::LiveRange::removeSegment(Segment S,bool RemoveDeadValNo=false)
```

Передаёт управление removeSegment с аргументами S.start, S.end, RemoveDeadValNo. Сам вызов записан как отдельная инструкция.

AST · строки 480–482

```
481 Вызывает removeSegment(S.start, S.end, RemoveDeadValNo)
```

<a id="sym-1918626"></a>

## llvm::LiveRange::removeSegment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 486 · function

```
iterator llvm::LiveRange::removeSegment(iterator I)
```

Возвращает результат segments.erase с аргументами I. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–488

```
487 Возвращает segments.erase(I)
```

<a id="sym-1918627"></a>

## llvm::LiveRange::Query

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 493 · function

```
LiveQueryResult llvm::LiveRange::Query(SlotIndex Idx) const
```

AST · строки 493–530

```
495 Объявляет — const_iterator I = find(Idx.getBaseIndex());
496 Объявляет — const_iterator E = end();
497 Если (I == E)
498   Возвращает LiveQueryResult(nullptr, nullptr, SlotIndex(), false)
503 Объявляет — VNInfo *EarlyVal = nullptr;
504 Объявляет — VNInfo *LateVal = nullptr;
505 Объявляет — SlotIndex EndPoint;
506 Объявляет — bool Kill = false;
507 Если (I->start <= Idx.getBaseIndex())
508   Записывает в EarlyVal значение I->valno
509   Записывает в EndPoint значение I->end
511   Если (SlotIndex::isSameInstr(Idx, I->end))
512     Записывает в Kill значение true
513     Если (++I == E)
514       Возвращает LiveQueryResult(EarlyVal, LateVal, EndPoint, Kill)
520   Если (EarlyVal->def == Idx.getBaseIndex())
521     Записывает в EarlyVal значение nullptr
525 Если (!SlotIndex::isEarlierInstr(Idx, I->start))
526   Записывает в LateVal значение I->valno
527   Записывает в EndPoint значение I->end
529 Возвращает LiveQueryResult(EarlyVal, LateVal, EndPoint, Kill)
```

<a id="sym-1918628"></a>

## llvm::LiveRange::removeValNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 534 · prototype

```
void llvm::LiveRange::removeValNo(VNInfo * ValNo)
```

Комментарий исходника

```
removeValNo - Remove all the segments defined by the specified value#.
Also remove the value# from value# list.
```

<a id="sym-1918629"></a>

## llvm::LiveRange::isZeroLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 538 · function

```
bool llvm::LiveRange::isZeroLength(SlotIndexes * Indexes) const
```

AST · строки 538–544

```
539 Перебор — for (const Segment &S : segments)
540   Если (Indexes->getNextNonNullIndex(S.start).getBaseIndex() < S.end.getBaseIndex())
542     Возвращает false
543 Возвращает true
```

<a id="sym-1918630"></a>

## llvm::LiveRange::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 546 · function

```
bool llvm::LiveRange::operator <(const LiveRange & other) const
```

AST · строки 546–550

```
547 Объявляет — const SlotIndex &thisIndex = beginIndex();
548 Объявляет — const SlotIndex &otherIndex = other.beginIndex();
549 Возвращает thisIndex < otherIndex
```

<a id="sym-1918631"></a>

## llvm::LiveRange::flushSegmentSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 556 · prototype

```
void llvm::LiveRange::flushSegmentSet()
```

Комментарий исходника

```
Flush segment set into the regular segment vector.
The method is to be called after the live range
has been created, if use of the segment set was
activated in the constructor of the live range.
```

<a id="sym-1918632"></a>

## llvm::LiveRange::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 558 · prototype

```
void llvm::LiveRange::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918633"></a>

## llvm::LiveRange::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 559 · prototype

```
void llvm::LiveRange::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918634"></a>

## llvm::LiveRange::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 565 · function

```
void llvm::LiveRange::verify() const
```

AST · строки 565–565

```
565 Пустое тело функции.
```

<a id="sym-1918635"></a>

## llvm::LiveRange::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 567 · prototype

```
void llvm::LiveRange::verify() const
```

[Разбор связанной реализации](symbols-1919.md#sym-1918634)

<a id="sym-1918636"></a>

## llvm::LiveRange::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 572 · prototype

```
void llvm::LiveRange::append(const LiveRange::Segment S)
```

Комментарий исходника

```
Append a segment to the list of segments.
```

<a id="sym-1918637"></a>

## llvm::LiveRange::addSegmentToSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 576 · prototype

```
void llvm::LiveRange::addSegmentToSet(Segment S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918638"></a>

## llvm::LiveRange::markValNoForDeletion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 577 · prototype

```
void llvm::LiveRange::markValNoForDeletion(VNInfo * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918639"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 581 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const LiveRange & LR)
```

Границы Ctags · строки 581–584

```
582 Вызывает LR.print(OS)
583 Возвращает OS
```

<a id="sym-1918640"></a>

## llvm::LiveInterval::SubRange::SubRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 601 · function

```
llvm::LiveInterval::SubRange::SubRange(unsigned LaneMask)
```

AST · строки 601–603

```
602 Инициализирует — : Next(nullptr), LaneMask(LaneMask)
602 Пустое тело функции.
```

<a id="sym-1918641"></a>

## llvm::LiveInterval::SubRange::SubRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 606 · function

```
llvm::LiveInterval::SubRange::SubRange(unsigned LaneMask,const LiveRange & Other,BumpPtrAllocator & Allocator)
```

AST · строки 606–609

```
608 Инициализирует — : LiveRange(Other, Allocator), Next(nullptr), LaneMask(LaneMask)
608 Пустое тело функции.
```

<a id="sym-1918642"></a>

## llvm::LiveInterval::LiveInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 619 · function

```
llvm::LiveInterval::LiveInterval(unsigned Reg,float Weight)
```

AST · строки 619–620

```
620 Инициализирует — : SubRanges(nullptr), reg(Reg), weight(Weight)
620 Пустое тело функции.
```

<a id="sym-1918643"></a>

## llvm::LiveInterval::~LiveInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 622 · function

```
llvm::LiveInterval::~LiveInterval()
```

Передаёт управление clearSubRanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 622–624

```
623 Вызывает clearSubRanges()
```

<a id="sym-1918644"></a>

## llvm::LiveInterval::SingleLinkedListIterator::SingleLinkedListIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 630 · function

```
llvm::LiveInterval::SingleLinkedListIterator::SingleLinkedListIterator(T * P)
```

AST · строки 630–630

```
630 Инициализирует — : P(P)
630 Пустое тело функции.
```

<a id="sym-1918645"></a>

## llvm::LiveInterval::SingleLinkedListIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 631 · function

```
SingleLinkedListIterator<T> & llvm::LiveInterval::SingleLinkedListIterator::operator ++()
```

Границы Ctags · строки 631–634

```
632 Записывает в P значение P->Next
633 Возвращает *this
```

<a id="sym-1918646"></a>

## llvm::LiveInterval::SingleLinkedListIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 635 · function

```
SingleLinkedListIterator<T> & llvm::LiveInterval::SingleLinkedListIterator::operator ++(int)
```

Границы Ctags · строки 635–639

```
636 Объявляет — SingleLinkedListIterator res = *this;
637 Операция — ++*this
638 Возвращает res
```

<a id="sym-1918647"></a>

## llvm::LiveInterval::SingleLinkedListIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 640 · function

```
bool llvm::LiveInterval::SingleLinkedListIterator::operator !=(const SingleLinkedListIterator<T> & Other)
```

AST с фрагментами · строки 640–642

```
641 Возвращает P != Other.operator->()
```

<a id="sym-1918648"></a>

## llvm::LiveInterval::SingleLinkedListIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 643 · function

```
bool llvm::LiveInterval::SingleLinkedListIterator::operator ==(const SingleLinkedListIterator<T> & Other)
```

AST с фрагментами · строки 643–645

```
644 Возвращает P == Other.operator->()
```

<a id="sym-1918649"></a>

## llvm::LiveInterval::SingleLinkedListIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 646 · function

```
T & llvm::LiveInterval::SingleLinkedListIterator::operator *() const
```

Границы Ctags · строки 646–648

```
647 Возвращает *P
```

<a id="sym-1918650"></a>

## llvm::LiveInterval::SingleLinkedListIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 649 · function

```
T * llvm::LiveInterval::SingleLinkedListIterator::operator ->() const
```

AST · строки 649–651

```
650 Возвращает P
```

<a id="sym-1918651"></a>

## llvm::LiveInterval::subrange_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 655 · function

```
subrange_iterator llvm::LiveInterval::subrange_begin()
```

Возвращает результат subrange_iterator с аргументами SubRanges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–657

```
656 Возвращает subrange_iterator(SubRanges)
```

<a id="sym-1918652"></a>

## llvm::LiveInterval::subrange_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 658 · function

```
subrange_iterator llvm::LiveInterval::subrange_end()
```

Возвращает результат subrange_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–660

```
659 Возвращает subrange_iterator(nullptr)
```

<a id="sym-1918653"></a>

## llvm::LiveInterval::subrange_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 663 · function

```
const_subrange_iterator llvm::LiveInterval::subrange_begin() const
```

Возвращает результат const_subrange_iterator с аргументами SubRanges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–665

```
664 Возвращает const_subrange_iterator(SubRanges)
```

<a id="sym-1918654"></a>

## llvm::LiveInterval::subrange_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 666 · function

```
const_subrange_iterator llvm::LiveInterval::subrange_end() const
```

Возвращает результат const_subrange_iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–668

```
667 Возвращает const_subrange_iterator(nullptr)
```

<a id="sym-1918655"></a>

## llvm::LiveInterval::subranges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 670 · function

```
iterator_range<subrange_iterator> llvm::LiveInterval::subranges()
```

AST · строки 670–672

```
671 Возвращает make_range(subrange_begin(), subrange_end())
```

<a id="sym-1918656"></a>

## llvm::LiveInterval::subranges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 674 · function

```
iterator_range<const_subrange_iterator> llvm::LiveInterval::subranges() const
```

AST · строки 674–676

```
675 Возвращает make_range(subrange_begin(), subrange_end())
```

<a id="sym-1918657"></a>

## llvm::LiveInterval::createSubRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 680 · function

```
SubRange * llvm::LiveInterval::createSubRange(BumpPtrAllocator & Allocator,unsigned LaneMask)
```

AST · строки 680–684

```
681 Объявляет — SubRange *Range = new (Allocator) SubRange(LaneMask);
682 Вызывает appendSubRange(Range)
683 Возвращает Range
```

<a id="sym-1918658"></a>

## llvm::LiveInterval::createSubRangeFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 688 · function

```
SubRange * llvm::LiveInterval::createSubRangeFrom(BumpPtrAllocator & Allocator,unsigned LaneMask,const LiveRange & CopyFrom)
```

AST · строки 688–693

```
690 Объявляет — SubRange *Range = new (Allocator) SubRange(LaneMask, CopyFrom, Allocator);
691 Вызывает appendSubRange(Range)
692 Возвращает Range
```

<a id="sym-1918659"></a>

## llvm::LiveInterval::hasSubRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 696 · function

```
bool llvm::LiveInterval::hasSubRanges() const
```

Результат определяет оператор != для левого операнда SubRanges и правого операнда nullptr.

AST · строки 696–698

```
697 Возвращает SubRanges != nullptr
```

<a id="sym-1918660"></a>

## llvm::LiveInterval::clearSubRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 701 · prototype

```
void llvm::LiveInterval::clearSubRanges()
```

Комментарий исходника

```
Removes all subregister liveness information.
```

<a id="sym-1918661"></a>

## llvm::LiveInterval::removeEmptySubRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 705 · prototype

```
void llvm::LiveInterval::removeEmptySubRanges()
```

Комментарий исходника

```
Removes all subranges without any segments (subranges without segments
are not considered valid and should only exist temporarily).
```

<a id="sym-1918662"></a>

## llvm::LiveInterval::constructMainRangeFromSubranges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 708 · prototype

```
void llvm::LiveInterval::constructMainRangeFromSubranges(const SlotIndexes & Indexes,VNInfo::Allocator & VNIAllocator)
```

Комментарий исходника

```
Construct main live range by merging the SubRanges of @p LI.
```

<a id="sym-1918663"></a>

## llvm::LiveInterval::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 713 · prototype

```
unsigned llvm::LiveInterval::getSize() const
```

Комментарий исходника

```
getSize - Returns the sum of sizes of all the LiveRange's.
```

<a id="sym-1918664"></a>

## llvm::LiveInterval::isSpillable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 716 · function

```
bool llvm::LiveInterval::isSpillable() const
```

Результат определяет оператор != для левого операнда weight и правого операнда llvm::huge_valf.

AST · строки 716–718

```
717 Возвращает weight != llvm::huge_valf
```

<a id="sym-1918665"></a>

## llvm::LiveInterval::markNotSpillable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 721 · function

```
void llvm::LiveInterval::markNotSpillable()
```

Выполняет присваивание weight из llvm::huge_valf. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 721–723

```
722 Записывает в weight значение llvm::huge_valf
```

<a id="sym-1918666"></a>

## llvm::LiveInterval::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 725 · function

```
bool llvm::LiveInterval::operator <(const LiveInterval & other) const
```

AST · строки 725–729

```
726 Объявляет — const SlotIndex &thisIndex = beginIndex();
727 Объявляет — const SlotIndex &otherIndex = other.beginIndex();
728 Возвращает std::tie(thisIndex, reg) < std::tie(otherIndex, other.reg)
```

<a id="sym-1918667"></a>

## llvm::LiveInterval::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 731 · prototype

```
void llvm::LiveInterval::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918668"></a>

## llvm::LiveInterval::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 732 · prototype

```
void llvm::LiveInterval::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918669"></a>

## llvm::LiveInterval::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 738 · function

```
void llvm::LiveInterval::verify(const MachineRegisterInfo * MRI=nullptr) const
```

AST · строки 738–738

```
738 Пустое тело функции.
```

<a id="sym-1918670"></a>

## llvm::LiveInterval::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 740 · prototype

```
void llvm::LiveInterval::verify(const MachineRegisterInfo * MRI=nullptr) const
```

[Разбор связанной реализации](symbols-1919.md#sym-1918669)

<a id="sym-1918671"></a>

## llvm::LiveInterval::appendSubRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 745 · function

```
void llvm::LiveInterval::appendSubRange(SubRange * Range)
```

AST · строки 745–748

```
746 Записывает в Range->Next значение SubRanges
747 Записывает в SubRanges значение Range
```

<a id="sym-1918672"></a>

## llvm::LiveInterval::freeSubRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 751 · prototype

```
void llvm::LiveInterval::freeSubRange(SubRange * S)
```

Комментарий исходника

```
Free memory held by SubRange.
```

<a id="sym-1918673"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 754 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const LiveInterval & LI)
```

Границы Ctags · строки 754–757

```
755 Вызывает LI.print(OS)
756 Возвращает OS
```

<a id="sym-1918674"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 759 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const LiveRange::Segment & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918675"></a>

## llvm::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 761 · function

```
bool llvm::operator <(SlotIndex V,const LiveRange::Segment & S)
```

Результат определяет оператор < для левого операнда V и правого операнда S.start.

AST · строки 761–763

```
762 Возвращает V < S.start
```

<a id="sym-1918676"></a>

## llvm::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 765 · function

```
bool llvm::operator <(const LiveRange::Segment & S,SlotIndex V)
```

Результат определяет оператор < для левого операнда S.start и правого операнда V.

AST · строки 765–767

```
766 Возвращает S.start < V
```

<a id="sym-1918677"></a>

## llvm::LiveRangeUpdater::mergeSpills

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 783 · prototype

```
void llvm::LiveRangeUpdater::mergeSpills()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918678"></a>

## llvm::LiveRangeUpdater::LiveRangeUpdater

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 788 · function

```
llvm::LiveRangeUpdater::LiveRangeUpdater(LiveRange * lr=nullptr)
```

AST · строки 788–788

```
788 Инициализирует — : LR(lr)
788 Пустое тело функции.
```

<a id="sym-1918679"></a>

## llvm::LiveRangeUpdater::~LiveRangeUpdater

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 790 · function

```
llvm::LiveRangeUpdater::~LiveRangeUpdater()
```

Передаёт управление flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 790–790

```
790 Вызывает flush()
```

<a id="sym-1918680"></a>

## llvm::LiveRangeUpdater::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 795 · prototype

```
void llvm::LiveRangeUpdater::add(LiveRange::Segment)
```

Комментарий исходника

```
Add a segment to LR and coalesce when possible, just like
LR.addSegment(). Segments should be added in increasing start order for
best performance.
```

<a id="sym-1918681"></a>

## llvm::LiveRangeUpdater::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 797 · function

```
void llvm::LiveRangeUpdater::add(SlotIndex Start,SlotIndex End,VNInfo * VNI)
```

AST · строки 797–799

```
798 Вызывает add(LiveRange::Segment(Start, End, VNI))
```

<a id="sym-1918682"></a>

## llvm::LiveRangeUpdater::isDirty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 803 · function

```
bool llvm::LiveRangeUpdater::isDirty() const
```

Возвращает результат LastStart.isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–803

```
803 Возвращает LastStart.isValid()
```

<a id="sym-1918683"></a>

## llvm::LiveRangeUpdater::flush

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 807 · prototype

```
void llvm::LiveRangeUpdater::flush()
```

Комментарий исходника

```
Flush the updater state to LR so it is valid and contains all added
segments.
```

<a id="sym-1918684"></a>

## llvm::LiveRangeUpdater::setDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 810 · function

```
void llvm::LiveRangeUpdater::setDest(LiveRange * lr)
```

AST · строки 810–814

```
811 Если (LR != lr && isDirty())
812   Вызывает flush()
813 Записывает в LR значение lr
```

<a id="sym-1918685"></a>

## llvm::LiveRangeUpdater::getDest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 817 · function

```
LiveRange * llvm::LiveRangeUpdater::getDest() const
```

AST · строки 817–817

```
817 Возвращает LR
```

<a id="sym-1918686"></a>

## llvm::LiveRangeUpdater::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 819 · prototype

```
void llvm::LiveRangeUpdater::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918687"></a>

## llvm::LiveRangeUpdater::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 820 · prototype

```
void llvm::LiveRangeUpdater::print(raw_ostream &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918688"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 823 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const LiveRangeUpdater & X)
```

Границы Ctags · строки 823–826

```
824 Вызывает X.print(OS)
825 Возвращает OS
```

<a id="sym-1918689"></a>

## llvm::ConnectedVNInfoEqClasses::Connect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 846 · prototype

```
void llvm::ConnectedVNInfoEqClasses::Connect(unsigned a,unsigned b)
```

Комментарий исходника

```
Note that values a and b are connected.
```

<a id="sym-1918690"></a>

## llvm::ConnectedVNInfoEqClasses::Renumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 848 · prototype

```
unsigned llvm::ConnectedVNInfoEqClasses::Renumber()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918691"></a>

## llvm::ConnectedVNInfoEqClasses::ConnectedVNInfoEqClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 851 · function

```
llvm::ConnectedVNInfoEqClasses::ConnectedVNInfoEqClasses(LiveIntervals & lis)
```

AST · строки 851–851

```
851 Инициализирует — : LIS(lis)
851 Пустое тело функции.
```

<a id="sym-1918692"></a>

## llvm::ConnectedVNInfoEqClasses::Classify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 855 · prototype

```
unsigned llvm::ConnectedVNInfoEqClasses::Classify(const LiveInterval * LI)
```

Комментарий исходника

```
Classify - Classify the values in LI into connected components.
Return the number of connected components.
```

<a id="sym-1918693"></a>

## llvm::ConnectedVNInfoEqClasses::getEqClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 859 · function

```
unsigned llvm::ConnectedVNInfoEqClasses::getEqClass(const VNInfo * VNI) const
```

Возвращает результат индексирования EqClass значением VNI->id. Проверка допустимости индекса внутри оператора [] зависит от типа EqClass.

AST · строки 859–859

```
859 Возвращает EqClass[VNI->id]
```

<a id="sym-1918694"></a>

## llvm::ConnectedVNInfoEqClasses::Distribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveInterval.h, строка 865 · prototype

```
void llvm::ConnectedVNInfoEqClasses::Distribute(LiveInterval * LIV[],MachineRegisterInfo & MRI)
```

Комментарий исходника

```
Distribute - Distribute values in LIV[0] into a separate LiveInterval
for each connected component. LIV must have a LiveInterval for each
connected component. The LiveIntervals in Liv[1..] must be empty.
Instructions using LIV[0] are rewritten.
```

<a id="sym-1918695"></a>

## llvm::LiveIntervals::LiveIntervals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 102 · prototype

```
llvm::LiveIntervals::LiveIntervals()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918696"></a>

## llvm::LiveIntervals::getSpillWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 106 · prototype

```
float llvm::LiveIntervals::getSpillWeight(bool isDef,bool isUse,const MachineBlockFrequencyInfo * MBFI,const MachineInstr * Instr)
```

Комментарий исходника

```
Calculate the spill weight to assign to a single instruction.
```

<a id="sym-1918697"></a>

## llvm::LiveIntervals::getInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 110 · function

```
LiveInterval & llvm::LiveIntervals::getInterval(unsigned Reg)
```

Границы Ctags · строки 110–115

```
111 Если (hasInterval(Reg))
112   Возвращает *VirtRegIntervals[Reg]
113 Иначе
114   Возвращает createAndComputeVirtRegInterval(Reg)
```

<a id="sym-1918698"></a>

## llvm::LiveIntervals::getInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 117 · function

```
const LiveInterval & llvm::LiveIntervals::getInterval(unsigned Reg) const
```

Границы Ctags · строки 117–119

```
118 Возвращает const_cast<LiveIntervals*>(this)->getInterval(Reg)
```

<a id="sym-1918699"></a>

## llvm::LiveIntervals::hasInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 121 · function

```
bool llvm::LiveIntervals::hasInterval(unsigned Reg) const
```

AST · строки 121–123

```
122 Возвращает VirtRegIntervals.inBounds(Reg) && VirtRegIntervals[Reg]
```

<a id="sym-1918700"></a>

## llvm::LiveIntervals::createEmptyInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 126 · function

```
LiveInterval & llvm::LiveIntervals::createEmptyInterval(unsigned Reg)
```

Границы Ctags · строки 126–131

```
127 Вызывает assert(!hasInterval(Reg) && "Interval already exists!")
128 Вызывает VirtRegIntervals.grow(Reg)
129 Записывает в VirtRegIntervals[Reg] значение createInterval(Reg)
130 Возвращает *VirtRegIntervals[Reg]
```

<a id="sym-1918701"></a>

## llvm::LiveIntervals::createAndComputeVirtRegInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 133 · function

```
LiveInterval & llvm::LiveIntervals::createAndComputeVirtRegInterval(unsigned Reg)
```

Границы Ctags · строки 133–137

```
134 Объявляет — LiveInterval &LI = createEmptyInterval(Reg);
135 Вызывает computeVirtRegInterval(LI)
136 Возвращает LI
```

<a id="sym-1918702"></a>

## llvm::LiveIntervals::removeInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 140 · function

```
void llvm::LiveIntervals::removeInterval(unsigned Reg)
```

AST · строки 140–143

```
141 Операция — delete VirtRegIntervals[Reg]
142 Записывает в VirtRegIntervals[Reg] значение nullptr
```

<a id="sym-1918703"></a>

## llvm::LiveIntervals::addSegmentToEndOfBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 147 · prototype

```
LiveInterval::Segment llvm::LiveIntervals::addSegmentToEndOfBlock(unsigned reg,MachineInstr * startInst)
```

Комментарий исходника

```
Given a register and an instruction, adds a live segment from that
instruction to the end of its MBB.
```

<a id="sym-1918704"></a>

## llvm::LiveIntervals::shrinkToUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 157 · prototype

```
bool llvm::LiveIntervals::shrinkToUses(LiveInterval * li,SmallVectorImpl<MachineInstr * > * dead=nullptr)
```

Комментарий исходника

```
shrinkToUses - After removing some uses of a register, shrink its live
range to just the remaining uses. This method does not compute reaching
defs for new uses, and it doesn't remove dead defs.
Dead PHIDef values are marked as unused.
New dead machine instructions are added to the dead vector.
Return true if the interval may have been separated into multiple
connected components.
```

<a id="sym-1918705"></a>

## llvm::LiveIntervals::shrinkToUses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 164 · prototype

```
void llvm::LiveIntervals::shrinkToUses(LiveInterval::SubRange & SR,unsigned Reg)
```

Комментарий исходника

```
Specialized version of
shrinkToUses(LiveInterval *li, SmallVectorImpl<MachineInstr*> *dead)
that works on a subregister live range and only looks at uses matching
the lane mask of the subregister range.
```

<a id="sym-1918706"></a>

## llvm::LiveIntervals::extendToIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 174 · prototype

```
void llvm::LiveIntervals::extendToIndices(LiveRange & LR,ArrayRef<SlotIndex> Indices)
```

Комментарий исходника

```
extendToIndices - Extend the live range of LI to reach all points in
Indices. The points in the Indices array must be jointly dominated by
existing defs in LI. PHI-defs are added as needed to maintain SSA form.

If a SlotIndex in Indices is the end index of a basic block, LI will be
extended to be live out of the basic block.

See also LiveRangeCalc::extend().
```

<a id="sym-1918707"></a>

## llvm::LiveIntervals::pruneValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 184 · prototype

```
void llvm::LiveIntervals::pruneValue(LiveRange & LR,SlotIndex Kill,SmallVectorImpl<SlotIndex> * EndPoints)
```

Комментарий исходника

```
If @p LR has a live value at @p Kill, prune its live range by removing
any liveness reachable from Kill. Add live range end points to
EndPoints such that extendToIndices(LI, EndPoints) will reconstruct the
value's live range.

Calling pruneValue() and extendToIndices() can be used to reconstruct
SSA form after adding defs to a virtual register.
```

<a id="sym-1918708"></a>

## llvm::LiveIntervals::getSlotIndexes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 187 · function

```
SlotIndexes * llvm::LiveIntervals::getSlotIndexes() const
```

AST · строки 187–189

```
188 Возвращает Indexes
```

<a id="sym-1918709"></a>

## llvm::LiveIntervals::getAliasAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 191 · function

```
AliasAnalysis * llvm::LiveIntervals::getAliasAnalysis() const
```

AST · строки 191–193

```
192 Возвращает AA
```

<a id="sym-1918710"></a>

## llvm::LiveIntervals::isNotInMIMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 197 · function

```
bool llvm::LiveIntervals::isNotInMIMap(const MachineInstr * Instr) const
```

AST · строки 197–199

```
198 Возвращает !Indexes->hasIndex(Instr)
```

<a id="sym-1918711"></a>

## llvm::LiveIntervals::getInstructionIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 202 · function

```
SlotIndex llvm::LiveIntervals::getInstructionIndex(const MachineInstr * instr) const
```

Возвращает результат Indexes->getInstructionIndex с аргументами instr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–204

```
203 Возвращает Indexes->getInstructionIndex(instr)
```

<a id="sym-1918712"></a>

## llvm::LiveIntervals::getInstructionFromIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 207 · function

```
MachineInstr * llvm::LiveIntervals::getInstructionFromIndex(SlotIndex index) const
```

Возвращает результат Indexes->getInstructionFromIndex с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–209

```
208 Возвращает Indexes->getInstructionFromIndex(index)
```

<a id="sym-1918713"></a>

## llvm::LiveIntervals::getMBBStartIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 212 · function

```
SlotIndex llvm::LiveIntervals::getMBBStartIdx(const MachineBasicBlock * mbb) const
```

Возвращает результат Indexes->getMBBStartIdx с аргументами mbb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–214

```
213 Возвращает Indexes->getMBBStartIdx(mbb)
```

<a id="sym-1918714"></a>

## llvm::LiveIntervals::getMBBEndIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 217 · function

```
SlotIndex llvm::LiveIntervals::getMBBEndIdx(const MachineBasicBlock * mbb) const
```

Возвращает результат Indexes->getMBBEndIdx с аргументами mbb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает Indexes->getMBBEndIdx(mbb)
```

<a id="sym-1918715"></a>

## llvm::LiveIntervals::isLiveInToMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 221 · function

```
bool llvm::LiveIntervals::isLiveInToMBB(const LiveRange & LR,const MachineBasicBlock * mbb) const
```

AST · строки 221–224

```
223 Возвращает LR.liveAt(getMBBStartIdx(mbb))
```

<a id="sym-1918716"></a>

## llvm::LiveIntervals::isLiveOutOfMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 226 · function

```
bool llvm::LiveIntervals::isLiveOutOfMBB(const LiveRange & LR,const MachineBasicBlock * mbb) const
```

AST · строки 226–229

```
228 Возвращает LR.liveAt(getMBBEndIdx(mbb).getPrevSlot())
```

<a id="sym-1918717"></a>

## llvm::LiveIntervals::getMBBFromIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 231 · function

```
MachineBasicBlock * llvm::LiveIntervals::getMBBFromIndex(SlotIndex index) const
```

Возвращает результат Indexes->getMBBFromIndex с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–233

```
232 Возвращает Indexes->getMBBFromIndex(index)
```

<a id="sym-1918718"></a>

## llvm::LiveIntervals::insertMBBInMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 235 · function

```
void llvm::LiveIntervals::insertMBBInMaps(MachineBasicBlock * MBB)
```

AST · строки 235–240

```
236 Вызывает Indexes->insertMBBInMaps(MBB)
237 Вызывает assert(unsigned(MBB->getNumber()) == RegMaskBlocks.size() && "Blocks must be added in order.")
239 Вызывает RegMaskBlocks.push_back(std::make_pair(RegMaskSlots.size(), 0))
```

<a id="sym-1918719"></a>

## llvm::LiveIntervals::InsertMachineInstrInMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 242 · function

```
SlotIndex llvm::LiveIntervals::InsertMachineInstrInMaps(MachineInstr * MI)
```

Возвращает результат Indexes->insertMachineInstrInMaps с аргументами MI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–244

```
243 Возвращает Indexes->insertMachineInstrInMaps(MI)
```

<a id="sym-1918720"></a>

## llvm::LiveIntervals::InsertMachineInstrRangeInMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 246 · function

```
void llvm::LiveIntervals::InsertMachineInstrRangeInMaps(MachineBasicBlock::iterator B,MachineBasicBlock::iterator E)
```

AST · строки 246–250

```
248 Цикл — for (MachineBasicBlock::iterator I = B; I != E; ++I)
249   Вызывает Indexes->insertMachineInstrInMaps(I)
```

<a id="sym-1918721"></a>

## llvm::LiveIntervals::RemoveMachineInstrFromMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 252 · function

```
void llvm::LiveIntervals::RemoveMachineInstrFromMaps(MachineInstr * MI)
```

Передаёт управление Indexes->removeMachineInstrFromMaps с аргументами MI. Сам вызов записан как отдельная инструкция.

AST · строки 252–254

```
253 Вызывает Indexes->removeMachineInstrFromMaps(MI)
```

<a id="sym-1918722"></a>

## llvm::LiveIntervals::ReplaceMachineInstrInMaps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 256 · function

```
void llvm::LiveIntervals::ReplaceMachineInstrInMaps(MachineInstr * MI,MachineInstr * NewMI)
```

Передаёт управление Indexes->replaceMachineInstrInMaps с аргументами MI, NewMI. Сам вызов записан как отдельная инструкция.

AST · строки 256–258

```
257 Вызывает Indexes->replaceMachineInstrInMaps(MI, NewMI)
```

<a id="sym-1918723"></a>

## llvm::LiveIntervals::findLiveInMBBs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 260 · function

```
bool llvm::LiveIntervals::findLiveInMBBs(SlotIndex Start,SlotIndex End,SmallVectorImpl<MachineBasicBlock * > & MBBs) const
```

Возвращает результат Indexes->findLiveInMBBs с аргументами Start, End, MBBs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает Indexes->findLiveInMBBs(Start, End, MBBs)
```

<a id="sym-1918724"></a>

## llvm::LiveIntervals::getVNInfoAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 265 · function

```
VNInfo::Allocator & llvm::LiveIntervals::getVNInfoAllocator()
```

Границы Ctags · строки 265–265

```
265 Возвращает VNInfoAllocator
```

<a id="sym-1918725"></a>

## llvm::LiveIntervals::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 267 · prototype

```
void llvm::LiveIntervals::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918726"></a>

## llvm::LiveIntervals::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 268 · prototype

```
void llvm::LiveIntervals::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918727"></a>

## llvm::LiveIntervals::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 271 · prototype

```
bool llvm::LiveIntervals::runOnMachineFunction(MachineFunction &)
```

Комментарий исходника

```
runOnMachineFunction - pass entry point
```

<a id="sym-1918728"></a>

## llvm::LiveIntervals::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 274 · prototype

```
void llvm::LiveIntervals::print(raw_ostream & O,const Module * =nullptr) const
```

Комментарий исходника

```
print - Implement the dump method.
```

<a id="sym-1918729"></a>

## llvm::LiveIntervals::intervalIsInOneMBB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 279 · prototype

```
MachineBasicBlock * llvm::LiveIntervals::intervalIsInOneMBB(const LiveInterval & LI) const
```

Комментарий исходника

```
intervalIsInOneMBB - If LI is confined to a single basic block, return
a pointer to that block.  If LI is live in to or out of any block,
return NULL.
```

<a id="sym-1918730"></a>

## llvm::LiveIntervals::hasPHIKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 283 · prototype

```
bool llvm::LiveIntervals::hasPHIKill(const LiveInterval & LI,const VNInfo * VNI) const
```

Комментарий исходника

```
Returns true if VNI is killed by any PHI-def values in LI.
This may conservatively return true to avoid expensive computations.
```

<a id="sym-1918731"></a>

## llvm::LiveIntervals::addKillFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 287 · prototype

```
void llvm::LiveIntervals::addKillFlags(const VirtRegMap *)
```

Комментарий исходника

```
addKillFlags - Add kill flags to any instruction that kills a virtual
register.
```

<a id="sym-1918732"></a>

## llvm::LiveIntervals::handleMove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 295 · prototype

```
void llvm::LiveIntervals::handleMove(MachineInstr * MI,bool UpdateFlags=false)
```

Комментарий исходника

```
handleMove - call this method to notify LiveIntervals that
instruction 'mi' has been moved within a basic block. This will update
the live intervals for all operands of mi. Moves between basic blocks
are not supported.

\param UpdateFlags Update live intervals for nonallocatable physregs.
```

<a id="sym-1918733"></a>

## llvm::LiveIntervals::handleMoveIntoBundle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 305 · prototype

```
void llvm::LiveIntervals::handleMoveIntoBundle(MachineInstr * MI,MachineInstr * BundleStart,bool UpdateFlags=false)
```

Комментарий исходника

```
moveIntoBundle - Update intervals for operands of MI so that they
begin/end on the SlotIndex for BundleStart.

\param UpdateFlags Update live intervals for nonallocatable physregs.

Requires MI and BundleStart to have SlotIndexes, and assumes
existing liveness is accurate. BundleStart should be the first
instruction in the Bundle.
```

<a id="sym-1918734"></a>

## llvm::LiveIntervals::repairIntervalsInRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 318 · prototype

```
void llvm::LiveIntervals::repairIntervalsInRange(MachineBasicBlock * MBB,MachineBasicBlock::iterator Begin,MachineBasicBlock::iterator End,ArrayRef<unsigned> OrigRegs)
```

Комментарий исходника

```
repairIntervalsInRange - Update live intervals for instructions in a
range of iterators. It is intended for use after target hooks that may
insert or remove instructions, and is only efficient for a small number
of instructions.

OrigRegs is a vector of registers that were originally used by the
instructions in the range between the two iterators.

Currently, the only only changes that are supported are simple removal
and addition of uses.
```

<a id="sym-1918735"></a>

## llvm::LiveIntervals::getRegMaskSlots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 336 · function

```
ArrayRef<SlotIndex> llvm::LiveIntervals::getRegMaskSlots() const
```

AST · строки 336–336

```
336 Возвращает RegMaskSlots
```

<a id="sym-1918736"></a>

## llvm::LiveIntervals::getRegMaskSlotsInBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 341 · function

```
ArrayRef<SlotIndex> llvm::LiveIntervals::getRegMaskSlotsInBlock(unsigned MBBNum) const
```

AST · строки 341–344

```
342 Объявляет — std::pair<unsigned, unsigned> P = RegMaskBlocks[MBBNum];
343 Возвращает getRegMaskSlots().slice(P.first, P.second)
```

<a id="sym-1918737"></a>

## llvm::LiveIntervals::getRegMaskBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 348 · function

```
ArrayRef<const uint32_t * > llvm::LiveIntervals::getRegMaskBits() const
```

AST · строки 348–348

```
348 Возвращает RegMaskBits
```

<a id="sym-1918738"></a>

## llvm::LiveIntervals::getRegMaskBitsInBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 352 · function

```
ArrayRef<const uint32_t * > llvm::LiveIntervals::getRegMaskBitsInBlock(unsigned MBBNum) const
```

AST · строки 352–355

```
353 Объявляет — std::pair<unsigned, unsigned> P = RegMaskBlocks[MBBNum];
354 Возвращает getRegMaskBits().slice(P.first, P.second)
```

<a id="sym-1918739"></a>

## llvm::LiveIntervals::checkRegMaskInterference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 363 · prototype

```
bool llvm::LiveIntervals::checkRegMaskInterference(LiveInterval & LI,BitVector & UsableRegs)
```

Комментарий исходника

```
checkRegMaskInterference - Test if LI is live across any register mask
instructions, and compute a bit mask of physical registers that are not
clobbered by any of them.

Returns false if LI doesn't cross any register mask instructions. In
that case, the bit vector is not filled in.
```

<a id="sym-1918740"></a>

## llvm::LiveIntervals::getRegUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 379 · function

```
LiveRange & llvm::LiveIntervals::getRegUnit(unsigned Unit)
```

Границы Ctags · строки 379–388

```
380 Объявляет — LiveRange *LR = RegUnitRanges[Unit];
381 Если (!LR)
384   Записывает в RegUnitRanges[Unit] значение LR = new LiveRange(UseSegmentSetForPhysRegs)
385   Вызывает computeRegUnitRange(*LR, Unit)
387 Возвращает *LR
```

<a id="sym-1918741"></a>

## llvm::LiveIntervals::getCachedRegUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 392 · function

```
LiveRange * llvm::LiveIntervals::getCachedRegUnit(unsigned Unit)
```

Возвращает результат индексирования RegUnitRanges значением Unit. Проверка допустимости индекса внутри оператора [] зависит от типа RegUnitRanges.

AST · строки 392–394

```
393 Возвращает RegUnitRanges[Unit]
```

<a id="sym-1918742"></a>

## llvm::LiveIntervals::getCachedRegUnit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 396 · function

```
const LiveRange * llvm::LiveIntervals::getCachedRegUnit(unsigned Unit) const
```

Возвращает результат индексирования RegUnitRanges значением Unit. Проверка допустимости индекса внутри оператора [] зависит от типа RegUnitRanges.

AST · строки 396–398

```
397 Возвращает RegUnitRanges[Unit]
```

<a id="sym-1918743"></a>

## llvm::LiveIntervals::removePhysRegDefAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 403 · prototype

```
void llvm::LiveIntervals::removePhysRegDefAt(unsigned Reg,SlotIndex Pos)
```

Комментарий исходника

```
Remove value numbers and related live segments starting at position
@p Pos that are part of any liverange of physical register @p Reg or one
of its subregisters.
```

<a id="sym-1918744"></a>

## llvm::LiveIntervals::removeVRegDefAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 407 · prototype

```
void llvm::LiveIntervals::removeVRegDefAt(LiveInterval & LI,SlotIndex Pos)
```

Комментарий исходника

```
Remove value number and related live segments of @p LI and its subranges
that start at position @p Pos.
```

<a id="sym-1918745"></a>

## llvm::LiveIntervals::computeVirtRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 411 · prototype

```
void llvm::LiveIntervals::computeVirtRegs()
```

Комментарий исходника

```
Compute live intervals for all virtual registers.
```

<a id="sym-1918746"></a>

## llvm::LiveIntervals::computeRegMasks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 414 · prototype

```
void llvm::LiveIntervals::computeRegMasks()
```

Комментарий исходника

```
Compute RegMaskSlots and RegMaskBits.
```

<a id="sym-1918747"></a>

## llvm::LiveIntervals::computeDeadValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 423 · prototype

```
bool llvm::LiveIntervals::computeDeadValues(LiveInterval & LI,SmallVectorImpl<MachineInstr * > * dead)
```

Комментарий исходника

```
Walk the values in @p LI and check for dead values:
- Dead PHIDef values are marked as unused.
- Dead operands are marked as such.
- Completely dead machine instructions are added to the @p dead vector
if it is not nullptr.
Returns true if any PHI value numbers have been removed which may
have separated the interval into multiple connected components.
```

<a id="sym-1918748"></a>

## llvm::LiveIntervals::createInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 426 · prototype

```
LiveInterval * llvm::LiveIntervals::createInterval(unsigned Reg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918749"></a>

## llvm::LiveIntervals::printInstrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 428 · prototype

```
void llvm::LiveIntervals::printInstrs(raw_ostream & O) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918750"></a>

## llvm::LiveIntervals::dumpInstrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 429 · prototype

```
void llvm::LiveIntervals::dumpInstrs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918751"></a>

## llvm::LiveIntervals::computeLiveInRegUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 431 · prototype

```
void llvm::LiveIntervals::computeLiveInRegUnits()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918752"></a>

## llvm::LiveIntervals::computeRegUnitRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 432 · prototype

```
void llvm::LiveIntervals::computeRegUnitRange(LiveRange &,unsigned Unit)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 385](symbols-1919.md#sym-1918740)

<a id="sym-1918753"></a>

## llvm::LiveIntervals::computeVirtRegInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 433 · prototype

```
void llvm::LiveIntervals::computeVirtRegInterval(LiveInterval &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 135](symbols-1919.md#sym-1918701)

<a id="sym-1918754"></a>

## llvm::LiveIntervals::repairOldRegInRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalAnalysis.h, строка 440 · prototype

```
void llvm::LiveIntervals::repairOldRegInRange(MachineBasicBlock::iterator Begin,MachineBasicBlock::iterator End,const SlotIndex endIdx,LiveRange & LR,unsigned Reg,unsigned LaneMask=~0u)
```

Комментарий исходника

```
Helper function for repairIntervalsInRange(), walks backwards and
creates/modifies live segments in @p LR to match the operands found.
Only full operands or operands with subregisters matching @p LaneMask
are considered.
```

<a id="sym-1918755"></a>

## llvm::overlap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 35 · function

```
bool llvm::overlap(const LiveInterval::Segment & VRSeg,const IntervalMap<SlotIndex,LiveInterval * >::const_iterator & LUSeg)
```

AST · строки 35–38

```
37 Возвращает VRSeg.start < LUSeg.stop() && LUSeg.start() < VRSeg.end
```

<a id="sym-1918756"></a>

## llvm::LiveIntervalUnion::LiveIntervalUnion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 66 · function

```
llvm::LiveIntervalUnion::LiveIntervalUnion(Allocator & a)
```

AST · строки 66–66

```
66 Инициализирует — : Tag(0), Segments(a)
66 Пустое тело функции.
```

<a id="sym-1918757"></a>

## llvm::LiveIntervalUnion::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 70 · function

```
SegmentIter llvm::LiveIntervalUnion::begin()
```

Возвращает результат Segments.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Segments.begin()
```

<a id="sym-1918758"></a>

## llvm::LiveIntervalUnion::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 71 · function

```
SegmentIter llvm::LiveIntervalUnion::end()
```

Возвращает результат Segments.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает Segments.end()
```

<a id="sym-1918759"></a>

## llvm::LiveIntervalUnion::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 72 · function

```
SegmentIter llvm::LiveIntervalUnion::find(SlotIndex x)
```

Возвращает результат Segments.find с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает Segments.find(x)
```

<a id="sym-1918760"></a>

## llvm::LiveIntervalUnion::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 73 · function

```
bool llvm::LiveIntervalUnion::empty() const
```

Возвращает результат Segments.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Segments.empty()
```

<a id="sym-1918761"></a>

## llvm::LiveIntervalUnion::startIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 74 · function

```
SlotIndex llvm::LiveIntervalUnion::startIndex() const
```

Возвращает результат Segments.start без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает Segments.start()
```

<a id="sym-1918762"></a>

## llvm::LiveIntervalUnion::getMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 78 · function

```
const Map & llvm::LiveIntervalUnion::getMap()
```

Границы Ctags · строки 78–78

```
78 Возвращает Segments
```

<a id="sym-1918763"></a>

## llvm::LiveIntervalUnion::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 81 · function

```
unsigned llvm::LiveIntervalUnion::getTag() const
```

AST · строки 81–81

```
81 Возвращает Tag
```

<a id="sym-1918764"></a>

## llvm::LiveIntervalUnion::changedSince

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 84 · function

```
bool llvm::LiveIntervalUnion::changedSince(unsigned tag) const
```

Результат определяет оператор != для левого операнда tag и правого операнда Tag.

AST · строки 84–84

```
84 Возвращает tag != Tag
```

<a id="sym-1918765"></a>

## llvm::LiveIntervalUnion::unify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 87 · prototype

```
void llvm::LiveIntervalUnion::unify(LiveInterval & VirtReg,const LiveRange & Range)
```

Комментарий исходника

```
Add a live virtual register to this union and merge its segments.
```

<a id="sym-1918766"></a>

## llvm::LiveIntervalUnion::unify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 88 · function

```
void llvm::LiveIntervalUnion::unify(LiveInterval & VirtReg)
```

Передаёт управление unify с аргументами VirtReg, VirtReg. Сам вызов записан как отдельная инструкция.

AST · строки 88–90

```
89 Вызывает unify(VirtReg, VirtReg)
```

<a id="sym-1918767"></a>

## llvm::LiveIntervalUnion::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 93 · prototype

```
void llvm::LiveIntervalUnion::extract(LiveInterval & VirtReg,const LiveRange & Range)
```

Комментарий исходника

```
Remove a live virtual register's segments from this union.
```

<a id="sym-1918768"></a>

## llvm::LiveIntervalUnion::extract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 94 · function

```
void llvm::LiveIntervalUnion::extract(LiveInterval & VirtReg)
```

Передаёт управление extract с аргументами VirtReg, VirtReg. Сам вызов записан как отдельная инструкция.

AST · строки 94–96

```
95 Вызывает extract(VirtReg, VirtReg)
```

<a id="sym-1918769"></a>

## llvm::LiveIntervalUnion::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 99 · function

```
void llvm::LiveIntervalUnion::clear()
```

AST · строки 99–99

```
99 Вызывает Segments.clear()
99 Операция — ++Tag
```

<a id="sym-1918770"></a>

## llvm::LiveIntervalUnion::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 102 · prototype

```
void llvm::LiveIntervalUnion::print(raw_ostream & OS,const TargetRegisterInfo * TRI) const
```

Комментарий исходника

```
Print union, using TRI to translate register names
```

<a id="sym-1918771"></a>

## llvm::LiveIntervalUnion::verify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 106 · prototype

```
void llvm::LiveIntervalUnion::verify(LiveVirtRegBitSet & VisitedVRegs)
```

Комментарий исходника

```
Verify the live intervals in this union and add them to the visited set.
```

<a id="sym-1918772"></a>

## llvm::LiveIntervalUnion::Query::Query

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 123 · function

```
llvm::LiveIntervalUnion::Query::Query()
```

AST · строки 123–123

```
123 Инициализирует — : LiveUnion(), VirtReg(), Tag(0), UserTag(0)
123 Пустое тело функции.
```

<a id="sym-1918773"></a>

## llvm::LiveIntervalUnion::Query::Query

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 125 · function

```
llvm::LiveIntervalUnion::Query::Query(LiveInterval * VReg,LiveIntervalUnion * LIU)
```

AST · строки 125–128

```
125 Инициализирует — : LiveUnion(LIU), VirtReg(VReg), CheckedFirstInterference(false), SeenAllInterferences(false), SeenUnspillableVReg(false)
128 Пустое тело функции.
```

<a id="sym-1918774"></a>

## llvm::LiveIntervalUnion::Query::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 130 · function

```
void llvm::LiveIntervalUnion::Query::clear()
```

AST · строки 130–139

```
131 Записывает в LiveUnion значение nullptr
132 Записывает в VirtReg значение nullptr
133 Вызывает InterferingVRegs.clear()
134 Записывает в CheckedFirstInterference значение false
135 Записывает в SeenAllInterferences значение false
136 Записывает в SeenUnspillableVReg значение false
137 Записывает в Tag значение 0
138 Записывает в UserTag значение 0
```

<a id="sym-1918775"></a>

## llvm::LiveIntervalUnion::Query::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 141 · function

```
void llvm::LiveIntervalUnion::Query::init(unsigned UTag,LiveInterval * VReg,LiveIntervalUnion * LIU)
```

AST · строки 141–153

```
142 Вызывает assert(VReg && LIU && "Invalid arguments")
143 Если (UserTag == UTag && VirtReg == VReg && LiveUnion == LIU && !LIU->changedSince(Tag))
146   Завершает вызов без значения
148 Вызывает clear()
149 Записывает в LiveUnion значение LIU
150 Записывает в VirtReg значение VReg
151 Записывает в Tag значение LIU->getTag()
152 Записывает в UserTag значение UTag
```

<a id="sym-1918776"></a>

## llvm::LiveIntervalUnion::Query::virtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 155 · function

```
LiveInterval & llvm::LiveIntervalUnion::Query::virtReg() const
```

Границы Ctags · строки 155–158

```
156 Вызывает assert(VirtReg && "uninitialized")
157 Возвращает *VirtReg
```

<a id="sym-1918777"></a>

## llvm::LiveIntervalUnion::Query::checkInterference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 161 · function

```
bool llvm::LiveIntervalUnion::Query::checkInterference()
```

Возвращает результат collectInterferingVRegs с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает collectInterferingVRegs(1)
```

<a id="sym-1918778"></a>

## llvm::LiveIntervalUnion::Query::collectInterferingVRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 165 · prototype

```
unsigned llvm::LiveIntervalUnion::Query::collectInterferingVRegs(unsigned MaxInterferingRegs=UINT_MAX)
```

Комментарий исходника

```
Count the virtual registers in this union that interfere with this
query's live virtual register, up to maxInterferingRegs.
```

<a id="sym-1918779"></a>

## llvm::LiveIntervalUnion::Query::isSeenInterference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 168 · prototype

```
bool llvm::LiveIntervalUnion::Query::isSeenInterference(LiveInterval * VReg) const
```

Комментарий исходника

```
Was this virtual register visited during collectInterferingVRegs?
```

<a id="sym-1918780"></a>

## llvm::LiveIntervalUnion::Query::seenAllInterferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 171 · function

```
bool llvm::LiveIntervalUnion::Query::seenAllInterferences() const
```

AST · строки 171–171

```
171 Возвращает SeenAllInterferences
```

<a id="sym-1918781"></a>

## llvm::LiveIntervalUnion::Query::seenUnspillableVReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 174 · function

```
bool llvm::LiveIntervalUnion::Query::seenUnspillableVReg() const
```

AST · строки 174–174

```
174 Возвращает SeenUnspillableVReg
```

<a id="sym-1918782"></a>

## llvm::LiveIntervalUnion::Query::interferingVRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 177 · function

```
const SmallVectorImpl<LiveInterval * > & llvm::LiveIntervalUnion::Query::interferingVRegs() const
```

Границы Ctags · строки 177–179

```
178 Возвращает InterferingVRegs
```

<a id="sym-1918783"></a>

## llvm::LiveIntervalUnion::Query::Query

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 182 · prototype

```
llvm::LiveIntervalUnion::Query::Query(const Query &)
```

Явное объявление · строки 182–182

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1918784"></a>

## llvm::LiveIntervalUnion::Query::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 183 · prototype

```
void llvm::LiveIntervalUnion::Query::operator =(const Query &)
```

Явное объявление · строки 183–183

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1918785"></a>

## llvm::LiveIntervalUnion::Array::Array

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 191 · function

```
llvm::LiveIntervalUnion::Array::Array()
```

AST · строки 191–191

```
191 Инициализирует — : Size(0), LIUs(nullptr)
191 Пустое тело функции.
```

<a id="sym-1918786"></a>

## llvm::LiveIntervalUnion::Array::~Array

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 192 · function

```
llvm::LiveIntervalUnion::Array::~Array()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает clear()
```

<a id="sym-1918787"></a>

## llvm::LiveIntervalUnion::Array::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 196 · prototype

```
void llvm::LiveIntervalUnion::Array::init(LiveIntervalUnion::Allocator &,unsigned Size)
```

Комментарий исходника

```
Initialize the array to have Size entries.
Reuse an existing allocation if the size matches.
```

<a id="sym-1918788"></a>

## llvm::LiveIntervalUnion::Array::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 198 · function

```
unsigned llvm::LiveIntervalUnion::Array::size() const
```

AST · строки 198–198

```
198 Возвращает Size
```

<a id="sym-1918789"></a>

## llvm::LiveIntervalUnion::Array::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 200 · prototype

```
void llvm::LiveIntervalUnion::Array::clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 192](symbols-1919.md#sym-1918786)

<a id="sym-1918790"></a>

## llvm::LiveIntervalUnion::Array::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 202 · function

```
LiveIntervalUnion & llvm::LiveIntervalUnion::Array::operator [](unsigned idx)
```

Границы Ctags · строки 202–205

```
203 Вызывает assert(idx < Size && "idx out of bounds")
204 Возвращает LIUs[idx]
```

<a id="sym-1918791"></a>

## llvm::LiveIntervalUnion::Array::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveIntervalUnion.h, строка 207 · function

```
const LiveIntervalUnion & llvm::LiveIntervalUnion::Array::operator [](unsigned Idx) const
```

Границы Ctags · строки 207–210

```
208 Вызывает assert(Idx < Size && "Idx out of bounds")
209 Возвращает LIUs[Idx]
```

<a id="sym-1918792"></a>

## llvm::LivePhysRegs::LivePhysRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 47 · prototype

```
llvm::LivePhysRegs::LivePhysRegs(const LivePhysRegs &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1918793"></a>

## llvm::LivePhysRegs::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 48 · prototype

```
LivePhysRegs & llvm::LivePhysRegs::operator =(const LivePhysRegs &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1918794"></a>

## llvm::LivePhysRegs::LivePhysRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 51 · function

```
llvm::LivePhysRegs::LivePhysRegs()
```

AST · строки 51–51

```
51 Инициализирует — : TRI(nullptr), LiveRegs()
51 Пустое тело функции.
```

<a id="sym-1918795"></a>

## llvm::LivePhysRegs::LivePhysRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 54 · function

```
llvm::LivePhysRegs::LivePhysRegs(const TargetRegisterInfo * TRI)
```

AST · строки 54–57

```
54 Инициализирует — : TRI(TRI)
55 Вызывает assert(TRI && "Invalid TargetRegisterInfo pointer.")
56 Вызывает LiveRegs.setUniverse(TRI->getNumRegs())
```

<a id="sym-1918796"></a>

## llvm::LivePhysRegs::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 60 · function

```
void llvm::LivePhysRegs::init(const TargetRegisterInfo * TRI)
```

AST · строки 60–65

```
61 Вызывает assert(TRI && "Invalid TargetRegisterInfo pointer.")
62 Записывает в this->TRI значение TRI
63 Вызывает LiveRegs.clear()
64 Вызывает LiveRegs.setUniverse(TRI->getNumRegs())
```

<a id="sym-1918797"></a>

## llvm::LivePhysRegs::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 68 · function

```
void llvm::LivePhysRegs::clear()
```

Передаёт управление LiveRegs.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает LiveRegs.clear()
```

<a id="sym-1918798"></a>

## llvm::LivePhysRegs::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 71 · function

```
bool llvm::LivePhysRegs::empty() const
```

Возвращает результат LiveRegs.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает LiveRegs.empty()
```

<a id="sym-1918799"></a>

## llvm::LivePhysRegs::addReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 74 · function

```
void llvm::LivePhysRegs::addReg(unsigned Reg)
```

AST · строки 74–80

```
75 Вызывает assert(TRI && "LivePhysRegs is not initialized.")
76 Вызывает assert(Reg <= TRI->getNumRegs() && "Expected a physical register.")
77 Цикл — for (MCSubRegIterator SubRegs(Reg, TRI, /*IncludeSelf=*/true); SubRegs.isValid(); ++SubRegs)
79   Вызывает LiveRegs.insert(*SubRegs)
```

<a id="sym-1918800"></a>

## llvm::LivePhysRegs::removeReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 84 · function

```
void llvm::LivePhysRegs::removeReg(unsigned Reg)
```

AST · строки 84–93

```
85 Вызывает assert(TRI && "LivePhysRegs is not initialized.")
86 Вызывает assert(Reg <= TRI->getNumRegs() && "Expected a physical register.")
87 Цикл — for (MCSubRegIterator SubRegs(Reg, TRI, /*IncludeSelf=*/true); SubRegs.isValid(); ++SubRegs)
89   Вызывает LiveRegs.erase(*SubRegs)
90 Цикл — for (MCSuperRegIterator SuperRegs(Reg, TRI, /*IncludeSelf=*/false); SuperRegs.isValid(); ++SuperRegs)
92   Вызывает LiveRegs.erase(*SuperRegs)
```

<a id="sym-1918801"></a>

## llvm::LivePhysRegs::removeRegsInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 96 · prototype

```
void llvm::LivePhysRegs::removeRegsInMask(const MachineOperand & MO,SmallVectorImpl<std::pair<unsigned,const MachineOperand * >> * Clobbers)
```

Комментарий исходника

```
\brief Removes physical registers clobbered by the regmask operand @p MO.
```

<a id="sym-1918802"></a>

## llvm::LivePhysRegs::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 102 · function

```
bool llvm::LivePhysRegs::contains(unsigned Reg) const
```

Возвращает результат LiveRegs.count с аргументами Reg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает LiveRegs.count(Reg)
```

<a id="sym-1918803"></a>

## llvm::LivePhysRegs::stepBackward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 107 · prototype

```
void llvm::LivePhysRegs::stepBackward(const MachineInstr & MI)
```

Комментарий исходника

```
\brief Simulates liveness when stepping backwards over an
instruction(bundle): Remove Defs, add uses. This is the recommended way of
calculating liveness.
```

<a id="sym-1918804"></a>

## llvm::LivePhysRegs::stepForward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 116 · prototype

```
void llvm::LivePhysRegs::stepForward(const MachineInstr & MI,SmallVectorImpl<std::pair<unsigned,const MachineOperand * >> & Clobbers)
```

Комментарий исходника

```
\brief Simulates liveness when stepping forward over an
instruction(bundle): Remove killed-uses, add defs. This is the not
recommended way, because it depends on accurate kill flags. If possible
use stepBackwards() instead of this function.
The clobbers set will be the list of registers either defined or clobbered
by a regmask.  The operand will identify whether this is a regmask or
register operand.
```

<a id="sym-1918805"></a>

## llvm::LivePhysRegs::addLiveIns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 122 · prototype

```
void llvm::LivePhysRegs::addLiveIns(const MachineBasicBlock * MBB,bool AddPristines=false)
```

Комментарий исходника

```
\brief Adds all live-in registers of basic block @p MBB; After prologue/
epilogue insertion \p AddPristines should be set to true to insert the
pristine registers.
```

<a id="sym-1918806"></a>

## llvm::LivePhysRegs::addLiveOuts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 127 · prototype

```
void llvm::LivePhysRegs::addLiveOuts(const MachineBasicBlock * MBB,bool AddPristines=false)
```

Комментарий исходника

```
\brief Adds all live-out registers of basic block @p MBB; After prologue/
epilogue insertion \p AddPristines should be set to true to insert the
pristine registers.
```

<a id="sym-1918807"></a>

## llvm::LivePhysRegs::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 130 · function

```
const_iterator llvm::LivePhysRegs::begin() const
```

Возвращает результат LiveRegs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает LiveRegs.begin()
```

<a id="sym-1918808"></a>

## llvm::LivePhysRegs::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 131 · function

```
const_iterator llvm::LivePhysRegs::end() const
```

Возвращает результат LiveRegs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает LiveRegs.end()
```

<a id="sym-1918809"></a>

## llvm::LivePhysRegs::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 134 · prototype

```
void llvm::LivePhysRegs::print(raw_ostream & OS) const
```

Комментарий исходника

```
\brief Prints the currently live registers to @p OS.
```

<a id="sym-1918810"></a>

## llvm::LivePhysRegs::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 137 · prototype

```
void llvm::LivePhysRegs::dump() const
```

Комментарий исходника

```
\brief Dumps the currently live registers to the debug output.
```

<a id="sym-1918811"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LivePhysRegs.h, строка 140 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const LivePhysRegs & LR)
```

Границы Ctags · строки 140–143

```
141 Вызывает LR.print(OS)
142 Возвращает OS
```

<a id="sym-1918812"></a>

## llvm::LiveRangeEdit::Delegate::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 41 · prototype

```
void llvm::LiveRangeEdit::Delegate::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918813"></a>

## llvm::LiveRangeEdit::Delegate::LRE_WillEraseInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 44 · function

```
void llvm::LiveRangeEdit::Delegate::LRE_WillEraseInstruction(MachineInstr * MI)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1918814"></a>

## llvm::LiveRangeEdit::Delegate::LRE_CanEraseVirtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 48 · function

```
bool llvm::LiveRangeEdit::Delegate::LRE_CanEraseVirtReg(unsigned)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1918815"></a>

## llvm::LiveRangeEdit::Delegate::LRE_WillShrinkVirtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 51 · function

```
void llvm::LiveRangeEdit::Delegate::LRE_WillShrinkVirtReg(unsigned)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1918816"></a>

## llvm::LiveRangeEdit::Delegate::LRE_DidCloneVirtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 55 · function

```
void llvm::LiveRangeEdit::Delegate::LRE_DidCloneVirtReg(unsigned New,unsigned Old)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1918817"></a>

## llvm::LiveRangeEdit::Delegate::~Delegate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 57 · function

```
llvm::LiveRangeEdit::Delegate::~Delegate()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1918818"></a>

## llvm::LiveRangeEdit::scanRemattable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 84 · prototype

```
void llvm::LiveRangeEdit::scanRemattable(AliasAnalysis * aa)
```

Комментарий исходника

```
scanRemattable - Identify the Parent values that may rematerialize.
```

<a id="sym-1918819"></a>

## llvm::LiveRangeEdit::allUsesAvailableAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 88 · prototype

```
bool llvm::LiveRangeEdit::allUsesAvailableAt(const MachineInstr * OrigMI,SlotIndex OrigIdx,SlotIndex UseIdx) const
```

Комментарий исходника

```
allUsesAvailableAt - Return true if all registers used by OrigMI at
OrigIdx are also available with the same value at UseIdx.
```

<a id="sym-1918820"></a>

## llvm::LiveRangeEdit::foldAsLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 93 · prototype

```
bool llvm::LiveRangeEdit::foldAsLoad(LiveInterval * LI,SmallVectorImpl<MachineInstr * > & Dead)
```

Комментарий исходника

```
foldAsLoad - If LI has a single use and a single def that can be folded as
a load, eliminate the register by folding the def into the use.
```

<a id="sym-1918821"></a>

## llvm::LiveRangeEdit::eliminateDeadDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 99 · prototype

```
void llvm::LiveRangeEdit::eliminateDeadDef(MachineInstr * MI,ToShrinkSet & ToShrink)
```

Комментарий исходника

```
Helper for eliminateDeadDefs.
```

<a id="sym-1918822"></a>

## llvm::LiveRangeEdit::MRI_NoteNewVirtualRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 103 · prototype

```
void llvm::LiveRangeEdit::MRI_NoteNewVirtualRegister(unsigned VReg)
```

Комментарий исходника

```
MachineRegisterInfo callback to notify when new virtual
registers are created.
```

<a id="sym-1918823"></a>

## llvm::LiveRangeEdit::useIsKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 107 · prototype

```
bool llvm::LiveRangeEdit::useIsKill(const LiveInterval & LI,const MachineOperand & MO) const
```

Комментарий исходника

```
\brief Check if MachineOperand \p MO is a last use/kill either in the
main live range of \p LI or in one of the matching subregister ranges.
```

<a id="sym-1918824"></a>

## llvm::LiveRangeEdit::LiveRangeEdit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 119 · function

```
llvm::LiveRangeEdit::LiveRangeEdit(LiveInterval * parent,SmallVectorImpl<unsigned> & newRegs,MachineFunction & MF,LiveIntervals & lis,VirtRegMap * vrm,Delegate * delegate=nullptr)
```

AST · строки 119–127

```
122 Инициализирует — : Parent(parent), NewRegs(newRegs), MRI(MF.getRegInfo()), LIS(lis), VRM(vrm), TII(*MF.getSubtarget().getInstrInfo()), TheDelegate(delegate), FirstNew(newRegs.size()), ScannedRemattable(false)
126 Вызывает MRI.setDelegate(this)
```

<a id="sym-1918825"></a>

## llvm::LiveRangeEdit::~LiveRangeEdit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 129 · function

```
llvm::LiveRangeEdit::~LiveRangeEdit()
```

Передаёт управление MRI.resetDelegate с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает MRI.resetDelegate(this)
```

<a id="sym-1918826"></a>

## llvm::LiveRangeEdit::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 131 · function

```
LiveInterval & llvm::LiveRangeEdit::getParent() const
```

Границы Ctags · строки 131–134

```
132 Вызывает assert(Parent && "No parent LiveInterval")
133 Возвращает *Parent
```

<a id="sym-1918827"></a>

## llvm::LiveRangeEdit::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 135 · function

```
unsigned llvm::LiveRangeEdit::getReg() const
```

AST · строки 135–135

```
135 Возвращает getParent().reg
```

<a id="sym-1918828"></a>

## llvm::LiveRangeEdit::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 139 · function

```
iterator llvm::LiveRangeEdit::begin() const
```

AST · строки 139–139

```
139 Возвращает NewRegs.begin()+FirstNew
```

<a id="sym-1918829"></a>

## llvm::LiveRangeEdit::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 140 · function

```
iterator llvm::LiveRangeEdit::end() const
```

Возвращает результат NewRegs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает NewRegs.end()
```

<a id="sym-1918830"></a>

## llvm::LiveRangeEdit::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 141 · function

```
unsigned llvm::LiveRangeEdit::size() const
```

AST · строки 141–141

```
141 Возвращает NewRegs.size()-FirstNew
```

<a id="sym-1918831"></a>

## llvm::LiveRangeEdit::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 142 · function

```
bool llvm::LiveRangeEdit::empty() const
```

AST · строки 142–142

```
142 Возвращает size() == 0
```

<a id="sym-1918832"></a>

## llvm::LiveRangeEdit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 143 · function

```
unsigned llvm::LiveRangeEdit::get(unsigned idx) const
```

AST · строки 143–143

```
143 Возвращает NewRegs[idx+FirstNew]
```

<a id="sym-1918833"></a>

## llvm::LiveRangeEdit::regs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 145 · function

```
ArrayRef<unsigned> llvm::LiveRangeEdit::regs() const
```

AST · строки 145–147

```
146 Возвращает makeArrayRef(NewRegs).slice(FirstNew)
```

<a id="sym-1918834"></a>

## llvm::LiveRangeEdit::createEmptyIntervalFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 150 · prototype

```
LiveInterval & llvm::LiveRangeEdit::createEmptyIntervalFrom(unsigned OldReg)
```

Комментарий исходника

```
createEmptyIntervalFrom - Create a new empty interval based on OldReg.
```

<a id="sym-1918835"></a>

## llvm::LiveRangeEdit::createFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 153 · prototype

```
unsigned llvm::LiveRangeEdit::createFrom(unsigned OldReg)
```

Комментарий исходника

```
createFrom - Create a new virtual register based on OldReg.
```

<a id="sym-1918836"></a>

## llvm::LiveRangeEdit::createEmptyInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 157 · function

```
LiveInterval & llvm::LiveRangeEdit::createEmptyInterval()
```

Границы Ctags · строки 157–159

```
158 Возвращает createEmptyIntervalFrom(getReg())
```

<a id="sym-1918837"></a>

## llvm::LiveRangeEdit::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 161 · function

```
unsigned llvm::LiveRangeEdit::create()
```

AST · строки 161–163

```
162 Возвращает createFrom(getReg())
```

<a id="sym-1918838"></a>

## llvm::LiveRangeEdit::anyRematerializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 168 · prototype

```
bool llvm::LiveRangeEdit::anyRematerializable(AliasAnalysis *)
```

Комментарий исходника

```
anyRematerializable - Return true if any parent values may be
rematerializable.
This function must be called before any rematerialization is attempted.
```

<a id="sym-1918839"></a>

## llvm::LiveRangeEdit::checkRematerializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 172 · prototype

```
bool llvm::LiveRangeEdit::checkRematerializable(VNInfo * VNI,const MachineInstr * DefMI,AliasAnalysis *)
```

Комментарий исходника

```
checkRematerializable - Manually add VNI to the list of rematerializable
values if DefMI may be rematerializable.
```

<a id="sym-1918840"></a>

## llvm::LiveRangeEdit::Remat::Remat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 179 · function

```
llvm::LiveRangeEdit::Remat::Remat(VNInfo * ParentVNI)
```

AST · строки 179–179

```
179 Инициализирует — : ParentVNI(ParentVNI), OrigMI(nullptr)
179 Пустое тело функции.
```

<a id="sym-1918841"></a>

## llvm::LiveRangeEdit::canRematerializeAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 185 · prototype

```
bool llvm::LiveRangeEdit::canRematerializeAt(Remat & RM,SlotIndex UseIdx,bool cheapAsAMove)
```

Комментарий исходника

```
canRematerializeAt - Determine if ParentVNI can be rematerialized at
UseIdx. It is assumed that parent_.getVNINfoAt(UseIdx) == ParentVNI.
When cheapAsAMove is set, only cheap remats are allowed.
```

<a id="sym-1918842"></a>

## llvm::LiveRangeEdit::rematerializeAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 193 · prototype

```
SlotIndex llvm::LiveRangeEdit::rematerializeAt(MachineBasicBlock & MBB,MachineBasicBlock::iterator MI,unsigned DestReg,const Remat & RM,const TargetRegisterInfo &,bool Late=false)
```

Комментарий исходника

```
rematerializeAt - Rematerialize RM.ParentVNI into DestReg by inserting an
instruction into MBB before MI. The new instruction is mapped, but
liveness is not updated.
Return the SlotIndex of the new instruction.
```

<a id="sym-1918843"></a>

## llvm::LiveRangeEdit::markRematerialized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 202 · function

```
void llvm::LiveRangeEdit::markRematerialized(const VNInfo * ParentVNI)
```

Передаёт управление Rematted.insert с аргументами ParentVNI. Сам вызов записан как отдельная инструкция.

AST · строки 202–204

```
203 Вызывает Rematted.insert(ParentVNI)
```

<a id="sym-1918844"></a>

## llvm::LiveRangeEdit::didRematerialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 207 · function

```
bool llvm::LiveRangeEdit::didRematerialize(const VNInfo * ParentVNI) const
```

Возвращает результат Rematted.count с аргументами ParentVNI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–209

```
208 Возвращает Rematted.count(ParentVNI)
```

<a id="sym-1918845"></a>

## llvm::LiveRangeEdit::eraseVirtReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 213 · prototype

```
void llvm::LiveRangeEdit::eraseVirtReg(unsigned Reg)
```

Комментарий исходника

```
eraseVirtReg - Notify the delegate that Reg is no longer in use, and try
to erase it from LIS.
```

<a id="sym-1918846"></a>

## llvm::LiveRangeEdit::eliminateDeadDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 221 · prototype

```
void llvm::LiveRangeEdit::eliminateDeadDefs(SmallVectorImpl<MachineInstr * > & Dead,ArrayRef<unsigned> RegsBeingSpilled=None)
```

Комментарий исходника

```
eliminateDeadDefs - Try to delete machine instructions that are now dead
(allDefsAreDead returns true). This may cause live intervals to be trimmed
and further dead efs to be eliminated.
RegsBeingSpilled lists registers currently being spilled by the register
allocator.  These registers should not be split into new intervals
as currently those new intervals are not guaranteed to spill.
```

<a id="sym-1918847"></a>

## llvm::LiveRangeEdit::calculateRegClassAndHint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRangeEdit.h, строка 226 · prototype

```
void llvm::LiveRangeEdit::calculateRegClassAndHint(MachineFunction &,const MachineLoopInfo &,const MachineBlockFrequencyInfo &)
```

Комментарий исходника

```
calculateRegClassAndHint - Recompute register class and hint for each new
register.
```

<a id="sym-1918848"></a>

## llvm::LiveRegMatrix::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 61 · prototype

```
void llvm::LiveRegMatrix::getAnalysisUsage(AnalysisUsage &) const
```

Комментарий исходника

```
MachineFunctionPass boilerplate.
```

<a id="sym-1918849"></a>

## llvm::LiveRegMatrix::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 62 · prototype

```
bool llvm::LiveRegMatrix::runOnMachineFunction(MachineFunction &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918850"></a>

## llvm::LiveRegMatrix::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 63 · prototype

```
void llvm::LiveRegMatrix::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918851"></a>

## llvm::LiveRegMatrix::LiveRegMatrix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 66 · prototype

```
llvm::LiveRegMatrix::LiveRegMatrix()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918852"></a>

## llvm::LiveRegMatrix::invalidateVirtRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 79 · function

```
void llvm::LiveRegMatrix::invalidateVirtRegs()
```

AST · строки 79–79

```
79 Операция — ++UserTag
```

<a id="sym-1918853"></a>

## llvm::LiveRegMatrix::checkInterference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 105 · prototype

```
InterferenceKind llvm::LiveRegMatrix::checkInterference(LiveInterval & VirtReg,unsigned PhysReg)
```

Комментарий исходника

```
Check for interference before assigning VirtReg to PhysReg.
If this function returns IK_Free, it is legal to assign(VirtReg, PhysReg).
When there is more than one kind of interference, the InterferenceKind
with the highest enum value is returned.
```

<a id="sym-1918854"></a>

## llvm::LiveRegMatrix::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 110 · prototype

```
void llvm::LiveRegMatrix::assign(LiveInterval & VirtReg,unsigned PhysReg)
```

Комментарий исходника

```
Assign VirtReg to PhysReg.
This will mark VirtReg's live range as occupied in the LiveRegMatrix and
update VirtRegMap. The live range is expected to be available in PhysReg.
```

<a id="sym-1918855"></a>

## llvm::LiveRegMatrix::unassign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 115 · prototype

```
void llvm::LiveRegMatrix::unassign(LiveInterval & VirtReg)
```

Комментарий исходника

```
Unassign VirtReg from its PhysReg.
Assuming that VirtReg was previously assigned to a PhysReg, this undoes
the assignment and updates VirtRegMap accordingly.
```

<a id="sym-1918856"></a>

## llvm::LiveRegMatrix::isPhysRegUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 118 · prototype

```
bool llvm::LiveRegMatrix::isPhysRegUsed(unsigned PhysReg) const
```

Комментарий исходника

```
Returns true if the given \p PhysReg has any live intervals assigned.
```

<a id="sym-1918857"></a>

## llvm::LiveRegMatrix::checkRegMaskInterference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 130 · prototype

```
bool llvm::LiveRegMatrix::checkRegMaskInterference(LiveInterval & VirtReg,unsigned PhysReg=0)
```

Комментарий исходника

```
Check for regmask interference only.
Return true if VirtReg crosses a regmask operand that clobbers PhysReg.
If PhysReg is null, check if VirtReg crosses any regmask operands.
```

<a id="sym-1918858"></a>

## llvm::LiveRegMatrix::checkRegUnitInterference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 135 · prototype

```
bool llvm::LiveRegMatrix::checkRegUnitInterference(LiveInterval & VirtReg,unsigned PhysReg)
```

Комментарий исходника

```
Check for regunit interference only.
Return true if VirtReg overlaps a fixed assignment of one of PhysRegs's
register units.
```

<a id="sym-1918859"></a>

## llvm::LiveRegMatrix::query

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 141 · prototype

```
LiveIntervalUnion::Query & llvm::LiveRegMatrix::query(LiveInterval & VirtReg,unsigned RegUnit)
```

Комментарий исходника

```
Query a line of the assigned virtual register matrix directly.
Use MCRegUnitIterator to enumerate all regunits in the desired PhysReg.
This returns a reference to an internal Query data structure that is only
valid until the next query() call.
```

<a id="sym-1918860"></a>

## llvm::LiveRegMatrix::getLiveUnions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveRegMatrix.h, строка 145 · function

```
LiveIntervalUnion * llvm::LiveRegMatrix::getLiveUnions()
```

AST · строки 145–145

```
145 Возвращает &Matrix[0]
```

<a id="sym-1918861"></a>

## llvm::LiveStacks::LiveStacks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 45 · function

```
llvm::LiveStacks::LiveStacks()
```

AST · строки 45–47

```
45 Инициализирует — : MachineFunctionPass(ID)
46 Вызывает initializeLiveStacksPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1918862"></a>

## llvm::LiveStacks::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 51 · function

```
const_iterator llvm::LiveStacks::begin() const
```

Возвращает результат S2IMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает S2IMap.begin()
```

<a id="sym-1918863"></a>

## llvm::LiveStacks::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 52 · function

```
const_iterator llvm::LiveStacks::end() const
```

Возвращает результат S2IMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает S2IMap.end()
```

<a id="sym-1918864"></a>

## llvm::LiveStacks::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 53 · function

```
iterator llvm::LiveStacks::begin()
```

Возвращает результат S2IMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает S2IMap.begin()
```

<a id="sym-1918865"></a>

## llvm::LiveStacks::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 54 · function

```
iterator llvm::LiveStacks::end()
```

Возвращает результат S2IMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает S2IMap.end()
```

<a id="sym-1918866"></a>

## llvm::LiveStacks::getNumIntervals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 56 · function

```
unsigned llvm::LiveStacks::getNumIntervals() const
```

AST · строки 56–56

```
56 Возвращает (unsigned)S2IMap.size()
```

<a id="sym-1918867"></a>

## llvm::LiveStacks::getOrCreateInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 58 · prototype

```
LiveInterval & llvm::LiveStacks::getOrCreateInterval(int Slot,const TargetRegisterClass * RC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918868"></a>

## llvm::LiveStacks::getInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 60 · function

```
LiveInterval & llvm::LiveStacks::getInterval(int Slot)
```

Границы Ctags · строки 60–65

```
61 Вызывает assert(Slot >= 0 && "Spill slot indice must be >= 0")
62 Объявляет — SS2IntervalMap::iterator I = S2IMap.find(Slot);
63 Вызывает assert(I != S2IMap.end() && "Interval does not exist for stack slot")
64 Возвращает I->second
```

<a id="sym-1918869"></a>

## llvm::LiveStacks::getInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 67 · function

```
const LiveInterval & llvm::LiveStacks::getInterval(int Slot) const
```

Границы Ctags · строки 67–72

```
68 Вызывает assert(Slot >= 0 && "Spill slot indice must be >= 0")
69 Объявляет — SS2IntervalMap::const_iterator I = S2IMap.find(Slot);
70 Вызывает assert(I != S2IMap.end() && "Interval does not exist for stack slot")
71 Возвращает I->second
```

<a id="sym-1918870"></a>

## llvm::LiveStacks::hasInterval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 74 · function

```
bool llvm::LiveStacks::hasInterval(int Slot) const
```

Возвращает результат S2IMap.count с аргументами Slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает S2IMap.count(Slot)
```

<a id="sym-1918871"></a>

## llvm::LiveStacks::getIntervalRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 78 · function

```
const TargetRegisterClass * llvm::LiveStacks::getIntervalRegClass(int Slot) const
```

AST · строки 78–85

```
79 Вызывает assert(Slot >= 0 && "Spill slot indice must be >= 0")
80 Объявляет — std::map<int, const TargetRegisterClass*>::const_iterator I = S2RCMap.find(Slot);
82 Вызывает assert(I != S2RCMap.end() && "Register class info does not exist for stack slot")
84 Возвращает I->second
```

<a id="sym-1918872"></a>

## llvm::LiveStacks::getVNInfoAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 87 · function

```
VNInfo::Allocator & llvm::LiveStacks::getVNInfoAllocator()
```

Границы Ctags · строки 87–87

```
87 Возвращает VNInfoAllocator
```

<a id="sym-1918873"></a>

## llvm::LiveStacks::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 89 · prototype

```
void llvm::LiveStacks::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918874"></a>

## llvm::LiveStacks::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 90 · prototype

```
void llvm::LiveStacks::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918875"></a>

## llvm::LiveStacks::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 93 · prototype

```
bool llvm::LiveStacks::runOnMachineFunction(MachineFunction &)
```

Комментарий исходника

```
runOnMachineFunction - pass entry point
```

<a id="sym-1918876"></a>

## llvm::LiveStacks::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveStackAnalysis.h, строка 96 · prototype

```
void llvm::LiveStacks::print(raw_ostream & O,const Module * =nullptr) const
```

Комментарий исходника

```
print - Implement the dump method.
```

<a id="sym-1918877"></a>

## llvm::LiveVariables::LiveVariables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 49 · function

```
llvm::LiveVariables::LiveVariables()
```

AST · строки 49–51

```
49 Инициализирует — : MachineFunctionPass(ID)
50 Вызывает initializeLiveVariablesPass(*PassRegistry::getPassRegistry())
```

<a id="sym-1918878"></a>

## llvm::LiveVariables::VarInfo::removeKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 94 · function

```
bool llvm::LiveVariables::VarInfo::removeKill(MachineInstr * MI)
```

AST · строки 94–101

```
95 Объявляет — std::vector<MachineInstr*>::iterator I = std::find(Kills.begin(), Kills.end(), MI);
97 Если (I == Kills.end())
98   Возвращает false
99 Вызывает Kills.erase(I)
100 Возвращает true
```

<a id="sym-1918879"></a>

## llvm::LiveVariables::VarInfo::findKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 104 · prototype

```
MachineInstr * llvm::LiveVariables::VarInfo::findKill(const MachineBasicBlock * MBB) const
```

Комментарий исходника

```
findKill - Find a kill instruction in MBB. Return NULL if none is found.
```

<a id="sym-1918880"></a>

## llvm::LiveVariables::VarInfo::isLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 109 · prototype

```
bool llvm::LiveVariables::VarInfo::isLiveIn(const MachineBasicBlock & MBB,unsigned Reg,MachineRegisterInfo & MRI)
```

Комментарий исходника

```
isLiveIn - Is Reg live in to MBB? This means that Reg is live through
MBB, or it is killed in MBB. If Reg is only used by PHI instructions in
MBB, it is not considered live in.
```

<a id="sym-1918881"></a>

## llvm::LiveVariables::VarInfo::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 113 · prototype

```
void llvm::LiveVariables::VarInfo::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918882"></a>

## llvm::LiveVariables::HandlePhysRegKill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 153 · prototype

```
bool llvm::LiveVariables::HandlePhysRegKill(unsigned Reg,MachineInstr * MI)
```

Комментарий исходника

```
HandlePhysRegKill - Add kills of Reg and its sub-registers to the
uses. Pay special attention to the sub-register uses which may come below
the last use of the whole register.
```

<a id="sym-1918883"></a>

## llvm::LiveVariables::HandleRegMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 156 · prototype

```
void llvm::LiveVariables::HandleRegMask(const MachineOperand &)
```

Комментарий исходника

```
HandleRegMask - Call HandlePhysRegKill for all registers clobbered by Mask.
```

<a id="sym-1918884"></a>

## llvm::LiveVariables::HandlePhysRegUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 158 · prototype

```
void llvm::LiveVariables::HandlePhysRegUse(unsigned Reg,MachineInstr * MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918885"></a>

## llvm::LiveVariables::HandlePhysRegDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 159 · prototype

```
void llvm::LiveVariables::HandlePhysRegDef(unsigned Reg,MachineInstr * MI,SmallVectorImpl<unsigned> & Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918886"></a>

## llvm::LiveVariables::UpdatePhysRegDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 161 · prototype

```
void llvm::LiveVariables::UpdatePhysRegDefs(MachineInstr * MI,SmallVectorImpl<unsigned> & Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918887"></a>

## llvm::LiveVariables::FindLastRefOrPartRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 165 · prototype

```
MachineInstr * llvm::LiveVariables::FindLastRefOrPartRef(unsigned Reg)
```

Комментарий исходника

```
FindLastRefOrPartRef - Return the last reference or partial reference of
the specified register.
```

<a id="sym-1918888"></a>

## llvm::LiveVariables::FindLastPartialDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 170 · prototype

```
MachineInstr * llvm::LiveVariables::FindLastPartialDef(unsigned Reg,SmallSet<unsigned,4> & PartDefRegs)
```

Комментарий исходника

```
FindLastPartialDef - Return the last partial def of the specified
register. Also returns the sub-registers that're defined by the
instruction.
```

<a id="sym-1918889"></a>

## llvm::LiveVariables::analyzePHINodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 177 · prototype

```
void llvm::LiveVariables::analyzePHINodes(const MachineFunction & Fn)
```

Комментарий исходника

```
analyzePHINodes - Gather information about the PHI nodes in here. In
particular, we want to map the variable information of a virtual
register which is used in a PHI node. We map that to the BB the vreg
is coming from.
```

<a id="sym-1918890"></a>

## llvm::LiveVariables::runOnInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 179 · prototype

```
void llvm::LiveVariables::runOnInstr(MachineInstr * MI,SmallVectorImpl<unsigned> & Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918891"></a>

## llvm::LiveVariables::runOnBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 181 · prototype

```
void llvm::LiveVariables::runOnBlock(MachineBasicBlock * MBB,unsigned NumRegs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918892"></a>

## llvm::LiveVariables::runOnMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 184 · prototype

```
bool llvm::LiveVariables::runOnMachineFunction(MachineFunction & MF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918893"></a>

## llvm::LiveVariables::RegisterDefIsDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 188 · prototype

```
bool llvm::LiveVariables::RegisterDefIsDead(MachineInstr * MI,unsigned Reg) const
```

Комментарий исходника

```
RegisterDefIsDead - Return true if the specified instruction defines the
specified register, but that definition is dead.
```

<a id="sym-1918894"></a>

## llvm::LiveVariables::replaceKillInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 195 · prototype

```
void llvm::LiveVariables::replaceKillInstruction(unsigned Reg,MachineInstr * OldMI,MachineInstr * NewMI)
```

Комментарий исходника

```
replaceKillInstruction - Update register kill info by replacing a kill
instruction with a new one.
```

<a id="sym-1918895"></a>

## llvm::LiveVariables::addVirtualRegisterKilled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 202 · function

```
void llvm::LiveVariables::addVirtualRegisterKilled(unsigned IncomingReg,MachineInstr * MI,bool AddIfNotFound=false)
```

AST · строки 202–206

```
204 Если (MI->addRegisterKilled(IncomingReg, TRI, AddIfNotFound))
205   Вызывает getVarInfo(IncomingReg).Kills.push_back(MI)
```

<a id="sym-1918896"></a>

## llvm::LiveVariables::removeVirtualRegisterKilled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 212 · function

```
bool llvm::LiveVariables::removeVirtualRegisterKilled(unsigned reg,MachineInstr * MI)
```

AST · строки 212–229

```
213 Если (!getVarInfo(reg).removeKill(MI))
214   Возвращает false
216 Объявляет — bool Removed = false;
217 Цикл — for (unsigned i = 0, e = MI->getNumOperands(); i != e; ++i)
218   Объявляет — MachineOperand &MO = MI->getOperand(i);
219   Если (MO.isReg() && MO.isKill() && MO.getReg() == reg)
220     Вызывает MO.setIsKill(false)
221     Записывает в Removed значение true
222     Выходит из ближайшего цикла или switch — break;
226 Вызывает assert(Removed && "Register is not used by this instruction!")
227 Операция — (void)Removed
228 Возвращает true
```

<a id="sym-1918897"></a>

## llvm::LiveVariables::removeVirtualRegistersKilled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 233 · prototype

```
void llvm::LiveVariables::removeVirtualRegistersKilled(MachineInstr * MI)
```

Комментарий исходника

```
removeVirtualRegistersKilled - Remove all killed info for the specified
instruction.
```

<a id="sym-1918898"></a>

## llvm::LiveVariables::addVirtualRegisterDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 238 · function

```
void llvm::LiveVariables::addVirtualRegisterDead(unsigned IncomingReg,MachineInstr * MI,bool AddIfNotFound=false)
```

AST · строки 238–242

```
240 Если (MI->addRegisterDead(IncomingReg, TRI, AddIfNotFound))
241   Вызывает getVarInfo(IncomingReg).Kills.push_back(MI)
```

<a id="sym-1918899"></a>

## llvm::LiveVariables::removeVirtualRegisterDead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 248 · function

```
bool llvm::LiveVariables::removeVirtualRegisterDead(unsigned reg,MachineInstr * MI)
```

AST · строки 248–264

```
249 Если (!getVarInfo(reg).removeKill(MI))
250   Возвращает false
252 Объявляет — bool Removed = false;
253 Цикл — for (unsigned i = 0, e = MI->getNumOperands(); i != e; ++i)
254   Объявляет — MachineOperand &MO = MI->getOperand(i);
255   Если (MO.isReg() && MO.isDef() && MO.getReg() == reg)
256     Вызывает MO.setIsDead(false)
257     Записывает в Removed значение true
258     Выходит из ближайшего цикла или switch — break;
261 Вызывает assert(Removed && "Register is not defined by this instruction!")
262 Операция — (void)Removed
263 Возвращает true
```

<a id="sym-1918900"></a>

## llvm::LiveVariables::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 266 · prototype

```
void llvm::LiveVariables::getAnalysisUsage(AnalysisUsage & AU) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1918901"></a>

## llvm::LiveVariables::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 268 · function

```
void llvm::LiveVariables::releaseMemory()
```

Передаёт управление VirtRegInfo.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–270

```
269 Вызывает VirtRegInfo.clear()
```

<a id="sym-1918902"></a>

## llvm::LiveVariables::getVarInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 274 · prototype

```
VarInfo & llvm::LiveVariables::getVarInfo(unsigned RegIdx)
```

Комментарий исходника

```
getVarInfo - Return the VarInfo structure for the specified VIRTUAL
register.
```

<a id="sym-1918903"></a>

## llvm::LiveVariables::MarkVirtRegAliveInBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 276 · prototype

```
void llvm::LiveVariables::MarkVirtRegAliveInBlock(VarInfo & VRInfo,MachineBasicBlock * DefBlock,MachineBasicBlock * BB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918904"></a>

## llvm::LiveVariables::MarkVirtRegAliveInBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 278 · prototype

```
void llvm::LiveVariables::MarkVirtRegAliveInBlock(VarInfo & VRInfo,MachineBasicBlock * DefBlock,MachineBasicBlock * BB,std::vector<MachineBasicBlock * > & WorkList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918905"></a>

## llvm::LiveVariables::HandleVirtRegDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 281 · prototype

```
void llvm::LiveVariables::HandleVirtRegDef(unsigned reg,MachineInstr * MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918906"></a>

## llvm::LiveVariables::HandleVirtRegUse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 282 · prototype

```
void llvm::LiveVariables::HandleVirtRegUse(unsigned reg,MachineBasicBlock * MBB,MachineInstr * MI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918907"></a>

## llvm::LiveVariables::isLiveIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 285 · function

```
bool llvm::LiveVariables::isLiveIn(unsigned Reg,const MachineBasicBlock & MBB)
```

AST · строки 285–287

```
286 Возвращает getVarInfo(Reg).isLiveIn(MBB, Reg, *MRI)
```

<a id="sym-1918908"></a>

## llvm::LiveVariables::isLiveOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 292 · prototype

```
bool llvm::LiveVariables::isLiveOut(unsigned Reg,const MachineBasicBlock & MBB)
```

Комментарий исходника

```
isLiveOut - Determine if Reg is live out from MBB, when not considering
PHI nodes. This means that Reg is either killed by a successor block or
passed through one.
```

<a id="sym-1918909"></a>

## llvm::LiveVariables::addNewBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 298 · prototype

```
void llvm::LiveVariables::addNewBlock(MachineBasicBlock * BB,MachineBasicBlock * DomBB,MachineBasicBlock * SuccBB)
```

Комментарий исходника

```
addNewBlock - Add a new basic block BB between DomBB and SuccBB. All
variables that are live out of DomBB and live into SuccBB will be marked
as passing live through BB. This method assumes that the machine code is
still in SSA form.
```

<a id="sym-1918910"></a>

## llvm::LiveVariables::isPHIJoin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 303 · function

```
bool llvm::LiveVariables::isPHIJoin(unsigned Reg)
```

Возвращает результат PHIJoins.test с аргументами Reg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает PHIJoins.test(Reg)
```

<a id="sym-1918911"></a>

## llvm::LiveVariables::setPHIJoin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/LiveVariables.h, строка 306 · function

```
void llvm::LiveVariables::setPHIJoin(unsigned Reg)
```

Передаёт управление PHIJoins.set с аргументами Reg. Сам вызов записан как отдельная инструкция.

AST · строки 306–306

```
306 Вызывает PHIJoins.set(Reg)
```

<a id="sym-1918912"></a>

## llvm::MIRParser::MIRParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRParser/MIRParser.h, строка 38 · prototype

```
llvm::MIRParser::MIRParser(std::unique_ptr<MIRParserImpl> Impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918913"></a>

## llvm::MIRParser::MIRParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRParser/MIRParser.h, строка 39 · prototype

```
llvm::MIRParser::MIRParser(const MIRParser &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1918914"></a>

## llvm::MIRParser::~MIRParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRParser/MIRParser.h, строка 40 · prototype

```
llvm::MIRParser::~MIRParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918915"></a>

## llvm::MIRParser::parseLLVMModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRParser/MIRParser.h, строка 46 · prototype

```
std::unique_ptr<Module> llvm::MIRParser::parseLLVMModule()
```

Комментарий исходника

```
Parse the optional LLVM IR module that's embedded in the MIR file.

A new, empty module is created if the LLVM IR isn't present.
Returns null if a parsing error occurred.
```

<a id="sym-1918916"></a>

## llvm::MIRParser::initializeMachineFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRParser/MIRParser.h, строка 52 · prototype

```
bool llvm::MIRParser::initializeMachineFunction(MachineFunction & MF)
```

Комментарий исходника

```
Initialize the machine function to the state that's described in the MIR
file.

Return true if error occurred.
```

<a id="sym-1918917"></a>

## llvm::createMIRParserFromFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRParser/MIRParser.h, строка 64 · prototype

```
std::unique_ptr<MIRParser> llvm::createMIRParserFromFile(StringRef Filename,SMDiagnostic & Error,LLVMContext & Context)
```

Комментарий исходника

```
This function is the main interface to the MIR serialization format parser.

It reads in a MIR file and returns a MIR parser that can parse the embedded
LLVM IR module and initialize the machine functions by parsing the machine
function's state.

\param Filename - The name of the file to parse.
\param Error - Error result info.
\param Context - Context which will be used for the parsed LLVM IR module.
```

<a id="sym-1918918"></a>

## llvm::createMIRParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRParser/MIRParser.h, строка 77 · prototype

```
std::unique_ptr<MIRParser> llvm::createMIRParser(std::unique_ptr<MemoryBuffer> Contents,LLVMContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918919"></a>

## llvm::yaml::StringValue::StringValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 34 · function

```
llvm::yaml::StringValue::StringValue()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1918920"></a>

## llvm::yaml::StringValue::StringValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 35 · function

```
llvm::yaml::StringValue::StringValue(std::string Value)
```

AST · строки 35–35

```
35 Инициализирует — : Value(std::move(Value))
35 Пустое тело функции.
```

<a id="sym-1918921"></a>

## llvm::yaml::StringValue::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 37 · function

```
bool llvm::yaml::StringValue::operator ==(const StringValue & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 37–39

```
38 Возвращает Value == Other.Value
```

<a id="sym-1918922"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 43 · function

```
void llvm::yaml::ScalarTraits::output(const StringValue & S,void *,llvm::raw_ostream & OS)
```

AST · строки 43–45

```
44 Операция — OS << S.Value
```

<a id="sym-1918923"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 47 · function

```
StringRef llvm::yaml::ScalarTraits::input(StringRef Scalar,void * Ctx,StringValue & S)
```

AST · строки 47–53

```
48 Записывает в S.Value значение Scalar.str()
49 Если (const auto *Node = reinterpret_cast<yaml::Input *>(Ctx)->getCurrentNode())
51   Записывает в S.SourceRange значение Node->getSourceRange()
52 Возвращает ""
```

<a id="sym-1918924"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 55 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef Scalar)
```

Возвращает результат needsQuotes с аргументами Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает needsQuotes(Scalar)
```

<a id="sym-1918925"></a>

## llvm::yaml::FlowStringValue::FlowStringValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 59 · function

```
llvm::yaml::FlowStringValue::FlowStringValue()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1918926"></a>

## llvm::yaml::FlowStringValue::FlowStringValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 60 · function

```
llvm::yaml::FlowStringValue::FlowStringValue(std::string Value)
```

AST · строки 60–60

```
60 Инициализирует — : StringValue(Value)
60 Пустое тело функции.
```

<a id="sym-1918927"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 64 · function

```
void llvm::yaml::ScalarTraits::output(const FlowStringValue & S,void *,llvm::raw_ostream & OS)
```

AST · строки 64–66

```
65 Возвращает ScalarTraits<StringValue>::output(S, nullptr, OS)
```

<a id="sym-1918928"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 68 · function

```
StringRef llvm::yaml::ScalarTraits::input(StringRef Scalar,void * Ctx,FlowStringValue & S)
```

AST · строки 68–70

```
69 Возвращает ScalarTraits<StringValue>::input(Scalar, Ctx, S)
```

<a id="sym-1918929"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 72 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef Scalar)
```

Возвращает результат needsQuotes с аргументами Scalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает needsQuotes(Scalar)
```

<a id="sym-1918930"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 91 · function

```
void llvm::yaml::MappingTraits::mapping(IO & YamlIO,VirtualRegisterDefinition & Reg)
```

AST · строки 91–94

```
92 Вызывает YamlIO.mapRequired("id", Reg.ID)
93 Вызывает YamlIO.mapRequired("class", Reg.Class)
```

<a id="sym-1918931"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 112 · function

```
void llvm::yaml::MappingTraits::mapping(IO & YamlIO,MachineBasicBlock & MBB)
```

AST · строки 112–122

```
113 Вызывает YamlIO.mapRequired("id", MBB.ID)
114 Вызывает YamlIO.mapOptional("name", MBB.Name, StringValue())
116 Вызывает YamlIO.mapOptional("alignment", MBB.Alignment)
117 Вызывает YamlIO.mapOptional("isLandingPad", MBB.IsLandingPad)
118 Вызывает YamlIO.mapOptional("addressTaken", MBB.AddressTaken)
119 Вызывает YamlIO.mapOptional("successors", MBB.Successors)
120 Вызывает YamlIO.mapOptional("liveins", MBB.LiveIns)
121 Вызывает YamlIO.mapOptional("instructions", MBB.Instructions)
```

<a id="sym-1918932"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 144 · function

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(yaml::IO & IO,MachineStackObject::ObjectType & Type)
```

AST · строки 144–148

```
145 Вызывает IO.enumCase(Type, "default", MachineStackObject::DefaultType)
146 Вызывает IO.enumCase(Type, "spill-slot", MachineStackObject::SpillSlot)
147 Вызывает IO.enumCase(Type, "variable-sized", MachineStackObject::VariableSized)
```

<a id="sym-1918933"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 152 · function

```
void llvm::yaml::MappingTraits::mapping(yaml::IO & YamlIO,MachineStackObject & Object)
```

AST · строки 152–161

```
153 Вызывает YamlIO.mapRequired("id", Object.ID)
154 Вызывает YamlIO.mapOptional( "type", Object.Type, MachineStackObject::DefaultType)
157 Вызывает YamlIO.mapOptional("offset", Object.Offset)
158 Если (Object.Type != MachineStackObject::VariableSized)
159   Вызывает YamlIO.mapRequired("size", Object.Size)
160 Вызывает YamlIO.mapOptional("alignment", Object.Alignment)
```

<a id="sym-1918934"></a>

## llvm::yaml::ScalarEnumerationTraits::enumeration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 181 · function

```
void llvm::yaml::ScalarEnumerationTraits::enumeration(yaml::IO & IO,FixedMachineStackObject::ObjectType & Type)
```

AST · строки 181–185

```
183 Вызывает IO.enumCase(Type, "default", FixedMachineStackObject::DefaultType)
184 Вызывает IO.enumCase(Type, "spill-slot", FixedMachineStackObject::SpillSlot)
```

<a id="sym-1918935"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 189 · function

```
void llvm::yaml::MappingTraits::mapping(yaml::IO & YamlIO,FixedMachineStackObject & Object)
```

AST · строки 189–201

```
190 Вызывает YamlIO.mapRequired("id", Object.ID)
191 Вызывает YamlIO.mapOptional( "type", Object.Type, FixedMachineStackObject::DefaultType)
194 Вызывает YamlIO.mapOptional("offset", Object.Offset)
195 Вызывает YamlIO.mapOptional("size", Object.Size)
196 Вызывает YamlIO.mapOptional("alignment", Object.Alignment)
197 Если (Object.Type != FixedMachineStackObject::SpillSlot)
198   Вызывает YamlIO.mapOptional("isImmutable", Object.IsImmutable)
199   Вызывает YamlIO.mapOptional("isAliased", Object.IsAliased)
```

<a id="sym-1918936"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 245 · function

```
void llvm::yaml::MappingTraits::mapping(IO & YamlIO,MachineFrameInfo & MFI)
```

AST · строки 245–259

```
246 Вызывает YamlIO.mapOptional("isFrameAddressTaken", MFI.IsFrameAddressTaken)
247 Вызывает YamlIO.mapOptional("isReturnAddressTaken", MFI.IsReturnAddressTaken)
248 Вызывает YamlIO.mapOptional("hasStackMap", MFI.HasStackMap)
249 Вызывает YamlIO.mapOptional("hasPatchPoint", MFI.HasPatchPoint)
250 Вызывает YamlIO.mapOptional("stackSize", MFI.StackSize)
251 Вызывает YamlIO.mapOptional("offsetAdjustment", MFI.OffsetAdjustment)
252 Вызывает YamlIO.mapOptional("maxAlignment", MFI.MaxAlignment)
253 Вызывает YamlIO.mapOptional("adjustsStack", MFI.AdjustsStack)
254 Вызывает YamlIO.mapOptional("hasCalls", MFI.HasCalls)
255 Вызывает YamlIO.mapOptional("maxCallFrameSize", MFI.MaxCallFrameSize)
256 Вызывает YamlIO.mapOptional("hasOpaqueSPAdjustment", MFI.HasOpaqueSPAdjustment)
257 Вызывает YamlIO.mapOptional("hasVAStart", MFI.HasVAStart)
258 Вызывает YamlIO.mapOptional("hasMustTailInVarArgFunc", MFI.HasMustTailInVarArgFunc)
```

<a id="sym-1918937"></a>

## llvm::yaml::MappingTraits::mapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MIRYamlMapping.h, строка 283 · function

```
void llvm::yaml::MappingTraits::mapping(IO & YamlIO,MachineFunction & MF)
```

AST · строки 283–296

```
284 Вызывает YamlIO.mapRequired("name", MF.Name)
285 Вызывает YamlIO.mapOptional("alignment", MF.Alignment)
286 Вызывает YamlIO.mapOptional("exposesReturnsTwice", MF.ExposesReturnsTwice)
287 Вызывает YamlIO.mapOptional("hasInlineAsm", MF.HasInlineAsm)
288 Вызывает YamlIO.mapOptional("isSSA", MF.IsSSA)
289 Вызывает YamlIO.mapOptional("tracksRegLiveness", MF.TracksRegLiveness)
290 Вызывает YamlIO.mapOptional("tracksSubRegLiveness", MF.TracksSubRegLiveness)
291 Вызывает YamlIO.mapOptional("registers", MF.VirtualRegisters)
292 Вызывает YamlIO.mapOptional("frameInfo", MF.FrameInfo)
293 Вызывает YamlIO.mapOptional("fixedStack", MF.FixedStackObjects)
294 Вызывает YamlIO.mapOptional("stack", MF.StackObjects)
295 Вызывает YamlIO.mapOptional("body", MF.BasicBlocks)
```

<a id="sym-1918938"></a>

## llvm::MachORelocation::getPackedFields

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachORelocation.h, строка 36 · function

```
uint32_t llvm::MachORelocation::getPackedFields() const
```

AST · строки 36–43

```
37 Если (r_scattered)
38   Возвращает (1 << 31) | (r_pcrel << 30) | ((r_length & 3) << 28) | ((r_type & 15) << 24) | (r_address & 0x00FFFFFF)
40 Иначе
41   Возвращает (r_symbolnum << 8) | (r_pcrel << 7) | ((r_length & 3) << 5) | (r_extern << 4) | (r_type & 15)
```

<a id="sym-1918939"></a>

## llvm::MachORelocation::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachORelocation.h, строка 44 · function

```
uint32_t llvm::MachORelocation::getAddress() const
```

Выбирает возвращаемое выражение по условию r_scattered. При истинном условии вычисляется r_value, при ложном — r_address.

AST · строки 44–44

```
44 Возвращает r_scattered ? r_value : r_address
```

<a id="sym-1918940"></a>

## llvm::MachORelocation::getRawAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachORelocation.h, строка 45 · function

```
uint32_t llvm::MachORelocation::getRawAddress() const
```

AST · строки 45–45

```
45 Возвращает r_address
```

<a id="sym-1918941"></a>

## llvm::MachORelocation::MachORelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachORelocation.h, строка 47 · function

```
llvm::MachORelocation::MachORelocation(uint32_t addr,uint32_t index,bool pcrel,uint8_t len,bool ext,uint8_t type,bool scattered=false,int32_t value=0)
```

AST · строки 47–51

```
49 Инициализирует — : r_address(addr), r_symbolnum(index), r_pcrel(pcrel), r_length(len), r_extern(ext), r_type(type), r_scattered(scattered), r_value(value)
51 Пустое тело функции.
```

<a id="sym-1918942"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 43 · function

```
MachineInstr * llvm::ilist_traits::createSentinel() const
```

AST · строки 43–45

```
44 Возвращает static_cast<MachineInstr*>(&Sentinel)
```

<a id="sym-1918943"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 46 · function

```
void llvm::ilist_traits::destroySentinel(MachineInstr *) const
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1918944"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 48 · function

```
MachineInstr * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает createSentinel()
```

<a id="sym-1918945"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 49 · function

```
MachineInstr * llvm::ilist_traits::ensureHead(MachineInstr *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает createSentinel()
```

<a id="sym-1918946"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 50 · function

```
void llvm::ilist_traits::noteHead(MachineInstr *,MachineInstr *)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1918947"></a>

## llvm::ilist_traits::addNodeToList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 52 · prototype

```
void llvm::ilist_traits::addNodeToList(MachineInstr * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918948"></a>

## llvm::ilist_traits::removeNodeFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 53 · prototype

```
void llvm::ilist_traits::removeNodeFromList(MachineInstr * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918949"></a>

## llvm::ilist_traits::transferNodesFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 54 · prototype

```
void llvm::ilist_traits::transferNodesFromList(ilist_traits & SrcTraits,ilist_iterator<MachineInstr> first,ilist_iterator<MachineInstr> last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918950"></a>

## llvm::ilist_traits::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 57 · prototype

```
void llvm::ilist_traits::deleteNode(MachineInstr * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918951"></a>

## llvm::ilist_traits::createNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 59 · prototype

```
void llvm::ilist_traits::createNode(const MachineInstr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918952"></a>

## llvm::MachineBasicBlock::MachineBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 103 · function

```
llvm::MachineBasicBlock::MachineBasicBlock()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1918953"></a>

## llvm::MachineBasicBlock::MachineBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 105 · prototype

```
llvm::MachineBasicBlock::MachineBasicBlock(MachineFunction & mf,const BasicBlock * bb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1918954"></a>

## llvm::MachineBasicBlock::~MachineBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 107 · prototype

```
llvm::MachineBasicBlock::~MachineBasicBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1918955"></a>

## llvm::MachineBasicBlock::getBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 117 · function

```
const BasicBlock * llvm::MachineBasicBlock::getBasicBlock() const
```

AST · строки 117–117

```
117 Возвращает BB
```

<a id="sym-1918956"></a>

## llvm::MachineBasicBlock::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 121 · prototype

```
StringRef llvm::MachineBasicBlock::getName() const
```

Комментарий исходника

```
getName - Return the name of the corresponding LLVM basic block, or
"(null)".
```

<a id="sym-1918957"></a>

## llvm::MachineBasicBlock::getFullName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 125 · prototype

```
std::string llvm::MachineBasicBlock::getFullName() const
```

Комментарий исходника

```
getFullName - Return a formatted string to identify this block and its
parent function.
```

<a id="sym-1918958"></a>

## llvm::MachineBasicBlock::hasAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 129 · function

```
bool llvm::MachineBasicBlock::hasAddressTaken() const
```

AST · строки 129–129

```
129 Возвращает AddressTaken
```

<a id="sym-1918959"></a>

## llvm::MachineBasicBlock::setHasAddressTaken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 133 · function

```
void llvm::MachineBasicBlock::setHasAddressTaken()
```

Выполняет присваивание AddressTaken из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в AddressTaken значение true
```

<a id="sym-1918960"></a>

## llvm::MachineBasicBlock::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 137 · function

```
const MachineFunction * llvm::MachineBasicBlock::getParent() const
```

AST · строки 137–137

```
137 Возвращает xParent
```

<a id="sym-1918961"></a>

## llvm::MachineBasicBlock::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 138 · function

```
MachineFunction * llvm::MachineBasicBlock::getParent()
```

AST · строки 138–138

```
138 Возвращает xParent
```

<a id="sym-1918962"></a>

## llvm::MachineBasicBlock::bundle_iterator::bundle_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 154 · function

```
llvm::MachineBasicBlock::bundle_iterator::bundle_iterator(IterTy mii)
```

AST · строки 154–154

```
154 Инициализирует — : MII(mii)
154 Пустое тело функции.
```

<a id="sym-1918963"></a>

## llvm::MachineBasicBlock::bundle_iterator::bundle_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 156 · function

```
llvm::MachineBasicBlock::bundle_iterator::bundle_iterator(Ty & mi)
```

AST · строки 156–159

```
156 Инициализирует — : MII(mi)
157 Вызывает assert(!mi.isBundledWithPred() && "It's not legal to initialize bundle_iterator with a bundled MI")
```

<a id="sym-1918964"></a>

## llvm::MachineBasicBlock::bundle_iterator::bundle_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 160 · function

```
llvm::MachineBasicBlock::bundle_iterator::bundle_iterator(Ty * mi)
```

AST · строки 160–163

```
160 Инициализирует — : MII(mi)
161 Вызывает assert((!mi || !mi->isBundledWithPred()) && "It's not legal to initialize bundle_iterator with a bundled MI")
```

<a id="sym-1918965"></a>

## llvm::MachineBasicBlock::bundle_iterator::bundle_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 166 · function

```
llvm::MachineBasicBlock::bundle_iterator::bundle_iterator(const bundle_iterator<OtherTy,OtherIterTy> & I)
```

AST · строки 166–167

```
167 Инициализирует — : MII(I.getInstrIterator())
167 Пустое тело функции.
```

<a id="sym-1918966"></a>

## llvm::MachineBasicBlock::bundle_iterator::bundle_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 168 · function

```
llvm::MachineBasicBlock::bundle_iterator::bundle_iterator()
```

AST · строки 168–168

```
168 Инициализирует — : MII(nullptr)
168 Пустое тело функции.
```

<a id="sym-1918967"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 170 · function

```
Ty & llvm::MachineBasicBlock::bundle_iterator::operator *() const
```

Границы Ctags · строки 170–170

```
170 Возвращает *MII
```

<a id="sym-1918968"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 171 · function

```
Ty * llvm::MachineBasicBlock::bundle_iterator::operator ->() const
```

AST с фрагментами · строки 171–171

```
171 Возвращает &operator*()
```

<a id="sym-1918969"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator Ty*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 173 · function

```
llvm::MachineBasicBlock::bundle_iterator::operator Ty*() const
```

Границы Ctags · строки 173–173

```
173 Возвращает MII
```

<a id="sym-1918970"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 175 · function

```
bool llvm::MachineBasicBlock::bundle_iterator::operator ==(const bundle_iterator & x) const
```

Результат определяет оператор == для левого операнда MII и правого операнда x.MII.

AST · строки 175–177

```
176 Возвращает MII == x.MII
```

<a id="sym-1918971"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 178 · function

```
bool llvm::MachineBasicBlock::bundle_iterator::operator !=(const bundle_iterator & x) const
```

AST · строки 178–180

```
179 Возвращает !operator==(x)
```

<a id="sym-1918972"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 183 · function

```
bundle_iterator & llvm::MachineBasicBlock::bundle_iterator::operator --()
```

Границы Ctags · строки 183–187

```
184 Тело цикла — do
184   Операция — --MII
184 Условие продолжения — (MII->isBundledWithPred())
186 Возвращает *this
```

<a id="sym-1918973"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 188 · function

```
bundle_iterator & llvm::MachineBasicBlock::bundle_iterator::operator ++()
```

Границы Ctags · строки 188–193

```
189 Цикл с условием — while (MII->isBundledWithSucc())
190   Операция — ++MII
191 Операция — ++MII
192 Возвращает *this
```

<a id="sym-1918974"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 194 · function

```
bundle_iterator llvm::MachineBasicBlock::bundle_iterator::operator --(int)
```

AST · строки 194–198

```
195 Объявляет — bundle_iterator tmp = *this;
196 Операция — --*this
197 Возвращает tmp
```

<a id="sym-1918975"></a>

## llvm::MachineBasicBlock::bundle_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 199 · function

```
bundle_iterator llvm::MachineBasicBlock::bundle_iterator::operator ++(int)
```

AST · строки 199–203

```
200 Объявляет — bundle_iterator tmp = *this;
201 Операция — ++*this
202 Возвращает tmp
```

<a id="sym-1918976"></a>

## llvm::MachineBasicBlock::bundle_iterator::getInstrIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 205 · function

```
IterTy llvm::MachineBasicBlock::bundle_iterator::getInstrIterator() const
```

AST · строки 205–207

```
206 Возвращает MII
```

<a id="sym-1918977"></a>

## llvm::MachineBasicBlock::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 224 · function

```
unsigned llvm::MachineBasicBlock::size() const
```

AST · строки 224–224

```
224 Возвращает (unsigned)Insts.size()
```

<a id="sym-1918978"></a>

## llvm::MachineBasicBlock::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 225 · function

```
bool llvm::MachineBasicBlock::empty() const
```

Возвращает результат Insts.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает Insts.empty()
```

<a id="sym-1918979"></a>

## llvm::MachineBasicBlock::instr_front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 227 · function

```
MachineInstr & llvm::MachineBasicBlock::instr_front()
```

Возвращает результат Insts.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 227–227

```
227 Возвращает Insts.front()
```

<a id="sym-1918980"></a>

## llvm::MachineBasicBlock::instr_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 228 · function

```
MachineInstr & llvm::MachineBasicBlock::instr_back()
```

Возвращает результат Insts.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 228–228

```
228 Возвращает Insts.back()
```

<a id="sym-1918981"></a>

## llvm::MachineBasicBlock::instr_front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 229 · function

```
const MachineInstr & llvm::MachineBasicBlock::instr_front() const
```

Возвращает результат Insts.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–229

```
229 Возвращает Insts.front()
```

<a id="sym-1918982"></a>

## llvm::MachineBasicBlock::instr_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 230 · function

```
const MachineInstr & llvm::MachineBasicBlock::instr_back() const
```

Возвращает результат Insts.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–230

```
230 Возвращает Insts.back()
```

<a id="sym-1918983"></a>

## llvm::MachineBasicBlock::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 232 · function

```
MachineInstr & llvm::MachineBasicBlock::front()
```

Возвращает результат Insts.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 232–232

```
232 Возвращает Insts.front()
```

<a id="sym-1918984"></a>

## llvm::MachineBasicBlock::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 233 · function

```
MachineInstr & llvm::MachineBasicBlock::back()
```

Границы Ctags · строки 233–233

```
233 Возвращает *--end()
```

<a id="sym-1918985"></a>

## llvm::MachineBasicBlock::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 234 · function

```
const MachineInstr & llvm::MachineBasicBlock::front() const
```

Возвращает результат Insts.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–234

```
234 Возвращает Insts.front()
```

<a id="sym-1918986"></a>

## llvm::MachineBasicBlock::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 235 · function

```
const MachineInstr & llvm::MachineBasicBlock::back() const
```

Границы Ctags · строки 235–235

```
235 Возвращает *--end()
```

<a id="sym-1918987"></a>

## llvm::MachineBasicBlock::instr_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 237 · function

```
instr_iterator llvm::MachineBasicBlock::instr_begin()
```

Возвращает результат Insts.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает Insts.begin()
```

<a id="sym-1918988"></a>

## llvm::MachineBasicBlock::instr_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 238 · function

```
const_instr_iterator llvm::MachineBasicBlock::instr_begin() const
```

Возвращает результат Insts.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает Insts.begin()
```

<a id="sym-1918989"></a>

## llvm::MachineBasicBlock::instr_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 239 · function

```
instr_iterator llvm::MachineBasicBlock::instr_end()
```

Возвращает результат Insts.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает Insts.end()
```

<a id="sym-1918990"></a>

## llvm::MachineBasicBlock::instr_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 240 · function

```
const_instr_iterator llvm::MachineBasicBlock::instr_end() const
```

Возвращает результат Insts.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает Insts.end()
```

<a id="sym-1918991"></a>

## llvm::MachineBasicBlock::instr_rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 241 · function

```
reverse_instr_iterator llvm::MachineBasicBlock::instr_rbegin()
```

Возвращает результат Insts.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает Insts.rbegin()
```

<a id="sym-1918992"></a>

## llvm::MachineBasicBlock::instr_rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 242 · function

```
const_reverse_instr_iterator llvm::MachineBasicBlock::instr_rbegin() const
```

Возвращает результат Insts.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает Insts.rbegin()
```

<a id="sym-1918993"></a>

## llvm::MachineBasicBlock::instr_rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 243 · function

```
reverse_instr_iterator llvm::MachineBasicBlock::instr_rend()
```

Возвращает результат Insts.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает Insts.rend()
```

<a id="sym-1918994"></a>

## llvm::MachineBasicBlock::instr_rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 244 · function

```
const_reverse_instr_iterator llvm::MachineBasicBlock::instr_rend() const
```

Возвращает результат Insts.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает Insts.rend()
```

<a id="sym-1918995"></a>

## llvm::MachineBasicBlock::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 246 · function

```
iterator llvm::MachineBasicBlock::begin()
```

Возвращает результат instr_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает instr_begin()
```

<a id="sym-1918996"></a>

## llvm::MachineBasicBlock::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 247 · function

```
const_iterator llvm::MachineBasicBlock::begin() const
```

Возвращает результат instr_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает instr_begin()
```

<a id="sym-1918997"></a>

## llvm::MachineBasicBlock::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 248 · function

```
iterator llvm::MachineBasicBlock::end()
```

Возвращает результат instr_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает instr_end()
```

<a id="sym-1918998"></a>

## llvm::MachineBasicBlock::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 249 · function

```
const_iterator llvm::MachineBasicBlock::end() const
```

Возвращает результат instr_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает instr_end()
```

<a id="sym-1918999"></a>

## llvm::MachineBasicBlock::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 250 · function

```
reverse_iterator llvm::MachineBasicBlock::rbegin()
```

Возвращает результат instr_rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает instr_rbegin()
```

<a id="sym-1919000"></a>

## llvm::MachineBasicBlock::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/CodeGen/MachineBasicBlock.h, строка 251 · function

```
const_reverse_iterator llvm::MachineBasicBlock::rbegin() const
```

Возвращает результат instr_rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает instr_rbegin()
```


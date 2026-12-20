# Записи 962001–963000

[По модулям](README.md) · [Предыдущий том](symbols-0962.md) · [Следующий том](symbols-0964.md)

<a id="sym-962001"></a>

## CrossCompiler::ConvertAttributeToMetaDataSemantic

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 126 · function

```
FString CrossCompiler::ConvertAttributeToMetaDataSemantic(const ANSICHAR * AttributeName,const SpvBuiltIn BuiltIn,bool bIsInput)
```

AST · строки 126–149

```
128 Если (const TCHAR* BuiltInName = SpirvBuiltinToString(BuiltIn))
130   Возвращает FString(BuiltInName)
132 Иначе
134   Вызывает check(AttributeName != nullptr && *AttributeName != '\0')
135   Объявляет — FString InSemantic = ANSI_TO_TCHAR(AttributeName);
136   Объявляет — FString OutSemantic = (bIsInput ? TEXT("in_") : TEXT("out_"));
138   Если (InSemantic.StartsWith(TEXT("SV_")))
140     Обновляет OutSemantic операцией += с InSemantic.Right(InSemantic.Len() - 3)
142   Иначе
144     Обновляет OutSemantic операцией += с InSemantic
147   Возвращает OutSemantic
```

<a id="sym-962002"></a>

## CrossCompiler::FlattenAttributeArrayDimension

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 152 · function

```
uint32 CrossCompiler::FlattenAttributeArrayDimension(const SpvReflectInterfaceVariable & Attribute,uint32 FirstArrayDim=0)
```

AST · строки 152–160

```
154 Объявляет — uint32 FlattenedArrayDim = 1;
155 Цикл — for (uint32 ArrayDimIndex = FirstArrayDim; ArrayDimIndex < Attribute.array.dims_count; ++ArrayDimIndex)
157   Обновляет FlattenedArrayDim операцией *= с Attribute.array.dims[ArrayDimIndex]
159 Возвращает FlattenedArrayDim
```

<a id="sym-962003"></a>

## CrossCompiler::FindIndexInHlslSemantic

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 163 · function

```
int32 CrossCompiler::FindIndexInHlslSemantic(const FString & Semantic)
```

AST · строки 163–175

```
165 Объявляет — int32 Index = Semantic.Len();
166 Если (Index > 0 && FChar::IsDigit(Semantic[Index - 1]))
168   Цикл с условием — while (Index > 0 && FChar::IsDigit(Semantic[Index - 1]))
170     Операция — --Index
172   Возвращает Index
174 Возвращает INDEX_NONE
```

<a id="sym-962004"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteIOAttribute

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 178 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteIOAttribute(FString & OutMetaData,const TCHAR * AttributeName,const TCHAR * TypeSpecifier,int32 Location,bool bLocationPrefix,bool bLocationSuffix)
```

AST · строки 178–197

```
180 Вызывает MetaDataPrintf(OutMetaData, TEXT("%s"), TypeSpecifier)
181 Если (bLocationPrefix)
183   Обновляет OutMetaData операцией += с FString::Printf(TEXT(";%d:"), Location)
185 Иначе
187   Обновляет OutMetaData операцией += с TEXT(":")
189 Если (bLocationSuffix)
191   Обновляет OutMetaData операцией += с FString::Printf(TEXT("%s%d"), AttributeName, Location)
193 Иначе
195   Обновляет OutMetaData операцией += с AttributeName
```

<a id="sym-962005"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteIOAttribute

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 200 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteIOAttribute(FString & OutMetaData,const SpvReflectInterfaceVariable & Attribute,bool bIsInput)
```

AST · строки 200–294

```
203 Если (CrossCompiler::FShaderConductorContext::IsIntermediateSpirvOutputVariable(Attribute.name))
205   Завершает вызов без значения
208 Объявляет — const FString TypeSpecifier = ConvertMetaDataTypeSpecifier(*Attribute.type_description);
209 Объявляет — const FString Semantic = ConvertAttributeToMetaDataSemantic(Attribute.semantic, Attribute.built_in, bIsInput);
211 Если (Attribute.array.dims_count > 0)
213   Если (Attribute.location == -1)
216     Объявляет — const uint32 FlattenedArrayDim = FlattenAttributeArrayDimension(Attribute);
219     Цикл — for (uint32 FlattenedArrayIndex = 0; FlattenedArrayIndex < FlattenedArrayDim; ++FlattenedArrayIndex)
222       Объявляет — const uint32 BindingSlot = Attribute.location;
223       Вызывает MetaDataPrintf( OutMetaData, TEXT("%s;%d:%s[%d]"), *TypeSpecifier, // type specifier BindingSlot, *Semantic, FlattenedArrayIndex )
233   Иначе
233     Если (!bIsInput)
237       Объявляет — const uint32 FlattenedArrayDim = FlattenAttributeArrayDimension(Attribute);
240       Цикл — for (uint32 FlattenedArrayIndex = 0; FlattenedArrayIndex < FlattenedArrayDim; ++FlattenedArrayIndex)
242         Объявляет — const uint32 BindingSlot = Attribute.location + FlattenedArrayIndex;
243         Вызывает MetaDataPrintf( OutMetaData, TEXT("%s;%d:%s"), *TypeSpecifier, // Type specifier BindingSlot, *Semantic )
252     Иначе
252       Если (Attribute.array.dims_count >= 2)
255         Объявляет — const uint32 FlattenedArrayDim = FlattenAttributeArrayDimension(Attribute, 1);
258         Цикл — for (uint32 FlattenedArrayIndex = 0; FlattenedArrayIndex < FlattenedArrayDim; ++FlattenedArrayIndex)
260           Объявляет — const uint32 BindingSlot = Attribute.location + FlattenedArrayIndex;
261           Вызывает MetaDataPrintf( OutMetaData, TEXT("%s[%d];%d:%s"), *TypeSpecifier, // Type specifier Attribute.array.dims[0], // Outer most array dimension BindingSlot, *Semantic )
271       Иначе
273         Объявляет — const uint32 BindingSlot = Attribute.location;
274         Вызывает MetaDataPrintf( OutMetaData, TEXT("%s[%d];%d:%s"), *TypeSpecifier, // Type specifier Attribute.array.dims[0], // Outer most array dimension BindingSlot, *Semantic )
284 Иначе
286   Вызывает MetaDataPrintf( OutMetaData, TEXT("%s;%d:%s"), *TypeSpecifier, // type specifier Attribute.location, *Semantic )
```

<a id="sym-962006"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteUniformBlock

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 296 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteUniformBlock(const TCHAR * ResourceName,uint32 BindingIndex)
```

AST · строки 296–299

```
298 Вызывает MetaDataPrintf(Strings.UniformBlocks, TEXT("%s(%u)"), ResourceName, BindingIndex)
```

<a id="sym-962007"></a>

## CrossCompiler::FHlslccHeaderWriter::EncodePackedGlobalType

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 301 · function

```
EPackedTypeName CrossCompiler::FHlslccHeaderWriter::EncodePackedGlobalType(const SpvReflectTypeDescription & TypeDescription,bool bHalfPrecision)
```

AST · строки 301–332

```
303 Объявляет — const SpvReflectTypeFlags ScalarTypeFlagsBitmask = ( SPV_REFLECT_TYPE_FLAG_VOID | SPV_REFLECT_TYPE_FLAG_BOOL | SPV_REFLECT_TYPE_FLAG_INT | SPV_REFLECT_TYPE_FLAG_FLOAT );
310 Объявляет — const SpvReflectTypeFlags TypeFlags = TypeDescription.type_flags;
311 Объявляет — const SpvReflectTypeFlags MaskedType = TypeFlags & ScalarTypeFlagsBitmask;
313 Выбор ветви — switch (MaskedType)
315   Ветка SPV_REFLECT_TYPE_FLAG_BOOL
316   Ветка SPV_REFLECT_TYPE_FLAG_INT
317     Возвращает (TypeDescription.traits.numeric.scalar.signedness ? EPackedTypeName::Int : EPackedTypeName::Uint)
318   Ветка SPV_REFLECT_TYPE_FLAG_FLOAT
319     Если (bHalfPrecision)
321       Возвращает EPackedTypeName::MediumP
323     Иначе
325       Возвращает EPackedTypeName::HighP
328   Ветка default
329     Вызывает checkf(false, TEXT("unsupported component type %d"), MaskedType)
330     Возвращает EPackedTypeName::LowP
```

<a id="sym-962008"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedGlobal

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 334 · function

```
void CrossCompiler::FHlslccHeaderWriter::WritePackedGlobal(const TCHAR * ResourceName,EPackedTypeName PackedType,uint32 ByteOffset,uint32 ByteSize)
```

AST · строки 334–340

```
337 Вызывает checkf(ByteOffset % 4 == 0, TEXT("field offset of \"%s\" in @PackedGlobals shader meta data must be a multiple of 4, but got %u"), ResourceName, ByteOffset)
338 Вызывает checkf(ByteSize % 4 == 0, TEXT("field size of \"%s\" in @PackedGlobals shader meta data must be a multiple of 4, but got %u"), ResourceName, ByteSize)
339 Вызывает MetaDataPrintf(Strings.PackedGlobals, TEXT("%s(%c:%u,%u)"), ResourceName, TCHAR(PackedType), ByteOffset / 4, ByteSize / 4)
```

<a id="sym-962009"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedGlobal

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 342 · function

```
void CrossCompiler::FHlslccHeaderWriter::WritePackedGlobal(const SpvReflectBlockVariable & Variable)
```

AST · строки 342–346

```
344 Объявляет — const EPackedTypeName PackedType = EncodePackedGlobalType(*(Variable.type_description));
345 Вызывает WritePackedGlobal(ANSI_TO_TCHAR(Variable.name), PackedType, Variable.absolute_offset, Variable.size)
```

<a id="sym-962010"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUB

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 348 · function

```
void CrossCompiler::FHlslccHeaderWriter::WritePackedUB(uint32 BindingIndex)
```

AST · строки 348–351

```
350 Вызывает WritePackedUB(TEXT("Globals"), BindingIndex)
```

<a id="sym-962011"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUBField

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 353 · function

```
void CrossCompiler::FHlslccHeaderWriter::WritePackedUBField(const TCHAR * ResourceName,uint32 ByteOffset,uint32 ByteSize)
```

AST · строки 353–356

```
355 Вызывает WritePackedUBField(TEXT("Globals"), ResourceName, ByteOffset, ByteSize)
```

<a id="sym-962012"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUB

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 358 · function

```
void CrossCompiler::FHlslccHeaderWriter::WritePackedUB(const FString & UBName,uint32 BindingIndex)
```

AST · строки 358–362

```
360 Вызывает checkf(Strings.PackedUBs.Find(UBName) == nullptr, TEXT("attempting to add a UB that has already been added"))
361 Вызывает MetaDataPrintf(Strings.PackedUBs.Add(UBName), TEXT("%s(%u): "), *UBName, BindingIndex)
```

<a id="sym-962013"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUBField

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 364 · function

```
void CrossCompiler::FHlslccHeaderWriter::WritePackedUBField(const FString & UBName,const TCHAR * ResourceName,uint32 ByteOffset,uint32 ByteSize)
```

AST · строки 364–370

```
366 Вызывает checkf(Strings.PackedUBs.Find(UBName), TEXT("cannot append field without @PackedUB attribute in shader meta data, %s"), *UBName)
367 Вызывает checkf(ByteOffset % 4 == 0, TEXT("field offset in @PackedUB shader meta data must be a multiple of 4, but got %u"), ByteOffset)
368 Вызывает checkf(ByteSize % 4 == 0, TEXT("field size in @PackedUB shader meta data must be a multiple of 4, but got %u"), ByteSize)
369 Вызывает MetaDataPrintf(Strings.PackedUBFields.FindOrAdd(UBName), TEXT("%s(%u,%u)"), ResourceName, ByteOffset / 4, ByteSize / 4)
```

<a id="sym-962014"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUBCopy

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 372 · function

```
void CrossCompiler::FHlslccHeaderWriter::WritePackedUBCopy(uint32 SourceCB,uint32 SourceOffset,uint32 DestCBIndex,uint32 DestCBPrecision,uint32 DestOffset,uint32 Size,bool bGroupFlattenedUBs)
```

AST · строки 372–383

```
374 Если (bGroupFlattenedUBs)
376   Вызывает MetaDataPrintf(Strings.PackedUBCopies, TEXT("%u:%u-%u:%c:%u:%u"), SourceCB, SourceOffset, DestCBIndex, DestCBPrecision, DestOffset, Size)
378 Иначе
380   Вызывает check(DestCBIndex == 0)
381   Вызывает MetaDataPrintf(Strings.PackedUBCopies, TEXT("%u:%u-%c:%u:%u"), SourceCB, SourceOffset, DestCBPrecision, DestOffset, Size)
```

<a id="sym-962015"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUBGlobalCopy

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 385 · function

```
void CrossCompiler::FHlslccHeaderWriter::WritePackedUBGlobalCopy(uint32 SourceCB,uint32 SourceOffset,uint32 DestCBIndex,uint32 DestCBPrecision,uint32 DestOffset,uint32 Size,bool bGroupFlattenedUBs)
```

AST · строки 385–396

```
387 Если (bGroupFlattenedUBs)
389   Вызывает MetaDataPrintf(Strings.PackedUBGlobalCopies, TEXT("%u:%u-%u:%c:%u:%u"), SourceCB, SourceOffset, DestCBIndex, DestCBPrecision, DestOffset, Size)
391 Иначе
393   Вызывает check(DestCBIndex == 0)
394   Вызывает MetaDataPrintf(Strings.PackedUBGlobalCopies, TEXT("%u:%u-%c:%u:%u"), SourceCB, SourceOffset, DestCBPrecision, DestOffset, Size)
```

<a id="sym-962016"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSRV

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 398 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteSRV(const TCHAR * ResourceName,uint32 BindingIndex,uint32 Count)
```

AST · строки 398–401

```
400 Вызывает MetaDataPrintf(Strings.SRVs, TEXT("%s(%u:%u)"), ResourceName, BindingIndex, Count)
```

<a id="sym-962017"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSRV

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 403 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteSRV(const TCHAR * ResourceName,uint32 BindingIndex,uint32 Count,const TArray<FString> & AssociatedResourceNames)
```

AST · строки 403–422

```
405 Вызывает MetaDataPrintf(Strings.SRVs, TEXT("%s(%u:%u"), ResourceName, BindingIndex, Count)
407 Если (!AssociatedResourceNames.IsEmpty())
409   Обновляет Strings.SRVs операцией += с TEXT("[")
410   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < AssociatedResourceNames.Num(); ++ArrayIndex)
412     Если (ArrayIndex > 0)
414       Обновляет Strings.SRVs операцией += с TEXT(",")
416     Обновляет Strings.SRVs операцией += с AssociatedResourceNames[ArrayIndex]
418   Обновляет Strings.SRVs операцией += с TEXT("]")
421 Обновляет Strings.SRVs операцией += с TEXT(")")
```

<a id="sym-962018"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteUAV

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 424 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteUAV(const TCHAR * ResourceName,uint32 BindingIndex,uint32 Count)
```

AST · строки 424–427

```
426 Вызывает MetaDataPrintf(Strings.UAVs, TEXT("%s(%u:%u)"), ResourceName, BindingIndex, Count)
```

<a id="sym-962019"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSamplerState

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 429 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteSamplerState(const TCHAR * ResourceName,uint32 BindingIndex)
```

AST · строки 429–432

```
431 Вызывает MetaDataPrintf(Strings.SamplerStates, TEXT("%u:%s"), BindingIndex, ResourceName)
```

<a id="sym-962020"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteNumThreads

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 434 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteNumThreads(uint32 NumThreadsX,uint32 NumThreadsY,uint32 NumThreadsZ)
```

AST · строки 434–437

```
436 Вызывает MetaDataPrintf(Strings.NumThreads, TEXT("%u, %u, %u"), NumThreadsX, NumThreadsY, NumThreadsZ)
```

<a id="sym-962021"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteAccelerationStructures

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 439 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteAccelerationStructures(const TCHAR * ResourceName,uint32 BindingIndex)
```

AST · строки 439–442

```
441 Вызывает MetaDataPrintf(Strings.AccelerationStructures, TEXT("%u:%s"), BindingIndex, ResourceName)
```

<a id="sym-962022"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSideTable

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 444 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteSideTable(const TCHAR * ResourceName,uint32 SideTableIndex)
```

AST · строки 444–447

```
446 Вызывает MetaDataPrintf(Strings.SideTable, TEXT("%s(%d)"), ResourceName, SideTableIndex)
```

<a id="sym-962023"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteArgumentBuffers

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 449 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteArgumentBuffers(uint32 BindingIndex,const TArray<uint32> & ResourceIndices)
```

AST · строки 449–463

```
451 Вызывает MetaDataPrintf(Strings.ArgumentBuffers, TEXT("%d["), BindingIndex)
453 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ResourceIndices.Num(); ++ArrayIndex)
455   Если (ArrayIndex > 0)
457     Обновляет Strings.ArgumentBuffers операцией += с TEXT(",")
459   Обновляет Strings.ArgumentBuffers операцией += с FString::Printf(TEXT("%u"), ResourceIndices[ArrayIndex])
462 Обновляет Strings.ArgumentBuffers операцией += с TEXT("]")
```

<a id="sym-962024"></a>

## CrossCompiler::FHlslccHeaderWriter::ToString

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 465 · function

```
FString CrossCompiler::FHlslccHeaderWriter::ToString() const
```

AST · строки 465–509

```
467 Объявляет — FString MetaData;
469 Если (!Strings.SourceInfo.IsEmpty())
471   Обновляет MetaData операцией += с FString::Printf(TEXT("// ! %s\n"), *Strings.SourceInfo)
474 Если (!Strings.CompilerInfo.IsEmpty())
476   Обновляет MetaData операцией += с FString::Printf(TEXT("// Compiled by %s\n"), *Strings.CompilerInfo)
479 Объявляет — auto PrintAttributes = [&MetaData](const TCHAR* Name, const FString& Value) { if (!Value.IsEmpty()) { MetaData += FString::Printf(TEXT("// @%s: %s\n"), Name, *Value); } };
487 Вызывает PrintAttributes(TEXT("Inputs"), Strings.InputAttributes)
488 Вызывает PrintAttributes(TEXT("Outputs"), Strings.OutputAttributes)
489 Вызывает PrintAttributes(TEXT("UniformBlocks"), Strings.UniformBlocks)
491 Вызывает PrintAttributes(TEXT("PackedGlobals"), Strings.PackedGlobals)
493 Перебор — for (TPair<FString, FString> UBName : Strings.PackedUBs)
495   Вызывает PrintAttributes(TEXT("PackedUB"), UBName.Value + Strings.PackedUBFields[UBName.Key])
498 Вызывает PrintAttributes(TEXT("PackedUBCopies"), Strings.PackedUBCopies)
499 Вызывает PrintAttributes(TEXT("PackedUBGlobalCopies"), Strings.PackedUBGlobalCopies)
500 Вызывает PrintAttributes(TEXT("Samplers"), Strings.SRVs)
501 Вызывает PrintAttributes(TEXT("UAVs"), Strings.UAVs)
502 Вызывает PrintAttributes(TEXT("SamplerStates"), Strings.SamplerStates)
503 Вызывает PrintAttributes(TEXT("NumThreads"), Strings.NumThreads)
504 Вызывает PrintAttributes(TEXT("AccelerationStructures"), Strings.AccelerationStructures)
505 Вызывает PrintAttributes(TEXT("SideTable"), Strings.SideTable)
506 Вызывает PrintAttributes(TEXT("ArgumentBuffers"), Strings.ArgumentBuffers)
508 Возвращает MetaData
```

<a id="sym-962025"></a>

## CrossCompiler::FHlslccHeaderWriter::ToString::__anon4b84fb3e0102

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 480 · function

```
CrossCompiler::FHlslccHeaderWriter::ToString::__anon4b84fb3e0102(const TCHAR* Name, const FString& Value)
```

Лямбда AST · строки 480–485

```
479 Захват лямбды — [&MetaData]
481 Если (!Value.IsEmpty())
483   Обновляет MetaData операцией += с FString::Printf(TEXT("// @%s: %s\n"), Name, *Value)
```

<a id="sym-962026"></a>

## FDebugParserRDNA1::AdjustAdvance

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 9 · function

```
uint32 FDebugParserRDNA1::AdjustAdvance(EInstructionType InstructionType,const uint32 * InstPtr)
```

AST · строки 9–26

```
11 Объявляет — uint32 AdvanceAmount = 0u;
13 Если (InstructionType == EInstructionType::VOP2)
15   Объявляет — const FInstVOP2& Inst = *reinterpret_cast<const FInstVOP2*>(InstPtr);
16   Объявляет — const RDNA1::EVOP2Ops Op = (const RDNA1::EVOP2Ops)Inst.OP;
19   Если (RDNA1::HasTrailingLiteral(Op))
21     Операция — AdvanceAmount++
25 Возвращает AdvanceAmount
```

<a id="sym-962027"></a>

## FDebugParserRDNA1::ParseSOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 28 · function

```
bool FDebugParserRDNA1::ParseSOP1(const FInstSOP1 & Inst)
```

AST · строки 28–32

```
30 Вызывает RDNA1::PrintSOP1(Inst)
31 Возвращает true
```

<a id="sym-962028"></a>

## FDebugParserRDNA1::ParseSOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 34 · function

```
bool FDebugParserRDNA1::ParseSOP2(const FInstSOP2 & Inst)
```

AST · строки 34–38

```
36 Вызывает RDNA1::PrintSOP2(Inst)
37 Возвращает true
```

<a id="sym-962029"></a>

## FDebugParserRDNA1::ParseSOPP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 40 · function

```
bool FDebugParserRDNA1::ParseSOPP(const FInstSOPP & Inst)
```

AST · строки 40–46

```
42 Вызывает RDNA1::PrintSOPP(Inst)
44 Объявляет — const RDNA1::ESOPPOps Op = (const RDNA1::ESOPPOps)Inst.OP;
45 Возвращает (Op != RDNA1::ESOPPOps::s_endpgm)
```

<a id="sym-962030"></a>

## FDebugParserRDNA1::ParseSOPK

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 48 · function

```
bool FDebugParserRDNA1::ParseSOPK(const FInstSOPK & Inst)
```

AST · строки 48–52

```
50 Вызывает RDNA1::PrintSOPK(Inst)
51 Возвращает true
```

<a id="sym-962031"></a>

## FDebugParserRDNA1::ParseSOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 54 · function

```
bool FDebugParserRDNA1::ParseSOPC(const FInstSOPC & Inst)
```

AST · строки 54–58

```
56 Вызывает RDNA1::PrintSOPC(Inst)
57 Возвращает true
```

<a id="sym-962032"></a>

## FDebugParserRDNA1::ParseSMEM

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 60 · function

```
bool FDebugParserRDNA1::ParseSMEM(const FInstSMEM & Inst)
```

AST · строки 60–64

```
62 Вызывает RDNA1::PrintSMEM(Inst)
63 Возвращает true
```

<a id="sym-962033"></a>

## FDebugParserRDNA1::ParseVOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 66 · function

```
bool FDebugParserRDNA1::ParseVOP1(const FInstVOP1 & Inst)
```

AST · строки 66–70

```
68 Вызывает RDNA1::PrintVOP1(Inst)
69 Возвращает true
```

<a id="sym-962034"></a>

## FDebugParserRDNA1::ParseVOP1_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 72 · function

```
bool FDebugParserRDNA1::ParseVOP1_DPP16(const FInstVOP1 & Inst,const FDPP16 & DPP16)
```

AST · строки 72–76

```
74 Вызывает RDNA1::PrintVOP1(Inst)
75 Возвращает true
```

<a id="sym-962035"></a>

## FDebugParserRDNA1::ParseVOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 78 · function

```
bool FDebugParserRDNA1::ParseVOP2(const FInstVOP2 & Inst)
```

AST · строки 78–82

```
80 Вызывает RDNA1::PrintVOP2(Inst)
81 Возвращает true
```

<a id="sym-962036"></a>

## FDebugParserRDNA1::ParseVOP2_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 84 · function

```
bool FDebugParserRDNA1::ParseVOP2_DPP16(const FInstVOP2 & Inst,const FDPP16 & DPP16)
```

AST · строки 84–92

```
86 Вызывает RDNA1::PrintVOP2(Inst)
87 Если (DPP16.DPPCTRL <= 0x0FF)
91 Возвращает true
```

<a id="sym-962037"></a>

## FDebugParserRDNA1::ParseVOP3

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 94 · function

```
bool FDebugParserRDNA1::ParseVOP3(const FInstVOP3 & Inst)
```

AST · строки 94–106

```
96 Если (RDNA1::IsVOP3BEncoding((RDNA1::EVOP3ABOps)Inst.Encoding.VOP3B.OP))
98   Вызывает RDNA1::PrintVOP3B(Inst.Encoding.VOP3B)
100 Иначе
102   Вызывает RDNA1::PrintVOP3A(Inst.Encoding.VOP3A)
105 Возвращает true
```

<a id="sym-962038"></a>

## FDebugParserRDNA1::ParseVOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 108 · function

```
bool FDebugParserRDNA1::ParseVOPC(const FInstVOPC & Inst)
```

AST · строки 108–112

```
110 Вызывает RDNA1::PrintVOPC(Inst)
111 Возвращает true
```

<a id="sym-962039"></a>

## FDebugParserRDNA1::ParseVOPC_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 114 · function

```
bool FDebugParserRDNA1::ParseVOPC_DPP16(const FInstVOPC & Inst,const FDPP16 & DPP16)
```

AST · строки 114–118

```
116 Вызывает RDNA1::PrintVOPC(Inst)
117 Возвращает true
```

<a id="sym-962040"></a>

## FDebugParserRDNA1::ParseVOP3P

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 120 · function

```
bool FDebugParserRDNA1::ParseVOP3P(const FInstVOP3P & Inst)
```

AST · строки 120–124

```
122 Вызывает RDNA1::PrintVOP3P(Inst)
123 Возвращает true
```

<a id="sym-962041"></a>

## FDebugParserRDNA1::ParseVINTERP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 126 · function

```
bool FDebugParserRDNA1::ParseVINTERP(const FInstVINTERP & Inst)
```

AST · строки 126–130

```
128 Вызывает RDNA1::PrintVINTERP(Inst)
129 Возвращает true
```

<a id="sym-962042"></a>

## FDebugParserRDNA1::ParseLDSGDS

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 132 · function

```
bool FDebugParserRDNA1::ParseLDSGDS(const FInstLDSGDS & Inst)
```

AST · строки 132–136

```
134 Вызывает RDNA1::PrintLDSGDS(Inst)
135 Возвращает true
```

<a id="sym-962043"></a>

## FDebugParserRDNA1::ParseMUBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 138 · function

```
bool FDebugParserRDNA1::ParseMUBUF(const FInstMUBUF & Inst)
```

AST · строки 138–142

```
140 Вызывает RDNA1::PrintMUBUF(Inst)
141 Возвращает true
```

<a id="sym-962044"></a>

## FDebugParserRDNA1::ParseMTBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 144 · function

```
bool FDebugParserRDNA1::ParseMTBUF(const FInstMTBUF & Inst)
```

AST · строки 144–148

```
146 Вызывает RDNA1::PrintMTBUF(Inst)
147 Возвращает true
```

<a id="sym-962045"></a>

## FDebugParserRDNA1::ParseEXPORT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 150 · function

```
bool FDebugParserRDNA1::ParseEXPORT(const FInstEXPORT & Inst)
```

AST · строки 150–154

```
152 Вызывает RDNA1::PrintEXPORT(Inst)
153 Возвращает true
```

<a id="sym-962046"></a>

## FDebugParserRDNA1::ParseFSG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 156 · function

```
bool FDebugParserRDNA1::ParseFSG(const FInstFSG & Inst)
```

AST · строки 156–160

```
158 Вызывает RDNA1::PrintFSG(Inst)
159 Возвращает true
```

<a id="sym-962047"></a>

## FDebugParserRDNA1::ParseMIMG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 162 · function

```
bool FDebugParserRDNA1::ParseMIMG(const FInstMIMG & Inst)
```

AST · строки 162–166

```
164 Вызывает RDNA1::PrintMIMG(Inst)
165 Возвращает true
```

<a id="sym-962048"></a>

## FDebugParserRDNA2::AdjustAdvance

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 171 · function

```
uint32 FDebugParserRDNA2::AdjustAdvance(EInstructionType InstructionType,const uint32 * InstPtr)
```

AST · строки 171–188

```
173 Объявляет — uint32 AdvanceAmount = 0u;
175 Если (InstructionType == EInstructionType::VOP2)
177   Объявляет — const FInstVOP2& Inst = *reinterpret_cast<const FInstVOP2*>(InstPtr);
178   Объявляет — const RDNA2::EVOP2Ops Op = (const RDNA2::EVOP2Ops)Inst.OP;
181   Если (RDNA2::HasTrailingLiteral(Op))
183     Операция — AdvanceAmount++
187 Возвращает AdvanceAmount
```

<a id="sym-962049"></a>

## FDebugParserRDNA2::ParseSOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 190 · function

```
bool FDebugParserRDNA2::ParseSOP1(const FInstSOP1 & Inst)
```

AST · строки 190–194

```
192 Вызывает RDNA2::PrintSOP1(Inst)
193 Возвращает true
```

<a id="sym-962050"></a>

## FDebugParserRDNA2::ParseSOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 196 · function

```
bool FDebugParserRDNA2::ParseSOP2(const FInstSOP2 & Inst)
```

AST · строки 196–200

```
198 Вызывает RDNA2::PrintSOP2(Inst)
199 Возвращает true
```

<a id="sym-962051"></a>

## FDebugParserRDNA2::ParseSOPP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 202 · function

```
bool FDebugParserRDNA2::ParseSOPP(const FInstSOPP & Inst)
```

AST · строки 202–208

```
204 Вызывает RDNA2::PrintSOPP(Inst)
206 Объявляет — const RDNA2::ESOPPOps Op = (const RDNA2::ESOPPOps)Inst.OP;
207 Возвращает (Op != RDNA2::ESOPPOps::s_endpgm)
```

<a id="sym-962052"></a>

## FDebugParserRDNA2::ParseSOPK

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 210 · function

```
bool FDebugParserRDNA2::ParseSOPK(const FInstSOPK & Inst)
```

AST · строки 210–214

```
212 Вызывает RDNA2::PrintSOPK(Inst)
213 Возвращает true
```

<a id="sym-962053"></a>

## FDebugParserRDNA2::ParseSOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 216 · function

```
bool FDebugParserRDNA2::ParseSOPC(const FInstSOPC & Inst)
```

AST · строки 216–220

```
218 Вызывает RDNA2::PrintSOPC(Inst)
219 Возвращает true
```

<a id="sym-962054"></a>

## FDebugParserRDNA2::ParseSMEM

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 222 · function

```
bool FDebugParserRDNA2::ParseSMEM(const FInstSMEM & Inst)
```

AST · строки 222–226

```
224 Вызывает RDNA2::PrintSMEM(Inst)
225 Возвращает true
```

<a id="sym-962055"></a>

## FDebugParserRDNA2::ParseVOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 228 · function

```
bool FDebugParserRDNA2::ParseVOP1(const FInstVOP1 & Inst)
```

AST · строки 228–232

```
230 Вызывает RDNA2::PrintVOP1(Inst)
231 Возвращает true
```

<a id="sym-962056"></a>

## FDebugParserRDNA2::ParseVOP1_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 234 · function

```
bool FDebugParserRDNA2::ParseVOP1_DPP16(const FInstVOP1 & Inst,const FDPP16 & DPP16)
```

AST · строки 234–238

```
236 Вызывает RDNA2::PrintVOP1(Inst)
237 Возвращает true
```

<a id="sym-962057"></a>

## FDebugParserRDNA2::ParseVOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 240 · function

```
bool FDebugParserRDNA2::ParseVOP2(const FInstVOP2 & Inst)
```

AST · строки 240–244

```
242 Вызывает RDNA2::PrintVOP2(Inst)
243 Возвращает true
```

<a id="sym-962058"></a>

## FDebugParserRDNA2::ParseVOP2_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 246 · function

```
bool FDebugParserRDNA2::ParseVOP2_DPP16(const FInstVOP2 & Inst,const FDPP16 & DPP16)
```

AST · строки 246–254

```
248 Вызывает RDNA2::PrintVOP2(Inst)
249 Если (DPP16.DPPCTRL <= 0x0FF)
253 Возвращает true
```

<a id="sym-962059"></a>

## FDebugParserRDNA2::ParseVOP3

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 256 · function

```
bool FDebugParserRDNA2::ParseVOP3(const FInstVOP3 & Inst)
```

AST · строки 256–268

```
258 Если (RDNA2::IsVOP3BEncoding((RDNA2::EVOP3ABOps)Inst.Encoding.VOP3B.OP))
260   Вызывает RDNA2::PrintVOP3B(Inst.Encoding.VOP3B)
262 Иначе
264   Вызывает RDNA2::PrintVOP3A(Inst.Encoding.VOP3A)
267 Возвращает true
```

<a id="sym-962060"></a>

## FDebugParserRDNA2::ParseVOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 270 · function

```
bool FDebugParserRDNA2::ParseVOPC(const FInstVOPC & Inst)
```

AST · строки 270–274

```
272 Вызывает RDNA2::PrintVOPC(Inst)
273 Возвращает true
```

<a id="sym-962061"></a>

## FDebugParserRDNA2::ParseVOPC_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 276 · function

```
bool FDebugParserRDNA2::ParseVOPC_DPP16(const FInstVOPC & Inst,const FDPP16 & DPP16)
```

AST · строки 276–280

```
278 Вызывает RDNA2::PrintVOPC(Inst)
279 Возвращает true
```

<a id="sym-962062"></a>

## FDebugParserRDNA2::ParseVOP3P

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 282 · function

```
bool FDebugParserRDNA2::ParseVOP3P(const FInstVOP3P & Inst)
```

AST · строки 282–286

```
284 Вызывает RDNA2::PrintVOP3P(Inst)
285 Возвращает true
```

<a id="sym-962063"></a>

## FDebugParserRDNA2::ParseVINTERP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 288 · function

```
bool FDebugParserRDNA2::ParseVINTERP(const FInstVINTERP & Inst)
```

AST · строки 288–292

```
290 Вызывает RDNA2::PrintVINTERP(Inst)
291 Возвращает true
```

<a id="sym-962064"></a>

## FDebugParserRDNA2::ParseLDSGDS

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 294 · function

```
bool FDebugParserRDNA2::ParseLDSGDS(const FInstLDSGDS & Inst)
```

AST · строки 294–298

```
296 Вызывает RDNA2::PrintLDSGDS(Inst)
297 Возвращает true
```

<a id="sym-962065"></a>

## FDebugParserRDNA2::ParseMUBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 300 · function

```
bool FDebugParserRDNA2::ParseMUBUF(const FInstMUBUF & Inst)
```

AST · строки 300–304

```
302 Вызывает RDNA2::PrintMUBUF(Inst)
303 Возвращает true
```

<a id="sym-962066"></a>

## FDebugParserRDNA2::ParseMTBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 306 · function

```
bool FDebugParserRDNA2::ParseMTBUF(const FInstMTBUF & Inst)
```

AST · строки 306–310

```
308 Вызывает RDNA2::PrintMTBUF(Inst)
309 Возвращает true
```

<a id="sym-962067"></a>

## FDebugParserRDNA2::ParseEXPORT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 312 · function

```
bool FDebugParserRDNA2::ParseEXPORT(const FInstEXPORT & Inst)
```

AST · строки 312–316

```
314 Вызывает RDNA2::PrintEXPORT(Inst)
315 Возвращает true
```

<a id="sym-962068"></a>

## FDebugParserRDNA2::ParseFSG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 318 · function

```
bool FDebugParserRDNA2::ParseFSG(const FInstFSG & Inst)
```

AST · строки 318–322

```
320 Вызывает RDNA2::PrintFSG(Inst)
321 Возвращает true
```

<a id="sym-962069"></a>

## FDebugParserRDNA2::ParseMIMG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 324 · function

```
bool FDebugParserRDNA2::ParseMIMG(const FInstMIMG & Inst)
```

AST · строки 324–328

```
326 Вызывает RDNA2::PrintMIMG(Inst)
327 Возвращает true
```

<a id="sym-962070"></a>

## FQuadModeParserRDNA1::AdjustAdvance

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 336 · function

```
uint32 FQuadModeParserRDNA1::AdjustAdvance(EInstructionType InstructionType,const uint32 * InstPtr)
```

AST · строки 336–353

```
338 Объявляет — uint32 AdvanceAmount = 0u;
340 Если (InstructionType == EInstructionType::VOP2)
342   Объявляет — const FInstVOP2& Inst = *reinterpret_cast<const FInstVOP2*>(InstPtr);
343   Объявляет — const RDNA1::EVOP2Ops Op = (const RDNA1::EVOP2Ops)Inst.OP;
346   Если (RDNA1::HasTrailingLiteral(Op))
348     Операция — AdvanceAmount++
352 Возвращает AdvanceAmount
```

<a id="sym-962071"></a>

## FQuadModeParserRDNA1::KeepParsing

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 355 · function

```
bool FQuadModeParserRDNA1::KeepParsing() const
```

AST · строки 355–359

```
358 Возвращает !bQuadMode || bDebug
```

<a id="sym-962072"></a>

## FQuadModeParserRDNA1::IsDPPQuadPerm

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 361 · function

```
bool FQuadModeParserRDNA1::IsDPPQuadPerm(const FDPP16 & DPP16)
```

AST · строки 361–364

```
363 Возвращает (DPP16.DPPCTRL <= 0x0FF)
```

<a id="sym-962073"></a>

## FQuadModeParserRDNA1::ParseSOPP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 366 · function

```
bool FQuadModeParserRDNA1::ParseSOPP(const FInstSOPP & Inst)
```

AST · строки 366–370

```
368 Объявляет — const RDNA1::ESOPPOps Op = (const RDNA1::ESOPPOps)Inst.OP;
369 Возвращает (Op != RDNA1::ESOPPOps::s_endpgm) && KeepParsing()
```

<a id="sym-962074"></a>

## FQuadModeParserRDNA1::ParseSOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 372 · function

```
bool FQuadModeParserRDNA1::ParseSOP1(const FInstSOP1 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает KeepParsing()
```

<a id="sym-962075"></a>

## FQuadModeParserRDNA1::ParseSOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 373 · function

```
bool FQuadModeParserRDNA1::ParseSOP2(const FInstSOP2 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает KeepParsing()
```

<a id="sym-962076"></a>

## FQuadModeParserRDNA1::ParseSOPK

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 374 · function

```
bool FQuadModeParserRDNA1::ParseSOPK(const FInstSOPK & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–374

```
374 Возвращает KeepParsing()
```

<a id="sym-962077"></a>

## FQuadModeParserRDNA1::ParseSOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 375 · function

```
bool FQuadModeParserRDNA1::ParseSOPC(const FInstSOPC & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–375

```
375 Возвращает KeepParsing()
```

<a id="sym-962078"></a>

## FQuadModeParserRDNA1::ParseSMEM

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 376 · function

```
bool FQuadModeParserRDNA1::ParseSMEM(const FInstSMEM & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–376

```
376 Возвращает KeepParsing()
```

<a id="sym-962079"></a>

## FQuadModeParserRDNA1::ParseVOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 377 · function

```
bool FQuadModeParserRDNA1::ParseVOP1(const FInstVOP1 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает KeepParsing()
```

<a id="sym-962080"></a>

## FQuadModeParserRDNA1::ParseVOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 378 · function

```
bool FQuadModeParserRDNA1::ParseVOP2(const FInstVOP2 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–378

```
378 Возвращает KeepParsing()
```

<a id="sym-962081"></a>

## FQuadModeParserRDNA1::ParseVOP3

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 379 · function

```
bool FQuadModeParserRDNA1::ParseVOP3(const FInstVOP3 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает KeepParsing()
```

<a id="sym-962082"></a>

## FQuadModeParserRDNA1::ParseVOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 380 · function

```
bool FQuadModeParserRDNA1::ParseVOPC(const FInstVOPC & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает KeepParsing()
```

<a id="sym-962083"></a>

## FQuadModeParserRDNA1::ParseVOP3P

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 381 · function

```
bool FQuadModeParserRDNA1::ParseVOP3P(const FInstVOP3P & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–381

```
381 Возвращает KeepParsing()
```

<a id="sym-962084"></a>

## FQuadModeParserRDNA1::ParseVINTERP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 382 · function

```
bool FQuadModeParserRDNA1::ParseVINTERP(const FInstVINTERP & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–382

```
382 Возвращает KeepParsing()
```

<a id="sym-962085"></a>

## FQuadModeParserRDNA1::ParseLDSGDS

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 383 · function

```
bool FQuadModeParserRDNA1::ParseLDSGDS(const FInstLDSGDS & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает KeepParsing()
```

<a id="sym-962086"></a>

## FQuadModeParserRDNA1::ParseMUBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 384 · function

```
bool FQuadModeParserRDNA1::ParseMUBUF(const FInstMUBUF & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает KeepParsing()
```

<a id="sym-962087"></a>

## FQuadModeParserRDNA1::ParseMTBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 385 · function

```
bool FQuadModeParserRDNA1::ParseMTBUF(const FInstMTBUF & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает KeepParsing()
```

<a id="sym-962088"></a>

## FQuadModeParserRDNA1::ParseEXPORT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 386 · function

```
bool FQuadModeParserRDNA1::ParseEXPORT(const FInstEXPORT & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает KeepParsing()
```

<a id="sym-962089"></a>

## FQuadModeParserRDNA1::ParseFSG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 387 · function

```
bool FQuadModeParserRDNA1::ParseFSG(const FInstFSG & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает KeepParsing()
```

<a id="sym-962090"></a>

## FQuadModeParserRDNA1::ParseVOP1_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 389 · function

```
bool FQuadModeParserRDNA1::ParseVOP1_DPP16(const FInstVOP1 & Inst,const FDPP16 & DPP16)
```

AST · строки 389–401

```
391 Если (IsDPPQuadPerm(DPP16))
393   Записывает в bQuadMode значение true
394   Если (bDebug)
396     Вызывает RDNA1::PrintVOP1(Inst)
400 Возвращает KeepParsing()
```

<a id="sym-962091"></a>

## FQuadModeParserRDNA1::ParseVOP2_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 403 · function

```
bool FQuadModeParserRDNA1::ParseVOP2_DPP16(const FInstVOP2 & Inst,const FDPP16 & DPP16)
```

AST · строки 403–415

```
405 Если (IsDPPQuadPerm(DPP16))
407   Записывает в bQuadMode значение true
408   Если (bDebug)
410     Вызывает RDNA1::PrintVOP2(Inst)
414 Возвращает KeepParsing()
```

<a id="sym-962092"></a>

## FQuadModeParserRDNA1::ParseVOPC_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 417 · function

```
bool FQuadModeParserRDNA1::ParseVOPC_DPP16(const FInstVOPC & Inst,const FDPP16 & DPP16)
```

AST · строки 417–429

```
419 Если (IsDPPQuadPerm(DPP16))
421   Записывает в bQuadMode значение true
422   Если (bDebug)
424     Вызывает RDNA1::PrintVOPC(Inst)
428 Возвращает KeepParsing()
```

<a id="sym-962093"></a>

## FQuadModeParserRDNA1::ParseMIMG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 431 · function

```
bool FQuadModeParserRDNA1::ParseMIMG(const FInstMIMG & Inst)
```

AST · строки 431–484

```
433 Объявляет — const RDNA1::EMIMGOps Op = (const RDNA1::EMIMGOps)Inst.OP;
435 Выбор ветви — switch (Op)
437   Ветка RDNA1::EMIMGOps::image_sample
438   Ветка RDNA1::EMIMGOps::image_sample_cl
439   Ветка RDNA1::EMIMGOps::image_sample_b
440   Ветка RDNA1::EMIMGOps::image_sample_b_cl
441   Ветка RDNA1::EMIMGOps::image_sample_c
442   Ветка RDNA1::EMIMGOps::image_sample_c_cl
443   Ветка RDNA1::EMIMGOps::image_sample_c_b
444   Ветка RDNA1::EMIMGOps::image_sample_c_b_cl
445   Ветка RDNA1::EMIMGOps::image_sample_o
446   Ветка RDNA1::EMIMGOps::image_sample_cl_o
447   Ветка RDNA1::EMIMGOps::image_sample_b_o
448   Ветка RDNA1::EMIMGOps::image_sample_b_cl_o
449   Ветка RDNA1::EMIMGOps::image_sample_c_o
450   Ветка RDNA1::EMIMGOps::image_sample_c_cl_o
451   Ветка RDNA1::EMIMGOps::image_sample_c_b_o
452   Ветка RDNA1::EMIMGOps::image_sample_c_b_cl_o
453   Ветка RDNA1::EMIMGOps::image_gather4
454   Ветка RDNA1::EMIMGOps::image_gather4_cl
455   Ветка RDNA1::EMIMGOps::image_gather4_b
456   Ветка RDNA1::EMIMGOps::image_gather4_b_cl
457   Ветка RDNA1::EMIMGOps::image_gather4_c
458   Ветка RDNA1::EMIMGOps::image_gather4_c_cl
459   Ветка RDNA1::EMIMGOps::image_gather4_c_b
460   Ветка RDNA1::EMIMGOps::image_gather4_c_b_cl
461   Ветка RDNA1::EMIMGOps::image_gather4_o
462   Ветка RDNA1::EMIMGOps::image_gather4_cl_o
463   Ветка RDNA1::EMIMGOps::image_gather4_b_o
464   Ветка RDNA1::EMIMGOps::image_gather4_b_cl_o
465   Ветка RDNA1::EMIMGOps::image_gather4_c_o
466   Ветка RDNA1::EMIMGOps::image_gather4_c_cl_o
467   Ветка RDNA1::EMIMGOps::image_gather4_c_b_o
468   Ветка RDNA1::EMIMGOps::image_gather4_c_b_cl_o
469   Ветка RDNA1::EMIMGOps::image_get_lod
470   Ветка RDNA1::EMIMGOps::image_gather4h
472     Если (bDebug)
474       Вызывает RDNA1::PrintMIMG(Inst)
476     Записывает в bQuadMode значение true
477     Выходит из ближайшего цикла или switch — break;
479   Ветка default
480     Выходит из ближайшего цикла или switch — break;
483 Возвращает KeepParsing()
```

<a id="sym-962094"></a>

## FQuadModeParserRDNA2::AdjustAdvance

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 492 · function

```
uint32 FQuadModeParserRDNA2::AdjustAdvance(EInstructionType InstructionType,const uint32 * InstPtr)
```

AST · строки 492–509

```
494 Объявляет — uint32 AdvanceAmount = 0u;
496 Если (InstructionType == EInstructionType::VOP2)
498   Объявляет — const FInstVOP2& Inst = *reinterpret_cast<const FInstVOP2*>(InstPtr);
499   Объявляет — const RDNA2::EVOP2Ops Op = (const RDNA2::EVOP2Ops)Inst.OP;
502   Если (RDNA2::HasTrailingLiteral(Op))
504     Операция — AdvanceAmount++
508 Возвращает AdvanceAmount
```

<a id="sym-962095"></a>

## FQuadModeParserRDNA2::KeepParsing

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 511 · function

```
bool FQuadModeParserRDNA2::KeepParsing() const
```

AST · строки 511–515

```
514 Возвращает !bQuadMode || bDebug
```

<a id="sym-962096"></a>

## FQuadModeParserRDNA2::IsDPPQuadPerm

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 517 · function

```
bool FQuadModeParserRDNA2::IsDPPQuadPerm(const FDPP16 & DPP16)
```

AST · строки 517–520

```
519 Возвращает (DPP16.DPPCTRL <= 0x0FF)
```

<a id="sym-962097"></a>

## FQuadModeParserRDNA2::ParseSOPP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 522 · function

```
bool FQuadModeParserRDNA2::ParseSOPP(const FInstSOPP & Inst)
```

AST · строки 522–526

```
524 Объявляет — const RDNA2::ESOPPOps Op = (const RDNA2::ESOPPOps)Inst.OP;
525 Возвращает (Op != RDNA2::ESOPPOps::s_endpgm) && KeepParsing()
```

<a id="sym-962098"></a>

## FQuadModeParserRDNA2::ParseSOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 528 · function

```
bool FQuadModeParserRDNA2::ParseSOP1(const FInstSOP1 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–528

```
528 Возвращает KeepParsing()
```

<a id="sym-962099"></a>

## FQuadModeParserRDNA2::ParseSOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 529 · function

```
bool FQuadModeParserRDNA2::ParseSOP2(const FInstSOP2 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–529

```
529 Возвращает KeepParsing()
```

<a id="sym-962100"></a>

## FQuadModeParserRDNA2::ParseSOPK

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 530 · function

```
bool FQuadModeParserRDNA2::ParseSOPK(const FInstSOPK & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–530

```
530 Возвращает KeepParsing()
```

<a id="sym-962101"></a>

## FQuadModeParserRDNA2::ParseSOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 531 · function

```
bool FQuadModeParserRDNA2::ParseSOPC(const FInstSOPC & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–531

```
531 Возвращает KeepParsing()
```

<a id="sym-962102"></a>

## FQuadModeParserRDNA2::ParseSMEM

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 532 · function

```
bool FQuadModeParserRDNA2::ParseSMEM(const FInstSMEM & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает KeepParsing()
```

<a id="sym-962103"></a>

## FQuadModeParserRDNA2::ParseVOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 533 · function

```
bool FQuadModeParserRDNA2::ParseVOP1(const FInstVOP1 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает KeepParsing()
```

<a id="sym-962104"></a>

## FQuadModeParserRDNA2::ParseVOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 534 · function

```
bool FQuadModeParserRDNA2::ParseVOP2(const FInstVOP2 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает KeepParsing()
```

<a id="sym-962105"></a>

## FQuadModeParserRDNA2::ParseVOP3

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 535 · function

```
bool FQuadModeParserRDNA2::ParseVOP3(const FInstVOP3 & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–535

```
535 Возвращает KeepParsing()
```

<a id="sym-962106"></a>

## FQuadModeParserRDNA2::ParseVOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 536 · function

```
bool FQuadModeParserRDNA2::ParseVOPC(const FInstVOPC & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–536

```
536 Возвращает KeepParsing()
```

<a id="sym-962107"></a>

## FQuadModeParserRDNA2::ParseVOP3P

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 537 · function

```
bool FQuadModeParserRDNA2::ParseVOP3P(const FInstVOP3P & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает KeepParsing()
```

<a id="sym-962108"></a>

## FQuadModeParserRDNA2::ParseVINTERP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 538 · function

```
bool FQuadModeParserRDNA2::ParseVINTERP(const FInstVINTERP & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–538

```
538 Возвращает KeepParsing()
```

<a id="sym-962109"></a>

## FQuadModeParserRDNA2::ParseLDSGDS

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 539 · function

```
bool FQuadModeParserRDNA2::ParseLDSGDS(const FInstLDSGDS & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–539

```
539 Возвращает KeepParsing()
```

<a id="sym-962110"></a>

## FQuadModeParserRDNA2::ParseMUBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 540 · function

```
bool FQuadModeParserRDNA2::ParseMUBUF(const FInstMUBUF & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–540

```
540 Возвращает KeepParsing()
```

<a id="sym-962111"></a>

## FQuadModeParserRDNA2::ParseMTBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 541 · function

```
bool FQuadModeParserRDNA2::ParseMTBUF(const FInstMTBUF & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–541

```
541 Возвращает KeepParsing()
```

<a id="sym-962112"></a>

## FQuadModeParserRDNA2::ParseEXPORT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 542 · function

```
bool FQuadModeParserRDNA2::ParseEXPORT(const FInstEXPORT & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–542

```
542 Возвращает KeepParsing()
```

<a id="sym-962113"></a>

## FQuadModeParserRDNA2::ParseFSG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 543 · function

```
bool FQuadModeParserRDNA2::ParseFSG(const FInstFSG & Inst)
```

Возвращает результат KeepParsing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–543

```
543 Возвращает KeepParsing()
```

<a id="sym-962114"></a>

## FQuadModeParserRDNA2::ParseVOP1_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 545 · function

```
bool FQuadModeParserRDNA2::ParseVOP1_DPP16(const FInstVOP1 & Inst,const FDPP16 & DPP16)
```

AST · строки 545–557

```
547 Если (IsDPPQuadPerm(DPP16))
549   Записывает в bQuadMode значение true
550   Если (bDebug)
552     Вызывает RDNA2::PrintVOP1(Inst)
556 Возвращает KeepParsing()
```

<a id="sym-962115"></a>

## FQuadModeParserRDNA2::ParseVOP2_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 559 · function

```
bool FQuadModeParserRDNA2::ParseVOP2_DPP16(const FInstVOP2 & Inst,const FDPP16 & DPP16)
```

AST · строки 559–571

```
561 Если (IsDPPQuadPerm(DPP16))
563   Записывает в bQuadMode значение true
564   Если (bDebug)
566     Вызывает RDNA2::PrintVOP2(Inst)
570 Возвращает KeepParsing()
```

<a id="sym-962116"></a>

## FQuadModeParserRDNA2::ParseVOPC_DPP16

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 573 · function

```
bool FQuadModeParserRDNA2::ParseVOPC_DPP16(const FInstVOPC & Inst,const FDPP16 & DPP16)
```

AST · строки 573–585

```
575 Если (IsDPPQuadPerm(DPP16))
577   Записывает в bQuadMode значение true
578   Если (bDebug)
580     Вызывает RDNA2::PrintVOPC(Inst)
584 Возвращает KeepParsing()
```

<a id="sym-962117"></a>

## FQuadModeParserRDNA2::ParseMIMG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 587 · function

```
bool FQuadModeParserRDNA2::ParseMIMG(const FInstMIMG & Inst)
```

AST · строки 587–642

```
589 Объявляет — const RDNA2::EMIMGOps Op = (const RDNA2::EMIMGOps)Inst.OP;
591 Выбор ветви — switch (Op)
593   Ветка RDNA2::EMIMGOps::image_sample
594   Ветка RDNA2::EMIMGOps::image_sample_cl
595   Ветка RDNA2::EMIMGOps::image_sample_b
596   Ветка RDNA2::EMIMGOps::image_sample_b_cl
597   Ветка RDNA2::EMIMGOps::image_sample_c
598   Ветка RDNA2::EMIMGOps::image_sample_c_cl
599   Ветка RDNA2::EMIMGOps::image_sample_c_b
600   Ветка RDNA2::EMIMGOps::image_sample_c_b_cl
601   Ветка RDNA2::EMIMGOps::image_sample_o
602   Ветка RDNA2::EMIMGOps::image_sample_cl_o
603   Ветка RDNA2::EMIMGOps::image_sample_b_o
604   Ветка RDNA2::EMIMGOps::image_sample_b_cl_o
605   Ветка RDNA2::EMIMGOps::image_sample_c_o
606   Ветка RDNA2::EMIMGOps::image_sample_c_cl_o
607   Ветка RDNA2::EMIMGOps::image_sample_c_b_o
608   Ветка RDNA2::EMIMGOps::image_sample_c_b_cl_o
609   Ветка RDNA2::EMIMGOps::image_gather4
610   Ветка RDNA2::EMIMGOps::image_gather4_cl
611   Ветка RDNA2::EMIMGOps::image_gather4_b
612   Ветка RDNA2::EMIMGOps::image_gather4_b_cl
613   Ветка RDNA2::EMIMGOps::image_gather4_c
614   Ветка RDNA2::EMIMGOps::image_gather4_c_cl
615   Ветка RDNA2::EMIMGOps::image_gather4_c_b
616   Ветка RDNA2::EMIMGOps::image_gather4_c_b_cl
617   Ветка RDNA2::EMIMGOps::image_gather4_o
618   Ветка RDNA2::EMIMGOps::image_gather4_cl_o
619   Ветка RDNA2::EMIMGOps::image_gather4_b_o
620   Ветка RDNA2::EMIMGOps::image_gather4_b_cl_o
621   Ветка RDNA2::EMIMGOps::image_gather4_c_o
622   Ветка RDNA2::EMIMGOps::image_gather4_c_cl_o
623   Ветка RDNA2::EMIMGOps::image_gather4_c_b_o
624   Ветка RDNA2::EMIMGOps::image_gather4_c_b_cl_o
625   Ветка RDNA2::EMIMGOps::image_get_lod
626   Ветка RDNA2::EMIMGOps::image_gather4h
627   Ветка RDNA2::EMIMGOps::image_gather4h_pck
628   Ветка RDNA2::EMIMGOps::image_gather8h_pck
630     Если (bDebug)
632       Вызывает RDNA2::PrintMIMG(Inst)
634     Записывает в bQuadMode значение true
635     Выходит из ближайшего цикла или switch — break;
637   Ветка default
638     Выходит из ближайшего цикла или switch — break;
641 Возвращает KeepParsing()
```

<a id="sym-962118"></a>

## PerformParsing

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 646 · function

```
bool PerformParsing(PARSER & Parser,const uint32 * ReadPtr,const uint32 * EndPtr)
```

AST с фрагментами · строки 646–736

```
648 Объявляет — bool bSuccess = true;
650 Объявляет — bool bParsing = true;
651 Цикл с условием — while (ReadPtr < EndPtr && bParsing)
653   Объявляет — uint32_t AdvanceAmount = uint32_t(EndPtr - ReadPtr);
654   Объявляет — EInstructionType InstructionType = DecodeInstructionType(ReadPtr, AdvanceAmount);
655   Обновляет AdvanceAmount операцией += с Parser.AdjustAdvance(InstructionType, ReadPtr)
657   Если (InstructionType == EInstructionType::UNKNOWN)
660     Записывает в bSuccess значение false
661     Выходит из ближайшего цикла или switch — break;
663   Иначе
663     Если (ReadPtr + AdvanceAmount >= EndPtr)
666       Записывает в bSuccess значение false
667       Выходит из ближайшего цикла или switch — break;
669     Иначе
669       Если (InstructionType == EInstructionType::VOP1)
671         Объявляет — const FInstVOP1& Inst = *reinterpret_cast<const FInstVOP1*>(ReadPtr);
672         Если (Inst.SRC0 == Operand_DPP16)
674           Объявляет — const FDPP16& DPP16 = *reinterpret_cast<const FDPP16*>(ReadPtr + 1);
675           Записывает в bParsing значение Parser.ParseVOP1_DPP16(Inst, DPP16)
677         Иначе
679           Записывает в bParsing значение Parser.ParseVOP1(Inst)
682       Иначе
682         Если (InstructionType == EInstructionType::VOP2)
684           Объявляет — const FInstVOP2& Inst = *reinterpret_cast<const FInstVOP2*>(ReadPtr);
685           Если (Inst.SRC0 == Operand_DPP16)
687             Объявляет — const FDPP16& DPP16 = *reinterpret_cast<const FDPP16*>(ReadPtr + GetAdvanceAmount(EInstructionType::VOP2));
688             Записывает в bParsing значение Parser.ParseVOP2_DPP16(Inst, DPP16)
690           Иначе
692             Записывает в bParsing значение Parser.ParseVOP2(Inst)
695         Иначе
695           Если (InstructionType == EInstructionType::VOPC)
697             Объявляет — const FInstVOPC& Inst = *reinterpret_cast<const FInstVOPC*>(ReadPtr);
698             Если (Inst.SRC0 == Operand_DPP16)
700               Объявляет — const FDPP16& DPP16 = *reinterpret_cast<const FDPP16*>(ReadPtr + 1);
701               Записывает в bParsing значение Parser.ParseVOPC_DPP16(Inst, DPP16)
703             Иначе
705               Записывает в bParsing значение Parser.ParseVOPC(Inst)
708   Операция — #define PARSE_MICROCODE_FORMAT(FORMAT) \ else if (InstructionType == EInstructionType::FORMAT) \ { \ bParsing = Parser.Parse##FORMAT(*reinterpret_cast<const FInst##FORMAT*>(ReadPtr)); \ }
714   Вызывает PARSE_MICROCODE_FORMAT(SOP1)
715   Вызывает PARSE_MICROCODE_FORMAT(SOP2)
716   Вызывает PARSE_MICROCODE_FORMAT(SOPP)
717   Вызывает PARSE_MICROCODE_FORMAT(SOPK)
718   Вызывает PARSE_MICROCODE_FORMAT(SOPC)
719   Вызывает PARSE_MICROCODE_FORMAT(SMEM)
720   Вызывает PARSE_MICROCODE_FORMAT(VOP3)
721   Вызывает PARSE_MICROCODE_FORMAT(VOP3P)
722   Вызывает PARSE_MICROCODE_FORMAT(VINTERP)
723   Вызывает PARSE_MICROCODE_FORMAT(LDSGDS)
724   Вызывает PARSE_MICROCODE_FORMAT(MUBUF)
725   Вызывает PARSE_MICROCODE_FORMAT(MTBUF)
726   Вызывает PARSE_MICROCODE_FORMAT(EXPORT)
727   Вызывает PARSE_MICROCODE_FORMAT(FSG)
728   Вызывает PARSE_MICROCODE_FORMAT(MIMG)
730   Операция — #undef PARSE_MICROCODE_FORMAT
732   Обновляет ReadPtr операцией += с AdvanceAmount
735 Возвращает bSuccess
```

<a id="sym-962119"></a>

## ISAParser::HasDerivativeOps

Source/Developer/ShaderCompilerCommon/Private/ISAParser/QuadModeDetect.cpp, строка 740 · function

```
bool ISAParser::HasDerivativeOps(bool & bHasDerivativeOps,const char * Code,uint32 CodeLength,EInstructionSet InstructionSet)
```

AST · строки 740–789

```
742 Объявляет — const uint32* ReadPtr = reinterpret_cast<const uint32*>(Code);
743 Объявляет — const uint32* EndPtr = reinterpret_cast<const uint32*>(Code + CodeLength);
746 Записывает в bHasDerivativeOps значение true
748 Если (InstructionSet == EInstructionSet::RDNA1)
750   Объявляет — FQuadModeParserRDNA1 Parser;
751   Если (PerformParsing(Parser, ReadPtr, EndPtr))
753     Записывает в bHasDerivativeOps значение Parser.bQuadMode
755   Иначе
757     Ветка препроцессора — #if DEBUG_DUMP_FAILURES
758       Объявляет — FDebugParserRDNA1 PrintParser;
759       Вызывает PerformParsing(PrintParser, ReadPtr, EndPtr)
762     Возвращает false
765 Иначе
765   Если (InstructionSet == EInstructionSet::RDNA2)
767     Объявляет — FQuadModeParserRDNA2 Parser;
768     Если (PerformParsing(Parser, ReadPtr, EndPtr))
770       Записывает в bHasDerivativeOps значение Parser.bQuadMode
772     Иначе
774       Ветка препроцессора — #if DEBUG_DUMP_FAILURES
775         Объявляет — FDebugParserRDNA2 PrintParser;
776         Вызывает PerformParsing(PrintParser, ReadPtr, EndPtr)
779       Возвращает false
782   Иначе
784     Вызывает checkNoEntry()
785     Возвращает false
788 Возвращает true
```

<a id="sym-962120"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 83 · function

```
const char * RDNA1::ToString(ESOP1Ops Op)
```

AST · строки 83–159

```
85 Операция — #define OP_TO_STRING_CASE(x) case ESOP1Ops::x: return #x
87 Выбор ветви — switch (Op)
89   Вызывает OP_TO_STRING_CASE(s_mov_b32)
90   Вызывает OP_TO_STRING_CASE(s_mov_b64)
91   Вызывает OP_TO_STRING_CASE(s_cmov_b32)
92   Вызывает OP_TO_STRING_CASE(s_cmov_b64)
93   Вызывает OP_TO_STRING_CASE(s_not_b32)
94   Вызывает OP_TO_STRING_CASE(s_not_b64)
95   Вызывает OP_TO_STRING_CASE(s_wqm_b32)
96   Вызывает OP_TO_STRING_CASE(s_wqm_b64)
97   Вызывает OP_TO_STRING_CASE(s_brev_b32)
98   Вызывает OP_TO_STRING_CASE(s_brev_b64)
99   Вызывает OP_TO_STRING_CASE(s_bcnt0_i32_b32)
100   Вызывает OP_TO_STRING_CASE(s_bcnt0_i32_b64)
101   Вызывает OP_TO_STRING_CASE(s_bcnt1_i32_b32)
102   Вызывает OP_TO_STRING_CASE(s_bcnt1_i32_b64)
103   Вызывает OP_TO_STRING_CASE(s_ff0_i32_b32)
104   Вызывает OP_TO_STRING_CASE(s_ff0_i32_b64)
105   Вызывает OP_TO_STRING_CASE(s_ff1_i32_b32)
106   Вызывает OP_TO_STRING_CASE(s_ff1_i32_b64)
107   Вызывает OP_TO_STRING_CASE(s_flbit_i32_b32)
108   Вызывает OP_TO_STRING_CASE(s_flbit_i32_b64)
109   Вызывает OP_TO_STRING_CASE(s_flbit_i32)
110   Вызывает OP_TO_STRING_CASE(s_flbit_i32_i64)
111   Вызывает OP_TO_STRING_CASE(s_sext_i32_i8)
112   Вызывает OP_TO_STRING_CASE(s_sext_i32_i16)
113   Вызывает OP_TO_STRING_CASE(s_bitset0_b32)
114   Вызывает OP_TO_STRING_CASE(s_bitset0_b64)
115   Вызывает OP_TO_STRING_CASE(s_bitset1_b32)
116   Вызывает OP_TO_STRING_CASE(s_bitset1_b64)
117   Вызывает OP_TO_STRING_CASE(s_getpc_b64)
118   Вызывает OP_TO_STRING_CASE(s_setpc_b64)
119   Вызывает OP_TO_STRING_CASE(s_swappc_b64)
120   Вызывает OP_TO_STRING_CASE(s_rfe_b64)
121   Вызывает OP_TO_STRING_CASE(s_and_saveexec_b64)
122   Вызывает OP_TO_STRING_CASE(s_or_saveexec_b64)
123   Вызывает OP_TO_STRING_CASE(s_xor_saveexec_b64)
124   Вызывает OP_TO_STRING_CASE(s_andn2_saveexec_b64)
125   Вызывает OP_TO_STRING_CASE(s_orn2_saveexec_b64)
126   Вызывает OP_TO_STRING_CASE(s_nand_saveexec_b64)
127   Вызывает OP_TO_STRING_CASE(s_nor_saveexec_b64)
128   Вызывает OP_TO_STRING_CASE(s_xnor_saveexec_b64)
129   Вызывает OP_TO_STRING_CASE(s_quadmask_b32)
130   Вызывает OP_TO_STRING_CASE(s_quadmask_b64)
131   Вызывает OP_TO_STRING_CASE(s_movrels_b32)
132   Вызывает OP_TO_STRING_CASE(s_movrels_b64)
133   Вызывает OP_TO_STRING_CASE(s_movreld_b32)
134   Вызывает OP_TO_STRING_CASE(s_movreld_b64)
135   Вызывает OP_TO_STRING_CASE(s_abs_i32)
136   Вызывает OP_TO_STRING_CASE(s_andn1_saveexec_b64)
137   Вызывает OP_TO_STRING_CASE(s_orn1_saveexec_b64)
138   Вызывает OP_TO_STRING_CASE(s_andn1_wrexec_b64)
139   Вызывает OP_TO_STRING_CASE(s_andn2_wrexec_b64)
140   Вызывает OP_TO_STRING_CASE(s_bitreplicate_b64_b32)
141   Вызывает OP_TO_STRING_CASE(s_and_saveexec_b32)
142   Вызывает OP_TO_STRING_CASE(s_or_saveexec_b32)
143   Вызывает OP_TO_STRING_CASE(s_xor_saveexec_b32)
144   Вызывает OP_TO_STRING_CASE(s_andn2_saveexec_b32)
145   Вызывает OP_TO_STRING_CASE(s_orn2_saveexec_b32)
146   Вызывает OP_TO_STRING_CASE(s_nand_saveexec_b32)
147   Вызывает OP_TO_STRING_CASE(s_nor_saveexec_b32)
148   Вызывает OP_TO_STRING_CASE(s_xnor_saveexec_b32)
149   Вызывает OP_TO_STRING_CASE(s_andn1_saveexec_b32)
150   Вызывает OP_TO_STRING_CASE(s_orn1_saveexec_b32)
151   Вызывает OP_TO_STRING_CASE(s_and1_wrexec_b32)
152   Вызывает OP_TO_STRING_CASE(s_andn2_wrexec_b32)
153   Вызывает OP_TO_STRING_CASE(s_movrelsd_2_b32)
154   Ветка default
155     Возвращает "UNKNOWN - SOP1"
158 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962121"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 216 · function

```
const char * RDNA1::ToString(ESOP2Ops Op)
```

AST · строки 216–278

```
218 Операция — #define OP_TO_STRING_CASE(x) case ESOP2Ops::x: return #x
220 Выбор ветви — switch (Op)
222   Вызывает OP_TO_STRING_CASE(s_add_u32)
223   Вызывает OP_TO_STRING_CASE(s_sub_u32)
224   Вызывает OP_TO_STRING_CASE(s_add_i32)
225   Вызывает OP_TO_STRING_CASE(s_sub_i32)
226   Вызывает OP_TO_STRING_CASE(s_addc_u32)
227   Вызывает OP_TO_STRING_CASE(s_subb_u32)
228   Вызывает OP_TO_STRING_CASE(s_min_i32)
229   Вызывает OP_TO_STRING_CASE(s_min_u32)
230   Вызывает OP_TO_STRING_CASE(s_max_i32)
231   Вызывает OP_TO_STRING_CASE(s_max_u32)
232   Вызывает OP_TO_STRING_CASE(s_cselect_b32)
233   Вызывает OP_TO_STRING_CASE(s_cselect_b64)
234   Вызывает OP_TO_STRING_CASE(s_and_b32)
235   Вызывает OP_TO_STRING_CASE(s_and_b64)
236   Вызывает OP_TO_STRING_CASE(s_or_b32)
237   Вызывает OP_TO_STRING_CASE(s_or_b64)
238   Вызывает OP_TO_STRING_CASE(s_xor_b32)
239   Вызывает OP_TO_STRING_CASE(s_xor_b64)
240   Вызывает OP_TO_STRING_CASE(s_andn2_b32)
241   Вызывает OP_TO_STRING_CASE(s_andn2_b64)
242   Вызывает OP_TO_STRING_CASE(s_orn2_b32)
243   Вызывает OP_TO_STRING_CASE(s_orn2_b64)
244   Вызывает OP_TO_STRING_CASE(s_nand_b32)
245   Вызывает OP_TO_STRING_CASE(s_nand_b64)
246   Вызывает OP_TO_STRING_CASE(s_nor_b32)
247   Вызывает OP_TO_STRING_CASE(s_nor_b64)
248   Вызывает OP_TO_STRING_CASE(s_xnor_b32)
249   Вызывает OP_TO_STRING_CASE(s_xnor_b64)
250   Вызывает OP_TO_STRING_CASE(s_lshl_b32)
251   Вызывает OP_TO_STRING_CASE(s_lshl_b64)
252   Вызывает OP_TO_STRING_CASE(s_lshr_b32)
253   Вызывает OP_TO_STRING_CASE(s_lshr_b64)
254   Вызывает OP_TO_STRING_CASE(s_ashr_i32)
255   Вызывает OP_TO_STRING_CASE(s_ashr_i64)
256   Вызывает OP_TO_STRING_CASE(s_bfm_b32)
257   Вызывает OP_TO_STRING_CASE(s_bfm_b64)
258   Вызывает OP_TO_STRING_CASE(s_mul_i32)
259   Вызывает OP_TO_STRING_CASE(s_bfe_u32)
260   Вызывает OP_TO_STRING_CASE(s_bfe_i32)
261   Вызывает OP_TO_STRING_CASE(s_bfe_u64)
262   Вызывает OP_TO_STRING_CASE(s_bfe_i64)
263   Вызывает OP_TO_STRING_CASE(s_absdiff_i32)
264   Вызывает OP_TO_STRING_CASE(s_lshl1_add_u32)
265   Вызывает OP_TO_STRING_CASE(s_lshl2_add_u32)
266   Вызывает OP_TO_STRING_CASE(s_lshl3_add_u32)
267   Вызывает OP_TO_STRING_CASE(s_lshl4_add_u32)
268   Вызывает OP_TO_STRING_CASE(s_pack_ll_b32_b16)
269   Вызывает OP_TO_STRING_CASE(s_pack_lh_b32_b16)
270   Вызывает OP_TO_STRING_CASE(s_pack_hh_b32_b16)
271   Вызывает OP_TO_STRING_CASE(s_mul_hi_u32)
272   Вызывает OP_TO_STRING_CASE(s_mul_hi_i32)
273   Ветка default
274     Возвращает "UNKNOWN - SOP2"
277 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962122"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 311 · function

```
const char * RDNA1::ToString(ESOPKOps Op)
```

AST · строки 311–349

```
313 Операция — #define OP_TO_STRING_CASE(x) case ESOPKOps::x: return #x
315 Выбор ветви — switch (Op)
317   Вызывает OP_TO_STRING_CASE(s_movk_i32)
318   Вызывает OP_TO_STRING_CASE(s_version)
319   Вызывает OP_TO_STRING_CASE(s_cmovk_i32)
320   Вызывает OP_TO_STRING_CASE(s_cmpk_eq_i32)
321   Вызывает OP_TO_STRING_CASE(s_cmpk_lg_i32)
322   Вызывает OP_TO_STRING_CASE(s_cmpk_gt_i32)
323   Вызывает OP_TO_STRING_CASE(s_cmpk_ge_i32)
324   Вызывает OP_TO_STRING_CASE(s_cmpk_lt_i32)
325   Вызывает OP_TO_STRING_CASE(s_cmpk_le_i32)
326   Вызывает OP_TO_STRING_CASE(s_cmpk_eq_u32)
327   Вызывает OP_TO_STRING_CASE(s_cmpk_lg_u32)
328   Вызывает OP_TO_STRING_CASE(s_cmpk_gt_u32)
329   Вызывает OP_TO_STRING_CASE(s_cmpk_ge_u32)
330   Вызывает OP_TO_STRING_CASE(s_cmpk_lt_u32)
331   Вызывает OP_TO_STRING_CASE(s_cmpk_le_u32)
332   Вызывает OP_TO_STRING_CASE(s_addk_i32)
333   Вызывает OP_TO_STRING_CASE(s_mulk_i32)
334   Вызывает OP_TO_STRING_CASE(s_getreg_b32)
335   Вызывает OP_TO_STRING_CASE(s_setreg_b32)
336   Вызывает OP_TO_STRING_CASE(s_setreg_imm32_b32)
337   Вызывает OP_TO_STRING_CASE(s_call_b64)
338   Вызывает OP_TO_STRING_CASE(s_waitcnt_vscnt)
339   Вызывает OP_TO_STRING_CASE(s_waitcnt_vmcnt)
340   Вызывает OP_TO_STRING_CASE(s_waitcnt_expcnt)
341   Вызывает OP_TO_STRING_CASE(s_waitcnt_lgkmcnt)
342   Вызывает OP_TO_STRING_CASE(s_subvector_loop_begin)
343   Вызывает OP_TO_STRING_CASE(s_subvector_loop_end)
344   Ветка default
345     Возвращает "UNKNOWN - SOPK"
348 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962123"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 391 · function

```
const char * RDNA1::ToString(ESOPPOps Op)
```

AST · строки 391–438

```
393 Операция — #define OP_TO_STRING_CASE(x) case ESOPPOps::x: return #x
395 Выбор ветви — switch (Op)
397   Вызывает OP_TO_STRING_CASE(s_nop)
398   Вызывает OP_TO_STRING_CASE(s_endpgm)
399   Вызывает OP_TO_STRING_CASE(s_branch)
400   Вызывает OP_TO_STRING_CASE(s_wakeup)
401   Вызывает OP_TO_STRING_CASE(s_cbranch_scc0)
402   Вызывает OP_TO_STRING_CASE(s_cbranch_scc1)
403   Вызывает OP_TO_STRING_CASE(s_cbranch_vccz)
404   Вызывает OP_TO_STRING_CASE(s_cbranch_vccnz)
405   Вызывает OP_TO_STRING_CASE(s_cbranch_execz)
406   Вызывает OP_TO_STRING_CASE(s_cbranch_execnz)
407   Вызывает OP_TO_STRING_CASE(s_barrier)
408   Вызывает OP_TO_STRING_CASE(s_setkill)
409   Вызывает OP_TO_STRING_CASE(s_waitcnt)
410   Вызывает OP_TO_STRING_CASE(s_sethalt)
411   Вызывает OP_TO_STRING_CASE(s_sleep)
412   Вызывает OP_TO_STRING_CASE(s_setprio)
413   Вызывает OP_TO_STRING_CASE(s_sendmsg)
414   Вызывает OP_TO_STRING_CASE(s_sendmsghalt)
415   Вызывает OP_TO_STRING_CASE(s_trap)
416   Вызывает OP_TO_STRING_CASE(s_icache_inv)
417   Вызывает OP_TO_STRING_CASE(s_incperflevel)
418   Вызывает OP_TO_STRING_CASE(s_decperflevel)
419   Вызывает OP_TO_STRING_CASE(s_ttracedata)
420   Вызывает OP_TO_STRING_CASE(s_cbranch_cdbgsys)
421   Вызывает OP_TO_STRING_CASE(s_cbranch_cdbguser)
422   Вызывает OP_TO_STRING_CASE(s_cbranch_cdbgsys_or_user)
423   Вызывает OP_TO_STRING_CASE(s_cbranch_cdbgsys_and_user)
424   Вызывает OP_TO_STRING_CASE(s_endpgm_saved)
425   Вызывает OP_TO_STRING_CASE(s_endpgm_ordered_ps_done)
426   Вызывает OP_TO_STRING_CASE(s_code_end)
427   Вызывает OP_TO_STRING_CASE(s_inst_prefetch)
428   Вызывает OP_TO_STRING_CASE(s_clause)
429   Вызывает OP_TO_STRING_CASE(s_waitcnt_depctr)
430   Вызывает OP_TO_STRING_CASE(s_round_mode)
431   Вызывает OP_TO_STRING_CASE(s_denorm_mode)
432   Вызывает OP_TO_STRING_CASE(s_ttracedata_imm)
433   Ветка default
434     Возвращает "UNKNOWN - SOPP"
437 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962124"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 460 · function

```
const char * RDNA1::ToString(ESMEMOps Op)
```

AST · строки 460–487

```
462 Операция — #define OP_TO_STRING_CASE(x) case ESMEMOps::x: return #x
464 Выбор ветви — switch (Op)
466   Вызывает OP_TO_STRING_CASE(s_load_dword)
467   Вызывает OP_TO_STRING_CASE(s_load_dwordx2)
468   Вызывает OP_TO_STRING_CASE(s_load_dwordx4)
469   Вызывает OP_TO_STRING_CASE(s_load_dwordx8)
470   Вызывает OP_TO_STRING_CASE(s_load_dwordx16)
471   Вызывает OP_TO_STRING_CASE(s_buffer_load_dword)
472   Вызывает OP_TO_STRING_CASE(s_buffer_load_dwordx2)
473   Вызывает OP_TO_STRING_CASE(s_buffer_load_dwordx4)
474   Вызывает OP_TO_STRING_CASE(s_buffer_load_dwordx8)
475   Вызывает OP_TO_STRING_CASE(s_buffer_load_dwordx16)
476   Вызывает OP_TO_STRING_CASE(s_gl1_inv)
477   Вызывает OP_TO_STRING_CASE(s_dcache_inv)
478   Вызывает OP_TO_STRING_CASE(s_memtime)
479   Вызывает OP_TO_STRING_CASE(s_memrealtime)
480   Вызывает OP_TO_STRING_CASE(s_atc_probe)
481   Вызывает OP_TO_STRING_CASE(s_atc_probe_buffer)
482   Ветка default
483     Возвращает "UNKNOWN - SMEM"
486 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962125"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 511 · function

```
const char * RDNA1::ToString(ESOPCOps Op)
```

AST · строки 511–540

```
513 Операция — #define OP_TO_STRING_CASE(x) case ESOPCOps::x: return #x
515 Выбор ветви — switch (Op)
517   Вызывает OP_TO_STRING_CASE(s_cmp_eq_i32)
518   Вызывает OP_TO_STRING_CASE(s_cmp_lg_i32)
519   Вызывает OP_TO_STRING_CASE(s_cmp_gt_i32)
520   Вызывает OP_TO_STRING_CASE(s_cmp_ge_i32)
521   Вызывает OP_TO_STRING_CASE(s_cmp_lt_i32)
522   Вызывает OP_TO_STRING_CASE(s_cmp_le_i32)
523   Вызывает OP_TO_STRING_CASE(s_cmp_eq_u32)
524   Вызывает OP_TO_STRING_CASE(s_cmp_lg_u32)
525   Вызывает OP_TO_STRING_CASE(s_cmp_gt_u32)
526   Вызывает OP_TO_STRING_CASE(s_cmp_ge_u32)
527   Вызывает OP_TO_STRING_CASE(s_cmp_lt_u32)
528   Вызывает OP_TO_STRING_CASE(s_cmp_le_u32)
529   Вызывает OP_TO_STRING_CASE(s_bitcmp0_b32)
530   Вызывает OP_TO_STRING_CASE(s_bitcmp1_b32)
531   Вызывает OP_TO_STRING_CASE(s_bitcmp0_b64)
532   Вызывает OP_TO_STRING_CASE(s_bitcmp1_b64)
533   Вызывает OP_TO_STRING_CASE(s_cmp_eq_u64)
534   Вызывает OP_TO_STRING_CASE(s_cmp_lg_u64)
535   Ветка default
536     Возвращает "UNKNOWN - SOPC"
539 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962126"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 627 · function

```
const char * RDNA1::ToString(EVOP1Ops Op)
```

AST · строки 627–719

```
629 Операция — #define OP_TO_STRING_CASE(x) case EVOP1Ops::x: return #x
631 Выбор ветви — switch (Op)
633   Вызывает OP_TO_STRING_CASE(v_nop)
634   Вызывает OP_TO_STRING_CASE(v_mov_b32)
635   Вызывает OP_TO_STRING_CASE(v_readfirstlane_b32)
636   Вызывает OP_TO_STRING_CASE(v_cvt_i32_f64)
637   Вызывает OP_TO_STRING_CASE(v_cvt_f64_i32)
638   Вызывает OP_TO_STRING_CASE(v_cvt_f32_i32)
639   Вызывает OP_TO_STRING_CASE(v_cvt_f32_u32)
640   Вызывает OP_TO_STRING_CASE(v_cvt_u32_f32)
641   Вызывает OP_TO_STRING_CASE(v_cvt_i32_f32)
642   Вызывает OP_TO_STRING_CASE(v_cvt_f16_f32)
643   Вызывает OP_TO_STRING_CASE(v_cvt_f32_f16)
644   Вызывает OP_TO_STRING_CASE(v_cvt_rpi_i32_f32)
645   Вызывает OP_TO_STRING_CASE(v_cvt_flr_i32_f32)
646   Вызывает OP_TO_STRING_CASE(v_cvt_off_f32_i4)
647   Вызывает OP_TO_STRING_CASE(v_cvt_f32_f64)
648   Вызывает OP_TO_STRING_CASE(v_cvt_f64_f32)
649   Вызывает OP_TO_STRING_CASE(v_cvt_f32_ubyte0)
650   Вызывает OP_TO_STRING_CASE(v_cvt_f32_ubyte1)
651   Вызывает OP_TO_STRING_CASE(v_cvt_f32_ubyte2)
652   Вызывает OP_TO_STRING_CASE(v_cvt_f32_ubyte3)
653   Вызывает OP_TO_STRING_CASE(v_cvt_u32_f64)
654   Вызывает OP_TO_STRING_CASE(v_cvt_f64_u32)
655   Вызывает OP_TO_STRING_CASE(v_trunc_f64)
656   Вызывает OP_TO_STRING_CASE(v_ceil_f64)
657   Вызывает OP_TO_STRING_CASE(v_rndne_f64)
658   Вызывает OP_TO_STRING_CASE(v_floor_f64)
659   Вызывает OP_TO_STRING_CASE(v_pipeflush)
660   Вызывает OP_TO_STRING_CASE(v_fract_f32)
661   Вызывает OP_TO_STRING_CASE(v_trunc_f32)
662   Вызывает OP_TO_STRING_CASE(v_ceil_f32)
663   Вызывает OP_TO_STRING_CASE(v_rndne_f32)
664   Вызывает OP_TO_STRING_CASE(v_floor_f32)
665   Вызывает OP_TO_STRING_CASE(v_exp_f32)
666   Вызывает OP_TO_STRING_CASE(v_log_f32)
667   Вызывает OP_TO_STRING_CASE(v_rcp_f32)
668   Вызывает OP_TO_STRING_CASE(v_rcp_iflag_f32)
669   Вызывает OP_TO_STRING_CASE(v_rsq_f32)
670   Вызывает OP_TO_STRING_CASE(v_rcp_f64)
671   Вызывает OP_TO_STRING_CASE(v_rsq_f64)
672   Вызывает OP_TO_STRING_CASE(v_sqrt_f32)
673   Вызывает OP_TO_STRING_CASE(v_sqrt_f64)
674   Вызывает OP_TO_STRING_CASE(v_sin_f32)
675   Вызывает OP_TO_STRING_CASE(v_cos_f32)
676   Вызывает OP_TO_STRING_CASE(v_not_b32)
677   Вызывает OP_TO_STRING_CASE(v_bfrev_b32)
678   Вызывает OP_TO_STRING_CASE(v_ffbh_u32)
679   Вызывает OP_TO_STRING_CASE(v_ffbl_b32)
680   Вызывает OP_TO_STRING_CASE(v_ffbh_i32)
681   Вызывает OP_TO_STRING_CASE(v_frexp_exp_i32_f64)
682   Вызывает OP_TO_STRING_CASE(v_frexp_mant_f64)
683   Вызывает OP_TO_STRING_CASE(v_fract_f64)
684   Вызывает OP_TO_STRING_CASE(v_frexp_exp_i32_f32)
685   Вызывает OP_TO_STRING_CASE(v_frexp_mant_f32)
686   Вызывает OP_TO_STRING_CASE(v_clrexcp)
687   Вызывает OP_TO_STRING_CASE(v_movreld_b32)
688   Вызывает OP_TO_STRING_CASE(v_movrels_b32)
689   Вызывает OP_TO_STRING_CASE(v_movrelsd_b32)
690   Вызывает OP_TO_STRING_CASE(v_movrelsd_2_b32)
691   Вызывает OP_TO_STRING_CASE(v_cvt_f16_u16)
692   Вызывает OP_TO_STRING_CASE(v_cvt_f16_i16)
693   Вызывает OP_TO_STRING_CASE(v_cvt_u16_f16)
694   Вызывает OP_TO_STRING_CASE(v_cvt_i16_f16)
695   Вызывает OP_TO_STRING_CASE(v_rcp_f16)
696   Вызывает OP_TO_STRING_CASE(v_sqrt_f16)
697   Вызывает OP_TO_STRING_CASE(v_rsq_f16)
698   Вызывает OP_TO_STRING_CASE(v_log_f16)
699   Вызывает OP_TO_STRING_CASE(v_exp_f16)
700   Вызывает OP_TO_STRING_CASE(v_frexp_mant_f16)
701   Вызывает OP_TO_STRING_CASE(v_frexp_exp_i16_f16)
702   Вызывает OP_TO_STRING_CASE(v_floor_f16)
703   Вызывает OP_TO_STRING_CASE(v_ceil_f16)
704   Вызывает OP_TO_STRING_CASE(v_trunc_f16)
705   Вызывает OP_TO_STRING_CASE(v_rndne_f16)
706   Вызывает OP_TO_STRING_CASE(v_fract_f16)
707   Вызывает OP_TO_STRING_CASE(v_sin_f16)
708   Вызывает OP_TO_STRING_CASE(v_cos_f16)
709   Вызывает OP_TO_STRING_CASE(v_sat_pk_u8_i16)
710   Вызывает OP_TO_STRING_CASE(v_cvt_norm_i16_f16)
711   Вызывает OP_TO_STRING_CASE(v_cvt_norm_u16_f16)
712   Вызывает OP_TO_STRING_CASE(v_swap_b32)
713   Вызывает OP_TO_STRING_CASE(v_swapref_b32)
714   Ветка default
715     Возвращает "UNKNOWN - VOP1"
718 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962127"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 747 · function

```
const char * RDNA1::ToString(EVOP3POps Op)
```

AST · строки 747–780

```
749 Операция — #define OP_TO_STRING_CASE(x) case EVOP3POps::x: return #x
751 Выбор ветви — switch (Op)
753   Вызывает OP_TO_STRING_CASE(v_pk_mad_i16)
754   Вызывает OP_TO_STRING_CASE(v_pk_mul_lo_u16)
755   Вызывает OP_TO_STRING_CASE(v_pk_add_i16)
756   Вызывает OP_TO_STRING_CASE(v_pk_sub_i16)
757   Вызывает OP_TO_STRING_CASE(v_pk_lshlrev_b16)
758   Вызывает OP_TO_STRING_CASE(v_pk_lshrrev_b16)
759   Вызывает OP_TO_STRING_CASE(v_pk_ashrrev_i16)
760   Вызывает OP_TO_STRING_CASE(v_pk_max_i16)
761   Вызывает OP_TO_STRING_CASE(v_pk_min_i16)
762   Вызывает OP_TO_STRING_CASE(v_pk_mad_u16)
763   Вызывает OP_TO_STRING_CASE(v_pk_add_u16)
764   Вызывает OP_TO_STRING_CASE(v_pk_sub_u16)
765   Вызывает OP_TO_STRING_CASE(v_pk_max_u16)
766   Вызывает OP_TO_STRING_CASE(v_pk_min_u16)
767   Вызывает OP_TO_STRING_CASE(v_pk_fma_f16)
768   Вызывает OP_TO_STRING_CASE(v_pk_add_f16)
769   Вызывает OP_TO_STRING_CASE(v_pk_mul_f16)
770   Вызывает OP_TO_STRING_CASE(v_pk_min_f16)
771   Вызывает OP_TO_STRING_CASE(v_pk_max_f16)
772   Вызывает OP_TO_STRING_CASE(v_fma_mix_f32)
773   Вызывает OP_TO_STRING_CASE(v_fma_mixlo_f16)
774   Вызывает OP_TO_STRING_CASE(v_fma_mixhi_f16)
775   Ветка default
776     Возвращает "UNKNOWN - VOP3P"
779 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962128"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 834 · function

```
const char * RDNA1::ToString(EVOP2Ops Op)
```

AST · строки 834–893

```
836 Операция — #define OP_TO_STRING_CASE(x) case EVOP2Ops::x: return #x
838 Выбор ветви — switch (Op)
840   Вызывает OP_TO_STRING_CASE(v_cndmask_b32)
841   Вызывает OP_TO_STRING_CASE(v_add_f32)
842   Вызывает OP_TO_STRING_CASE(v_sub_f32)
843   Вызывает OP_TO_STRING_CASE(v_subrev_f32)
844   Вызывает OP_TO_STRING_CASE(v_fmac_legacy_f32)
845   Вызывает OP_TO_STRING_CASE(v_mul_legacy_f32)
846   Вызывает OP_TO_STRING_CASE(v_mul_f32)
847   Вызывает OP_TO_STRING_CASE(v_mul_i32_i24)
848   Вызывает OP_TO_STRING_CASE(v_mul_hi_i32_i24)
849   Вызывает OP_TO_STRING_CASE(v_mul_u32_u24)
850   Вызывает OP_TO_STRING_CASE(v_mul_hi_u32_u24)
851   Вызывает OP_TO_STRING_CASE(v_min_f32)
852   Вызывает OP_TO_STRING_CASE(v_max_f32)
853   Вызывает OP_TO_STRING_CASE(v_min_i32)
854   Вызывает OP_TO_STRING_CASE(v_max_i32)
855   Вызывает OP_TO_STRING_CASE(v_min_u32)
856   Вызывает OP_TO_STRING_CASE(v_max_u32)
857   Вызывает OP_TO_STRING_CASE(v_lshrrev_b32)
858   Вызывает OP_TO_STRING_CASE(v_ashrrev_i32)
859   Вызывает OP_TO_STRING_CASE(v_lshlrev_b32)
860   Вызывает OP_TO_STRING_CASE(v_and_b32)
861   Вызывает OP_TO_STRING_CASE(v_or_b32)
862   Вызывает OP_TO_STRING_CASE(v_xor_b32)
863   Вызывает OP_TO_STRING_CASE(v_xnor_b32)
864   Вызывает OP_TO_STRING_CASE(v_mac_f32)
865   Вызывает OP_TO_STRING_CASE(v_madmk_f32)
866   Вызывает OP_TO_STRING_CASE(v_madak_f32)
867   Вызывает OP_TO_STRING_CASE(v_add_nc_u32)
868   Вызывает OP_TO_STRING_CASE(v_sub_nc_u32)
869   Вызывает OP_TO_STRING_CASE(v_subrev_nc_u32)
870   Вызывает OP_TO_STRING_CASE(v_add_co_ci_u32)
871   Вызывает OP_TO_STRING_CASE(v_sub_co_ci_u32)
872   Вызывает OP_TO_STRING_CASE(v_subrev_co_ci_u32)
873   Вызывает OP_TO_STRING_CASE(v_fmac_f32)
874   Вызывает OP_TO_STRING_CASE(v_fmamk_f32)
875   Вызывает OP_TO_STRING_CASE(v_fmaak_f32)
876   Вызывает OP_TO_STRING_CASE(v_cvt_pkrtz_f16_f32)
877   Вызывает OP_TO_STRING_CASE(v_add_f16)
878   Вызывает OP_TO_STRING_CASE(v_sub_f16)
879   Вызывает OP_TO_STRING_CASE(v_subrev_f16)
880   Вызывает OP_TO_STRING_CASE(v_mul_f16)
881   Вызывает OP_TO_STRING_CASE(v_fmac_f16)
882   Вызывает OP_TO_STRING_CASE(v_fmamk_f16)
883   Вызывает OP_TO_STRING_CASE(v_fmaak_f16)
884   Вызывает OP_TO_STRING_CASE(v_max_f16)
885   Вызывает OP_TO_STRING_CASE(v_min_f16)
886   Вызывает OP_TO_STRING_CASE(v_ldexp_f16)
887   Вызывает OP_TO_STRING_CASE(v_pk_fmac_f16)
888   Ветка default
889     Возвращает "UNKNOWN - VOP2"
892 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962129"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 1089 · function

```
const char * RDNA1::ToString(EVOPCOps Op)
```

AST · строки 1089–1290

```
1091 Операция — #define OP_TO_STRING_CASE(x) case EVOPCOps::x: return #x
1093 Выбор ветви — switch (Op)
1095   Вызывает OP_TO_STRING_CASE(v_cmp_f_f32)
1096   Вызывает OP_TO_STRING_CASE(v_cmp_lt_f32)
1097   Вызывает OP_TO_STRING_CASE(v_cmp_eq_f32)
1098   Вызывает OP_TO_STRING_CASE(v_cmp_le_f32)
1099   Вызывает OP_TO_STRING_CASE(v_cmp_gt_f32)
1100   Вызывает OP_TO_STRING_CASE(v_cmp_lg_f32)
1101   Вызывает OP_TO_STRING_CASE(v_cmp_ge_f32)
1102   Вызывает OP_TO_STRING_CASE(v_cmp_o_f32)
1103   Вызывает OP_TO_STRING_CASE(v_cmp_u_f32)
1104   Вызывает OP_TO_STRING_CASE(v_cmp_nge_f32)
1105   Вызывает OP_TO_STRING_CASE(v_cmp_nlg_f32)
1106   Вызывает OP_TO_STRING_CASE(v_cmp_ngt_f32)
1107   Вызывает OP_TO_STRING_CASE(v_cmp_nle_f32)
1108   Вызывает OP_TO_STRING_CASE(v_cmp_neq_f32)
1109   Вызывает OP_TO_STRING_CASE(v_cmp_nlt_f32)
1110   Вызывает OP_TO_STRING_CASE(v_cmp_tru_f32)
1111   Вызывает OP_TO_STRING_CASE(v_cmpx_f_f32)
1112   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_f32)
1113   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_f32)
1114   Вызывает OP_TO_STRING_CASE(v_cmpx_le_f32)
1115   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_f32)
1116   Вызывает OP_TO_STRING_CASE(v_cmpx_lg_f32)
1117   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_f32)
1118   Вызывает OP_TO_STRING_CASE(v_cmpx_o_f32)
1119   Вызывает OP_TO_STRING_CASE(v_cmpx_u_f32)
1120   Вызывает OP_TO_STRING_CASE(v_cmpx_nge_f32)
1121   Вызывает OP_TO_STRING_CASE(v_cmpx_nlg_f32)
1122   Вызывает OP_TO_STRING_CASE(v_cmpx_ngt_f32)
1123   Вызывает OP_TO_STRING_CASE(v_cmpx_nle_f32)
1124   Вызывает OP_TO_STRING_CASE(v_cmpx_neq_f32)
1125   Вызывает OP_TO_STRING_CASE(v_cmpx_nlt_f32)
1126   Вызывает OP_TO_STRING_CASE(v_cmpx_tru_f32)
1127   Вызывает OP_TO_STRING_CASE(v_cmp_f_f64)
1128   Вызывает OP_TO_STRING_CASE(v_cmp_lt_f64)
1129   Вызывает OP_TO_STRING_CASE(v_cmp_eq_f64)
1130   Вызывает OP_TO_STRING_CASE(v_cmp_le_f64)
1131   Вызывает OP_TO_STRING_CASE(v_cmp_gt_f64)
1132   Вызывает OP_TO_STRING_CASE(v_cmp_lg_f64)
1133   Вызывает OP_TO_STRING_CASE(v_cmp_ge_f64)
1134   Вызывает OP_TO_STRING_CASE(v_cmp_o_f64)
1135   Вызывает OP_TO_STRING_CASE(v_cmp_u_f64)
1136   Вызывает OP_TO_STRING_CASE(v_cmp_nge_f64)
1137   Вызывает OP_TO_STRING_CASE(v_cmp_nlg_f64)
1138   Вызывает OP_TO_STRING_CASE(v_cmp_ngt_f64)
1139   Вызывает OP_TO_STRING_CASE(v_cmp_nle_f64)
1140   Вызывает OP_TO_STRING_CASE(v_cmp_neq_f64)
1141   Вызывает OP_TO_STRING_CASE(v_cmp_nlt_f64)
1142   Вызывает OP_TO_STRING_CASE(v_cmp_tru_f64)
1143   Вызывает OP_TO_STRING_CASE(v_cmpx_f_f64)
1144   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_f64)
1145   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_f64)
1146   Вызывает OP_TO_STRING_CASE(v_cmpx_le_f64)
1147   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_f64)
1148   Вызывает OP_TO_STRING_CASE(v_cmpx_lg_f64)
1149   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_f64)
1150   Вызывает OP_TO_STRING_CASE(v_cmpx_o_f64)
1151   Вызывает OP_TO_STRING_CASE(v_cmpx_u_f64)
1152   Вызывает OP_TO_STRING_CASE(v_cmpx_nge_f64)
1153   Вызывает OP_TO_STRING_CASE(v_cmpx_nlg_f64)
1154   Вызывает OP_TO_STRING_CASE(v_cmpx_ngt_f64)
1155   Вызывает OP_TO_STRING_CASE(v_cmpx_nle_f64)
1156   Вызывает OP_TO_STRING_CASE(v_cmpx_neq_f64)
1157   Вызывает OP_TO_STRING_CASE(v_cmpx_nlt_f64)
1158   Вызывает OP_TO_STRING_CASE(v_cmpx_tru_f64)
1159   Вызывает OP_TO_STRING_CASE(v_cmp_f_i32)
1160   Вызывает OP_TO_STRING_CASE(v_cmp_lt_i32)
1161   Вызывает OP_TO_STRING_CASE(v_cmp_eq_i32)
1162   Вызывает OP_TO_STRING_CASE(v_cmp_le_i32)
1163   Вызывает OP_TO_STRING_CASE(v_cmp_gt_i32)
1164   Вызывает OP_TO_STRING_CASE(v_cmp_ne_i32)
1165   Вызывает OP_TO_STRING_CASE(v_cmp_ge_i32)
1166   Вызывает OP_TO_STRING_CASE(v_cmp_t_i32)
1167   Вызывает OP_TO_STRING_CASE(v_cmp_class_f32)
1168   Вызывает OP_TO_STRING_CASE(v_cmp_lt_i16)
1169   Вызывает OP_TO_STRING_CASE(v_cmp_eq_i16)
1170   Вызывает OP_TO_STRING_CASE(v_cmp_le_i16)
1171   Вызывает OP_TO_STRING_CASE(v_cmp_gt_i16)
1172   Вызывает OP_TO_STRING_CASE(v_cmp_ne_i16)
1173   Вызывает OP_TO_STRING_CASE(v_cmp_ge_i16)
1174   Вызывает OP_TO_STRING_CASE(v_cmp_class_f16)
1175   Вызывает OP_TO_STRING_CASE(v_cmpx_f_i32)
1176   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_i32)
1177   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_i32)
1178   Вызывает OP_TO_STRING_CASE(v_cmpx_le_i32)
1179   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_i32)
1180   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_i32)
1181   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_i32)
1182   Вызывает OP_TO_STRING_CASE(v_cmpx_t_i32)
1183   Вызывает OP_TO_STRING_CASE(v_cmpx_class_f32)
1184   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_i16)
1185   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_i16)
1186   Вызывает OP_TO_STRING_CASE(v_cmpx_le_i16)
1187   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_i16)
1188   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_i16)
1189   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_i16)
1190   Вызывает OP_TO_STRING_CASE(v_cmpx_class_f16)
1191   Вызывает OP_TO_STRING_CASE(v_cmp_f_i64)
1192   Вызывает OP_TO_STRING_CASE(v_cmp_lt_i64)
1193   Вызывает OP_TO_STRING_CASE(v_cmp_eq_i64)
1194   Вызывает OP_TO_STRING_CASE(v_cmp_le_i64)
1195   Вызывает OP_TO_STRING_CASE(v_cmp_gt_i64)
1196   Вызывает OP_TO_STRING_CASE(v_cmp_ne_i64)
1197   Вызывает OP_TO_STRING_CASE(v_cmp_ge_i64)
1198   Вызывает OP_TO_STRING_CASE(v_cmp_t_i64)
1199   Вызывает OP_TO_STRING_CASE(v_cmp_class_f64)
1200   Вызывает OP_TO_STRING_CASE(v_cmp_lt_u16)
1201   Вызывает OP_TO_STRING_CASE(v_cmp_eq_u16)
1202   Вызывает OP_TO_STRING_CASE(v_cmp_le_u16)
1203   Вызывает OP_TO_STRING_CASE(v_cmp_gt_u16)
1204   Вызывает OP_TO_STRING_CASE(v_cmp_ne_u16)
1205   Вызывает OP_TO_STRING_CASE(v_cmp_ge_u16)
1206   Вызывает OP_TO_STRING_CASE(v_cmpx_f_i64)
1207   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_i64)
1208   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_i64)
1209   Вызывает OP_TO_STRING_CASE(v_cmpx_le_i64)
1210   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_i64)
1211   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_i64)
1212   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_i64)
1213   Вызывает OP_TO_STRING_CASE(v_cmpx_t_i64)
1214   Вызывает OP_TO_STRING_CASE(v_cmpx_class_f64)
1215   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_u16)
1216   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_u16)
1217   Вызывает OP_TO_STRING_CASE(v_cmpx_le_u16)
1218   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_u16)
1219   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_u16)
1220   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_u16)
1221   Вызывает OP_TO_STRING_CASE(v_cmp_f_u32)
1222   Вызывает OP_TO_STRING_CASE(v_cmp_lt_u32)
1223   Вызывает OP_TO_STRING_CASE(v_cmp_eq_u32)
1224   Вызывает OP_TO_STRING_CASE(v_cmp_le_u32)
1225   Вызывает OP_TO_STRING_CASE(v_cmp_gt_u32)
1226   Вызывает OP_TO_STRING_CASE(v_cmp_ne_u32)
1227   Вызывает OP_TO_STRING_CASE(v_cmp_ge_u32)
1228   Вызывает OP_TO_STRING_CASE(v_cmp_t_u32)
1229   Вызывает OP_TO_STRING_CASE(v_cmp_f_f16)
1230   Вызывает OP_TO_STRING_CASE(v_cmp_lt_f16)
1231   Вызывает OP_TO_STRING_CASE(v_cmp_eq_f16)
1232   Вызывает OP_TO_STRING_CASE(v_cmp_le_f16)
1233   Вызывает OP_TO_STRING_CASE(v_cmp_gt_f16)
1234   Вызывает OP_TO_STRING_CASE(v_cmp_lg_f16)
1235   Вызывает OP_TO_STRING_CASE(v_cmp_ge_f16)
1236   Вызывает OP_TO_STRING_CASE(v_cmp_o_f16)
1237   Вызывает OP_TO_STRING_CASE(v_cmpx_f_u32)
1238   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_u32)
1239   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_u32)
1240   Вызывает OP_TO_STRING_CASE(v_cmpx_le_u32)
1241   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_u32)
1242   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_u32)
1243   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_u32)
1244   Вызывает OP_TO_STRING_CASE(v_cmpx_t_u32)
1245   Вызывает OP_TO_STRING_CASE(v_cmpx_f_f16)
1246   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_f16)
1247   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_f16)
1248   Вызывает OP_TO_STRING_CASE(v_cmpx_le_f16)
1249   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_f16)
1250   Вызывает OP_TO_STRING_CASE(v_cmpx_lg_f16)
1251   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_f16)
1252   Вызывает OP_TO_STRING_CASE(v_cmpx_o_f16 )
1253   Вызывает OP_TO_STRING_CASE(v_cmp_f_u64)
1254   Вызывает OP_TO_STRING_CASE(v_cmp_lt_u64)
1255   Вызывает OP_TO_STRING_CASE(v_cmp_eq_u64)
1256   Вызывает OP_TO_STRING_CASE(v_cmp_le_u64)
1257   Вызывает OP_TO_STRING_CASE(v_cmp_gt_u64)
1258   Вызывает OP_TO_STRING_CASE(v_cmp_ne_u64)
1259   Вызывает OP_TO_STRING_CASE(v_cmp_ge_u64)
1260   Вызывает OP_TO_STRING_CASE(v_cmp_t_u64)
1261   Вызывает OP_TO_STRING_CASE(v_cmp_u_f16)
1262   Вызывает OP_TO_STRING_CASE(v_cmp_nge_f16)
1263   Вызывает OP_TO_STRING_CASE(v_cmp_nlg_f16)
1264   Вызывает OP_TO_STRING_CASE(v_cmp_ngt_f16)
1265   Вызывает OP_TO_STRING_CASE(v_cmp_nle_f16)
1266   Вызывает OP_TO_STRING_CASE(v_cmp_neq_f16)
1267   Вызывает OP_TO_STRING_CASE(v_cmp_nlt_f16)
1268   Вызывает OP_TO_STRING_CASE(v_cmp_tru_f16)
1269   Вызывает OP_TO_STRING_CASE(v_cmpx_f_u64)
1270   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_u64)
1271   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_u64)
1272   Вызывает OP_TO_STRING_CASE(v_cmpx_le_u64)
1273   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_u64)
1274   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_u64)
1275   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_u64)
1276   Вызывает OP_TO_STRING_CASE(v_cmpx_t_u64)
1277   Вызывает OP_TO_STRING_CASE(v_cmpx_u_f16)
1278   Вызывает OP_TO_STRING_CASE(v_cmpx_nge_f16)
1279   Вызывает OP_TO_STRING_CASE(v_cmpx_nlg_f16)
1280   Вызывает OP_TO_STRING_CASE(v_cmpx_ngt_f16)
1281   Вызывает OP_TO_STRING_CASE(v_cmpx_nle_f16)
1282   Вызывает OP_TO_STRING_CASE(v_cmpx_neq_f16)
1283   Вызывает OP_TO_STRING_CASE(v_cmpx_nlt_f16)
1284   Вызывает OP_TO_STRING_CASE(v_cmpx_tru_f16)
1285   Ветка default
1286     Возвращает "UNKNOWN - VOPC"
1289 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962130"></a>

## RDNA1::IsVOP3BEncoding

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 1411 · function

```
bool RDNA1::IsVOP3BEncoding(EVOP3ABOps Op)
```

AST · строки 1411–1429

```
1413 Выбор ветви — switch (Op)
1415   Ветка EVOP3ABOps::v_add_co_u32
1416   Ветка EVOP3ABOps::v_sub_co_u32
1417   Ветка EVOP3ABOps::v_subrev_co_u32
1421   Ветка EVOP3ABOps::v_div_scale_f32
1422   Ветка EVOP3ABOps::v_div_scale_f64
1423   Ветка EVOP3ABOps::v_mad_u64_u32
1424   Ветка EVOP3ABOps::v_mad_i64_i32
1425     Возвращает true
1426   Ветка default
1427     Возвращает false
```

<a id="sym-962131"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 1431 · function

```
const char * RDNA1::ToString(EVOP3ABOps Op)
```

AST · строки 1431–1557

```
1433 Операция — #define OP_TO_STRING_CASE(x) case EVOP3ABOps::x: return #x
1435 Выбор ветви — switch (Op)
1437   Вызывает OP_TO_STRING_CASE(v_fma_legacy_f32)
1438   Вызывает OP_TO_STRING_CASE(v_mad_f32)
1439   Вызывает OP_TO_STRING_CASE(v_mad_i32_i24)
1440   Вызывает OP_TO_STRING_CASE(v_mad_u32_u24)
1441   Вызывает OP_TO_STRING_CASE(v_cubeid_f32)
1442   Вызывает OP_TO_STRING_CASE(v_cubesc_f32)
1443   Вызывает OP_TO_STRING_CASE(v_cubetc_f32)
1444   Вызывает OP_TO_STRING_CASE(v_cubema_f32)
1445   Вызывает OP_TO_STRING_CASE(v_bfe_u32)
1446   Вызывает OP_TO_STRING_CASE(v_bfe_i32)
1447   Вызывает OP_TO_STRING_CASE(v_bfi_b32)
1448   Вызывает OP_TO_STRING_CASE(v_fma_f32)
1449   Вызывает OP_TO_STRING_CASE(v_fma_f64)
1450   Вызывает OP_TO_STRING_CASE(v_lerp_u8)
1451   Вызывает OP_TO_STRING_CASE(v_alignbit_b32)
1452   Вызывает OP_TO_STRING_CASE(v_alignbyte_b32)
1453   Вызывает OP_TO_STRING_CASE(v_mullit_f32)
1454   Вызывает OP_TO_STRING_CASE(v_min3_f32)
1455   Вызывает OP_TO_STRING_CASE(v_min3_i32)
1456   Вызывает OP_TO_STRING_CASE(v_min3_u32)
1457   Вызывает OP_TO_STRING_CASE(v_max3_f32)
1458   Вызывает OP_TO_STRING_CASE(v_max3_i32)
1459   Вызывает OP_TO_STRING_CASE(v_max3_u32)
1460   Вызывает OP_TO_STRING_CASE(v_med3_f32)
1461   Вызывает OP_TO_STRING_CASE(v_med3_i32)
1462   Вызывает OP_TO_STRING_CASE(v_med3_u32)
1463   Вызывает OP_TO_STRING_CASE(v_sad_u8)
1464   Вызывает OP_TO_STRING_CASE(v_sad_hi_u8)
1465   Вызывает OP_TO_STRING_CASE(v_sad_u16)
1466   Вызывает OP_TO_STRING_CASE(v_sad_u32)
1467   Вызывает OP_TO_STRING_CASE(v_cvt_pk_u8_f32)
1468   Вызывает OP_TO_STRING_CASE(v_div_fixup_f32)
1469   Вызывает OP_TO_STRING_CASE(v_div_fixup_f64)
1470   Вызывает OP_TO_STRING_CASE(v_add_f64)
1471   Вызывает OP_TO_STRING_CASE(v_mul_f64)
1472   Вызывает OP_TO_STRING_CASE(v_min_f64)
1473   Вызывает OP_TO_STRING_CASE(v_max_f64)
1474   Вызывает OP_TO_STRING_CASE(v_ldexp_f64)
1475   Вызывает OP_TO_STRING_CASE(v_mul_lo_u32)
1476   Вызывает OP_TO_STRING_CASE(v_mul_hi_u32)
1477   Вызывает OP_TO_STRING_CASE(v_mul_hi_i32)
1478   Вызывает OP_TO_STRING_CASE(v_div_scale_f32)
1479   Вызывает OP_TO_STRING_CASE(v_div_scale_f64)
1480   Вызывает OP_TO_STRING_CASE(v_div_fmas_f32)
1481   Вызывает OP_TO_STRING_CASE(v_div_fmas_f64)
1482   Вызывает OP_TO_STRING_CASE(v_msad_u8)
1483   Вызывает OP_TO_STRING_CASE(v_qsad_pk_u16_u8)
1484   Вызывает OP_TO_STRING_CASE(v_mqsad_pk_u16_u8)
1485   Вызывает OP_TO_STRING_CASE(v_trig_preop_f64)
1486   Вызывает OP_TO_STRING_CASE(v_mqsad_u32_u8)
1487   Вызывает OP_TO_STRING_CASE(v_mad_u64_u32)
1488   Вызывает OP_TO_STRING_CASE(v_mad_i64_i32)
1489   Вызывает OP_TO_STRING_CASE(v_xor3_b32)
1490   Вызывает OP_TO_STRING_CASE(v_lshlrev_b64)
1491   Вызывает OP_TO_STRING_CASE(v_lshrrev_b64)
1492   Вызывает OP_TO_STRING_CASE(v_ashrrev_i64)
1493   Вызывает OP_TO_STRING_CASE(v_add_nc_u16)
1494   Вызывает OP_TO_STRING_CASE(v_sub_nc_u16)
1495   Вызывает OP_TO_STRING_CASE(v_mul_lo_u16)
1496   Вызывает OP_TO_STRING_CASE(v_lshrrev_b16)
1497   Вызывает OP_TO_STRING_CASE(v_ashrrev_i16)
1498   Вызывает OP_TO_STRING_CASE(v_max_u16)
1499   Вызывает OP_TO_STRING_CASE(v_max_i16)
1500   Вызывает OP_TO_STRING_CASE(v_min_u16)
1501   Вызывает OP_TO_STRING_CASE(v_min_i16)
1502   Вызывает OP_TO_STRING_CASE(v_add_nc_i16)
1503   Вызывает OP_TO_STRING_CASE(v_sub_nc_i16)
1504   Вызывает OP_TO_STRING_CASE(v_add_co_u32)
1505   Вызывает OP_TO_STRING_CASE(v_sub_co_u32)
1506   Вызывает OP_TO_STRING_CASE(v_pack_b32_f16)
1507   Вызывает OP_TO_STRING_CASE(v_cvt_pknorm_i16_f16)
1508   Вызывает OP_TO_STRING_CASE(v_cvt_pknorm_u16_f16)
1509   Вызывает OP_TO_STRING_CASE(v_lshlrev_b16)
1510   Вызывает OP_TO_STRING_CASE(v_subrev_co_u32)
1511   Вызывает OP_TO_STRING_CASE(v_mad_u16)
1512   Вызывает OP_TO_STRING_CASE(v_interp_p1ll_f16)
1513   Вызывает OP_TO_STRING_CASE(v_interp_p1lv_f16)
1514   Вызывает OP_TO_STRING_CASE(v_perm_b32)
1515   Вызывает OP_TO_STRING_CASE(v_xad_u32)
1516   Вызывает OP_TO_STRING_CASE(v_lshl_add_u32)
1517   Вызывает OP_TO_STRING_CASE(v_add_lshl_u32)
1518   Вызывает OP_TO_STRING_CASE(v_fma_f16)
1519   Вызывает OP_TO_STRING_CASE(v_min3_f16)
1520   Вызывает OP_TO_STRING_CASE(v_min3_i16)
1521   Вызывает OP_TO_STRING_CASE(v_min3_u16)
1522   Вызывает OP_TO_STRING_CASE(v_max3_f16)
1523   Вызывает OP_TO_STRING_CASE(v_max3_i16)
1524   Вызывает OP_TO_STRING_CASE(v_max3_u16)
1525   Вызывает OP_TO_STRING_CASE(v_med3_f16)
1526   Вызывает OP_TO_STRING_CASE(v_med3_i16)
1527   Вызывает OP_TO_STRING_CASE(v_med3_u16)
1528   Вызывает OP_TO_STRING_CASE(v_interp_p2_f16)
1529   Вызывает OP_TO_STRING_CASE(v_mad_i16)
1530   Вызывает OP_TO_STRING_CASE(v_div_fixup_f16)
1531   Вызывает OP_TO_STRING_CASE(v_readlane_b32)
1532   Вызывает OP_TO_STRING_CASE(v_writelane_b32)
1533   Вызывает OP_TO_STRING_CASE(v_ldexp_f32)
1534   Вызывает OP_TO_STRING_CASE(v_bfm_b32)
1535   Вызывает OP_TO_STRING_CASE(v_bcnt_u32_b32)
1536   Вызывает OP_TO_STRING_CASE(v_mbcnt_lo_u32_b32)
1537   Вызывает OP_TO_STRING_CASE(v_mbcnt_hi_u32_b32)
1538   Вызывает OP_TO_STRING_CASE(v_cvt_pknorm_i16_f32)
1539   Вызывает OP_TO_STRING_CASE(v_cvt_pknorm_u16_f32)
1540   Вызывает OP_TO_STRING_CASE(v_cvt_pk_u16_u32)
1541   Вызывает OP_TO_STRING_CASE(v_cvt_pk_i16_i32)
1542   Вызывает OP_TO_STRING_CASE(v_add3_u32)
1543   Вызывает OP_TO_STRING_CASE(v_lshl_or_b32)
1544   Вызывает OP_TO_STRING_CASE(v_and_or_b32)
1545   Вызывает OP_TO_STRING_CASE(v_or3_b32)
1546   Вызывает OP_TO_STRING_CASE(v_mad_u32_u16)
1547   Вызывает OP_TO_STRING_CASE(v_mad_i32_i16)
1548   Вызывает OP_TO_STRING_CASE(v_sub_nc_i32)
1549   Вызывает OP_TO_STRING_CASE(v_permlane16_b32)
1550   Вызывает OP_TO_STRING_CASE(v_permlanex16_b32)
1551   Вызывает OP_TO_STRING_CASE(v_add_nc_i32)
1552   Ветка default
1553     Возвращает "UNKNOWN - VOP3 A/B"
1556 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962132"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 1566 · function

```
const char * RDNA1::ToString(EVINTERPOps Op)
```

AST · строки 1566–1580

```
1568 Операция — #define OP_TO_STRING_CASE(x) case EVINTERPOps::x: return #x
1570 Выбор ветви — switch (Op)
1572   Вызывает OP_TO_STRING_CASE(v_interp_p1_f32)
1573   Вызывает OP_TO_STRING_CASE(v_interp_p2_f32)
1574   Вызывает OP_TO_STRING_CASE(v_interp_mov_f32)
1575   Ветка default
1576     Возвращает "UNKNOWN - VINTERP"
1579 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962133"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 1679 · function

```
const char * RDNA1::ToString(EMIMGOps Op)
```

AST · строки 1679–1783

```
1681 Операция — #define OP_TO_STRING_CASE(x) case EMIMGOps::x: return #x
1683 Выбор ветви — switch (Op)
1685   Вызывает OP_TO_STRING_CASE(image_load)
1686   Вызывает OP_TO_STRING_CASE(image_load_mip)
1687   Вызывает OP_TO_STRING_CASE(image_load_pck)
1688   Вызывает OP_TO_STRING_CASE(image_load_pck_sgn)
1689   Вызывает OP_TO_STRING_CASE(image_load_mip_pck)
1690   Вызывает OP_TO_STRING_CASE(image_load_mip_pck_sgn)
1691   Вызывает OP_TO_STRING_CASE(image_store)
1692   Вызывает OP_TO_STRING_CASE(image_store_mip)
1693   Вызывает OP_TO_STRING_CASE(image_store_pck)
1694   Вызывает OP_TO_STRING_CASE(image_store_mip_pck)
1695   Вызывает OP_TO_STRING_CASE(image_get_resinfo)
1696   Вызывает OP_TO_STRING_CASE(image_atomic_swap)
1697   Вызывает OP_TO_STRING_CASE(image_atomic_cmpswap)
1698   Вызывает OP_TO_STRING_CASE(image_atomic_add)
1699   Вызывает OP_TO_STRING_CASE(image_atomic_sub)
1700   Вызывает OP_TO_STRING_CASE(image_atomic_smin)
1701   Вызывает OP_TO_STRING_CASE(image_atomic_umin)
1702   Вызывает OP_TO_STRING_CASE(image_atomic_smax)
1703   Вызывает OP_TO_STRING_CASE(image_atomic_umax)
1704   Вызывает OP_TO_STRING_CASE(image_atomic_and)
1705   Вызывает OP_TO_STRING_CASE(image_atomic_or)
1706   Вызывает OP_TO_STRING_CASE(image_atomic_xor)
1707   Вызывает OP_TO_STRING_CASE(image_atomic_inc)
1708   Вызывает OP_TO_STRING_CASE(image_atomic_dec)
1709   Вызывает OP_TO_STRING_CASE(image_atomic_fcmpswap)
1710   Вызывает OP_TO_STRING_CASE(image_atomic_fmin)
1711   Вызывает OP_TO_STRING_CASE(image_atomic_fmax)
1712   Вызывает OP_TO_STRING_CASE(image_sample)
1713   Вызывает OP_TO_STRING_CASE(image_sample_cl)
1714   Вызывает OP_TO_STRING_CASE(image_sample_d)
1715   Вызывает OP_TO_STRING_CASE(image_sample_d_cl)
1716   Вызывает OP_TO_STRING_CASE(image_sample_l)
1717   Вызывает OP_TO_STRING_CASE(image_sample_b)
1718   Вызывает OP_TO_STRING_CASE(image_sample_b_cl)
1719   Вызывает OP_TO_STRING_CASE(image_sample_lz)
1720   Вызывает OP_TO_STRING_CASE(image_sample_c)
1721   Вызывает OP_TO_STRING_CASE(image_sample_c_cl)
1722   Вызывает OP_TO_STRING_CASE(image_sample_c_d)
1723   Вызывает OP_TO_STRING_CASE(image_sample_c_d_cl)
1724   Вызывает OP_TO_STRING_CASE(image_sample_c_l)
1725   Вызывает OP_TO_STRING_CASE(image_sample_c_b)
1726   Вызывает OP_TO_STRING_CASE(image_sample_c_b_cl)
1727   Вызывает OP_TO_STRING_CASE(image_sample_c_lz)
1728   Вызывает OP_TO_STRING_CASE(image_sample_o)
1729   Вызывает OP_TO_STRING_CASE(image_sample_cl_o)
1730   Вызывает OP_TO_STRING_CASE(image_sample_d_o)
1731   Вызывает OP_TO_STRING_CASE(image_sample_d_cl_o)
1732   Вызывает OP_TO_STRING_CASE(image_sample_l_o)
1733   Вызывает OP_TO_STRING_CASE(image_sample_b_o)
1734   Вызывает OP_TO_STRING_CASE(image_sample_b_cl_o)
1735   Вызывает OP_TO_STRING_CASE(image_sample_lz_o)
1736   Вызывает OP_TO_STRING_CASE(image_sample_c_o)
1737   Вызывает OP_TO_STRING_CASE(image_sample_c_cl_o)
1738   Вызывает OP_TO_STRING_CASE(image_sample_c_do_o)
1739   Вызывает OP_TO_STRING_CASE(image_sample_c_d_cl_o)
1740   Вызывает OP_TO_STRING_CASE(image_sample_c_l_o)
1741   Вызывает OP_TO_STRING_CASE(image_sample_c_b_o)
1742   Вызывает OP_TO_STRING_CASE(image_sample_c_b_cl_o)
1743   Вызывает OP_TO_STRING_CASE(image_sample_c_lz_o)
1744   Вызывает OP_TO_STRING_CASE(image_gather4)
1745   Вызывает OP_TO_STRING_CASE(image_gather4_cl)
1746   Вызывает OP_TO_STRING_CASE(image_gather4_l)
1747   Вызывает OP_TO_STRING_CASE(image_gather4_b)
1748   Вызывает OP_TO_STRING_CASE(image_gather4_b_cl)
1749   Вызывает OP_TO_STRING_CASE(image_gather4_lz)
1750   Вызывает OP_TO_STRING_CASE(image_gather4_c)
1751   Вызывает OP_TO_STRING_CASE(image_gather4_c_cl)
1752   Вызывает OP_TO_STRING_CASE(image_gather4_c_l)
1753   Вызывает OP_TO_STRING_CASE(image_gather4_c_b)
1754   Вызывает OP_TO_STRING_CASE(image_gather4_c_b_cl)
1755   Вызывает OP_TO_STRING_CASE(image_gather4_c_lz)
1756   Вызывает OP_TO_STRING_CASE(image_gather4_o)
1757   Вызывает OP_TO_STRING_CASE(image_gather4_cl_o)
1758   Вызывает OP_TO_STRING_CASE(image_gather4_l_o)
1759   Вызывает OP_TO_STRING_CASE(image_gather4_b_o)
1760   Вызывает OP_TO_STRING_CASE(image_gather4_b_cl_o)
1761   Вызывает OP_TO_STRING_CASE(image_gather4_lz_o)
1762   Вызывает OP_TO_STRING_CASE(image_gather4_c_o)
1763   Вызывает OP_TO_STRING_CASE(image_gather4_c_cl_o)
1764   Вызывает OP_TO_STRING_CASE(image_gather4_c_l_o)
1765   Вызывает OP_TO_STRING_CASE(image_gather4_c_b_o)
1766   Вызывает OP_TO_STRING_CASE(image_gather4_c_b_cl_o)
1767   Вызывает OP_TO_STRING_CASE(image_gather4_c_lz_o)
1768   Вызывает OP_TO_STRING_CASE(image_get_lod)
1769   Вызывает OP_TO_STRING_CASE(image_gather4h)
1770   Вызывает OP_TO_STRING_CASE(image_sample_d_g16)
1771   Вызывает OP_TO_STRING_CASE(image_sample_d_cl_g16)
1772   Вызывает OP_TO_STRING_CASE(image_sample_c_d_g16)
1773   Вызывает OP_TO_STRING_CASE(image_sample_c_d_cl_g16)
1774   Вызывает OP_TO_STRING_CASE(image_sample_d_o_g16)
1775   Вызывает OP_TO_STRING_CASE(image_sample_d_cl_o_g16)
1776   Вызывает OP_TO_STRING_CASE(image_sample_c_d_o_g16)
1777   Вызывает OP_TO_STRING_CASE(image_sample_c_d_cl_o_g16)
1778   Ветка default
1779     Возвращает "UNKNOWN - MIMG"
1782 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962134"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 1864 · function

```
const char * RDNA1::ToString(EMUBUFOps Op)
```

AST · строки 1864–1950

```
1866 Операция — #define OP_TO_STRING_CASE(x) case EMUBUFOps::x: return #x
1868 Выбор ветви — switch (Op)
1870   Вызывает OP_TO_STRING_CASE(buffer_load_format_x)
1871   Вызывает OP_TO_STRING_CASE(buffer_load_format_xy)
1872   Вызывает OP_TO_STRING_CASE(buffer_load_format_xyz)
1873   Вызывает OP_TO_STRING_CASE(buffer_load_format_xyzw)
1874   Вызывает OP_TO_STRING_CASE(buffer_store_format_x)
1875   Вызывает OP_TO_STRING_CASE(buffer_store_format_xy)
1876   Вызывает OP_TO_STRING_CASE(buffer_store_format_xyz)
1877   Вызывает OP_TO_STRING_CASE(buffer_store_format_xyzw)
1878   Вызывает OP_TO_STRING_CASE(buffer_load_ubyte)
1879   Вызывает OP_TO_STRING_CASE(buffer_load_sbyte)
1880   Вызывает OP_TO_STRING_CASE(buffer_load_ushort)
1881   Вызывает OP_TO_STRING_CASE(buffer_load_sshort)
1882   Вызывает OP_TO_STRING_CASE(buffer_load_dword)
1883   Вызывает OP_TO_STRING_CASE(buffer_load_dwordx2)
1884   Вызывает OP_TO_STRING_CASE(buffer_load_dwordx4)
1885   Вызывает OP_TO_STRING_CASE(buffer_load_dwordx3)
1886   Вызывает OP_TO_STRING_CASE(buffer_store_byte)
1887   Вызывает OP_TO_STRING_CASE(buffer_store_byte_d16_hi)
1888   Вызывает OP_TO_STRING_CASE(buffer_store_short)
1889   Вызывает OP_TO_STRING_CASE(buffer_store_short_d16_hi)
1890   Вызывает OP_TO_STRING_CASE(buffer_store_dword)
1891   Вызывает OP_TO_STRING_CASE(buffer_store_dwordx2)
1892   Вызывает OP_TO_STRING_CASE(buffer_store_dwordx4)
1893   Вызывает OP_TO_STRING_CASE(buffer_store_dwordx3)
1894   Вызывает OP_TO_STRING_CASE(buffer_load_ubyte_d16)
1895   Вызывает OP_TO_STRING_CASE(buffer_load_ubyte_d16_hi)
1896   Вызывает OP_TO_STRING_CASE(buffer_load_sbyte_d16)
1897   Вызывает OP_TO_STRING_CASE(buffer_load_sbyte_d16_hi)
1898   Вызывает OP_TO_STRING_CASE(buffer_load_short_d16)
1899   Вызывает OP_TO_STRING_CASE(buffer_load_short_d16_hi)
1900   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_hi_x)
1901   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_hi_x)
1902   Вызывает OP_TO_STRING_CASE(buffer_atomic_swap)
1903   Вызывает OP_TO_STRING_CASE(buffer_atomic_cmpswap)
1904   Вызывает OP_TO_STRING_CASE(buffer_atomic_add)
1905   Вызывает OP_TO_STRING_CASE(buffer_atomic_sub)
1906   Вызывает OP_TO_STRING_CASE(buffer_atomic_csub)
1907   Вызывает OP_TO_STRING_CASE(buffer_atomic_smin)
1908   Вызывает OP_TO_STRING_CASE(buffer_atomic_umin)
1909   Вызывает OP_TO_STRING_CASE(buffer_atomic_smax)
1910   Вызывает OP_TO_STRING_CASE(buffer_atomic_umax)
1911   Вызывает OP_TO_STRING_CASE(buffer_atomic_and)
1912   Вызывает OP_TO_STRING_CASE(buffer_atomic_or)
1913   Вызывает OP_TO_STRING_CASE(buffer_atomic_xor)
1914   Вызывает OP_TO_STRING_CASE(buffer_atomic_inc)
1915   Вызывает OP_TO_STRING_CASE(buffer_atomic_dec)
1916   Вызывает OP_TO_STRING_CASE(buffer_atomic_fcmpswap)
1917   Вызывает OP_TO_STRING_CASE(buffer_atomic_fmin)
1918   Вызывает OP_TO_STRING_CASE(buffer_atomic_fmax)
1919   Вызывает OP_TO_STRING_CASE(buffer_atomic_swap_x2)
1920   Вызывает OP_TO_STRING_CASE(buffer_atomic_cmpswap_x2)
1921   Вызывает OP_TO_STRING_CASE(buffer_atomic_add_x2)
1922   Вызывает OP_TO_STRING_CASE(buffer_atomic_sub_x2)
1923   Вызывает OP_TO_STRING_CASE(buffer_atomic_smin_x2)
1924   Вызывает OP_TO_STRING_CASE(buffer_atomic_umin_x2)
1925   Вызывает OP_TO_STRING_CASE(buffer_atomic_smax_x2)
1926   Вызывает OP_TO_STRING_CASE(buffer_atomic_umax_x2)
1927   Вызывает OP_TO_STRING_CASE(buffer_atomic_and_x2)
1928   Вызывает OP_TO_STRING_CASE(buffer_atomic_or_x2)
1929   Вызывает OP_TO_STRING_CASE(buffer_atomic_xor_x2)
1930   Вызывает OP_TO_STRING_CASE(buffer_atomic_inc_x2)
1931   Вызывает OP_TO_STRING_CASE(buffer_atomic_dec_x2)
1932   Вызывает OP_TO_STRING_CASE(buffer_atomic_fcmpswap_x2)
1933   Вызывает OP_TO_STRING_CASE(buffer_atomic_fmin_x2)
1934   Вызывает OP_TO_STRING_CASE(buffer_atomic_fmax_x2)
1935   Вызывает OP_TO_STRING_CASE(buffer_gl0_inv)
1936   Вызывает OP_TO_STRING_CASE(buffer_gl1_inv)
1937   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_x)
1938   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_xy)
1939   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_xyz)
1940   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_xyzw)
1941   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_x)
1942   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_xy)
1943   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_xyz)
1944   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_xyzw)
1945   Ветка default
1946     Возвращает "UNKNOWN - MUBUF"
1949 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962135"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 1972 · function

```
const char * RDNA1::ToString(EMTBUFOps Op)
```

AST · строки 1972–1999

```
1974 Операция — #define OP_TO_STRING_CASE(x) case EMTBUFOps::x: return #x
1976 Выбор ветви — switch (Op)
1978   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_x)
1979   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_xy)
1980   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_xyz)
1981   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_xyzw)
1982   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_x)
1983   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_xy)
1984   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_xyz)
1985   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_xyzw)
1986   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_d16_x)
1987   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_d16_xy)
1988   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_d16_xyz)
1989   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_d16_xyzw)
1990   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_d16_x)
1991   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_d16_xy)
1992   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_d16_xyz)
1993   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_d16_xyzw)
1994   Ветка default
1995     Возвращает "UNKNOWN - MTBUF"
1998 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962136"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2059 · function

```
const char * RDNA1::ToString(EFLATOps Op)
```

AST · строки 2059–2124

```
2061 Операция — #define OP_TO_STRING_CASE(x) case EFLATOps::x: return #x
2063 Выбор ветви — switch (Op)
2065   Вызывает OP_TO_STRING_CASE(flat_load_ubyte)
2066   Вызывает OP_TO_STRING_CASE(flat_load_sbyte)
2067   Вызывает OP_TO_STRING_CASE(flat_load_ushort)
2068   Вызывает OP_TO_STRING_CASE(flat_load_sshort)
2069   Вызывает OP_TO_STRING_CASE(flat_load_dword)
2070   Вызывает OP_TO_STRING_CASE(flat_load_dwordx2)
2071   Вызывает OP_TO_STRING_CASE(flat_load_dwordx4)
2072   Вызывает OP_TO_STRING_CASE(flat_load_dwordx3)
2073   Вызывает OP_TO_STRING_CASE(flat_store_byte)
2074   Вызывает OP_TO_STRING_CASE(flat_store_byte_d16_hi)
2075   Вызывает OP_TO_STRING_CASE(flat_store_short)
2076   Вызывает OP_TO_STRING_CASE(flat_store_short_d16_hi)
2077   Вызывает OP_TO_STRING_CASE(flat_store_dword)
2078   Вызывает OP_TO_STRING_CASE(flat_store_dwordx2)
2079   Вызывает OP_TO_STRING_CASE(flat_store_dwordx4)
2080   Вызывает OP_TO_STRING_CASE(flat_store_dwordx3)
2081   Вызывает OP_TO_STRING_CASE(flat_load_ubyte_d16)
2082   Вызывает OP_TO_STRING_CASE(flat_load_ubyte_d16_hi)
2083   Вызывает OP_TO_STRING_CASE(flat_load_sbyte_d16)
2084   Вызывает OP_TO_STRING_CASE(flat_load_sbyte_d16_hi)
2085   Вызывает OP_TO_STRING_CASE(flat_load_short_d16)
2086   Вызывает OP_TO_STRING_CASE(flat_load_short_d16_hi)
2087   Вызывает OP_TO_STRING_CASE(flat_atomic_swap)
2088   Вызывает OP_TO_STRING_CASE(flat_atomic_cmpswap)
2089   Вызывает OP_TO_STRING_CASE(flat_atomic_add)
2090   Вызывает OP_TO_STRING_CASE(flat_atomic_sub)
2091   Вызывает OP_TO_STRING_CASE(flat_atomic_smin)
2092   Вызывает OP_TO_STRING_CASE(flat_atomic_umin)
2093   Вызывает OP_TO_STRING_CASE(flat_atomic_smax)
2094   Вызывает OP_TO_STRING_CASE(flat_atomic_umax)
2095   Вызывает OP_TO_STRING_CASE(flat_atomic_and)
2096   Вызывает OP_TO_STRING_CASE(flat_atomic_or)
2097   Вызывает OP_TO_STRING_CASE(flat_atomic_xor)
2098   Вызывает OP_TO_STRING_CASE(flat_atomic_inc)
2099   Вызывает OP_TO_STRING_CASE(flat_atomic_dec)
2100   Вызывает OP_TO_STRING_CASE(flat_atomic_fcmpswap)
2101   Вызывает OP_TO_STRING_CASE(flat_atomic_fmin)
2102   Вызывает OP_TO_STRING_CASE(flat_atomic_fmax)
2103   Вызывает OP_TO_STRING_CASE(flat_atomic_swap_x2)
2104   Вызывает OP_TO_STRING_CASE(flat_atomic_cmpswap_x2)
2105   Вызывает OP_TO_STRING_CASE(flat_atomic_add_x2)
2106   Вызывает OP_TO_STRING_CASE(flat_atomic_sub_x2)
2107   Вызывает OP_TO_STRING_CASE(flat_atomic_smin_x2)
2108   Вызывает OP_TO_STRING_CASE(flat_atomic_umin_x2)
2109   Вызывает OP_TO_STRING_CASE(flat_atomic_smax_x2)
2110   Вызывает OP_TO_STRING_CASE(flat_atomic_umax_x2)
2111   Вызывает OP_TO_STRING_CASE(flat_atomic_and_x2)
2112   Вызывает OP_TO_STRING_CASE(flat_atomic_or_x2)
2113   Вызывает OP_TO_STRING_CASE(flat_atomic_xor_x2)
2114   Вызывает OP_TO_STRING_CASE(flat_atomic_inc_x2)
2115   Вызывает OP_TO_STRING_CASE(flat_atomic_dec_x2)
2116   Вызывает OP_TO_STRING_CASE(flat_atomic_fcmpswap_x2)
2117   Вызывает OP_TO_STRING_CASE(flat_atomic_fmin_x2)
2118   Вызывает OP_TO_STRING_CASE(flat_atomic_fmax_x2)
2119   Ветка default
2120     Возвращает "UNKNOWN - FLAT"
2123 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962137"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2152 · function

```
const char * RDNA1::ToString(ESCRATCHOps Op)
```

AST · строки 2152–2185

```
2154 Операция — #define OP_TO_STRING_CASE(x) case ESCRATCHOps::x: return #x
2156 Выбор ветви — switch (Op)
2158   Вызывает OP_TO_STRING_CASE(scratch_load_ubyte)
2159   Вызывает OP_TO_STRING_CASE(scratch_load_sbyte)
2160   Вызывает OP_TO_STRING_CASE(scratch_load_ushort)
2161   Вызывает OP_TO_STRING_CASE(scratch_load_sshort)
2162   Вызывает OP_TO_STRING_CASE(scratch_load_dword)
2163   Вызывает OP_TO_STRING_CASE(scratch_load_dwordx2)
2164   Вызывает OP_TO_STRING_CASE(scratch_load_dwordx4)
2165   Вызывает OP_TO_STRING_CASE(scratch_load_dwordx3)
2166   Вызывает OP_TO_STRING_CASE(scratch_store_byte)
2167   Вызывает OP_TO_STRING_CASE(scratch_store_byte_d16_hi)
2168   Вызывает OP_TO_STRING_CASE(scratch_store_short)
2169   Вызывает OP_TO_STRING_CASE(scratch_store_short_d16_hi)
2170   Вызывает OP_TO_STRING_CASE(scratch_store_dword)
2171   Вызывает OP_TO_STRING_CASE(scratch_store_dwordx2)
2172   Вызывает OP_TO_STRING_CASE(scratch_store_dwordx4)
2173   Вызывает OP_TO_STRING_CASE(scratch_store_dwordx3)
2174   Вызывает OP_TO_STRING_CASE(scratch_load_ubyte_d16)
2175   Вызывает OP_TO_STRING_CASE(scratch_load_ubyte_d16_hi)
2176   Вызывает OP_TO_STRING_CASE(scratch_load_sbyte_d16)
2177   Вызывает OP_TO_STRING_CASE(scratch_load_sbyte_d16_hi)
2178   Вызывает OP_TO_STRING_CASE(scratch_load_short_d16)
2179   Вызывает OP_TO_STRING_CASE(scratch_load_short_d16_hi)
2180   Ветка default
2181     Возвращает "UNKNOWN - SCRATCH"
2184 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962138"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2314 · function

```
const char * RDNA1::ToString(ELDSGDSOps Op)
```

AST · строки 2314–2448

```
2316 Операция — #define OP_TO_STRING_CASE(x) case ELDSGDSOps::x: return #x
2318 Выбор ветви — switch (Op)
2320   Вызывает OP_TO_STRING_CASE(ds_add_u32)
2321   Вызывает OP_TO_STRING_CASE(ds_sub_u32)
2322   Вызывает OP_TO_STRING_CASE(ds_rsub_u32)
2323   Вызывает OP_TO_STRING_CASE(ds_inc_u32)
2324   Вызывает OP_TO_STRING_CASE(ds_dec_u32)
2325   Вызывает OP_TO_STRING_CASE(ds_min_i32)
2326   Вызывает OP_TO_STRING_CASE(ds_max_i32)
2327   Вызывает OP_TO_STRING_CASE(ds_min_u32)
2328   Вызывает OP_TO_STRING_CASE(ds_max_u32)
2329   Вызывает OP_TO_STRING_CASE(ds_and_b32)
2330   Вызывает OP_TO_STRING_CASE(ds_or_b32)
2331   Вызывает OP_TO_STRING_CASE(ds_xor_b32)
2332   Вызывает OP_TO_STRING_CASE(ds_mskor_b32)
2333   Вызывает OP_TO_STRING_CASE(ds_write_b32)
2334   Вызывает OP_TO_STRING_CASE(ds_write2_b32)
2335   Вызывает OP_TO_STRING_CASE(ds_write2st64_b32)
2336   Вызывает OP_TO_STRING_CASE(ds_cmpst_b32)
2337   Вызывает OP_TO_STRING_CASE(ds_cmpst_f32)
2338   Вызывает OP_TO_STRING_CASE(ds_min_f32)
2339   Вызывает OP_TO_STRING_CASE(ds_max_f32)
2340   Вызывает OP_TO_STRING_CASE(ds_nop)
2341   Вызывает OP_TO_STRING_CASE(ds_add_f32)
2342   Вызывает OP_TO_STRING_CASE(ds_gws_sema_release_all)
2343   Вызывает OP_TO_STRING_CASE(ds_gws_init)
2344   Вызывает OP_TO_STRING_CASE(ds_gws_sema_v)
2345   Вызывает OP_TO_STRING_CASE(ds_gws_sema_br)
2346   Вызывает OP_TO_STRING_CASE(ds_gws_sema_p)
2347   Вызывает OP_TO_STRING_CASE(ds_gws_barrier)
2348   Вызывает OP_TO_STRING_CASE(ds_write_b8)
2349   Вызывает OP_TO_STRING_CASE(ds_write_b16)
2350   Вызывает OP_TO_STRING_CASE(ds_add_rtn_u32)
2351   Вызывает OP_TO_STRING_CASE(ds_sub_rtn_u32)
2352   Вызывает OP_TO_STRING_CASE(ds_rsub_rtn_u32)
2353   Вызывает OP_TO_STRING_CASE(ds_inc_rtn_u32)
2354   Вызывает OP_TO_STRING_CASE(ds_dec_rtn_u32)
2355   Вызывает OP_TO_STRING_CASE(ds_min_rtn_i32)
2356   Вызывает OP_TO_STRING_CASE(ds_max_rtn_i32)
2357   Вызывает OP_TO_STRING_CASE(ds_min_rtn_u32)
2358   Вызывает OP_TO_STRING_CASE(ds_max_rtn_u32)
2359   Вызывает OP_TO_STRING_CASE(ds_and_rtn_b32)
2360   Вызывает OP_TO_STRING_CASE(ds_or_rtn_b32)
2361   Вызывает OP_TO_STRING_CASE(ds_xor_rtn_b32)
2362   Вызывает OP_TO_STRING_CASE(ds_mskor_rtn_b32)
2363   Вызывает OP_TO_STRING_CASE(ds_wrxchg_rtn_b32)
2364   Вызывает OP_TO_STRING_CASE(ds_wrxchg2_rtn_b32)
2365   Вызывает OP_TO_STRING_CASE(ds_wrxchg2st64_rtn_b32)
2366   Вызывает OP_TO_STRING_CASE(ds_cmpst_rtn_b32)
2367   Вызывает OP_TO_STRING_CASE(ds_cmpst_rtn_f32)
2368   Вызывает OP_TO_STRING_CASE(ds_min_rtn_f32)
2369   Вызывает OP_TO_STRING_CASE(ds_max_rtn_f32)
2370   Вызывает OP_TO_STRING_CASE(ds_wrap_rtn_b32)
2371   Вызывает OP_TO_STRING_CASE(ds_swizzle_b32)
2372   Вызывает OP_TO_STRING_CASE(ds_read_b32)
2373   Вызывает OP_TO_STRING_CASE(ds_read2_b32)
2374   Вызывает OP_TO_STRING_CASE(ds_read2st64_b32)
2375   Вызывает OP_TO_STRING_CASE(ds_read_i8)
2376   Вызывает OP_TO_STRING_CASE(ds_read_u8)
2377   Вызывает OP_TO_STRING_CASE(ds_read_i16)
2378   Вызывает OP_TO_STRING_CASE(ds_read_u16)
2379   Вызывает OP_TO_STRING_CASE(ds_consume)
2380   Вызывает OP_TO_STRING_CASE(ds_append)
2381   Вызывает OP_TO_STRING_CASE(ds_ordered_count)
2382   Вызывает OP_TO_STRING_CASE(ds_add_u64)
2383   Вызывает OP_TO_STRING_CASE(ds_sub_u64)
2384   Вызывает OP_TO_STRING_CASE(ds_rsub_u64)
2385   Вызывает OP_TO_STRING_CASE(ds_inc_u64)
2386   Вызывает OP_TO_STRING_CASE(ds_dec_u64)
2387   Вызывает OP_TO_STRING_CASE(ds_min_i64)
2388   Вызывает OP_TO_STRING_CASE(ds_max_i64)
2389   Вызывает OP_TO_STRING_CASE(ds_min_u64)
2390   Вызывает OP_TO_STRING_CASE(ds_max_u64)
2391   Вызывает OP_TO_STRING_CASE(ds_and_b64)
2392   Вызывает OP_TO_STRING_CASE(ds_or_b64)
2393   Вызывает OP_TO_STRING_CASE(ds_xor_b64)
2394   Вызывает OP_TO_STRING_CASE(ds_mskor_b64)
2395   Вызывает OP_TO_STRING_CASE(ds_write_b64)
2396   Вызывает OP_TO_STRING_CASE(ds_write2_b64)
2397   Вызывает OP_TO_STRING_CASE(ds_write2st64_b64)
2398   Вызывает OP_TO_STRING_CASE(ds_cmpst_b64)
2399   Вызывает OP_TO_STRING_CASE(ds_cmpst_f64)
2400   Вызывает OP_TO_STRING_CASE(ds_min_f64)
2401   Вызывает OP_TO_STRING_CASE(ds_max_f64)
2402   Вызывает OP_TO_STRING_CASE(ds_add_rtn_f32)
2403   Вызывает OP_TO_STRING_CASE(ds_add_rtn_u64)
2404   Вызывает OP_TO_STRING_CASE(ds_sub_rtn_u64)
2405   Вызывает OP_TO_STRING_CASE(ds_rsub_rtn_u64)
2406   Вызывает OP_TO_STRING_CASE(ds_inc_rtn_u64)
2407   Вызывает OP_TO_STRING_CASE(ds_dec_rtn_u64)
2408   Вызывает OP_TO_STRING_CASE(ds_min_rtn_i64)
2409   Вызывает OP_TO_STRING_CASE(ds_max_rtn_i64)
2410   Вызывает OP_TO_STRING_CASE(ds_min_rtn_u64)
2411   Вызывает OP_TO_STRING_CASE(ds_max_rtn_u64)
2412   Вызывает OP_TO_STRING_CASE(ds_and_rtn_b64)
2413   Вызывает OP_TO_STRING_CASE(ds_or_rtn_b64)
2414   Вызывает OP_TO_STRING_CASE(ds_xor_rtn_b64)
2415   Вызывает OP_TO_STRING_CASE(ds_mskor_rtn_b64)
2416   Вызывает OP_TO_STRING_CASE(ds_wrxchg_rtn_b64)
2417   Вызывает OP_TO_STRING_CASE(ds_wrxchg2_rtn_b64)
2418   Вызывает OP_TO_STRING_CASE(ds_wrxchg2st64_rtn_b64)
2419   Вызывает OP_TO_STRING_CASE(ds_cmpst_rtn_b64)
2420   Вызывает OP_TO_STRING_CASE(ds_cmpst_rtn_f64)
2421   Вызывает OP_TO_STRING_CASE(ds_min_rtn_f64)
2422   Вызывает OP_TO_STRING_CASE(ds_max_rtn_f64)
2423   Вызывает OP_TO_STRING_CASE(ds_read_b64)
2424   Вызывает OP_TO_STRING_CASE(ds_read2_b64)
2425   Вызывает OP_TO_STRING_CASE(ds_read2st64_b64)
2426   Вызывает OP_TO_STRING_CASE(ds_condxchg32_rtn_b64)
2427   Вызывает OP_TO_STRING_CASE(ds_write_b8_d16_hi)
2428   Вызывает OP_TO_STRING_CASE(ds_write_b16_d16_hi)
2429   Вызывает OP_TO_STRING_CASE(ds_read_u8_d16)
2430   Вызывает OP_TO_STRING_CASE(ds_read_u8_d16_hi)
2431   Вызывает OP_TO_STRING_CASE(ds_read_i8_d16)
2432   Вызывает OP_TO_STRING_CASE(ds_read_i8_d16_hi)
2433   Вызывает OP_TO_STRING_CASE(ds_read_u16_d16)
2434   Вызывает OP_TO_STRING_CASE(ds_read_u16_d16_hi)
2435   Вызывает OP_TO_STRING_CASE(ds_write_addtid_b32)
2436   Вызывает OP_TO_STRING_CASE(ds_read_addtid_b32)
2437   Вызывает OP_TO_STRING_CASE(ds_permute_b32)
2438   Вызывает OP_TO_STRING_CASE(ds_bpermute_b32)
2439   Вызывает OP_TO_STRING_CASE(ds_write_b96)
2440   Вызывает OP_TO_STRING_CASE(ds_write_b128)
2441   Вызывает OP_TO_STRING_CASE(ds_read_b96)
2442   Вызывает OP_TO_STRING_CASE(ds_read_b128)
2443   Ветка default
2444     Возвращает "UNKNOWN - LDS / GDS"
2447 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962139"></a>

## RDNA1::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2511 · function

```
const char * RDNA1::ToString(EGLOBALOps Op)
```

AST · строки 2511–2579

```
2513 Операция — #define OP_TO_STRING_CASE(x) case EGLOBALOps::x: return #x
2515 Выбор ветви — switch (Op)
2517   Вызывает OP_TO_STRING_CASE(global_load_ubyte)
2518   Вызывает OP_TO_STRING_CASE(global_load_sbyte)
2519   Вызывает OP_TO_STRING_CASE(global_load_ushort)
2520   Вызывает OP_TO_STRING_CASE(global_load_sshort)
2521   Вызывает OP_TO_STRING_CASE(global_load_dword)
2522   Вызывает OP_TO_STRING_CASE(global_load_dwordx2)
2523   Вызывает OP_TO_STRING_CASE(global_load_dwordx4)
2524   Вызывает OP_TO_STRING_CASE(global_load_dwordx3)
2525   Вызывает OP_TO_STRING_CASE(global_load_dword_addtid)
2526   Вызывает OP_TO_STRING_CASE(global_store_dword_addtid)
2527   Вызывает OP_TO_STRING_CASE(global_store_byte)
2528   Вызывает OP_TO_STRING_CASE(global_store_byte_d16_hi)
2529   Вызывает OP_TO_STRING_CASE(global_store_short)
2530   Вызывает OP_TO_STRING_CASE(global_store_short_d16_hi)
2531   Вызывает OP_TO_STRING_CASE(global_store_dword)
2532   Вызывает OP_TO_STRING_CASE(global_store_dwordx2)
2533   Вызывает OP_TO_STRING_CASE(global_store_dwordx4)
2534   Вызывает OP_TO_STRING_CASE(global_store_dwordx3)
2535   Вызывает OP_TO_STRING_CASE(global_load_ubyte_d16)
2536   Вызывает OP_TO_STRING_CASE(global_load_ubyte_d16_hi)
2537   Вызывает OP_TO_STRING_CASE(global_load_sbyte_d16)
2538   Вызывает OP_TO_STRING_CASE(global_load_sbyte_d16_hi)
2539   Вызывает OP_TO_STRING_CASE(global_load_short_d16)
2540   Вызывает OP_TO_STRING_CASE(global_load_short_d16_hi)
2541   Вызывает OP_TO_STRING_CASE(global_atomic_swap)
2542   Вызывает OP_TO_STRING_CASE(global_atomic_cmpswap)
2543   Вызывает OP_TO_STRING_CASE(global_atomic_add)
2544   Вызывает OP_TO_STRING_CASE(global_atomic_sub)
2545   Вызывает OP_TO_STRING_CASE(global_atomic_csub)
2546   Вызывает OP_TO_STRING_CASE(global_atomic_smin)
2547   Вызывает OP_TO_STRING_CASE(global_atomic_umin)
2548   Вызывает OP_TO_STRING_CASE(global_atomic_smax)
2549   Вызывает OP_TO_STRING_CASE(global_atomic_umax)
2550   Вызывает OP_TO_STRING_CASE(global_atomic_and)
2551   Вызывает OP_TO_STRING_CASE(global_atomic_or)
2552   Вызывает OP_TO_STRING_CASE(global_atomic_xor)
2553   Вызывает OP_TO_STRING_CASE(global_atomic_inc)
2554   Вызывает OP_TO_STRING_CASE(global_atomic_dec)
2555   Вызывает OP_TO_STRING_CASE(global_atomic_fcmpswap)
2556   Вызывает OP_TO_STRING_CASE(global_atomic_fmin)
2557   Вызывает OP_TO_STRING_CASE(global_atomic_fmax)
2558   Вызывает OP_TO_STRING_CASE(global_atomic_swap_x2)
2559   Вызывает OP_TO_STRING_CASE(global_atomic_cmpswap_x2)
2560   Вызывает OP_TO_STRING_CASE(global_atomic_add_x2)
2561   Вызывает OP_TO_STRING_CASE(global_atomic_sub_x2)
2562   Вызывает OP_TO_STRING_CASE(global_atomic_smin_x2)
2563   Вызывает OP_TO_STRING_CASE(global_atomic_umin_x2)
2564   Вызывает OP_TO_STRING_CASE(global_atomic_smax_x2)
2565   Вызывает OP_TO_STRING_CASE(global_atomic_umax_x2)
2566   Вызывает OP_TO_STRING_CASE(global_atomic_and_x2)
2567   Вызывает OP_TO_STRING_CASE(global_atomic_or_x2)
2568   Вызывает OP_TO_STRING_CASE(global_atomic_xor_x2)
2569   Вызывает OP_TO_STRING_CASE(global_atomic_inc_x2)
2570   Вызывает OP_TO_STRING_CASE(global_atomic_dec_x2)
2571   Вызывает OP_TO_STRING_CASE(global_atomic_fcmpswap_x2)
2572   Вызывает OP_TO_STRING_CASE(global_atomic_fmin_x2)
2573   Вызывает OP_TO_STRING_CASE(global_atomic_fmax_x2)
2574   Ветка default
2575     Возвращает "UNKNOWN - GLOBAL"
2578 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962140"></a>

## RDNA1::HasTrailingLiteral

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2581 · function

```
bool RDNA1::HasTrailingLiteral(RDNA1::EVOP2Ops Op)
```

AST · строки 2581–2596

```
2583 Выбор ветви — switch (Op)
2585   Ветка RDNA1::EVOP2Ops::v_madmk_f32
2586   Ветка RDNA1::EVOP2Ops::v_madak_f32
2587   Ветка RDNA1::EVOP2Ops::v_fmamk_f32
2588   Ветка RDNA1::EVOP2Ops::v_fmaak_f32
2589   Ветка RDNA1::EVOP2Ops::v_fmamk_f16
2590   Ветка RDNA1::EVOP2Ops::v_fmaak_f16
2591     Возвращает true
2593   Ветка default
2594     Возвращает false
```

<a id="sym-962141"></a>

## RDNA1::PrintSMEM

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2598 · function

```
void RDNA1::PrintSMEM(const FInstSMEM & Inst)
```

AST · строки 2598–2602

```
2600 Объявляет — ESMEMOps Op = (ESMEMOps)Inst.OP;
2601 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962142"></a>

## RDNA1::PrintSOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2604 · function

```
void RDNA1::PrintSOP1(const FInstSOP1 & Inst)
```

AST · строки 2604–2608

```
2606 Объявляет — ESOP1Ops Op = (ESOP1Ops)Inst.OP;
2607 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962143"></a>

## RDNA1::PrintSOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2610 · function

```
void RDNA1::PrintSOP2(const FInstSOP2 & Inst)
```

AST · строки 2610–2614

```
2612 Объявляет — ESOP2Ops Op = (ESOP2Ops)Inst.OP;
2613 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962144"></a>

## RDNA1::PrintSOPP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2616 · function

```
void RDNA1::PrintSOPP(const FInstSOPP & Inst)
```

AST · строки 2616–2620

```
2618 Объявляет — ESOPPOps Op = (ESOPPOps)Inst.OP;
2619 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962145"></a>

## RDNA1::PrintSOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2622 · function

```
void RDNA1::PrintSOPC(const FInstSOPC & Inst)
```

AST · строки 2622–2626

```
2624 Объявляет — ESOPCOps Op = (ESOPCOps)Inst.OP;
2625 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962146"></a>

## RDNA1::PrintSOPK

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2628 · function

```
void RDNA1::PrintSOPK(const FInstSOPK & Inst)
```

AST · строки 2628–2632

```
2630 Объявляет — ESOPKOps Op = (ESOPKOps)Inst.OP;
2631 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962147"></a>

## RDNA1::PrintMIMG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2634 · function

```
void RDNA1::PrintMIMG(const FInstMIMG & Inst)
```

AST · строки 2634–2638

```
2636 Объявляет — EMIMGOps Op = (EMIMGOps)Inst.OP;
2637 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962148"></a>

## RDNA1::PrintVINTERP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2640 · function

```
void RDNA1::PrintVINTERP(const FInstVINTERP & Inst)
```

AST · строки 2640–2644

```
2642 Объявляет — EVINTERPOps Op = (EVINTERPOps)Inst.OP;
2643 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962149"></a>

## RDNA1::PrintVOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2646 · function

```
void RDNA1::PrintVOP1(const FInstVOP1 & Inst)
```

AST · строки 2646–2650

```
2648 Объявляет — EVOP1Ops Op = (EVOP1Ops)Inst.OP;
2649 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962150"></a>

## RDNA1::PrintVOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2652 · function

```
void RDNA1::PrintVOP2(const FInstVOP2 & Inst)
```

AST · строки 2652–2656

```
2654 Объявляет — EVOP2Ops Op = (EVOP2Ops)Inst.OP;
2655 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962151"></a>

## RDNA1::PrintVOP3A

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2658 · function

```
void RDNA1::PrintVOP3A(const FInstVOP3A & Inst)
```

AST · строки 2658–2686

```
2660 Объявляет — const uint32_t VOP1Offset = 0x180;
2661 Объявляет — const uint32_t VOP2Offset = 0x100;
2663 Если (Inst.OP >= VOP1Offset && (Inst.OP - VOP1Offset) <= 104 /* v_swapref_b32 */)
2666   Объявляет — EVOP1Ops Op = (EVOP1Ops)(Inst.OP - VOP1Offset);
2667   Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
2669 Иначе
2669   Если (Inst.OP >= VOP2Offset && (Inst.OP - VOP2Offset) <= 60 /* v_pk_fmac_f16 */)
2672     Объявляет — EVOP2Ops Op = (EVOP2Ops)(Inst.OP - VOP2Offset);
2673     Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
2675   Иначе
2675     Если (Inst.OP <= 255 /* v_cmpx_tru_f16 */)
2678       Объявляет — EVOPCOps Op = (EVOPCOps)Inst.OP;
2679       Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
2681     Иначе
2683       Объявляет — EVOP3ABOps Op = (EVOP3ABOps)Inst.OP;
2684       Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962152"></a>

## RDNA1::PrintVOP3B

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2688 · function

```
void RDNA1::PrintVOP3B(const FInstVOP3B & Inst)
```

AST · строки 2688–2692

```
2690 Объявляет — EVOP3ABOps Op = (EVOP3ABOps)Inst.OP;
2691 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962153"></a>

## RDNA1::PrintVOP3P

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2694 · function

```
void RDNA1::PrintVOP3P(const FInstVOP3P & Inst)
```

AST · строки 2694–2698

```
2696 Объявляет — EVOP3POps Op = (EVOP3POps)Inst.OP;
2697 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962154"></a>

## RDNA1::PrintVOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2700 · function

```
void RDNA1::PrintVOPC(const FInstVOPC & Inst)
```

AST · строки 2700–2704

```
2702 Объявляет — EVOPCOps Op = (EVOPCOps)Inst.OP;
2703 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962155"></a>

## RDNA1::PrintLDSGDS

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2706 · function

```
void RDNA1::PrintLDSGDS(const FInstLDSGDS & Inst)
```

AST · строки 2706–2710

```
2708 Объявляет — ELDSGDSOps Op = (ELDSGDSOps)Inst.OP;
2709 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962156"></a>

## RDNA1::PrintMUBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2712 · function

```
void RDNA1::PrintMUBUF(const FInstMUBUF & Inst)
```

AST · строки 2712–2716

```
2714 Объявляет — EMUBUFOps Op = (EMUBUFOps)Inst.OP;
2715 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962157"></a>

## RDNA1::PrintMTBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2718 · function

```
void RDNA1::PrintMTBUF(const FInstMTBUF & Inst)
```

AST · строки 2718–2722

```
2720 Объявляет — EMTBUFOps Op = (EMTBUFOps)Inst.OP;
2721 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962158"></a>

## RDNA1::PrintEXPORT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2724 · function

```
void RDNA1::PrintEXPORT(const FInstEXPORT & Inst)
```

Передаёт управление UE_LOGF с аргументами LogTemp, Warning, "exp". Сам вызов записан как отдельная инструкция.

AST · строки 2724–2727

```
2726 Вызывает UE_LOGF(LogTemp, Warning, "exp")
```

<a id="sym-962159"></a>

## RDNA1::PrintFLAT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2729 · function

```
void RDNA1::PrintFLAT(const FInstFSG & Inst)
```

AST · строки 2729–2733

```
2731 Объявляет — EFLATOps Op = (EFLATOps)Inst.OP;
2732 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962160"></a>

## RDNA1::PrintSCRATCH

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2735 · function

```
void RDNA1::PrintSCRATCH(const FInstFSG & Inst)
```

AST · строки 2735–2739

```
2737 Объявляет — ESCRATCHOps Op = (ESCRATCHOps)Inst.OP;
2738 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962161"></a>

## RDNA1::PrintGLOBAL

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2741 · function

```
void RDNA1::PrintGLOBAL(const FInstFSG & Inst)
```

AST · строки 2741–2745

```
2743 Объявляет — EGLOBALOps Op = (EGLOBALOps)Inst.OP;
2744 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962162"></a>

## RDNA1::PrintFSG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA1_ISA.inl, строка 2747 · function

```
void RDNA1::PrintFSG(const FInstFSG & Inst)
```

AST · строки 2747–2761

```
2749 Если (Inst.SEG == 0)
2751   Вызывает PrintFLAT(Inst)
2753 Иначе
2753   Если (Inst.SEG == 1)
2755     Вызывает PrintSCRATCH(Inst)
2757   Иначе
2757     Если (Inst.SEG == 2)
2759       Вызывает PrintGLOBAL(Inst)
```

<a id="sym-962163"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 83 · function

```
const char * RDNA2::ToString(ESOP1Ops Op)
```

AST · строки 83–159

```
85 Операция — #define OP_TO_STRING_CASE(x) case ESOP1Ops::x: return #x
87 Выбор ветви — switch (Op)
89   Вызывает OP_TO_STRING_CASE(s_mov_b32)
90   Вызывает OP_TO_STRING_CASE(s_mov_b64)
91   Вызывает OP_TO_STRING_CASE(s_cmov_b32)
92   Вызывает OP_TO_STRING_CASE(s_cmov_b64)
93   Вызывает OP_TO_STRING_CASE(s_not_b32)
94   Вызывает OP_TO_STRING_CASE(s_not_b64)
95   Вызывает OP_TO_STRING_CASE(s_wqm_b32)
96   Вызывает OP_TO_STRING_CASE(s_wqm_b64)
97   Вызывает OP_TO_STRING_CASE(s_brev_b32)
98   Вызывает OP_TO_STRING_CASE(s_brev_b64)
99   Вызывает OP_TO_STRING_CASE(s_bcnt0_i32_b32)
100   Вызывает OP_TO_STRING_CASE(s_bcnt0_i32_b64)
101   Вызывает OP_TO_STRING_CASE(s_bcnt1_i32_b32)
102   Вызывает OP_TO_STRING_CASE(s_bcnt1_i32_b64)
103   Вызывает OP_TO_STRING_CASE(s_ff0_i32_b32)
104   Вызывает OP_TO_STRING_CASE(s_ff0_i32_b64)
105   Вызывает OP_TO_STRING_CASE(s_ff1_i32_b32)
106   Вызывает OP_TO_STRING_CASE(s_ff1_i32_b64)
107   Вызывает OP_TO_STRING_CASE(s_flbit_i32_b32)
108   Вызывает OP_TO_STRING_CASE(s_flbit_i32_b64)
109   Вызывает OP_TO_STRING_CASE(s_flbit_i32)
110   Вызывает OP_TO_STRING_CASE(s_flbit_i32_i64)
111   Вызывает OP_TO_STRING_CASE(s_sext_i32_i8)
112   Вызывает OP_TO_STRING_CASE(s_sext_i32_i16)
113   Вызывает OP_TO_STRING_CASE(s_bitset0_b32)
114   Вызывает OP_TO_STRING_CASE(s_bitset0_b64)
115   Вызывает OP_TO_STRING_CASE(s_bitset1_b32)
116   Вызывает OP_TO_STRING_CASE(s_bitset1_b64)
117   Вызывает OP_TO_STRING_CASE(s_getpc_b64)
118   Вызывает OP_TO_STRING_CASE(s_setpc_b64)
119   Вызывает OP_TO_STRING_CASE(s_swappc_b64)
120   Вызывает OP_TO_STRING_CASE(s_rfe_b64)
121   Вызывает OP_TO_STRING_CASE(s_and_saveexec_b64)
122   Вызывает OP_TO_STRING_CASE(s_or_saveexec_b64)
123   Вызывает OP_TO_STRING_CASE(s_xor_saveexec_b64)
124   Вызывает OP_TO_STRING_CASE(s_andn2_saveexec_b64)
125   Вызывает OP_TO_STRING_CASE(s_orn2_saveexec_b64)
126   Вызывает OP_TO_STRING_CASE(s_nand_saveexec_b64)
127   Вызывает OP_TO_STRING_CASE(s_nor_saveexec_b64)
128   Вызывает OP_TO_STRING_CASE(s_xnor_saveexec_b64)
129   Вызывает OP_TO_STRING_CASE(s_quadmask_b32)
130   Вызывает OP_TO_STRING_CASE(s_quadmask_b64)
131   Вызывает OP_TO_STRING_CASE(s_movrels_b32)
132   Вызывает OP_TO_STRING_CASE(s_movrels_b64)
133   Вызывает OP_TO_STRING_CASE(s_movreld_b32)
134   Вызывает OP_TO_STRING_CASE(s_movreld_b64)
135   Вызывает OP_TO_STRING_CASE(s_abs_i32)
136   Вызывает OP_TO_STRING_CASE(s_andn1_saveexec_b64)
137   Вызывает OP_TO_STRING_CASE(s_orn1_saveexec_b64)
138   Вызывает OP_TO_STRING_CASE(s_andn1_wrexec_b64)
139   Вызывает OP_TO_STRING_CASE(s_andn2_wrexec_b64)
140   Вызывает OP_TO_STRING_CASE(s_bitreplicate_b64_b32)
141   Вызывает OP_TO_STRING_CASE(s_and_saveexec_b32)
142   Вызывает OP_TO_STRING_CASE(s_or_saveexec_b32)
143   Вызывает OP_TO_STRING_CASE(s_xor_saveexec_b32)
144   Вызывает OP_TO_STRING_CASE(s_andn2_saveexec_b32)
145   Вызывает OP_TO_STRING_CASE(s_orn2_saveexec_b32)
146   Вызывает OP_TO_STRING_CASE(s_nand_saveexec_b32)
147   Вызывает OP_TO_STRING_CASE(s_nor_saveexec_b32)
148   Вызывает OP_TO_STRING_CASE(s_xnor_saveexec_b32)
149   Вызывает OP_TO_STRING_CASE(s_andn1_saveexec_b32)
150   Вызывает OP_TO_STRING_CASE(s_orn1_saveexec_b32)
151   Вызывает OP_TO_STRING_CASE(s_and1_wrexec_b32)
152   Вызывает OP_TO_STRING_CASE(s_andn2_wrexec_b32)
153   Вызывает OP_TO_STRING_CASE(s_movrelsd_2_b32)
154   Ветка default
155     Возвращает "UNKNOWN - SOP1"
158 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962164"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 216 · function

```
const char * RDNA2::ToString(ESOP2Ops Op)
```

AST · строки 216–278

```
218 Операция — #define OP_TO_STRING_CASE(x) case ESOP2Ops::x: return #x
220 Выбор ветви — switch (Op)
222   Вызывает OP_TO_STRING_CASE(s_add_u32)
223   Вызывает OP_TO_STRING_CASE(s_sub_u32)
224   Вызывает OP_TO_STRING_CASE(s_add_i32)
225   Вызывает OP_TO_STRING_CASE(s_sub_i32)
226   Вызывает OP_TO_STRING_CASE(s_addc_u32)
227   Вызывает OP_TO_STRING_CASE(s_subb_u32)
228   Вызывает OP_TO_STRING_CASE(s_min_i32)
229   Вызывает OP_TO_STRING_CASE(s_min_u32)
230   Вызывает OP_TO_STRING_CASE(s_max_i32)
231   Вызывает OP_TO_STRING_CASE(s_max_u32)
232   Вызывает OP_TO_STRING_CASE(s_cselect_b32)
233   Вызывает OP_TO_STRING_CASE(s_cselect_b64)
234   Вызывает OP_TO_STRING_CASE(s_and_b32)
235   Вызывает OP_TO_STRING_CASE(s_and_b64)
236   Вызывает OP_TO_STRING_CASE(s_or_b32)
237   Вызывает OP_TO_STRING_CASE(s_or_b64)
238   Вызывает OP_TO_STRING_CASE(s_xor_b32)
239   Вызывает OP_TO_STRING_CASE(s_xor_b64)
240   Вызывает OP_TO_STRING_CASE(s_andn2_b32)
241   Вызывает OP_TO_STRING_CASE(s_andn2_b64)
242   Вызывает OP_TO_STRING_CASE(s_orn2_b32)
243   Вызывает OP_TO_STRING_CASE(s_orn2_b64)
244   Вызывает OP_TO_STRING_CASE(s_nand_b32)
245   Вызывает OP_TO_STRING_CASE(s_nand_b64)
246   Вызывает OP_TO_STRING_CASE(s_nor_b32)
247   Вызывает OP_TO_STRING_CASE(s_nor_b64)
248   Вызывает OP_TO_STRING_CASE(s_xnor_b32)
249   Вызывает OP_TO_STRING_CASE(s_xnor_b64)
250   Вызывает OP_TO_STRING_CASE(s_lshl_b32)
251   Вызывает OP_TO_STRING_CASE(s_lshl_b64)
252   Вызывает OP_TO_STRING_CASE(s_lshr_b32)
253   Вызывает OP_TO_STRING_CASE(s_lshr_b64)
254   Вызывает OP_TO_STRING_CASE(s_ashr_i32)
255   Вызывает OP_TO_STRING_CASE(s_ashr_i64)
256   Вызывает OP_TO_STRING_CASE(s_bfm_b32)
257   Вызывает OP_TO_STRING_CASE(s_bfm_b64)
258   Вызывает OP_TO_STRING_CASE(s_mul_i32)
259   Вызывает OP_TO_STRING_CASE(s_bfe_u32)
260   Вызывает OP_TO_STRING_CASE(s_bfe_i32)
261   Вызывает OP_TO_STRING_CASE(s_bfe_u64)
262   Вызывает OP_TO_STRING_CASE(s_bfe_i64)
263   Вызывает OP_TO_STRING_CASE(s_absdiff_i32)
264   Вызывает OP_TO_STRING_CASE(s_lshl1_add_u32)
265   Вызывает OP_TO_STRING_CASE(s_lshl2_add_u32)
266   Вызывает OP_TO_STRING_CASE(s_lshl3_add_u32)
267   Вызывает OP_TO_STRING_CASE(s_lshl4_add_u32)
268   Вызывает OP_TO_STRING_CASE(s_pack_ll_b32_b16)
269   Вызывает OP_TO_STRING_CASE(s_pack_lh_b32_b16)
270   Вызывает OP_TO_STRING_CASE(s_pack_hh_b32_b16)
271   Вызывает OP_TO_STRING_CASE(s_mul_hi_u32)
272   Вызывает OP_TO_STRING_CASE(s_mul_hi_i32)
273   Ветка default
274     Возвращает "UNKNOWN - SOP2"
277 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962165"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 311 · function

```
const char * RDNA2::ToString(ESOPKOps Op)
```

AST · строки 311–349

```
313 Операция — #define OP_TO_STRING_CASE(x) case ESOPKOps::x: return #x
315 Выбор ветви — switch (Op)
317   Вызывает OP_TO_STRING_CASE(s_movk_i32)
318   Вызывает OP_TO_STRING_CASE(s_version)
319   Вызывает OP_TO_STRING_CASE(s_cmovk_i32)
320   Вызывает OP_TO_STRING_CASE(s_cmpk_eq_i32)
321   Вызывает OP_TO_STRING_CASE(s_cmpk_lg_i32)
322   Вызывает OP_TO_STRING_CASE(s_cmpk_gt_i32)
323   Вызывает OP_TO_STRING_CASE(s_cmpk_ge_i32)
324   Вызывает OP_TO_STRING_CASE(s_cmpk_lt_i32)
325   Вызывает OP_TO_STRING_CASE(s_cmpk_le_i32)
326   Вызывает OP_TO_STRING_CASE(s_cmpk_eq_u32)
327   Вызывает OP_TO_STRING_CASE(s_cmpk_lg_u32)
328   Вызывает OP_TO_STRING_CASE(s_cmpk_gt_u32)
329   Вызывает OP_TO_STRING_CASE(s_cmpk_ge_u32)
330   Вызывает OP_TO_STRING_CASE(s_cmpk_lt_u32)
331   Вызывает OP_TO_STRING_CASE(s_cmpk_le_u32)
332   Вызывает OP_TO_STRING_CASE(s_addk_i32)
333   Вызывает OP_TO_STRING_CASE(s_mulk_i32)
334   Вызывает OP_TO_STRING_CASE(s_getreg_b32)
335   Вызывает OP_TO_STRING_CASE(s_setreg_b32)
336   Вызывает OP_TO_STRING_CASE(s_setreg_imm32_b32)
337   Вызывает OP_TO_STRING_CASE(s_call_b64)
338   Вызывает OP_TO_STRING_CASE(s_waitcnt_vscnt)
339   Вызывает OP_TO_STRING_CASE(s_waitcnt_vmcnt)
340   Вызывает OP_TO_STRING_CASE(s_waitcnt_expcnt)
341   Вызывает OP_TO_STRING_CASE(s_waitcnt_lgkmcnt)
342   Вызывает OP_TO_STRING_CASE(s_subvector_loop_begin)
343   Вызывает OP_TO_STRING_CASE(s_subvector_loop_end)
344   Ветка default
345     Возвращает "UNKNOWN - SOPK"
348 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962166"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 391 · function

```
const char * RDNA2::ToString(ESOPPOps Op)
```

AST · строки 391–438

```
393 Операция — #define OP_TO_STRING_CASE(x) case ESOPPOps::x: return #x
395 Выбор ветви — switch (Op)
397   Вызывает OP_TO_STRING_CASE(s_nop)
398   Вызывает OP_TO_STRING_CASE(s_endpgm)
399   Вызывает OP_TO_STRING_CASE(s_branch)
400   Вызывает OP_TO_STRING_CASE(s_wakeup)
401   Вызывает OP_TO_STRING_CASE(s_cbranch_scc0)
402   Вызывает OP_TO_STRING_CASE(s_cbranch_scc1)
403   Вызывает OP_TO_STRING_CASE(s_cbranch_vccz)
404   Вызывает OP_TO_STRING_CASE(s_cbranch_vccnz)
405   Вызывает OP_TO_STRING_CASE(s_cbranch_execz)
406   Вызывает OP_TO_STRING_CASE(s_cbranch_execnz)
407   Вызывает OP_TO_STRING_CASE(s_barrier)
408   Вызывает OP_TO_STRING_CASE(s_setkill)
409   Вызывает OP_TO_STRING_CASE(s_waitcnt)
410   Вызывает OP_TO_STRING_CASE(s_sethalt)
411   Вызывает OP_TO_STRING_CASE(s_sleep)
412   Вызывает OP_TO_STRING_CASE(s_setprio)
413   Вызывает OP_TO_STRING_CASE(s_sendmsg)
414   Вызывает OP_TO_STRING_CASE(s_sendmsghalt)
415   Вызывает OP_TO_STRING_CASE(s_trap)
416   Вызывает OP_TO_STRING_CASE(s_icache_inv)
417   Вызывает OP_TO_STRING_CASE(s_incperflevel)
418   Вызывает OP_TO_STRING_CASE(s_decperflevel)
419   Вызывает OP_TO_STRING_CASE(s_ttracedata)
420   Вызывает OP_TO_STRING_CASE(s_cbranch_cdbgsys)
421   Вызывает OP_TO_STRING_CASE(s_cbranch_cdbguser)
422   Вызывает OP_TO_STRING_CASE(s_cbranch_cdbgsys_or_user)
423   Вызывает OP_TO_STRING_CASE(s_cbranch_cdbgsys_and_user)
424   Вызывает OP_TO_STRING_CASE(s_endpgm_saved)
425   Вызывает OP_TO_STRING_CASE(s_endpgm_ordered_ps_done)
426   Вызывает OP_TO_STRING_CASE(s_code_end)
427   Вызывает OP_TO_STRING_CASE(s_inst_prefetch)
428   Вызывает OP_TO_STRING_CASE(s_clause)
429   Вызывает OP_TO_STRING_CASE(s_waitcnt_depctr)
430   Вызывает OP_TO_STRING_CASE(s_round_mode)
431   Вызывает OP_TO_STRING_CASE(s_denorm_mode)
432   Вызывает OP_TO_STRING_CASE(s_ttracedata_imm)
433   Ветка default
434     Возвращает "UNKNOWN - SOPP"
437 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962167"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 460 · function

```
const char * RDNA2::ToString(ESMEMOps Op)
```

AST · строки 460–487

```
462 Операция — #define OP_TO_STRING_CASE(x) case ESMEMOps::x: return #x
464 Выбор ветви — switch (Op)
466   Вызывает OP_TO_STRING_CASE(s_load_dword)
467   Вызывает OP_TO_STRING_CASE(s_load_dwordx2)
468   Вызывает OP_TO_STRING_CASE(s_load_dwordx4)
469   Вызывает OP_TO_STRING_CASE(s_load_dwordx8)
470   Вызывает OP_TO_STRING_CASE(s_load_dwordx16)
471   Вызывает OP_TO_STRING_CASE(s_buffer_load_dword)
472   Вызывает OP_TO_STRING_CASE(s_buffer_load_dwordx2)
473   Вызывает OP_TO_STRING_CASE(s_buffer_load_dwordx4)
474   Вызывает OP_TO_STRING_CASE(s_buffer_load_dwordx8)
475   Вызывает OP_TO_STRING_CASE(s_buffer_load_dwordx16)
476   Вызывает OP_TO_STRING_CASE(s_gl1_inv)
477   Вызывает OP_TO_STRING_CASE(s_dcache_inv)
478   Вызывает OP_TO_STRING_CASE(s_memtime)
479   Вызывает OP_TO_STRING_CASE(s_memrealtime)
480   Вызывает OP_TO_STRING_CASE(s_atc_probe)
481   Вызывает OP_TO_STRING_CASE(s_atc_probe_buffer)
482   Ветка default
483     Возвращает "UNKNOWN - SMEM"
486 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962168"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 511 · function

```
const char * RDNA2::ToString(ESOPCOps Op)
```

AST · строки 511–540

```
513 Операция — #define OP_TO_STRING_CASE(x) case ESOPCOps::x: return #x
515 Выбор ветви — switch (Op)
517   Вызывает OP_TO_STRING_CASE(s_cmp_eq_i32)
518   Вызывает OP_TO_STRING_CASE(s_cmp_lg_i32)
519   Вызывает OP_TO_STRING_CASE(s_cmp_gt_i32)
520   Вызывает OP_TO_STRING_CASE(s_cmp_ge_i32)
521   Вызывает OP_TO_STRING_CASE(s_cmp_lt_i32)
522   Вызывает OP_TO_STRING_CASE(s_cmp_le_i32)
523   Вызывает OP_TO_STRING_CASE(s_cmp_eq_u32)
524   Вызывает OP_TO_STRING_CASE(s_cmp_lg_u32)
525   Вызывает OP_TO_STRING_CASE(s_cmp_gt_u32)
526   Вызывает OP_TO_STRING_CASE(s_cmp_ge_u32)
527   Вызывает OP_TO_STRING_CASE(s_cmp_lt_u32)
528   Вызывает OP_TO_STRING_CASE(s_cmp_le_u32)
529   Вызывает OP_TO_STRING_CASE(s_bitcmp0_b32)
530   Вызывает OP_TO_STRING_CASE(s_bitcmp1_b32)
531   Вызывает OP_TO_STRING_CASE(s_bitcmp0_b64)
532   Вызывает OP_TO_STRING_CASE(s_bitcmp1_b64)
533   Вызывает OP_TO_STRING_CASE(s_cmp_eq_u64)
534   Вызывает OP_TO_STRING_CASE(s_cmp_lg_u64)
535   Ветка default
536     Возвращает "UNKNOWN - SOPC"
539 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962169"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 627 · function

```
const char * RDNA2::ToString(EVOP1Ops Op)
```

AST · строки 627–719

```
629 Операция — #define OP_TO_STRING_CASE(x) case EVOP1Ops::x: return #x
631 Выбор ветви — switch (Op)
633   Вызывает OP_TO_STRING_CASE(v_nop)
634   Вызывает OP_TO_STRING_CASE(v_mov_b32)
635   Вызывает OP_TO_STRING_CASE(v_readfirstlane_b32)
636   Вызывает OP_TO_STRING_CASE(v_cvt_i32_f64)
637   Вызывает OP_TO_STRING_CASE(v_cvt_f64_i32)
638   Вызывает OP_TO_STRING_CASE(v_cvt_f32_i32)
639   Вызывает OP_TO_STRING_CASE(v_cvt_f32_u32)
640   Вызывает OP_TO_STRING_CASE(v_cvt_u32_f32)
641   Вызывает OP_TO_STRING_CASE(v_cvt_i32_f32)
642   Вызывает OP_TO_STRING_CASE(v_cvt_f16_f32)
643   Вызывает OP_TO_STRING_CASE(v_cvt_f32_f16)
644   Вызывает OP_TO_STRING_CASE(v_cvt_rpi_i32_f32)
645   Вызывает OP_TO_STRING_CASE(v_cvt_flr_i32_f32)
646   Вызывает OP_TO_STRING_CASE(v_cvt_off_f32_i4)
647   Вызывает OP_TO_STRING_CASE(v_cvt_f32_f64)
648   Вызывает OP_TO_STRING_CASE(v_cvt_f64_f32)
649   Вызывает OP_TO_STRING_CASE(v_cvt_f32_ubyte0)
650   Вызывает OP_TO_STRING_CASE(v_cvt_f32_ubyte1)
651   Вызывает OP_TO_STRING_CASE(v_cvt_f32_ubyte2)
652   Вызывает OP_TO_STRING_CASE(v_cvt_f32_ubyte3)
653   Вызывает OP_TO_STRING_CASE(v_cvt_u32_f64)
654   Вызывает OP_TO_STRING_CASE(v_cvt_f64_u32)
655   Вызывает OP_TO_STRING_CASE(v_trunc_f64)
656   Вызывает OP_TO_STRING_CASE(v_ceil_f64)
657   Вызывает OP_TO_STRING_CASE(v_rndne_f64)
658   Вызывает OP_TO_STRING_CASE(v_floor_f64)
659   Вызывает OP_TO_STRING_CASE(v_pipeflush)
660   Вызывает OP_TO_STRING_CASE(v_fract_f32)
661   Вызывает OP_TO_STRING_CASE(v_trunc_f32)
662   Вызывает OP_TO_STRING_CASE(v_ceil_f32)
663   Вызывает OP_TO_STRING_CASE(v_rndne_f32)
664   Вызывает OP_TO_STRING_CASE(v_floor_f32)
665   Вызывает OP_TO_STRING_CASE(v_exp_f32)
666   Вызывает OP_TO_STRING_CASE(v_log_f32)
667   Вызывает OP_TO_STRING_CASE(v_rcp_f32)
668   Вызывает OP_TO_STRING_CASE(v_rcp_iflag_f32)
669   Вызывает OP_TO_STRING_CASE(v_rsq_f32)
670   Вызывает OP_TO_STRING_CASE(v_rcp_f64)
671   Вызывает OP_TO_STRING_CASE(v_rsq_f64)
672   Вызывает OP_TO_STRING_CASE(v_sqrt_f32)
673   Вызывает OP_TO_STRING_CASE(v_sqrt_f64)
674   Вызывает OP_TO_STRING_CASE(v_sin_f32)
675   Вызывает OP_TO_STRING_CASE(v_cos_f32)
676   Вызывает OP_TO_STRING_CASE(v_not_b32)
677   Вызывает OP_TO_STRING_CASE(v_bfrev_b32)
678   Вызывает OP_TO_STRING_CASE(v_ffbh_u32)
679   Вызывает OP_TO_STRING_CASE(v_ffbl_b32)
680   Вызывает OP_TO_STRING_CASE(v_ffbh_i32)
681   Вызывает OP_TO_STRING_CASE(v_frexp_exp_i32_f64)
682   Вызывает OP_TO_STRING_CASE(v_frexp_mant_f64)
683   Вызывает OP_TO_STRING_CASE(v_fract_f64)
684   Вызывает OP_TO_STRING_CASE(v_frexp_exp_i32_f32)
685   Вызывает OP_TO_STRING_CASE(v_frexp_mant_f32)
686   Вызывает OP_TO_STRING_CASE(v_clrexcp)
687   Вызывает OP_TO_STRING_CASE(v_movreld_b32)
688   Вызывает OP_TO_STRING_CASE(v_movrels_b32)
689   Вызывает OP_TO_STRING_CASE(v_movrelsd_b32)
690   Вызывает OP_TO_STRING_CASE(v_movrelsd_2_b32)
691   Вызывает OP_TO_STRING_CASE(v_cvt_f16_u16)
692   Вызывает OP_TO_STRING_CASE(v_cvt_f16_i16)
693   Вызывает OP_TO_STRING_CASE(v_cvt_u16_f16)
694   Вызывает OP_TO_STRING_CASE(v_cvt_i16_f16)
695   Вызывает OP_TO_STRING_CASE(v_rcp_f16)
696   Вызывает OP_TO_STRING_CASE(v_sqrt_f16)
697   Вызывает OP_TO_STRING_CASE(v_rsq_f16)
698   Вызывает OP_TO_STRING_CASE(v_log_f16)
699   Вызывает OP_TO_STRING_CASE(v_exp_f16)
700   Вызывает OP_TO_STRING_CASE(v_frexp_mant_f16)
701   Вызывает OP_TO_STRING_CASE(v_frexp_exp_i16_f16)
702   Вызывает OP_TO_STRING_CASE(v_floor_f16)
703   Вызывает OP_TO_STRING_CASE(v_ceil_f16)
704   Вызывает OP_TO_STRING_CASE(v_trunc_f16)
705   Вызывает OP_TO_STRING_CASE(v_rndne_f16)
706   Вызывает OP_TO_STRING_CASE(v_fract_f16)
707   Вызывает OP_TO_STRING_CASE(v_sin_f16)
708   Вызывает OP_TO_STRING_CASE(v_cos_f16)
709   Вызывает OP_TO_STRING_CASE(v_sat_pk_u8_i16)
710   Вызывает OP_TO_STRING_CASE(v_cvt_norm_i16_f16)
711   Вызывает OP_TO_STRING_CASE(v_cvt_norm_u16_f16)
712   Вызывает OP_TO_STRING_CASE(v_swap_b32)
713   Вызывает OP_TO_STRING_CASE(v_swapref_b32)
714   Ветка default
715     Возвращает "UNKNOWN - VOP1"
718 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962170"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 747 · function

```
const char * RDNA2::ToString(EVOP3POps Op)
```

AST · строки 747–780

```
749 Операция — #define OP_TO_STRING_CASE(x) case EVOP3POps::x: return #x
751 Выбор ветви — switch (Op)
753   Вызывает OP_TO_STRING_CASE(v_pk_mad_i16)
754   Вызывает OP_TO_STRING_CASE(v_pk_mul_lo_u16)
755   Вызывает OP_TO_STRING_CASE(v_pk_add_i16)
756   Вызывает OP_TO_STRING_CASE(v_pk_sub_i16)
757   Вызывает OP_TO_STRING_CASE(v_pk_lshlrev_b16)
758   Вызывает OP_TO_STRING_CASE(v_pk_lshrrev_b16)
759   Вызывает OP_TO_STRING_CASE(v_pk_ashrrev_i16)
760   Вызывает OP_TO_STRING_CASE(v_pk_max_i16)
761   Вызывает OP_TO_STRING_CASE(v_pk_min_i16)
762   Вызывает OP_TO_STRING_CASE(v_pk_mad_u16)
763   Вызывает OP_TO_STRING_CASE(v_pk_add_u16)
764   Вызывает OP_TO_STRING_CASE(v_pk_sub_u16)
765   Вызывает OP_TO_STRING_CASE(v_pk_max_u16)
766   Вызывает OP_TO_STRING_CASE(v_pk_min_u16)
767   Вызывает OP_TO_STRING_CASE(v_pk_fma_f16)
768   Вызывает OP_TO_STRING_CASE(v_pk_add_f16)
769   Вызывает OP_TO_STRING_CASE(v_pk_mul_f16)
770   Вызывает OP_TO_STRING_CASE(v_pk_min_f16)
771   Вызывает OP_TO_STRING_CASE(v_pk_max_f16)
772   Вызывает OP_TO_STRING_CASE(v_fma_mix_f32)
773   Вызывает OP_TO_STRING_CASE(v_fma_mixlo_f16)
774   Вызывает OP_TO_STRING_CASE(v_fma_mixhi_f16)
775   Ветка default
776     Возвращает "UNKNOWN - VOP3P"
779 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962171"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 836 · function

```
const char * RDNA2::ToString(EVOP2Ops Op)
```

AST · строки 836–897

```
838 Операция — #define OP_TO_STRING_CASE(x) case EVOP2Ops::x: return #x
840 Выбор ветви — switch (Op)
842   Вызывает OP_TO_STRING_CASE(v_cndmask_b32)
843   Вызывает OP_TO_STRING_CASE(v_dot2c_f32_f16)
844   Вызывает OP_TO_STRING_CASE(v_add_f32)
845   Вызывает OP_TO_STRING_CASE(v_sub_f32)
846   Вызывает OP_TO_STRING_CASE(v_subrev_f32)
847   Вызывает OP_TO_STRING_CASE(v_fmac_legacy_f32)
848   Вызывает OP_TO_STRING_CASE(v_mul_legacy_f32)
849   Вызывает OP_TO_STRING_CASE(v_mul_f32)
850   Вызывает OP_TO_STRING_CASE(v_mul_i32_i24)
851   Вызывает OP_TO_STRING_CASE(v_mul_hi_i32_i24)
852   Вызывает OP_TO_STRING_CASE(v_mul_u32_u24)
853   Вызывает OP_TO_STRING_CASE(v_mul_hi_u32_u24)
854   Вызывает OP_TO_STRING_CASE(v_dot4c_i32_i8)
855   Вызывает OP_TO_STRING_CASE(v_min_f32)
856   Вызывает OP_TO_STRING_CASE(v_max_f32)
857   Вызывает OP_TO_STRING_CASE(v_min_i32)
858   Вызывает OP_TO_STRING_CASE(v_max_i32)
859   Вызывает OP_TO_STRING_CASE(v_min_u32)
860   Вызывает OP_TO_STRING_CASE(v_max_u32)
861   Вызывает OP_TO_STRING_CASE(v_lshrrev_b32)
862   Вызывает OP_TO_STRING_CASE(v_ashrrev_i32)
863   Вызывает OP_TO_STRING_CASE(v_lshlrev_b32)
864   Вызывает OP_TO_STRING_CASE(v_and_b32)
865   Вызывает OP_TO_STRING_CASE(v_or_b32)
866   Вызывает OP_TO_STRING_CASE(v_xor_b32)
867   Вызывает OP_TO_STRING_CASE(v_xnor_b32)
868   Вызывает OP_TO_STRING_CASE(v_mac_f32)
869   Вызывает OP_TO_STRING_CASE(v_madmk_f32)
870   Вызывает OP_TO_STRING_CASE(v_madak_f32)
871   Вызывает OP_TO_STRING_CASE(v_add_nc_u32)
872   Вызывает OP_TO_STRING_CASE(v_sub_nc_u32)
873   Вызывает OP_TO_STRING_CASE(v_subrev_nc_u32)
874   Вызывает OP_TO_STRING_CASE(v_add_co_ci_u32)
875   Вызывает OP_TO_STRING_CASE(v_sub_co_ci_u32)
876   Вызывает OP_TO_STRING_CASE(v_subrev_co_ci_u32)
877   Вызывает OP_TO_STRING_CASE(v_fmac_f32)
878   Вызывает OP_TO_STRING_CASE(v_fmamk_f32)
879   Вызывает OP_TO_STRING_CASE(v_fmaak_f32)
880   Вызывает OP_TO_STRING_CASE(v_cvt_pkrtz_f16_f32)
881   Вызывает OP_TO_STRING_CASE(v_add_f16)
882   Вызывает OP_TO_STRING_CASE(v_sub_f16)
883   Вызывает OP_TO_STRING_CASE(v_subrev_f16)
884   Вызывает OP_TO_STRING_CASE(v_mul_f16)
885   Вызывает OP_TO_STRING_CASE(v_fmac_f16)
886   Вызывает OP_TO_STRING_CASE(v_fmamk_f16)
887   Вызывает OP_TO_STRING_CASE(v_fmaak_f16)
888   Вызывает OP_TO_STRING_CASE(v_max_f16)
889   Вызывает OP_TO_STRING_CASE(v_min_f16)
890   Вызывает OP_TO_STRING_CASE(v_ldexp_f16)
891   Вызывает OP_TO_STRING_CASE(v_pk_fmac_f16)
892   Ветка default
893     Возвращает "UNKNOWN - VOP2"
896 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962172"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 1093 · function

```
const char * RDNA2::ToString(EVOPCOps Op)
```

AST · строки 1093–1294

```
1095 Операция — #define OP_TO_STRING_CASE(x) case EVOPCOps::x: return #x
1097 Выбор ветви — switch (Op)
1099   Вызывает OP_TO_STRING_CASE(v_cmp_f_f32)
1100   Вызывает OP_TO_STRING_CASE(v_cmp_lt_f32)
1101   Вызывает OP_TO_STRING_CASE(v_cmp_eq_f32)
1102   Вызывает OP_TO_STRING_CASE(v_cmp_le_f32)
1103   Вызывает OP_TO_STRING_CASE(v_cmp_gt_f32)
1104   Вызывает OP_TO_STRING_CASE(v_cmp_lg_f32)
1105   Вызывает OP_TO_STRING_CASE(v_cmp_ge_f32)
1106   Вызывает OP_TO_STRING_CASE(v_cmp_o_f32)
1107   Вызывает OP_TO_STRING_CASE(v_cmp_u_f32)
1108   Вызывает OP_TO_STRING_CASE(v_cmp_nge_f32)
1109   Вызывает OP_TO_STRING_CASE(v_cmp_nlg_f32)
1110   Вызывает OP_TO_STRING_CASE(v_cmp_ngt_f32)
1111   Вызывает OP_TO_STRING_CASE(v_cmp_nle_f32)
1112   Вызывает OP_TO_STRING_CASE(v_cmp_neq_f32)
1113   Вызывает OP_TO_STRING_CASE(v_cmp_nlt_f32)
1114   Вызывает OP_TO_STRING_CASE(v_cmp_tru_f32)
1115   Вызывает OP_TO_STRING_CASE(v_cmpx_f_f32)
1116   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_f32)
1117   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_f32)
1118   Вызывает OP_TO_STRING_CASE(v_cmpx_le_f32)
1119   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_f32)
1120   Вызывает OP_TO_STRING_CASE(v_cmpx_lg_f32)
1121   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_f32)
1122   Вызывает OP_TO_STRING_CASE(v_cmpx_o_f32)
1123   Вызывает OP_TO_STRING_CASE(v_cmpx_u_f32)
1124   Вызывает OP_TO_STRING_CASE(v_cmpx_nge_f32)
1125   Вызывает OP_TO_STRING_CASE(v_cmpx_nlg_f32)
1126   Вызывает OP_TO_STRING_CASE(v_cmpx_ngt_f32)
1127   Вызывает OP_TO_STRING_CASE(v_cmpx_nle_f32)
1128   Вызывает OP_TO_STRING_CASE(v_cmpx_neq_f32)
1129   Вызывает OP_TO_STRING_CASE(v_cmpx_nlt_f32)
1130   Вызывает OP_TO_STRING_CASE(v_cmpx_tru_f32)
1131   Вызывает OP_TO_STRING_CASE(v_cmp_f_f64)
1132   Вызывает OP_TO_STRING_CASE(v_cmp_lt_f64)
1133   Вызывает OP_TO_STRING_CASE(v_cmp_eq_f64)
1134   Вызывает OP_TO_STRING_CASE(v_cmp_le_f64)
1135   Вызывает OP_TO_STRING_CASE(v_cmp_gt_f64)
1136   Вызывает OP_TO_STRING_CASE(v_cmp_lg_f64)
1137   Вызывает OP_TO_STRING_CASE(v_cmp_ge_f64)
1138   Вызывает OP_TO_STRING_CASE(v_cmp_o_f64)
1139   Вызывает OP_TO_STRING_CASE(v_cmp_u_f64)
1140   Вызывает OP_TO_STRING_CASE(v_cmp_nge_f64)
1141   Вызывает OP_TO_STRING_CASE(v_cmp_nlg_f64)
1142   Вызывает OP_TO_STRING_CASE(v_cmp_ngt_f64)
1143   Вызывает OP_TO_STRING_CASE(v_cmp_nle_f64)
1144   Вызывает OP_TO_STRING_CASE(v_cmp_neq_f64)
1145   Вызывает OP_TO_STRING_CASE(v_cmp_nlt_f64)
1146   Вызывает OP_TO_STRING_CASE(v_cmp_tru_f64)
1147   Вызывает OP_TO_STRING_CASE(v_cmpx_f_f64)
1148   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_f64)
1149   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_f64)
1150   Вызывает OP_TO_STRING_CASE(v_cmpx_le_f64)
1151   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_f64)
1152   Вызывает OP_TO_STRING_CASE(v_cmpx_lg_f64)
1153   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_f64)
1154   Вызывает OP_TO_STRING_CASE(v_cmpx_o_f64)
1155   Вызывает OP_TO_STRING_CASE(v_cmpx_u_f64)
1156   Вызывает OP_TO_STRING_CASE(v_cmpx_nge_f64)
1157   Вызывает OP_TO_STRING_CASE(v_cmpx_nlg_f64)
1158   Вызывает OP_TO_STRING_CASE(v_cmpx_ngt_f64)
1159   Вызывает OP_TO_STRING_CASE(v_cmpx_nle_f64)
1160   Вызывает OP_TO_STRING_CASE(v_cmpx_neq_f64)
1161   Вызывает OP_TO_STRING_CASE(v_cmpx_nlt_f64)
1162   Вызывает OP_TO_STRING_CASE(v_cmpx_tru_f64)
1163   Вызывает OP_TO_STRING_CASE(v_cmp_f_i32)
1164   Вызывает OP_TO_STRING_CASE(v_cmp_lt_i32)
1165   Вызывает OP_TO_STRING_CASE(v_cmp_eq_i32)
1166   Вызывает OP_TO_STRING_CASE(v_cmp_le_i32)
1167   Вызывает OP_TO_STRING_CASE(v_cmp_gt_i32)
1168   Вызывает OP_TO_STRING_CASE(v_cmp_ne_i32)
1169   Вызывает OP_TO_STRING_CASE(v_cmp_ge_i32)
1170   Вызывает OP_TO_STRING_CASE(v_cmp_t_i32)
1171   Вызывает OP_TO_STRING_CASE(v_cmp_class_f32)
1172   Вызывает OP_TO_STRING_CASE(v_cmp_lt_i16)
1173   Вызывает OP_TO_STRING_CASE(v_cmp_eq_i16)
1174   Вызывает OP_TO_STRING_CASE(v_cmp_le_i16)
1175   Вызывает OP_TO_STRING_CASE(v_cmp_gt_i16)
1176   Вызывает OP_TO_STRING_CASE(v_cmp_ne_i16)
1177   Вызывает OP_TO_STRING_CASE(v_cmp_ge_i16)
1178   Вызывает OP_TO_STRING_CASE(v_cmp_class_f16)
1179   Вызывает OP_TO_STRING_CASE(v_cmpx_f_i32)
1180   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_i32)
1181   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_i32)
1182   Вызывает OP_TO_STRING_CASE(v_cmpx_le_i32)
1183   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_i32)
1184   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_i32)
1185   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_i32)
1186   Вызывает OP_TO_STRING_CASE(v_cmpx_t_i32)
1187   Вызывает OP_TO_STRING_CASE(v_cmpx_class_f32)
1188   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_i16)
1189   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_i16)
1190   Вызывает OP_TO_STRING_CASE(v_cmpx_le_i16)
1191   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_i16)
1192   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_i16)
1193   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_i16)
1194   Вызывает OP_TO_STRING_CASE(v_cmpx_class_f16)
1195   Вызывает OP_TO_STRING_CASE(v_cmp_f_i64)
1196   Вызывает OP_TO_STRING_CASE(v_cmp_lt_i64)
1197   Вызывает OP_TO_STRING_CASE(v_cmp_eq_i64)
1198   Вызывает OP_TO_STRING_CASE(v_cmp_le_i64)
1199   Вызывает OP_TO_STRING_CASE(v_cmp_gt_i64)
1200   Вызывает OP_TO_STRING_CASE(v_cmp_ne_i64)
1201   Вызывает OP_TO_STRING_CASE(v_cmp_ge_i64)
1202   Вызывает OP_TO_STRING_CASE(v_cmp_t_i64)
1203   Вызывает OP_TO_STRING_CASE(v_cmp_class_f64)
1204   Вызывает OP_TO_STRING_CASE(v_cmp_lt_u16)
1205   Вызывает OP_TO_STRING_CASE(v_cmp_eq_u16)
1206   Вызывает OP_TO_STRING_CASE(v_cmp_le_u16)
1207   Вызывает OP_TO_STRING_CASE(v_cmp_gt_u16)
1208   Вызывает OP_TO_STRING_CASE(v_cmp_ne_u16)
1209   Вызывает OP_TO_STRING_CASE(v_cmp_ge_u16)
1210   Вызывает OP_TO_STRING_CASE(v_cmpx_f_i64)
1211   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_i64)
1212   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_i64)
1213   Вызывает OP_TO_STRING_CASE(v_cmpx_le_i64)
1214   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_i64)
1215   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_i64)
1216   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_i64)
1217   Вызывает OP_TO_STRING_CASE(v_cmpx_t_i64)
1218   Вызывает OP_TO_STRING_CASE(v_cmpx_class_f64)
1219   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_u16)
1220   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_u16)
1221   Вызывает OP_TO_STRING_CASE(v_cmpx_le_u16)
1222   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_u16)
1223   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_u16)
1224   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_u16)
1225   Вызывает OP_TO_STRING_CASE(v_cmp_f_u32)
1226   Вызывает OP_TO_STRING_CASE(v_cmp_lt_u32)
1227   Вызывает OP_TO_STRING_CASE(v_cmp_eq_u32)
1228   Вызывает OP_TO_STRING_CASE(v_cmp_le_u32)
1229   Вызывает OP_TO_STRING_CASE(v_cmp_gt_u32)
1230   Вызывает OP_TO_STRING_CASE(v_cmp_ne_u32)
1231   Вызывает OP_TO_STRING_CASE(v_cmp_ge_u32)
1232   Вызывает OP_TO_STRING_CASE(v_cmp_t_u32)
1233   Вызывает OP_TO_STRING_CASE(v_cmp_f_f16)
1234   Вызывает OP_TO_STRING_CASE(v_cmp_lt_f16)
1235   Вызывает OP_TO_STRING_CASE(v_cmp_eq_f16)
1236   Вызывает OP_TO_STRING_CASE(v_cmp_le_f16)
1237   Вызывает OP_TO_STRING_CASE(v_cmp_gt_f16)
1238   Вызывает OP_TO_STRING_CASE(v_cmp_lg_f16)
1239   Вызывает OP_TO_STRING_CASE(v_cmp_ge_f16)
1240   Вызывает OP_TO_STRING_CASE(v_cmp_o_f16)
1241   Вызывает OP_TO_STRING_CASE(v_cmpx_f_u32)
1242   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_u32)
1243   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_u32)
1244   Вызывает OP_TO_STRING_CASE(v_cmpx_le_u32)
1245   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_u32)
1246   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_u32)
1247   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_u32)
1248   Вызывает OP_TO_STRING_CASE(v_cmpx_t_u32)
1249   Вызывает OP_TO_STRING_CASE(v_cmpx_f_f16)
1250   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_f16)
1251   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_f16)
1252   Вызывает OP_TO_STRING_CASE(v_cmpx_le_f16)
1253   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_f16)
1254   Вызывает OP_TO_STRING_CASE(v_cmpx_lg_f16)
1255   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_f16)
1256   Вызывает OP_TO_STRING_CASE(v_cmpx_o_f16 )
1257   Вызывает OP_TO_STRING_CASE(v_cmp_f_u64)
1258   Вызывает OP_TO_STRING_CASE(v_cmp_lt_u64)
1259   Вызывает OP_TO_STRING_CASE(v_cmp_eq_u64)
1260   Вызывает OP_TO_STRING_CASE(v_cmp_le_u64)
1261   Вызывает OP_TO_STRING_CASE(v_cmp_gt_u64)
1262   Вызывает OP_TO_STRING_CASE(v_cmp_ne_u64)
1263   Вызывает OP_TO_STRING_CASE(v_cmp_ge_u64)
1264   Вызывает OP_TO_STRING_CASE(v_cmp_t_u64)
1265   Вызывает OP_TO_STRING_CASE(v_cmp_u_f16)
1266   Вызывает OP_TO_STRING_CASE(v_cmp_nge_f16)
1267   Вызывает OP_TO_STRING_CASE(v_cmp_nlg_f16)
1268   Вызывает OP_TO_STRING_CASE(v_cmp_ngt_f16)
1269   Вызывает OP_TO_STRING_CASE(v_cmp_nle_f16)
1270   Вызывает OP_TO_STRING_CASE(v_cmp_neq_f16)
1271   Вызывает OP_TO_STRING_CASE(v_cmp_nlt_f16)
1272   Вызывает OP_TO_STRING_CASE(v_cmp_tru_f16)
1273   Вызывает OP_TO_STRING_CASE(v_cmpx_f_u64)
1274   Вызывает OP_TO_STRING_CASE(v_cmpx_lt_u64)
1275   Вызывает OP_TO_STRING_CASE(v_cmpx_eq_u64)
1276   Вызывает OP_TO_STRING_CASE(v_cmpx_le_u64)
1277   Вызывает OP_TO_STRING_CASE(v_cmpx_gt_u64)
1278   Вызывает OP_TO_STRING_CASE(v_cmpx_ne_u64)
1279   Вызывает OP_TO_STRING_CASE(v_cmpx_ge_u64)
1280   Вызывает OP_TO_STRING_CASE(v_cmpx_t_u64)
1281   Вызывает OP_TO_STRING_CASE(v_cmpx_u_f16)
1282   Вызывает OP_TO_STRING_CASE(v_cmpx_nge_f16)
1283   Вызывает OP_TO_STRING_CASE(v_cmpx_nlg_f16)
1284   Вызывает OP_TO_STRING_CASE(v_cmpx_ngt_f16)
1285   Вызывает OP_TO_STRING_CASE(v_cmpx_nle_f16)
1286   Вызывает OP_TO_STRING_CASE(v_cmpx_neq_f16)
1287   Вызывает OP_TO_STRING_CASE(v_cmpx_nlt_f16)
1288   Вызывает OP_TO_STRING_CASE(v_cmpx_tru_f16)
1289   Ветка default
1290     Возвращает "UNKNOWN - VOPC"
1293 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962173"></a>

## RDNA2::IsVOP3BEncoding

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 1415 · function

```
bool RDNA2::IsVOP3BEncoding(EVOP3ABOps Op)
```

AST · строки 1415–1433

```
1417 Выбор ветви — switch (Op)
1419   Ветка EVOP3ABOps::v_add_co_u32
1420   Ветка EVOP3ABOps::v_sub_co_u32
1421   Ветка EVOP3ABOps::v_subrev_co_u32
1425   Ветка EVOP3ABOps::v_div_scale_f32
1426   Ветка EVOP3ABOps::v_div_scale_f64
1427   Ветка EVOP3ABOps::v_mad_u64_u32
1428   Ветка EVOP3ABOps::v_mad_i64_i32
1429     Возвращает true
1430   Ветка default
1431     Возвращает false
```

<a id="sym-962174"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 1435 · function

```
const char * RDNA2::ToString(EVOP3ABOps Op)
```

AST · строки 1435–1561

```
1437 Операция — #define OP_TO_STRING_CASE(x) case EVOP3ABOps::x: return #x
1439 Выбор ветви — switch (Op)
1441   Вызывает OP_TO_STRING_CASE(v_fma_legacy_f32)
1442   Вызывает OP_TO_STRING_CASE(v_mad_f32)
1443   Вызывает OP_TO_STRING_CASE(v_mad_i32_i24)
1444   Вызывает OP_TO_STRING_CASE(v_mad_u32_u24)
1445   Вызывает OP_TO_STRING_CASE(v_cubeid_f32)
1446   Вызывает OP_TO_STRING_CASE(v_cubesc_f32)
1447   Вызывает OP_TO_STRING_CASE(v_cubetc_f32)
1448   Вызывает OP_TO_STRING_CASE(v_cubema_f32)
1449   Вызывает OP_TO_STRING_CASE(v_bfe_u32)
1450   Вызывает OP_TO_STRING_CASE(v_bfe_i32)
1451   Вызывает OP_TO_STRING_CASE(v_bfi_b32)
1452   Вызывает OP_TO_STRING_CASE(v_fma_f32)
1453   Вызывает OP_TO_STRING_CASE(v_fma_f64)
1454   Вызывает OP_TO_STRING_CASE(v_lerp_u8)
1455   Вызывает OP_TO_STRING_CASE(v_alignbit_b32)
1456   Вызывает OP_TO_STRING_CASE(v_alignbyte_b32)
1457   Вызывает OP_TO_STRING_CASE(v_mullit_f32)
1458   Вызывает OP_TO_STRING_CASE(v_min3_f32)
1459   Вызывает OP_TO_STRING_CASE(v_min3_i32)
1460   Вызывает OP_TO_STRING_CASE(v_min3_u32)
1461   Вызывает OP_TO_STRING_CASE(v_max3_f32)
1462   Вызывает OP_TO_STRING_CASE(v_max3_i32)
1463   Вызывает OP_TO_STRING_CASE(v_max3_u32)
1464   Вызывает OP_TO_STRING_CASE(v_med3_f32)
1465   Вызывает OP_TO_STRING_CASE(v_med3_i32)
1466   Вызывает OP_TO_STRING_CASE(v_med3_u32)
1467   Вызывает OP_TO_STRING_CASE(v_sad_u8)
1468   Вызывает OP_TO_STRING_CASE(v_sad_hi_u8)
1469   Вызывает OP_TO_STRING_CASE(v_sad_u16)
1470   Вызывает OP_TO_STRING_CASE(v_sad_u32)
1471   Вызывает OP_TO_STRING_CASE(v_cvt_pk_u8_f32)
1472   Вызывает OP_TO_STRING_CASE(v_div_fixup_f32)
1473   Вызывает OP_TO_STRING_CASE(v_div_fixup_f64)
1474   Вызывает OP_TO_STRING_CASE(v_add_f64)
1475   Вызывает OP_TO_STRING_CASE(v_mul_f64)
1476   Вызывает OP_TO_STRING_CASE(v_min_f64)
1477   Вызывает OP_TO_STRING_CASE(v_max_f64)
1478   Вызывает OP_TO_STRING_CASE(v_ldexp_f64)
1479   Вызывает OP_TO_STRING_CASE(v_mul_lo_u32)
1480   Вызывает OP_TO_STRING_CASE(v_mul_hi_u32)
1481   Вызывает OP_TO_STRING_CASE(v_mul_hi_i32)
1482   Вызывает OP_TO_STRING_CASE(v_div_scale_f32)
1483   Вызывает OP_TO_STRING_CASE(v_div_scale_f64)
1484   Вызывает OP_TO_STRING_CASE(v_div_fmas_f32)
1485   Вызывает OP_TO_STRING_CASE(v_div_fmas_f64)
1486   Вызывает OP_TO_STRING_CASE(v_msad_u8)
1487   Вызывает OP_TO_STRING_CASE(v_qsad_pk_u16_u8)
1488   Вызывает OP_TO_STRING_CASE(v_mqsad_pk_u16_u8)
1489   Вызывает OP_TO_STRING_CASE(v_trig_preop_f64)
1490   Вызывает OP_TO_STRING_CASE(v_mqsad_u32_u8)
1491   Вызывает OP_TO_STRING_CASE(v_mad_u64_u32)
1492   Вызывает OP_TO_STRING_CASE(v_mad_i64_i32)
1493   Вызывает OP_TO_STRING_CASE(v_xor3_b32)
1494   Вызывает OP_TO_STRING_CASE(v_lshlrev_b64)
1495   Вызывает OP_TO_STRING_CASE(v_lshrrev_b64)
1496   Вызывает OP_TO_STRING_CASE(v_ashrrev_i64)
1497   Вызывает OP_TO_STRING_CASE(v_add_nc_u16)
1498   Вызывает OP_TO_STRING_CASE(v_sub_nc_u16)
1499   Вызывает OP_TO_STRING_CASE(v_mul_lo_u16)
1500   Вызывает OP_TO_STRING_CASE(v_lshrrev_b16)
1501   Вызывает OP_TO_STRING_CASE(v_ashrrev_i16)
1502   Вызывает OP_TO_STRING_CASE(v_max_u16)
1503   Вызывает OP_TO_STRING_CASE(v_max_i16)
1504   Вызывает OP_TO_STRING_CASE(v_min_u16)
1505   Вызывает OP_TO_STRING_CASE(v_min_i16)
1506   Вызывает OP_TO_STRING_CASE(v_add_nc_i16)
1507   Вызывает OP_TO_STRING_CASE(v_sub_nc_i16)
1508   Вызывает OP_TO_STRING_CASE(v_add_co_u32)
1509   Вызывает OP_TO_STRING_CASE(v_sub_co_u32)
1510   Вызывает OP_TO_STRING_CASE(v_pack_b32_f16)
1511   Вызывает OP_TO_STRING_CASE(v_cvt_pknorm_i16_f16)
1512   Вызывает OP_TO_STRING_CASE(v_cvt_pknorm_u16_f16)
1513   Вызывает OP_TO_STRING_CASE(v_lshlrev_b16)
1514   Вызывает OP_TO_STRING_CASE(v_subrev_co_u32)
1515   Вызывает OP_TO_STRING_CASE(v_mad_u16)
1516   Вызывает OP_TO_STRING_CASE(v_interp_p1ll_f16)
1517   Вызывает OP_TO_STRING_CASE(v_interp_p1lv_f16)
1518   Вызывает OP_TO_STRING_CASE(v_perm_b32)
1519   Вызывает OP_TO_STRING_CASE(v_xad_u32)
1520   Вызывает OP_TO_STRING_CASE(v_lshl_add_u32)
1521   Вызывает OP_TO_STRING_CASE(v_add_lshl_u32)
1522   Вызывает OP_TO_STRING_CASE(v_fma_f16)
1523   Вызывает OP_TO_STRING_CASE(v_min3_f16)
1524   Вызывает OP_TO_STRING_CASE(v_min3_i16)
1525   Вызывает OP_TO_STRING_CASE(v_min3_u16)
1526   Вызывает OP_TO_STRING_CASE(v_max3_f16)
1527   Вызывает OP_TO_STRING_CASE(v_max3_i16)
1528   Вызывает OP_TO_STRING_CASE(v_max3_u16)
1529   Вызывает OP_TO_STRING_CASE(v_med3_f16)
1530   Вызывает OP_TO_STRING_CASE(v_med3_i16)
1531   Вызывает OP_TO_STRING_CASE(v_med3_u16)
1532   Вызывает OP_TO_STRING_CASE(v_interp_p2_f16)
1533   Вызывает OP_TO_STRING_CASE(v_mad_i16)
1534   Вызывает OP_TO_STRING_CASE(v_div_fixup_f16)
1535   Вызывает OP_TO_STRING_CASE(v_readlane_b32)
1536   Вызывает OP_TO_STRING_CASE(v_writelane_b32)
1537   Вызывает OP_TO_STRING_CASE(v_ldexp_f32)
1538   Вызывает OP_TO_STRING_CASE(v_bfm_b32)
1539   Вызывает OP_TO_STRING_CASE(v_bcnt_u32_b32)
1540   Вызывает OP_TO_STRING_CASE(v_mbcnt_lo_u32_b32)
1541   Вызывает OP_TO_STRING_CASE(v_mbcnt_hi_u32_b32)
1542   Вызывает OP_TO_STRING_CASE(v_cvt_pknorm_i16_f32)
1543   Вызывает OP_TO_STRING_CASE(v_cvt_pknorm_u16_f32)
1544   Вызывает OP_TO_STRING_CASE(v_cvt_pk_u16_u32)
1545   Вызывает OP_TO_STRING_CASE(v_cvt_pk_i16_i32)
1546   Вызывает OP_TO_STRING_CASE(v_add3_u32)
1547   Вызывает OP_TO_STRING_CASE(v_lshl_or_b32)
1548   Вызывает OP_TO_STRING_CASE(v_and_or_b32)
1549   Вызывает OP_TO_STRING_CASE(v_or3_b32)
1550   Вызывает OP_TO_STRING_CASE(v_mad_u32_u16)
1551   Вызывает OP_TO_STRING_CASE(v_mad_i32_i16)
1552   Вызывает OP_TO_STRING_CASE(v_sub_nc_i32)
1553   Вызывает OP_TO_STRING_CASE(v_permlane16_b32)
1554   Вызывает OP_TO_STRING_CASE(v_permlanex16_b32)
1555   Вызывает OP_TO_STRING_CASE(v_add_nc_i32)
1556   Ветка default
1557     Возвращает "UNKNOWN - VOP3 A/B"
1560 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962175"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 1570 · function

```
const char * RDNA2::ToString(EVINTERPOps Op)
```

AST · строки 1570–1584

```
1572 Операция — #define OP_TO_STRING_CASE(x) case EVINTERPOps::x: return #x
1574 Выбор ветви — switch (Op)
1576   Вызывает OP_TO_STRING_CASE(v_interp_p1_f32)
1577   Вызывает OP_TO_STRING_CASE(v_interp_p2_f32)
1578   Вызывает OP_TO_STRING_CASE(v_interp_mov_f32)
1579   Ветка default
1580     Возвращает "UNKNOWN - VINTERP"
1583 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962176"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 1685 · function

```
const char * RDNA2::ToString(EMIMGOps Op)
```

AST · строки 1685–1791

```
1687 Операция — #define OP_TO_STRING_CASE(x) case EMIMGOps::x: return #x
1689 Выбор ветви — switch (Op)
1691   Вызывает OP_TO_STRING_CASE(image_load)
1692   Вызывает OP_TO_STRING_CASE(image_load_mip)
1693   Вызывает OP_TO_STRING_CASE(image_load_pck)
1694   Вызывает OP_TO_STRING_CASE(image_load_pck_sgn)
1695   Вызывает OP_TO_STRING_CASE(image_load_mip_pck)
1696   Вызывает OP_TO_STRING_CASE(image_load_mip_pck_sgn)
1697   Вызывает OP_TO_STRING_CASE(image_store)
1698   Вызывает OP_TO_STRING_CASE(image_store_mip)
1699   Вызывает OP_TO_STRING_CASE(image_store_pck)
1700   Вызывает OP_TO_STRING_CASE(image_store_mip_pck)
1701   Вызывает OP_TO_STRING_CASE(image_get_resinfo)
1702   Вызывает OP_TO_STRING_CASE(image_atomic_swap)
1703   Вызывает OP_TO_STRING_CASE(image_atomic_cmpswap)
1704   Вызывает OP_TO_STRING_CASE(image_atomic_add)
1705   Вызывает OP_TO_STRING_CASE(image_atomic_sub)
1706   Вызывает OP_TO_STRING_CASE(image_atomic_smin)
1707   Вызывает OP_TO_STRING_CASE(image_atomic_umin)
1708   Вызывает OP_TO_STRING_CASE(image_atomic_smax)
1709   Вызывает OP_TO_STRING_CASE(image_atomic_umax)
1710   Вызывает OP_TO_STRING_CASE(image_atomic_and)
1711   Вызывает OP_TO_STRING_CASE(image_atomic_or)
1712   Вызывает OP_TO_STRING_CASE(image_atomic_xor)
1713   Вызывает OP_TO_STRING_CASE(image_atomic_inc)
1714   Вызывает OP_TO_STRING_CASE(image_atomic_dec)
1715   Вызывает OP_TO_STRING_CASE(image_atomic_fcmpswap)
1716   Вызывает OP_TO_STRING_CASE(image_atomic_fmin)
1717   Вызывает OP_TO_STRING_CASE(image_atomic_fmax)
1718   Вызывает OP_TO_STRING_CASE(image_sample)
1719   Вызывает OP_TO_STRING_CASE(image_sample_cl)
1720   Вызывает OP_TO_STRING_CASE(image_sample_d)
1721   Вызывает OP_TO_STRING_CASE(image_sample_d_cl)
1722   Вызывает OP_TO_STRING_CASE(image_sample_l)
1723   Вызывает OP_TO_STRING_CASE(image_sample_b)
1724   Вызывает OP_TO_STRING_CASE(image_sample_b_cl)
1725   Вызывает OP_TO_STRING_CASE(image_sample_lz)
1726   Вызывает OP_TO_STRING_CASE(image_sample_c)
1727   Вызывает OP_TO_STRING_CASE(image_sample_c_cl)
1728   Вызывает OP_TO_STRING_CASE(image_sample_c_d)
1729   Вызывает OP_TO_STRING_CASE(image_sample_c_d_cl)
1730   Вызывает OP_TO_STRING_CASE(image_sample_c_l)
1731   Вызывает OP_TO_STRING_CASE(image_sample_c_b)
1732   Вызывает OP_TO_STRING_CASE(image_sample_c_b_cl)
1733   Вызывает OP_TO_STRING_CASE(image_sample_c_lz)
1734   Вызывает OP_TO_STRING_CASE(image_sample_o)
1735   Вызывает OP_TO_STRING_CASE(image_sample_cl_o)
1736   Вызывает OP_TO_STRING_CASE(image_sample_d_o)
1737   Вызывает OP_TO_STRING_CASE(image_sample_d_cl_o)
1738   Вызывает OP_TO_STRING_CASE(image_sample_l_o)
1739   Вызывает OP_TO_STRING_CASE(image_sample_b_o)
1740   Вызывает OP_TO_STRING_CASE(image_sample_b_cl_o)
1741   Вызывает OP_TO_STRING_CASE(image_sample_lz_o)
1742   Вызывает OP_TO_STRING_CASE(image_sample_c_o)
1743   Вызывает OP_TO_STRING_CASE(image_sample_c_cl_o)
1744   Вызывает OP_TO_STRING_CASE(image_sample_c_do_o)
1745   Вызывает OP_TO_STRING_CASE(image_sample_c_d_cl_o)
1746   Вызывает OP_TO_STRING_CASE(image_sample_c_l_o)
1747   Вызывает OP_TO_STRING_CASE(image_sample_c_b_o)
1748   Вызывает OP_TO_STRING_CASE(image_sample_c_b_cl_o)
1749   Вызывает OP_TO_STRING_CASE(image_sample_c_lz_o)
1750   Вызывает OP_TO_STRING_CASE(image_gather4)
1751   Вызывает OP_TO_STRING_CASE(image_gather4_cl)
1752   Вызывает OP_TO_STRING_CASE(image_gather4_l)
1753   Вызывает OP_TO_STRING_CASE(image_gather4_b)
1754   Вызывает OP_TO_STRING_CASE(image_gather4_b_cl)
1755   Вызывает OP_TO_STRING_CASE(image_gather4_lz)
1756   Вызывает OP_TO_STRING_CASE(image_gather4_c)
1757   Вызывает OP_TO_STRING_CASE(image_gather4_c_cl)
1758   Вызывает OP_TO_STRING_CASE(image_gather4_c_l)
1759   Вызывает OP_TO_STRING_CASE(image_gather4_c_b)
1760   Вызывает OP_TO_STRING_CASE(image_gather4_c_b_cl)
1761   Вызывает OP_TO_STRING_CASE(image_gather4_c_lz)
1762   Вызывает OP_TO_STRING_CASE(image_gather4_o)
1763   Вызывает OP_TO_STRING_CASE(image_gather4_cl_o)
1764   Вызывает OP_TO_STRING_CASE(image_gather4_l_o)
1765   Вызывает OP_TO_STRING_CASE(image_gather4_b_o)
1766   Вызывает OP_TO_STRING_CASE(image_gather4_b_cl_o)
1767   Вызывает OP_TO_STRING_CASE(image_gather4_lz_o)
1768   Вызывает OP_TO_STRING_CASE(image_gather4_c_o)
1769   Вызывает OP_TO_STRING_CASE(image_gather4_c_cl_o)
1770   Вызывает OP_TO_STRING_CASE(image_gather4_c_l_o)
1771   Вызывает OP_TO_STRING_CASE(image_gather4_c_b_o)
1772   Вызывает OP_TO_STRING_CASE(image_gather4_c_b_cl_o)
1773   Вызывает OP_TO_STRING_CASE(image_gather4_c_lz_o)
1774   Вызывает OP_TO_STRING_CASE(image_get_lod)
1775   Вызывает OP_TO_STRING_CASE(image_gather4h)
1776   Вызывает OP_TO_STRING_CASE(image_gather4h_pck)
1777   Вызывает OP_TO_STRING_CASE(image_gather8h_pck)
1778   Вызывает OP_TO_STRING_CASE(image_sample_d_g16)
1779   Вызывает OP_TO_STRING_CASE(image_sample_d_cl_g16)
1780   Вызывает OP_TO_STRING_CASE(image_sample_c_d_g16)
1781   Вызывает OP_TO_STRING_CASE(image_sample_c_d_cl_g16)
1782   Вызывает OP_TO_STRING_CASE(image_sample_d_o_g16)
1783   Вызывает OP_TO_STRING_CASE(image_sample_d_cl_o_g16)
1784   Вызывает OP_TO_STRING_CASE(image_sample_c_d_o_g16)
1785   Вызывает OP_TO_STRING_CASE(image_sample_c_d_cl_o_g16)
1786   Ветка default
1787     Возвращает "UNKNOWN - MIMG"
1790 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962177"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 1872 · function

```
const char * RDNA2::ToString(EMUBUFOps Op)
```

AST · строки 1872–1958

```
1874 Операция — #define OP_TO_STRING_CASE(x) case EMUBUFOps::x: return #x
1876 Выбор ветви — switch (Op)
1878   Вызывает OP_TO_STRING_CASE(buffer_load_format_x)
1879   Вызывает OP_TO_STRING_CASE(buffer_load_format_xy)
1880   Вызывает OP_TO_STRING_CASE(buffer_load_format_xyz)
1881   Вызывает OP_TO_STRING_CASE(buffer_load_format_xyzw)
1882   Вызывает OP_TO_STRING_CASE(buffer_store_format_x)
1883   Вызывает OP_TO_STRING_CASE(buffer_store_format_xy)
1884   Вызывает OP_TO_STRING_CASE(buffer_store_format_xyz)
1885   Вызывает OP_TO_STRING_CASE(buffer_store_format_xyzw)
1886   Вызывает OP_TO_STRING_CASE(buffer_load_ubyte)
1887   Вызывает OP_TO_STRING_CASE(buffer_load_sbyte)
1888   Вызывает OP_TO_STRING_CASE(buffer_load_ushort)
1889   Вызывает OP_TO_STRING_CASE(buffer_load_sshort)
1890   Вызывает OP_TO_STRING_CASE(buffer_load_dword)
1891   Вызывает OP_TO_STRING_CASE(buffer_load_dwordx2)
1892   Вызывает OP_TO_STRING_CASE(buffer_load_dwordx4)
1893   Вызывает OP_TO_STRING_CASE(buffer_load_dwordx3)
1894   Вызывает OP_TO_STRING_CASE(buffer_store_byte)
1895   Вызывает OP_TO_STRING_CASE(buffer_store_byte_d16_hi)
1896   Вызывает OP_TO_STRING_CASE(buffer_store_short)
1897   Вызывает OP_TO_STRING_CASE(buffer_store_short_d16_hi)
1898   Вызывает OP_TO_STRING_CASE(buffer_store_dword)
1899   Вызывает OP_TO_STRING_CASE(buffer_store_dwordx2)
1900   Вызывает OP_TO_STRING_CASE(buffer_store_dwordx4)
1901   Вызывает OP_TO_STRING_CASE(buffer_store_dwordx3)
1902   Вызывает OP_TO_STRING_CASE(buffer_load_ubyte_d16)
1903   Вызывает OP_TO_STRING_CASE(buffer_load_ubyte_d16_hi)
1904   Вызывает OP_TO_STRING_CASE(buffer_load_sbyte_d16)
1905   Вызывает OP_TO_STRING_CASE(buffer_load_sbyte_d16_hi)
1906   Вызывает OP_TO_STRING_CASE(buffer_load_short_d16)
1907   Вызывает OP_TO_STRING_CASE(buffer_load_short_d16_hi)
1908   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_hi_x)
1909   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_hi_x)
1910   Вызывает OP_TO_STRING_CASE(buffer_atomic_swap)
1911   Вызывает OP_TO_STRING_CASE(buffer_atomic_cmpswap)
1912   Вызывает OP_TO_STRING_CASE(buffer_atomic_add)
1913   Вызывает OP_TO_STRING_CASE(buffer_atomic_sub)
1914   Вызывает OP_TO_STRING_CASE(buffer_atomic_csub)
1915   Вызывает OP_TO_STRING_CASE(buffer_atomic_smin)
1916   Вызывает OP_TO_STRING_CASE(buffer_atomic_umin)
1917   Вызывает OP_TO_STRING_CASE(buffer_atomic_smax)
1918   Вызывает OP_TO_STRING_CASE(buffer_atomic_umax)
1919   Вызывает OP_TO_STRING_CASE(buffer_atomic_and)
1920   Вызывает OP_TO_STRING_CASE(buffer_atomic_or)
1921   Вызывает OP_TO_STRING_CASE(buffer_atomic_xor)
1922   Вызывает OP_TO_STRING_CASE(buffer_atomic_inc)
1923   Вызывает OP_TO_STRING_CASE(buffer_atomic_dec)
1924   Вызывает OP_TO_STRING_CASE(buffer_atomic_fcmpswap)
1925   Вызывает OP_TO_STRING_CASE(buffer_atomic_fmin)
1926   Вызывает OP_TO_STRING_CASE(buffer_atomic_fmax)
1927   Вызывает OP_TO_STRING_CASE(buffer_atomic_swap_x2)
1928   Вызывает OP_TO_STRING_CASE(buffer_atomic_cmpswap_x2)
1929   Вызывает OP_TO_STRING_CASE(buffer_atomic_add_x2)
1930   Вызывает OP_TO_STRING_CASE(buffer_atomic_sub_x2)
1931   Вызывает OP_TO_STRING_CASE(buffer_atomic_smin_x2)
1932   Вызывает OP_TO_STRING_CASE(buffer_atomic_umin_x2)
1933   Вызывает OP_TO_STRING_CASE(buffer_atomic_smax_x2)
1934   Вызывает OP_TO_STRING_CASE(buffer_atomic_umax_x2)
1935   Вызывает OP_TO_STRING_CASE(buffer_atomic_and_x2)
1936   Вызывает OP_TO_STRING_CASE(buffer_atomic_or_x2)
1937   Вызывает OP_TO_STRING_CASE(buffer_atomic_xor_x2)
1938   Вызывает OP_TO_STRING_CASE(buffer_atomic_inc_x2)
1939   Вызывает OP_TO_STRING_CASE(buffer_atomic_dec_x2)
1940   Вызывает OP_TO_STRING_CASE(buffer_atomic_fcmpswap_x2)
1941   Вызывает OP_TO_STRING_CASE(buffer_atomic_fmin_x2)
1942   Вызывает OP_TO_STRING_CASE(buffer_atomic_fmax_x2)
1943   Вызывает OP_TO_STRING_CASE(buffer_gl0_inv)
1944   Вызывает OP_TO_STRING_CASE(buffer_gl1_inv)
1945   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_x)
1946   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_xy)
1947   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_xyz)
1948   Вызывает OP_TO_STRING_CASE(buffer_load_format_d16_xyzw)
1949   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_x)
1950   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_xy)
1951   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_xyz)
1952   Вызывает OP_TO_STRING_CASE(buffer_store_format_d16_xyzw)
1953   Ветка default
1954     Возвращает "UNKNOWN - MUBUF"
1957 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962178"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 1980 · function

```
const char * RDNA2::ToString(EMTBUFOps Op)
```

AST · строки 1980–2007

```
1982 Операция — #define OP_TO_STRING_CASE(x) case EMTBUFOps::x: return #x
1984 Выбор ветви — switch (Op)
1986   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_x)
1987   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_xy)
1988   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_xyz)
1989   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_xyzw)
1990   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_x)
1991   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_xy)
1992   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_xyz)
1993   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_xyzw)
1994   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_d16_x)
1995   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_d16_xy)
1996   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_d16_xyz)
1997   Вызывает OP_TO_STRING_CASE(tbuffer_load_format_d16_xyzw)
1998   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_d16_x)
1999   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_d16_xy)
2000   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_d16_xyz)
2001   Вызывает OP_TO_STRING_CASE(tbuffer_store_format_d16_xyzw)
2002   Ветка default
2003     Возвращает "UNKNOWN - MTBUF"
2006 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962179"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2067 · function

```
const char * RDNA2::ToString(EFLATOps Op)
```

AST · строки 2067–2132

```
2069 Операция — #define OP_TO_STRING_CASE(x) case EFLATOps::x: return #x
2071 Выбор ветви — switch (Op)
2073   Вызывает OP_TO_STRING_CASE(flat_load_ubyte)
2074   Вызывает OP_TO_STRING_CASE(flat_load_sbyte)
2075   Вызывает OP_TO_STRING_CASE(flat_load_ushort)
2076   Вызывает OP_TO_STRING_CASE(flat_load_sshort)
2077   Вызывает OP_TO_STRING_CASE(flat_load_dword)
2078   Вызывает OP_TO_STRING_CASE(flat_load_dwordx2)
2079   Вызывает OP_TO_STRING_CASE(flat_load_dwordx4)
2080   Вызывает OP_TO_STRING_CASE(flat_load_dwordx3)
2081   Вызывает OP_TO_STRING_CASE(flat_store_byte)
2082   Вызывает OP_TO_STRING_CASE(flat_store_byte_d16_hi)
2083   Вызывает OP_TO_STRING_CASE(flat_store_short)
2084   Вызывает OP_TO_STRING_CASE(flat_store_short_d16_hi)
2085   Вызывает OP_TO_STRING_CASE(flat_store_dword)
2086   Вызывает OP_TO_STRING_CASE(flat_store_dwordx2)
2087   Вызывает OP_TO_STRING_CASE(flat_store_dwordx4)
2088   Вызывает OP_TO_STRING_CASE(flat_store_dwordx3)
2089   Вызывает OP_TO_STRING_CASE(flat_load_ubyte_d16)
2090   Вызывает OP_TO_STRING_CASE(flat_load_ubyte_d16_hi)
2091   Вызывает OP_TO_STRING_CASE(flat_load_sbyte_d16)
2092   Вызывает OP_TO_STRING_CASE(flat_load_sbyte_d16_hi)
2093   Вызывает OP_TO_STRING_CASE(flat_load_short_d16)
2094   Вызывает OP_TO_STRING_CASE(flat_load_short_d16_hi)
2095   Вызывает OP_TO_STRING_CASE(flat_atomic_swap)
2096   Вызывает OP_TO_STRING_CASE(flat_atomic_cmpswap)
2097   Вызывает OP_TO_STRING_CASE(flat_atomic_add)
2098   Вызывает OP_TO_STRING_CASE(flat_atomic_sub)
2099   Вызывает OP_TO_STRING_CASE(flat_atomic_smin)
2100   Вызывает OP_TO_STRING_CASE(flat_atomic_umin)
2101   Вызывает OP_TO_STRING_CASE(flat_atomic_smax)
2102   Вызывает OP_TO_STRING_CASE(flat_atomic_umax)
2103   Вызывает OP_TO_STRING_CASE(flat_atomic_and)
2104   Вызывает OP_TO_STRING_CASE(flat_atomic_or)
2105   Вызывает OP_TO_STRING_CASE(flat_atomic_xor)
2106   Вызывает OP_TO_STRING_CASE(flat_atomic_inc)
2107   Вызывает OP_TO_STRING_CASE(flat_atomic_dec)
2108   Вызывает OP_TO_STRING_CASE(flat_atomic_fcmpswap)
2109   Вызывает OP_TO_STRING_CASE(flat_atomic_fmin)
2110   Вызывает OP_TO_STRING_CASE(flat_atomic_fmax)
2111   Вызывает OP_TO_STRING_CASE(flat_atomic_swap_x2)
2112   Вызывает OP_TO_STRING_CASE(flat_atomic_cmpswap_x2)
2113   Вызывает OP_TO_STRING_CASE(flat_atomic_add_x2)
2114   Вызывает OP_TO_STRING_CASE(flat_atomic_sub_x2)
2115   Вызывает OP_TO_STRING_CASE(flat_atomic_smin_x2)
2116   Вызывает OP_TO_STRING_CASE(flat_atomic_umin_x2)
2117   Вызывает OP_TO_STRING_CASE(flat_atomic_smax_x2)
2118   Вызывает OP_TO_STRING_CASE(flat_atomic_umax_x2)
2119   Вызывает OP_TO_STRING_CASE(flat_atomic_and_x2)
2120   Вызывает OP_TO_STRING_CASE(flat_atomic_or_x2)
2121   Вызывает OP_TO_STRING_CASE(flat_atomic_xor_x2)
2122   Вызывает OP_TO_STRING_CASE(flat_atomic_inc_x2)
2123   Вызывает OP_TO_STRING_CASE(flat_atomic_dec_x2)
2124   Вызывает OP_TO_STRING_CASE(flat_atomic_fcmpswap_x2)
2125   Вызывает OP_TO_STRING_CASE(flat_atomic_fmin_x2)
2126   Вызывает OP_TO_STRING_CASE(flat_atomic_fmax_x2)
2127   Ветка default
2128     Возвращает "UNKNOWN - FLAT"
2131 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962180"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2160 · function

```
const char * RDNA2::ToString(ESCRATCHOps Op)
```

AST · строки 2160–2193

```
2162 Операция — #define OP_TO_STRING_CASE(x) case ESCRATCHOps::x: return #x
2164 Выбор ветви — switch (Op)
2166   Вызывает OP_TO_STRING_CASE(scratch_load_ubyte)
2167   Вызывает OP_TO_STRING_CASE(scratch_load_sbyte)
2168   Вызывает OP_TO_STRING_CASE(scratch_load_ushort)
2169   Вызывает OP_TO_STRING_CASE(scratch_load_sshort)
2170   Вызывает OP_TO_STRING_CASE(scratch_load_dword)
2171   Вызывает OP_TO_STRING_CASE(scratch_load_dwordx2)
2172   Вызывает OP_TO_STRING_CASE(scratch_load_dwordx4)
2173   Вызывает OP_TO_STRING_CASE(scratch_load_dwordx3)
2174   Вызывает OP_TO_STRING_CASE(scratch_store_byte)
2175   Вызывает OP_TO_STRING_CASE(scratch_store_byte_d16_hi)
2176   Вызывает OP_TO_STRING_CASE(scratch_store_short)
2177   Вызывает OP_TO_STRING_CASE(scratch_store_short_d16_hi)
2178   Вызывает OP_TO_STRING_CASE(scratch_store_dword)
2179   Вызывает OP_TO_STRING_CASE(scratch_store_dwordx2)
2180   Вызывает OP_TO_STRING_CASE(scratch_store_dwordx4)
2181   Вызывает OP_TO_STRING_CASE(scratch_store_dwordx3)
2182   Вызывает OP_TO_STRING_CASE(scratch_load_ubyte_d16)
2183   Вызывает OP_TO_STRING_CASE(scratch_load_ubyte_d16_hi)
2184   Вызывает OP_TO_STRING_CASE(scratch_load_sbyte_d16)
2185   Вызывает OP_TO_STRING_CASE(scratch_load_sbyte_d16_hi)
2186   Вызывает OP_TO_STRING_CASE(scratch_load_short_d16)
2187   Вызывает OP_TO_STRING_CASE(scratch_load_short_d16_hi)
2188   Ветка default
2189     Возвращает "UNKNOWN - SCRATCH"
2192 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962181"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2322 · function

```
const char * RDNA2::ToString(ELDSGDSOps Op)
```

AST · строки 2322–2456

```
2324 Операция — #define OP_TO_STRING_CASE(x) case ELDSGDSOps::x: return #x
2326 Выбор ветви — switch (Op)
2328   Вызывает OP_TO_STRING_CASE(ds_add_u32)
2329   Вызывает OP_TO_STRING_CASE(ds_sub_u32)
2330   Вызывает OP_TO_STRING_CASE(ds_rsub_u32)
2331   Вызывает OP_TO_STRING_CASE(ds_inc_u32)
2332   Вызывает OP_TO_STRING_CASE(ds_dec_u32)
2333   Вызывает OP_TO_STRING_CASE(ds_min_i32)
2334   Вызывает OP_TO_STRING_CASE(ds_max_i32)
2335   Вызывает OP_TO_STRING_CASE(ds_min_u32)
2336   Вызывает OP_TO_STRING_CASE(ds_max_u32)
2337   Вызывает OP_TO_STRING_CASE(ds_and_b32)
2338   Вызывает OP_TO_STRING_CASE(ds_or_b32)
2339   Вызывает OP_TO_STRING_CASE(ds_xor_b32)
2340   Вызывает OP_TO_STRING_CASE(ds_mskor_b32)
2341   Вызывает OP_TO_STRING_CASE(ds_write_b32)
2342   Вызывает OP_TO_STRING_CASE(ds_write2_b32)
2343   Вызывает OP_TO_STRING_CASE(ds_write2st64_b32)
2344   Вызывает OP_TO_STRING_CASE(ds_cmpst_b32)
2345   Вызывает OP_TO_STRING_CASE(ds_cmpst_f32)
2346   Вызывает OP_TO_STRING_CASE(ds_min_f32)
2347   Вызывает OP_TO_STRING_CASE(ds_max_f32)
2348   Вызывает OP_TO_STRING_CASE(ds_nop)
2349   Вызывает OP_TO_STRING_CASE(ds_add_f32)
2350   Вызывает OP_TO_STRING_CASE(ds_gws_sema_release_all)
2351   Вызывает OP_TO_STRING_CASE(ds_gws_init)
2352   Вызывает OP_TO_STRING_CASE(ds_gws_sema_v)
2353   Вызывает OP_TO_STRING_CASE(ds_gws_sema_br)
2354   Вызывает OP_TO_STRING_CASE(ds_gws_sema_p)
2355   Вызывает OP_TO_STRING_CASE(ds_gws_barrier)
2356   Вызывает OP_TO_STRING_CASE(ds_write_b8)
2357   Вызывает OP_TO_STRING_CASE(ds_write_b16)
2358   Вызывает OP_TO_STRING_CASE(ds_add_rtn_u32)
2359   Вызывает OP_TO_STRING_CASE(ds_sub_rtn_u32)
2360   Вызывает OP_TO_STRING_CASE(ds_rsub_rtn_u32)
2361   Вызывает OP_TO_STRING_CASE(ds_inc_rtn_u32)
2362   Вызывает OP_TO_STRING_CASE(ds_dec_rtn_u32)
2363   Вызывает OP_TO_STRING_CASE(ds_min_rtn_i32)
2364   Вызывает OP_TO_STRING_CASE(ds_max_rtn_i32)
2365   Вызывает OP_TO_STRING_CASE(ds_min_rtn_u32)
2366   Вызывает OP_TO_STRING_CASE(ds_max_rtn_u32)
2367   Вызывает OP_TO_STRING_CASE(ds_and_rtn_b32)
2368   Вызывает OP_TO_STRING_CASE(ds_or_rtn_b32)
2369   Вызывает OP_TO_STRING_CASE(ds_xor_rtn_b32)
2370   Вызывает OP_TO_STRING_CASE(ds_mskor_rtn_b32)
2371   Вызывает OP_TO_STRING_CASE(ds_wrxchg_rtn_b32)
2372   Вызывает OP_TO_STRING_CASE(ds_wrxchg2_rtn_b32)
2373   Вызывает OP_TO_STRING_CASE(ds_wrxchg2st64_rtn_b32)
2374   Вызывает OP_TO_STRING_CASE(ds_cmpst_rtn_b32)
2375   Вызывает OP_TO_STRING_CASE(ds_cmpst_rtn_f32)
2376   Вызывает OP_TO_STRING_CASE(ds_min_rtn_f32)
2377   Вызывает OP_TO_STRING_CASE(ds_max_rtn_f32)
2378   Вызывает OP_TO_STRING_CASE(ds_wrap_rtn_b32)
2379   Вызывает OP_TO_STRING_CASE(ds_swizzle_b32)
2380   Вызывает OP_TO_STRING_CASE(ds_read_b32)
2381   Вызывает OP_TO_STRING_CASE(ds_read2_b32)
2382   Вызывает OP_TO_STRING_CASE(ds_read2st64_b32)
2383   Вызывает OP_TO_STRING_CASE(ds_read_i8)
2384   Вызывает OP_TO_STRING_CASE(ds_read_u8)
2385   Вызывает OP_TO_STRING_CASE(ds_read_i16)
2386   Вызывает OP_TO_STRING_CASE(ds_read_u16)
2387   Вызывает OP_TO_STRING_CASE(ds_consume)
2388   Вызывает OP_TO_STRING_CASE(ds_append)
2389   Вызывает OP_TO_STRING_CASE(ds_ordered_count)
2390   Вызывает OP_TO_STRING_CASE(ds_add_u64)
2391   Вызывает OP_TO_STRING_CASE(ds_sub_u64)
2392   Вызывает OP_TO_STRING_CASE(ds_rsub_u64)
2393   Вызывает OP_TO_STRING_CASE(ds_inc_u64)
2394   Вызывает OP_TO_STRING_CASE(ds_dec_u64)
2395   Вызывает OP_TO_STRING_CASE(ds_min_i64)
2396   Вызывает OP_TO_STRING_CASE(ds_max_i64)
2397   Вызывает OP_TO_STRING_CASE(ds_min_u64)
2398   Вызывает OP_TO_STRING_CASE(ds_max_u64)
2399   Вызывает OP_TO_STRING_CASE(ds_and_b64)
2400   Вызывает OP_TO_STRING_CASE(ds_or_b64)
2401   Вызывает OP_TO_STRING_CASE(ds_xor_b64)
2402   Вызывает OP_TO_STRING_CASE(ds_mskor_b64)
2403   Вызывает OP_TO_STRING_CASE(ds_write_b64)
2404   Вызывает OP_TO_STRING_CASE(ds_write2_b64)
2405   Вызывает OP_TO_STRING_CASE(ds_write2st64_b64)
2406   Вызывает OP_TO_STRING_CASE(ds_cmpst_b64)
2407   Вызывает OP_TO_STRING_CASE(ds_cmpst_f64)
2408   Вызывает OP_TO_STRING_CASE(ds_min_f64)
2409   Вызывает OP_TO_STRING_CASE(ds_max_f64)
2410   Вызывает OP_TO_STRING_CASE(ds_add_rtn_f32)
2411   Вызывает OP_TO_STRING_CASE(ds_add_rtn_u64)
2412   Вызывает OP_TO_STRING_CASE(ds_sub_rtn_u64)
2413   Вызывает OP_TO_STRING_CASE(ds_rsub_rtn_u64)
2414   Вызывает OP_TO_STRING_CASE(ds_inc_rtn_u64)
2415   Вызывает OP_TO_STRING_CASE(ds_dec_rtn_u64)
2416   Вызывает OP_TO_STRING_CASE(ds_min_rtn_i64)
2417   Вызывает OP_TO_STRING_CASE(ds_max_rtn_i64)
2418   Вызывает OP_TO_STRING_CASE(ds_min_rtn_u64)
2419   Вызывает OP_TO_STRING_CASE(ds_max_rtn_u64)
2420   Вызывает OP_TO_STRING_CASE(ds_and_rtn_b64)
2421   Вызывает OP_TO_STRING_CASE(ds_or_rtn_b64)
2422   Вызывает OP_TO_STRING_CASE(ds_xor_rtn_b64)
2423   Вызывает OP_TO_STRING_CASE(ds_mskor_rtn_b64)
2424   Вызывает OP_TO_STRING_CASE(ds_wrxchg_rtn_b64)
2425   Вызывает OP_TO_STRING_CASE(ds_wrxchg2_rtn_b64)
2426   Вызывает OP_TO_STRING_CASE(ds_wrxchg2st64_rtn_b64)
2427   Вызывает OP_TO_STRING_CASE(ds_cmpst_rtn_b64)
2428   Вызывает OP_TO_STRING_CASE(ds_cmpst_rtn_f64)
2429   Вызывает OP_TO_STRING_CASE(ds_min_rtn_f64)
2430   Вызывает OP_TO_STRING_CASE(ds_max_rtn_f64)
2431   Вызывает OP_TO_STRING_CASE(ds_read_b64)
2432   Вызывает OP_TO_STRING_CASE(ds_read2_b64)
2433   Вызывает OP_TO_STRING_CASE(ds_read2st64_b64)
2434   Вызывает OP_TO_STRING_CASE(ds_condxchg32_rtn_b64)
2435   Вызывает OP_TO_STRING_CASE(ds_write_b8_d16_hi)
2436   Вызывает OP_TO_STRING_CASE(ds_write_b16_d16_hi)
2437   Вызывает OP_TO_STRING_CASE(ds_read_u8_d16)
2438   Вызывает OP_TO_STRING_CASE(ds_read_u8_d16_hi)
2439   Вызывает OP_TO_STRING_CASE(ds_read_i8_d16)
2440   Вызывает OP_TO_STRING_CASE(ds_read_i8_d16_hi)
2441   Вызывает OP_TO_STRING_CASE(ds_read_u16_d16)
2442   Вызывает OP_TO_STRING_CASE(ds_read_u16_d16_hi)
2443   Вызывает OP_TO_STRING_CASE(ds_write_addtid_b32)
2444   Вызывает OP_TO_STRING_CASE(ds_read_addtid_b32)
2445   Вызывает OP_TO_STRING_CASE(ds_permute_b32)
2446   Вызывает OP_TO_STRING_CASE(ds_bpermute_b32)
2447   Вызывает OP_TO_STRING_CASE(ds_write_b96)
2448   Вызывает OP_TO_STRING_CASE(ds_write_b128)
2449   Вызывает OP_TO_STRING_CASE(ds_read_b96)
2450   Вызывает OP_TO_STRING_CASE(ds_read_b128)
2451   Ветка default
2452     Возвращает "UNKNOWN - LDS / GDS"
2455 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962182"></a>

## RDNA2::ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2519 · function

```
const char * RDNA2::ToString(EGLOBALOps Op)
```

AST · строки 2519–2587

```
2521 Операция — #define OP_TO_STRING_CASE(x) case EGLOBALOps::x: return #x
2523 Выбор ветви — switch (Op)
2525   Вызывает OP_TO_STRING_CASE(global_load_ubyte)
2526   Вызывает OP_TO_STRING_CASE(global_load_sbyte)
2527   Вызывает OP_TO_STRING_CASE(global_load_ushort)
2528   Вызывает OP_TO_STRING_CASE(global_load_sshort)
2529   Вызывает OP_TO_STRING_CASE(global_load_dword)
2530   Вызывает OP_TO_STRING_CASE(global_load_dwordx2)
2531   Вызывает OP_TO_STRING_CASE(global_load_dwordx4)
2532   Вызывает OP_TO_STRING_CASE(global_load_dwordx3)
2533   Вызывает OP_TO_STRING_CASE(global_load_dword_addtid)
2534   Вызывает OP_TO_STRING_CASE(global_store_dword_addtid)
2535   Вызывает OP_TO_STRING_CASE(global_store_byte)
2536   Вызывает OP_TO_STRING_CASE(global_store_byte_d16_hi)
2537   Вызывает OP_TO_STRING_CASE(global_store_short)
2538   Вызывает OP_TO_STRING_CASE(global_store_short_d16_hi)
2539   Вызывает OP_TO_STRING_CASE(global_store_dword)
2540   Вызывает OP_TO_STRING_CASE(global_store_dwordx2)
2541   Вызывает OP_TO_STRING_CASE(global_store_dwordx4)
2542   Вызывает OP_TO_STRING_CASE(global_store_dwordx3)
2543   Вызывает OP_TO_STRING_CASE(global_load_ubyte_d16)
2544   Вызывает OP_TO_STRING_CASE(global_load_ubyte_d16_hi)
2545   Вызывает OP_TO_STRING_CASE(global_load_sbyte_d16)
2546   Вызывает OP_TO_STRING_CASE(global_load_sbyte_d16_hi)
2547   Вызывает OP_TO_STRING_CASE(global_load_short_d16)
2548   Вызывает OP_TO_STRING_CASE(global_load_short_d16_hi)
2549   Вызывает OP_TO_STRING_CASE(global_atomic_swap)
2550   Вызывает OP_TO_STRING_CASE(global_atomic_cmpswap)
2551   Вызывает OP_TO_STRING_CASE(global_atomic_add)
2552   Вызывает OP_TO_STRING_CASE(global_atomic_sub)
2553   Вызывает OP_TO_STRING_CASE(global_atomic_csub)
2554   Вызывает OP_TO_STRING_CASE(global_atomic_smin)
2555   Вызывает OP_TO_STRING_CASE(global_atomic_umin)
2556   Вызывает OP_TO_STRING_CASE(global_atomic_smax)
2557   Вызывает OP_TO_STRING_CASE(global_atomic_umax)
2558   Вызывает OP_TO_STRING_CASE(global_atomic_and)
2559   Вызывает OP_TO_STRING_CASE(global_atomic_or)
2560   Вызывает OP_TO_STRING_CASE(global_atomic_xor)
2561   Вызывает OP_TO_STRING_CASE(global_atomic_inc)
2562   Вызывает OP_TO_STRING_CASE(global_atomic_dec)
2563   Вызывает OP_TO_STRING_CASE(global_atomic_fcmpswap)
2564   Вызывает OP_TO_STRING_CASE(global_atomic_fmin)
2565   Вызывает OP_TO_STRING_CASE(global_atomic_fmax)
2566   Вызывает OP_TO_STRING_CASE(global_atomic_swap_x2)
2567   Вызывает OP_TO_STRING_CASE(global_atomic_cmpswap_x2)
2568   Вызывает OP_TO_STRING_CASE(global_atomic_add_x2)
2569   Вызывает OP_TO_STRING_CASE(global_atomic_sub_x2)
2570   Вызывает OP_TO_STRING_CASE(global_atomic_smin_x2)
2571   Вызывает OP_TO_STRING_CASE(global_atomic_umin_x2)
2572   Вызывает OP_TO_STRING_CASE(global_atomic_smax_x2)
2573   Вызывает OP_TO_STRING_CASE(global_atomic_umax_x2)
2574   Вызывает OP_TO_STRING_CASE(global_atomic_and_x2)
2575   Вызывает OP_TO_STRING_CASE(global_atomic_or_x2)
2576   Вызывает OP_TO_STRING_CASE(global_atomic_xor_x2)
2577   Вызывает OP_TO_STRING_CASE(global_atomic_inc_x2)
2578   Вызывает OP_TO_STRING_CASE(global_atomic_dec_x2)
2579   Вызывает OP_TO_STRING_CASE(global_atomic_fcmpswap_x2)
2580   Вызывает OP_TO_STRING_CASE(global_atomic_fmin_x2)
2581   Вызывает OP_TO_STRING_CASE(global_atomic_fmax_x2)
2582   Ветка default
2583     Возвращает "UNKNOWN - GLOBAL"
2586 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962183"></a>

## RDNA2::HasTrailingLiteral

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2589 · function

```
bool RDNA2::HasTrailingLiteral(RDNA2::EVOP2Ops Op)
```

AST · строки 2589–2604

```
2591 Выбор ветви — switch (Op)
2593   Ветка RDNA2::EVOP2Ops::v_madmk_f32
2594   Ветка RDNA2::EVOP2Ops::v_madak_f32
2595   Ветка RDNA2::EVOP2Ops::v_fmamk_f32
2596   Ветка RDNA2::EVOP2Ops::v_fmaak_f32
2597   Ветка RDNA2::EVOP2Ops::v_fmamk_f16
2598   Ветка RDNA2::EVOP2Ops::v_fmaak_f16
2599     Возвращает true
2601   Ветка default
2602     Возвращает false
```

<a id="sym-962184"></a>

## RDNA2::PrintSMEM

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2606 · function

```
void RDNA2::PrintSMEM(const FInstSMEM & Inst)
```

AST · строки 2606–2610

```
2608 Объявляет — ESMEMOps Op = (ESMEMOps)Inst.OP;
2609 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962185"></a>

## RDNA2::PrintSOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2612 · function

```
void RDNA2::PrintSOP1(const FInstSOP1 & Inst)
```

AST · строки 2612–2616

```
2614 Объявляет — ESOP1Ops Op = (ESOP1Ops)Inst.OP;
2615 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962186"></a>

## RDNA2::PrintSOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2618 · function

```
void RDNA2::PrintSOP2(const FInstSOP2 & Inst)
```

AST · строки 2618–2622

```
2620 Объявляет — ESOP2Ops Op = (ESOP2Ops)Inst.OP;
2621 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962187"></a>

## RDNA2::PrintSOPP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2624 · function

```
void RDNA2::PrintSOPP(const FInstSOPP & Inst)
```

AST · строки 2624–2628

```
2626 Объявляет — ESOPPOps Op = (ESOPPOps)Inst.OP;
2627 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962188"></a>

## RDNA2::PrintSOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2630 · function

```
void RDNA2::PrintSOPC(const FInstSOPC & Inst)
```

AST · строки 2630–2634

```
2632 Объявляет — ESOPCOps Op = (ESOPCOps)Inst.OP;
2633 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962189"></a>

## RDNA2::PrintSOPK

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2636 · function

```
void RDNA2::PrintSOPK(const FInstSOPK & Inst)
```

AST · строки 2636–2640

```
2638 Объявляет — ESOPKOps Op = (ESOPKOps)Inst.OP;
2639 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962190"></a>

## RDNA2::PrintMIMG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2642 · function

```
void RDNA2::PrintMIMG(const FInstMIMG & Inst)
```

AST · строки 2642–2646

```
2644 Объявляет — EMIMGOps Op = (EMIMGOps)Inst.OP;
2645 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962191"></a>

## RDNA2::PrintVINTERP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2648 · function

```
void RDNA2::PrintVINTERP(const FInstVINTERP & Inst)
```

AST · строки 2648–2652

```
2650 Объявляет — EVINTERPOps Op = (EVINTERPOps)Inst.OP;
2651 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962192"></a>

## RDNA2::PrintVOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2654 · function

```
void RDNA2::PrintVOP1(const FInstVOP1 & Inst)
```

AST · строки 2654–2658

```
2656 Объявляет — EVOP1Ops Op = (EVOP1Ops)Inst.OP;
2657 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962193"></a>

## RDNA2::PrintVOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2660 · function

```
void RDNA2::PrintVOP2(const FInstVOP2 & Inst)
```

AST · строки 2660–2664

```
2662 Объявляет — EVOP2Ops Op = (EVOP2Ops)Inst.OP;
2663 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962194"></a>

## RDNA2::PrintVOP3A

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2666 · function

```
void RDNA2::PrintVOP3A(const FInstVOP3A & Inst)
```

AST · строки 2666–2694

```
2668 Объявляет — const uint32_t VOP1Offset = 0x180;
2669 Объявляет — const uint32_t VOP2Offset = 0x100;
2671 Если (Inst.OP >= VOP1Offset && (Inst.OP - VOP1Offset) <= 104 /* v_swapref_b32 */)
2674   Объявляет — EVOP1Ops Op = (EVOP1Ops)(Inst.OP - VOP1Offset);
2675   Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
2677 Иначе
2677   Если (Inst.OP >= VOP2Offset && (Inst.OP - VOP2Offset) <= 60 /* v_pk_fmac_f16 */)
2680     Объявляет — EVOP2Ops Op = (EVOP2Ops)(Inst.OP - VOP2Offset);
2681     Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
2683   Иначе
2683     Если (Inst.OP <= 255 /* v_cmpx_tru_f16 */)
2686       Объявляет — EVOPCOps Op = (EVOPCOps)Inst.OP;
2687       Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
2689     Иначе
2691       Объявляет — EVOP3ABOps Op = (EVOP3ABOps)Inst.OP;
2692       Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962195"></a>

## RDNA2::PrintVOP3B

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2696 · function

```
void RDNA2::PrintVOP3B(const FInstVOP3B & Inst)
```

AST · строки 2696–2700

```
2698 Объявляет — EVOP3ABOps Op = (EVOP3ABOps)Inst.OP;
2699 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962196"></a>

## RDNA2::PrintVOP3P

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2702 · function

```
void RDNA2::PrintVOP3P(const FInstVOP3P & Inst)
```

AST · строки 2702–2706

```
2704 Объявляет — EVOP3POps Op = (EVOP3POps)Inst.OP;
2705 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962197"></a>

## RDNA2::PrintVOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2708 · function

```
void RDNA2::PrintVOPC(const FInstVOPC & Inst)
```

AST · строки 2708–2712

```
2710 Объявляет — EVOPCOps Op = (EVOPCOps)Inst.OP;
2711 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962198"></a>

## RDNA2::PrintLDSGDS

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2714 · function

```
void RDNA2::PrintLDSGDS(const FInstLDSGDS & Inst)
```

AST · строки 2714–2718

```
2716 Объявляет — ELDSGDSOps Op = (ELDSGDSOps)Inst.OP;
2717 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962199"></a>

## RDNA2::PrintMUBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2720 · function

```
void RDNA2::PrintMUBUF(const FInstMUBUF & Inst)
```

AST · строки 2720–2724

```
2722 Объявляет — EMUBUFOps Op = (EMUBUFOps)Inst.OP;
2723 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962200"></a>

## RDNA2::PrintMTBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2726 · function

```
void RDNA2::PrintMTBUF(const FInstMTBUF & Inst)
```

AST · строки 2726–2730

```
2728 Объявляет — EMTBUFOps Op = (EMTBUFOps)Inst.OP;
2729 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962201"></a>

## RDNA2::PrintEXPORT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2732 · function

```
void RDNA2::PrintEXPORT(const FInstEXPORT & Inst)
```

Передаёт управление UE_LOGF с аргументами LogTemp, Warning, "exp". Сам вызов записан как отдельная инструкция.

AST · строки 2732–2735

```
2734 Вызывает UE_LOGF(LogTemp, Warning, "exp")
```

<a id="sym-962202"></a>

## RDNA2::PrintFLAT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2737 · function

```
void RDNA2::PrintFLAT(const FInstFSG & Inst)
```

AST · строки 2737–2741

```
2739 Объявляет — EFLATOps Op = (EFLATOps)Inst.OP;
2740 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962203"></a>

## RDNA2::PrintSCRATCH

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2743 · function

```
void RDNA2::PrintSCRATCH(const FInstFSG & Inst)
```

AST · строки 2743–2747

```
2745 Объявляет — ESCRATCHOps Op = (ESCRATCHOps)Inst.OP;
2746 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962204"></a>

## RDNA2::PrintGLOBAL

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2749 · function

```
void RDNA2::PrintGLOBAL(const FInstFSG & Inst)
```

AST · строки 2749–2753

```
2751 Объявляет — EGLOBALOps Op = (EGLOBALOps)Inst.OP;
2752 Вызывает UE_LOGF(LogTemp, Warning, "%s", ToString(Op))
```

<a id="sym-962205"></a>

## RDNA2::PrintFSG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA2_ISA.inl, строка 2755 · function

```
void RDNA2::PrintFSG(const FInstFSG & Inst)
```

AST · строки 2755–2769

```
2757 Если (Inst.SEG == 0)
2759   Вызывает PrintFLAT(Inst)
2761 Иначе
2761   Если (Inst.SEG == 1)
2763     Вызывает PrintSCRATCH(Inst)
2765   Иначе
2765     Если (Inst.SEG == 2)
2767       Вызывает PrintGLOBAL(Inst)
```

<a id="sym-962206"></a>

## GetAdvanceAmount

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 343 · function

```
uint32 GetAdvanceAmount(EInstructionType InstructionType)
```

AST · строки 343–370

```
345 Выбор ветви — switch (InstructionType)
347   Ветка EInstructionType::SOP2
347     Возвращает 1u
348   Ветка EInstructionType::SOPK
348     Возвращает 1u
349   Ветка EInstructionType::SOP1
349     Возвращает 1u
350   Ветка EInstructionType::SOPC
350     Возвращает 1u
351   Ветка EInstructionType::SOPP
351     Возвращает 1u
352   Ветка EInstructionType::SMEM
352     Возвращает 2u
353   Ветка EInstructionType::VOP2
353     Возвращает 1u
354   Ветка EInstructionType::VOP1
354     Возвращает 1u
355   Ветка EInstructionType::VOP3
355     Возвращает 2u
356   Ветка EInstructionType::VOPC
356     Возвращает 1u
357   Ветка EInstructionType::VOP3P
357     Возвращает 2u
358   Ветка EInstructionType::VINTERP
358     Возвращает 1u
359   Ветка EInstructionType::LDSGDS
359     Возвращает 2u
360   Ветка EInstructionType::MUBUF
360     Возвращает 2u
361   Ветка EInstructionType::MTBUF
361     Возвращает 2u
362   Ветка EInstructionType::MIMG
362     Возвращает 2u
363   Ветка EInstructionType::EXPORT
363     Возвращает 2u
364   Ветка EInstructionType::FSG
364     Возвращает 2u
365   Ветка default
366     Выходит из ближайшего цикла или switch — break;
369 Возвращает 0xffffffffu
```

<a id="sym-962207"></a>

## IsSOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 372 · function

```
bool IsSOP2(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 372–386

```
374 Объявляет — const FInstSOP2& SOP2 = *reinterpret_cast<const FInstSOP2*>(Code);
375 Объявляет — const bool bMatch = (SOP2.ID == SOP2Header);
376 Если (bMatch)
378   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::SOP2)
379   Если (SOP2.SSRC0 == Operand_Literal || SOP2.SSRC1 == Operand_Literal)
382     Операция — AdvanceAmount++
385 Возвращает bMatch
```

<a id="sym-962208"></a>

## IsSOPK

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 388 · function

```
bool IsSOPK(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 388–400

```
390 Объявляет — const FInstSOPK& SOPK = *reinterpret_cast<const FInstSOPK*>(Code);
391 Объявляет — const bool bMatch = (SOPK.ID == SOPKHeader);
392 Если (bMatch)
394   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::SOPK)
399 Возвращает bMatch
```

<a id="sym-962209"></a>

## IsSOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 402 · function

```
bool IsSOP1(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 402–416

```
404 Объявляет — const FInstSOP1& SOP1 = *reinterpret_cast<const FInstSOP1*>(Code);
405 Объявляет — const bool bMatch = (SOP1.ID == SOP1Header);
406 Если (bMatch)
408   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::SOP1)
409   Если (SOP1.SSRC0 == Operand_Literal)
412     Операция — AdvanceAmount++
415 Возвращает bMatch
```

<a id="sym-962210"></a>

## IsSOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 418 · function

```
bool IsSOPC(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 418–432

```
420 Объявляет — const FInstSOPC& SOPC = *reinterpret_cast<const FInstSOPC*>(Code);
421 Объявляет — const bool bMatch = (SOPC.ID == SOPCHeader);
422 Если (bMatch)
424   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::SOPC)
425   Если (SOPC.SSRC0 == Operand_Literal || SOPC.SSRC1 == Operand_Literal)
428     Операция — AdvanceAmount++
431 Возвращает bMatch
```

<a id="sym-962211"></a>

## IsSOPP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 434 · function

```
bool IsSOPP(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 434–443

```
436 Объявляет — const FInstSOPP& SOPP = *reinterpret_cast<const FInstSOPP*>(Code);
437 Объявляет — const bool bMatch = (SOPP.ID == SOPPHeader);
438 Если (bMatch)
440   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::SOPP)
442 Возвращает bMatch
```

<a id="sym-962212"></a>

## IsSMEM

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 445 · function

```
bool IsSMEM(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 445–454

```
447 Объявляет — const FInstSMEM& SMEM = *reinterpret_cast<const FInstSMEM*>(Code);
448 Объявляет — const bool bMatch = (SMEM.ID == SMEMHeader);
449 Если (bMatch)
451   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::SMEM)
453 Возвращает bMatch
```

<a id="sym-962213"></a>

## IsVOP2

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 456 · function

```
bool IsVOP2(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 456–469

```
458 Объявляет — const FInstVOP2& VOP2 = *reinterpret_cast<const FInstVOP2*>(Code);
459 Объявляет — const bool bMatch = (VOP2.ID == VOP2Header);
460 Если (bMatch)
462   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::VOP2)
463   Если (VOP2.SRC0 == Operand_DPP8 || VOP2.SRC0 == Operand_DPP8FI || VOP2.SRC0 == Operand_DPP16 || VOP2.SRC0 == Operand_SDWA || VOP2.SRC0 == Operand_Literal)
465     Операция — AdvanceAmount++
468 Возвращает bMatch
```

<a id="sym-962214"></a>

## IsVOP3

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 471 · function

```
bool IsVOP3(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 471–487

```
473 Объявляет — const FInstVOP3A& VOP3 = *reinterpret_cast<const FInstVOP3A*>(Code);
475 Объявляет — const bool bMatch = (VOP3.ID == VOP3Header);
476 Если (bMatch)
478   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::VOP3)
479   Если (VOP3.SRC0 == Operand_DPP8 || VOP3.SRC0 == Operand_DPP8FI || VOP3.SRC0 == Operand_DPP16 || VOP3.SRC0 == Operand_SDWA || VOP3.SRC0 == Operand_Literal || VOP3.SRC1 == Operand_DPP8 || VOP3.SRC1 == Operand_DPP8FI || VOP3.SRC1 == Operand_DPP16 || VOP3.SRC1 == Operand_SDWA || VOP3.SRC1 == Operand_Literal || VOP3.SRC2 == Operand_DPP8 || VOP3.SRC2 == Operand_DPP8FI || VOP3.SRC2 == Operand_DPP16 || VOP3.SRC2 == Operand_SDWA || VOP3.SRC2 == Operand_Literal)
483     Операция — AdvanceAmount++
486 Возвращает bMatch
```

<a id="sym-962215"></a>

## IsVOP1

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 489 · function

```
bool IsVOP1(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 489–502

```
491 Объявляет — const FInstVOP1& VOP1 = *reinterpret_cast<const FInstVOP1*>(Code);
492 Объявляет — const bool bMatch = (VOP1.ID == VOP1Header);
493 Если (bMatch)
495   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::VOP1)
496   Если (VOP1.SRC0 == Operand_DPP8 || VOP1.SRC0 == Operand_DPP8FI || VOP1.SRC0 == Operand_DPP16 || VOP1.SRC0 == Operand_SDWA || VOP1.SRC0 == Operand_Literal)
498     Операция — AdvanceAmount++
501 Возвращает bMatch
```

<a id="sym-962216"></a>

## IsVOPC

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 504 · function

```
bool IsVOPC(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 504–517

```
506 Объявляет — const FInstVOPC& VOPC = *reinterpret_cast<const FInstVOPC*>(Code);
507 Объявляет — const bool bMatch = (VOPC.ID == VOPCHeader);
508 Если (bMatch)
510   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::VOPC)
511   Если (VOPC.SRC0 == Operand_Literal || VOPC.SRC0 == Operand_SDWA)
513     Операция — AdvanceAmount++
516 Возвращает bMatch
```

<a id="sym-962217"></a>

## IsVOP3P

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 519 · function

```
bool IsVOP3P(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 519–528

```
521 Объявляет — const FInstVOP3P& VOP3P = *reinterpret_cast<const FInstVOP3P*>(Code);
522 Объявляет — const bool bMatch = (VOP3P.ID == VOP3PHeader);
523 Если (bMatch)
525   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::VOP3P)
527 Возвращает bMatch
```

<a id="sym-962218"></a>

## IsVINTERP

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 530 · function

```
bool IsVINTERP(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 530–539

```
532 Объявляет — const FInstVINTERP& VINTERP = *reinterpret_cast<const FInstVINTERP*>(Code);
533 Объявляет — const bool bMatch = (VINTERP.ID == VINTERPHeader);
534 Если (bMatch)
536   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::VINTERP)
538 Возвращает bMatch
```

<a id="sym-962219"></a>

## IsLDSGDS

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 541 · function

```
bool IsLDSGDS(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 541–550

```
543 Объявляет — const FInstLDSGDS& LDSGDS = *reinterpret_cast<const FInstLDSGDS*>(Code);
544 Объявляет — const bool bMatch = (LDSGDS.ID == LDSGDSHeader);
545 Если (bMatch)
547   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::LDSGDS)
549 Возвращает bMatch
```

<a id="sym-962220"></a>

## IsMUBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 552 · function

```
bool IsMUBUF(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 552–561

```
554 Объявляет — const FInstMUBUF& MUBUF = *reinterpret_cast<const FInstMUBUF*>(Code);
555 Объявляет — const bool bMatch = (MUBUF.ID == MUBUFHeader);
556 Если (bMatch)
558   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::MUBUF)
560 Возвращает bMatch
```

<a id="sym-962221"></a>

## IsMTBUF

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 563 · function

```
bool IsMTBUF(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 563–572

```
565 Объявляет — const FInstMTBUF& MTBUF = *reinterpret_cast<const FInstMTBUF*>(Code);
566 Объявляет — const bool bMatch = (MTBUF.ID == MTBUFHeader);
567 Если (bMatch)
569   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::MTBUF)
571 Возвращает bMatch
```

<a id="sym-962222"></a>

## IsMIMG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 574 · function

```
bool IsMIMG(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 574–584

```
576 Объявляет — const FInstMIMG& MIMG = *reinterpret_cast<const FInstMIMG*>(Code);
577 Объявляет — const bool bMatch = (MIMG.ID == MIMGHeader);
578 Если (bMatch)
580   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::MIMG)
581   Обновляет AdvanceAmount операцией += с MIMG.NSA
583 Возвращает bMatch
```

<a id="sym-962223"></a>

## IsEXPORT

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 586 · function

```
bool IsEXPORT(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 586–595

```
588 Объявляет — const FInstEXPORT& EXPORT = *reinterpret_cast<const FInstEXPORT*>(Code);
589 Объявляет — const bool bMatch = (EXPORT.ID == EXPORTHeader);
590 Если (bMatch)
592   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::EXPORT)
594 Возвращает bMatch
```

<a id="sym-962224"></a>

## IsFSG

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 597 · function

```
bool IsFSG(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 597–606

```
599 Объявляет — const FInstFSG& FSG = *reinterpret_cast<const FInstFSG*>(Code);
600 Объявляет — const bool bMatch = (FSG.ID == FSGHeader);
601 Если (bMatch)
603   Записывает в AdvanceAmount значение GetAdvanceAmount(EInstructionType::FSG)
605 Возвращает bMatch
```

<a id="sym-962225"></a>

## DecodeInstructionType

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 608 · function

```
EInstructionType DecodeInstructionType(const uint32 * Code,uint32 & AdvanceAmount)
```

AST · строки 608–629

```
610 Если (IsSOP1(Code, AdvanceAmount))
610   Возвращает EInstructionType::SOP1
611 Если (IsSOPC(Code, AdvanceAmount))
611   Возвращает EInstructionType::SOPC
612 Если (IsSOPP(Code, AdvanceAmount))
612   Возвращает EInstructionType::SOPP
613 Если (IsSMEM(Code, AdvanceAmount))
613   Возвращает EInstructionType::SMEM
614 Если (IsVOP1(Code, AdvanceAmount))
614   Возвращает EInstructionType::VOP1
615 Если (IsVOP3(Code, AdvanceAmount))
615   Возвращает EInstructionType::VOP3
616 Если (IsVOPC(Code, AdvanceAmount))
616   Возвращает EInstructionType::VOPC
617 Если (IsVINTERP(Code, AdvanceAmount))
617   Возвращает EInstructionType::VINTERP
618 Если (IsLDSGDS(Code, AdvanceAmount))
618   Возвращает EInstructionType::LDSGDS
619 Если (IsMUBUF(Code, AdvanceAmount))
619   Возвращает EInstructionType::MUBUF
620 Если (IsMTBUF(Code, AdvanceAmount))
620   Возвращает EInstructionType::MTBUF
621 Если (IsMIMG(Code, AdvanceAmount))
621   Возвращает EInstructionType::MIMG
622 Если (IsEXPORT(Code, AdvanceAmount))
622   Возвращает EInstructionType::EXPORT
623 Если (IsFSG(Code, AdvanceAmount))
623   Возвращает EInstructionType::FSG
624 Если (IsVOP3P(Code, AdvanceAmount))
624   Возвращает EInstructionType::VOP3P
625 Если (IsSOPK(Code, AdvanceAmount))
625   Возвращает EInstructionType::SOPK
626 Если (IsSOP2(Code, AdvanceAmount))
626   Возвращает EInstructionType::SOP2
627 Если (IsVOP2(Code, AdvanceAmount))
627   Возвращает EInstructionType::VOP2
628 Возвращает EInstructionType::UNKNOWN
```

<a id="sym-962226"></a>

## ToString

Source/Developer/ShaderCompilerCommon/Private/ISAParser/RDNA_Common.h, строка 631 · function

```
const char * ToString(EInstructionType Inst)
```

AST · строки 631–661

```
633 Операция — #define OP_TO_STRING_CASE(x) case EInstructionType::x: return #x
635 Выбор ветви — switch (Inst)
637   Вызывает OP_TO_STRING_CASE(SOP2)
638   Вызывает OP_TO_STRING_CASE(SOPK)
639   Вызывает OP_TO_STRING_CASE(SOP1)
640   Вызывает OP_TO_STRING_CASE(SOPC)
641   Вызывает OP_TO_STRING_CASE(SOPP)
642   Вызывает OP_TO_STRING_CASE(SMEM)
643   Вызывает OP_TO_STRING_CASE(VOP2)
644   Вызывает OP_TO_STRING_CASE(VOP1)
645   Вызывает OP_TO_STRING_CASE(VOP3)
646   Вызывает OP_TO_STRING_CASE(VOPC)
647   Вызывает OP_TO_STRING_CASE(VOP3P)
648   Вызывает OP_TO_STRING_CASE(VINTERP)
649   Вызывает OP_TO_STRING_CASE(LDSGDS)
650   Вызывает OP_TO_STRING_CASE(MUBUF)
651   Вызывает OP_TO_STRING_CASE(MTBUF)
652   Вызывает OP_TO_STRING_CASE(MIMG)
653   Вызывает OP_TO_STRING_CASE(EXPORT)
654   Вызывает OP_TO_STRING_CASE(FSG)
656   Ветка default
657     Возвращает "UNKNOWN"
660 Операция — #undef OP_TO_STRING_CASE
```

<a id="sym-962227"></a>

## UE::ShaderMinifier::SDCE::TMutableStringView::TMutableStringView

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCECommon.h, строка 22 · function

```
UE::ShaderMinifier::SDCE::TMutableStringView::TMutableStringView()
```

AST · строки 22–25

```
22 Инициализирует — : Begin(nullptr), Length(0)
23 Пустое тело функции.
```

<a id="sym-962228"></a>

## UE::ShaderMinifier::SDCE::TMutableStringView::TMutableStringView

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCECommon.h, строка 27 · function

```
UE::ShaderMinifier::SDCE::TMutableStringView::TMutableStringView(TString<T> & InView)
```

AST · строки 27–30

```
27 Инициализирует — : Begin(InView.GetCharArray().GetData()), Length(InView.Len())
28 Пустое тело функции.
```

<a id="sym-962229"></a>

## UE::ShaderMinifier::SDCE::TMutableStringView::TMutableStringView

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCECommon.h, строка 32 · function

```
UE::ShaderMinifier::SDCE::TMutableStringView::TMutableStringView(T * InBegin,int32 InLength)
```

AST · строки 32–35

```
32 Инициализирует — : Begin(InBegin), Length(InLength)
33 Пустое тело функции.
```

<a id="sym-962230"></a>

## UE::ShaderMinifier::SDCE::TMutableStringView::TMutableStringView

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCECommon.h, строка 37 · function

```
UE::ShaderMinifier::SDCE::TMutableStringView::TMutableStringView(T * InBegin)
```

AST · строки 37–40

```
37 Инициализирует — : TMutableStringView(InBegin, TCString<T>::Strlen(InBegin))
38 Пустое тело функции.
```

<a id="sym-962231"></a>

## UE::ShaderMinifier::SDCE::TMutableStringView::begin

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCECommon.h, строка 42 · function

```
T * UE::ShaderMinifier::SDCE::TMutableStringView::begin() const
```

AST · строки 42–42

```
42 Возвращает Begin
```

<a id="sym-962232"></a>

## UE::ShaderMinifier::SDCE::TMutableStringView::end

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCECommon.h, строка 43 · function

```
T * UE::ShaderMinifier::SDCE::TMutableStringView::end() const
```

AST · строки 43–43

```
43 Возвращает Begin + Length
```

<a id="sym-962233"></a>

## UE::ShaderMinifier::SDCE::FContext::FContext

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 22 · function

```
UE::ShaderMinifier::SDCE::FContext::FContext(const TConstArrayView<FParseConstViewType> & DCESymbols)
```

AST · строки 22–29

```
22 Инициализирует — : SemanticCtx(SymbolCtx)
25 Перебор — for (FParseConstViewType SymbolicDceStructName : DCESymbols)
27   Вызывает TaggedTypes.Add(FConstSmallStringView::Text(SymbolicDceStructName.begin(), SymbolicDceStructName.Len()))
```

<a id="sym-962234"></a>

## UE::ShaderMinifier::SDCE::FContext::Analyze

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 34 · function

```
void UE::ShaderMinifier::SDCE::FContext::Analyze(const FParseViewType & Code)
```

Передаёт управление Parser.ParseCode с аргументами Code, *this. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает Parser.ParseCode(Code, *this)
```

<a id="sym-962235"></a>

## UE::ShaderMinifier::SDCE::FContext::MinifyInPlace

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 43 · function

```
void UE::ShaderMinifier::SDCE::FContext::MinifyInPlace()
```

AST · строки 43–115

```
46 Вызывает SymbolCtx.StoreSites.Sort([](const FMemberStoreSite& A, const FMemberStoreSite& B) { return A.AssignmentSite.Begin < B.AssignmentSite.Begin; })
58 Цикл — for (;;)
60   Объявляет — bool bMutatedRealizedLoad = false;
63   Перебор — for (FMemberStoreSite& StoreSite : SymbolCtx.StoreSites)
65     Вызывает check(StoreSite.AddressSymbol->bTagged)
68     Если (StoreSite.bVisited || StoreSite.AddressSymbol->Variable.RealizedLoadCount > 0)
70       Переходит к следующей итерации — continue;
74     Записывает в StoreSite.bVisited значение true
78     Записывает в StoreSite.bIsResolvedToComplex значение SymbolCtx.ComplexBaseSet.Contains(StoreSite.AddressSymbol->ID)
79     Если (StoreSite.bIsResolvedToComplex)
81       Переходит к следующей итерации — continue;
85     Вызывает SemanticCtx.RemoveRealizedLoads(StoreSite.ValueSpan)
86     Записывает в bMutatedRealizedLoad значение true
89   Если (!bMutatedRealizedLoad)
91     Выходит из ближайшего цикла или switch — break;
96 Перебор — for (const FMemberStoreSite& StoreSite : SymbolCtx.StoreSites)
98   Вызывает check(StoreSite.AddressSymbol->bTagged)
101   Если (StoreSite.AddressSymbol->Variable.RealizedLoadCount > 0 || StoreSite.bIsResolvedToComplex)
103     Переходит к следующей итерации — continue;
107   Цикл — for (int32 i = 0; i < StoreSite.AssignmentSite.Length; i++)
109     Если (StoreSite.AssignmentSite.Begin[i] != '\n')
111       Записывает в StoreSite.AssignmentSite.Begin[i] значение ' '
```

<a id="sym-962236"></a>

## UE::ShaderMinifier::SDCE::FContext::MinifyInPlace::__anon99282a560102

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 47 · function

```
UE::ShaderMinifier::SDCE::FContext::MinifyInPlace::__anon99282a560102(const FMemberStoreSite& A, const FMemberStoreSite& B)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Возвращает A.AssignmentSite.Begin < B.AssignmentSite.Begin
```

<a id="sym-962237"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitStructPrologue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 119 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitStructPrologue(const FSmallStringView & ID)
```

AST · строки 119–146

```
122 Объявляет — FSymbolScope& Scope = SymbolCtx.SymbolStack.Emplace_GetRef();
125 Объявляет — const bool bTagged = TaggedTypes.Contains(ID);
127 Ветка препроцессора — #if UE_SHADER_SDCE_LOG_STRUCTURAL
128   Вызывает UE_LOGF(LogTemp, Error, ">> ENTER %s", *FParseStringType::ConstructFromPtrSize(ID.Begin, ID.Length))
131 Ветка препроцессора — #if UE_SHADER_SDCE_TAGGED_ONLY
132   Если (!bTagged)
134     Завершает вызов без значения
139 Объявляет — FSymbol* Symbol = SymbolCtx.CreateSymbol(ESymbolKind::Composite);
140 Записывает в Symbol->ID значение ID
141 Записывает в Symbol->bTagged значение bTagged
142 Записывает в Scope.Composite значение Symbol
145 Вызывает SymbolCtx.SymbolStack[SymbolCtx.SymbolStack.Num() - 2].Symbols.Add(ID, Symbol)
```

<a id="sym-962238"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitStructEpilogue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 148 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitStructEpilogue()
```

Передаёт управление SymbolCtx.SymbolStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает SymbolCtx.SymbolStack.Pop()
```

<a id="sym-962239"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitFunctionPrologue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 155 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitFunctionPrologue()
```

AST · строки 155–167

```
158 Вызывает SymbolCtx.SymbolStack.Emplace()
160 Ветка препроцессора — #if UE_SHADER_SDCE_LOG_STRUCTURAL
161   Объявляет — FSmallStringView ID = SemanticCtx.GetOp(SemanticCtx.OpCount() - 1).ID;
162   Вызывает UE_LOGF(LogTemp, Error, ">> ENTER %s", *FParseStringType::ConstructFromPtrSize(ID.Begin, ID.Length))
166 Вызывает SemanticCtx.Empty()
```

<a id="sym-962240"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitFunctionEpilogue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 169 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitFunctionEpilogue()
```

Передаёт управление SymbolCtx.SymbolStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает SymbolCtx.SymbolStack.Pop()
```

<a id="sym-962241"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitDeclaration

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 176 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitDeclaration()
```

AST · строки 176–181

```
178 Объявляет — FSemanticOp& Node = SemanticCtx.PushOp();
179 Записывает в Node.Type значение ESemanticOp::Declare
180 Записывает в Node.Precedence значение EPrecedence::Declare
```

<a id="sym-962242"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitDrain

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 183 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitDrain(EPrecedence Precedence,const TCHAR * DebugReason)
```

AST · строки 183–190

```
185 Объявляет — FSemanticOp& DrainNode = SemanticCtx.PushOp();
186 Записывает в DrainNode.Type значение ESemanticOp::Drain
187 Записывает в DrainNode.Precedence значение Precedence
188 Записывает в DrainNode.Drain.Count значение 1
189 Записывает в DrainNode.Drain.DebugReason значение DebugReason
```

<a id="sym-962243"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitType

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 192 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitType(const FSmallStringView & Type)
```

AST · строки 192–198

```
194 Объявляет — FSemanticOp& Node = SemanticCtx.PushOp();
195 Записывает в Node.Type значение ESemanticOp::Type
196 Записывает в Node.Precedence значение EPrecedence::Primary
197 Записывает в Node.ID значение Type
```

<a id="sym-962244"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitAlias

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 200 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitAlias()
```

AST · строки 200–211

```
202 Объявляет — FSymbolScope& Scope = SymbolCtx.SymbolStack.Last();
204 Ветка препроцессора — #if 0
206   Если (FSymbol* Symbol = FindSymbol(Type.ID, ESymbolKind::Composite))
208     Вызывает Scope.Symbols.Add(ID.ID, Symbol)
```

<a id="sym-962245"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitFramePrologue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 213 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitFramePrologue()
```

AST · строки 213–217

```
215 Объявляет — FSemanticOp& Node = SemanticCtx.PushOp();
216 Записывает в Node.Type значение ESemanticOp::FramePrologue
```

<a id="sym-962246"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitFrameEpilogue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 219 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitFrameEpilogue()
```

AST · строки 219–223

```
221 Объявляет — FSemanticOp& Node = SemanticCtx.PushOp();
222 Записывает в Node.Type значение ESemanticOp::FrameEpilogue
```

<a id="sym-962247"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitAggregateComposite

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 225 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitAggregateComposite()
```

AST · строки 225–231

```
227 Объявляет — FSemanticOp& Node = SemanticCtx.PushOp();
228 Записывает в Node.Type значение ESemanticOp::ID
229 Записывает в Node.Precedence значение EPrecedence::Primary
230 Записывает в Node.ID значение FSmallStringView{}
```

<a id="sym-962248"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitPrimaryMemberAccess

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 233 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitPrimaryMemberAccess(const FSmallStringView & ID)
```

AST · строки 233–243

```
235 Объявляет — FSemanticOp& NodeAccess = SemanticCtx.PushOp();
236 Записывает в NodeAccess.Type значение ESemanticOp::Access
237 Записывает в NodeAccess.Precedence значение EPrecedence::Access
239 Объявляет — FSemanticOp& Node = SemanticCtx.PushOp();
240 Записывает в Node.Type значение ESemanticOp::ID
241 Записывает в Node.Precedence значение EPrecedence::Primary
242 Записывает в Node.ID значение ID
```

<a id="sym-962249"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitPrimaryID

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 245 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitPrimaryID(const FSmallStringView & ID)
```

AST · строки 245–251

```
247 Объявляет — FSemanticOp& Node = SemanticCtx.PushOp();
248 Записывает в Node.Type значение ESemanticOp::ID
249 Записывает в Node.Precedence значение EPrecedence::Primary
250 Записывает в Node.ID значение ID
```

<a id="sym-962250"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitComplexID

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 253 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitComplexID(const FSmallStringView & ID)
```

Передаёт управление SymbolCtx.AddComplexAccessor с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 253–257

```
256 Вызывает SymbolCtx.AddComplexAccessor(ID)
```

<a id="sym-962251"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitBinary

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 259 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitBinary(FToken Op)
```

AST · строки 259–265

```
261 Объявляет — FSemanticOp& Node = SemanticCtx.PushOp();
262 Записывает в Node.Type значение ESemanticOp::Binary
263 Записывает в Node.Precedence значение Op.Type == ETokenType::BinaryEq ? EPrecedence::BinaryAssign : EPrecedence::BinaryGeneric
264 Записывает в Node.Binary.Op значение Op
```

<a id="sym-962252"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitStatementPrologue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 269 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitStatementPrologue(FParseCharType * Cursor)
```

AST · строки 269–275

```
271 Записывает в CurrentStatementPrologueCursor значение Cursor
274 Вызывает SemanticCtx.Empty()
```

<a id="sym-962253"></a>

## UE::ShaderMinifier::SDCE::FContext::VisitStatementEpilogue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEContext.h, строка 277 · function

```
void UE::ShaderMinifier::SDCE::FContext::VisitStatementEpilogue(FParseCharType * Cursor)
```

AST · строки 277–296

```
279 Ветка препроцессора — #if UE_BUILD_DEBUG
281   Объявляет — static uint32 DebugCounter = 0;
282   Операция — ++DebugCounter
286 Вызывает SemanticCtx.Evaluate( FParseViewType( CurrentStatementPrologueCursor, Cursor - CurrentStatementPrologueCursor ) )
293 Ветка препроцессора — #if UE_SHADER_SDCE_LOG_ALL
294   Вызывает UE_LOGF(LogTemp, Error, "End of statement")
```

<a id="sym-962254"></a>

## UE::ShaderMinifier::SDCE::TOpBuffer::EmplaceUninitialized

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEOpBuffer.h, строка 12 · function

```
T & UE::ShaderMinifier::SDCE::TOpBuffer::EmplaceUninitialized()
```

Границы Ctags · строки 12–28

```
14 Объявляет — int32 ChunkIndex = Count / ChunkSize;
15 Объявляет — int32 OpIndex = Count % ChunkSize;
17 Если (!Chunks.IsValidIndex(ChunkIndex))
19   Цикл — for (int32 i = Chunks.Num(); i <= ChunkIndex; i++)
21     Вызывает Chunks.Add(static_cast<Chunk*>(FMemStack::Get().Alloc(sizeof(Chunk), alignof(Chunk))))
25 Объявляет — T& Op = Chunks[ChunkIndex]->Ops[OpIndex];
26 Операция — Count++
27 Возвращает Op
```

<a id="sym-962255"></a>

## UE::ShaderMinifier::SDCE::TOpBuffer::Add

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEOpBuffer.h, строка 31 · function

```
void UE::ShaderMinifier::SDCE::TOpBuffer::Add(const T & Value)
```

AST · строки 31–34

```
33 Операция — new (&EmplaceUninitialized()) T(Value)
```

<a id="sym-962256"></a>

## UE::ShaderMinifier::SDCE::TOpBuffer::operator []

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEOpBuffer.h, строка 37 · function

```
const T & UE::ShaderMinifier::SDCE::TOpBuffer::operator [](int32 Index) const
```

Границы Ctags · строки 37–42

```
39 Объявляет — int32 ChunkIndex = Index / ChunkSize;
40 Объявляет — int32 OpIndex = Index % ChunkSize;
41 Возвращает Chunks[ChunkIndex]->Ops[OpIndex]
```

<a id="sym-962257"></a>

## UE::ShaderMinifier::SDCE::TOpBuffer::operator []

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEOpBuffer.h, строка 45 · function

```
T & UE::ShaderMinifier::SDCE::TOpBuffer::operator [](int32 Index)
```

Границы Ctags · строки 45–50

```
47 Объявляет — int32 ChunkIndex = Index / ChunkSize;
48 Объявляет — int32 OpIndex = Index % ChunkSize;
49 Возвращает Chunks[ChunkIndex]->Ops[OpIndex]
```

<a id="sym-962258"></a>

## UE::ShaderMinifier::SDCE::TOpBuffer::IsEmpty

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEOpBuffer.h, строка 53 · function

```
bool UE::ShaderMinifier::SDCE::TOpBuffer::IsEmpty() const
```

Результат определяет оператор == для левого операнда Count и правого операнда 0.

AST · строки 53–56

```
55 Возвращает Count == 0
```

<a id="sym-962259"></a>

## UE::ShaderMinifier::SDCE::TOpBuffer::SetNumNoAlloc

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEOpBuffer.h, строка 59 · function

```
void UE::ShaderMinifier::SDCE::TOpBuffer::SetNumNoAlloc(int32 InCount)
```

AST · строки 59–63

```
61 Вызывает check(InCount >= 0 && InCount <= static_cast<int32>(Chunks.Num() * ChunkSize))
62 Записывает в Count значение InCount
```

<a id="sym-962260"></a>

## UE::ShaderMinifier::SDCE::TOpBuffer::Empty

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEOpBuffer.h, строка 66 · function

```
void UE::ShaderMinifier::SDCE::TOpBuffer::Empty()
```

Выполняет присваивание Count из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в Count значение 0
```

<a id="sym-962261"></a>

## UE::ShaderMinifier::SDCE::TOpBuffer::Num

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEOpBuffer.h, строка 72 · function

```
int32 UE::ShaderMinifier::SDCE::TOpBuffer::Num() const
```

AST · строки 72–75

```
74 Возвращает Count
```

<a id="sym-962262"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::FSemanticContext

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 60 · function

```
UE::ShaderMinifier::SDCE::FSemanticContext::FSemanticContext(FSymbolContext & SymCtx)
```

AST · строки 60–63

```
60 Инициализирует — : SymCtx(SymCtx)
61 Пустое тело функции.
```

<a id="sym-962263"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::Empty

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 66 · function

```
void UE::ShaderMinifier::SDCE::FSemanticContext::Empty()
```

Передаёт управление OpBuffer.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает OpBuffer.Empty()
```

<a id="sym-962264"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::PushOp

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 72 · function

```
FSemanticOp & UE::ShaderMinifier::SDCE::FSemanticContext::PushOp()
```

Возвращает результат OpBuffer.EmplaceUninitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–75

```
74 Возвращает OpBuffer.EmplaceUninitialized()
```

<a id="sym-962265"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::GetOp

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 77 · function

```
const FSemanticOp & UE::ShaderMinifier::SDCE::FSemanticContext::GetOp(int32 Index) const
```

Возвращает результат индексирования OpBuffer значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа OpBuffer.

Границы Ctags · строки 77–80

```
79 Возвращает OpBuffer[Index]
```

<a id="sym-962266"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::OpCount

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 82 · function

```
int32 UE::ShaderMinifier::SDCE::FSemanticContext::OpCount() const
```

Возвращает результат OpBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает OpBuffer.Num()
```

<a id="sym-962267"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::Evaluate

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 88 · function

```
void UE::ShaderMinifier::SDCE::FSemanticContext::Evaluate(const FParseViewType & StatementRegion)
```

AST · строки 88–219

```
90 Записывает в CurrentStatementRegion значение StatementRegion
93 Если (OpBuffer.IsEmpty())
95   Завершает вызов без значения
98 Объявляет — const int32 ValueHistoryBegin = ValueHistory.Num();
101 Цикл — for (int32 OpIndex = 0; OpIndex < OpBuffer.Num(); OpIndex++)
103   Объявляет — const FSemanticOp& Buffer = OpBuffer[OpIndex];
104   Выбор ветви — switch (Buffer.Type)
106     Ветка ESemanticOp::ID
108       Объявляет — FStackValue Value;
109       Записывает в Value.ID значение Buffer.ID
110       Записывает в Value.Span значение FValueSpan(ValueHistory.Num(), ValueHistory.Num() + 1)
111       Вызывает PushValue(Value)
112       Выходит из ближайшего цикла или switch — break;
114     Ветка ESemanticOp::Type
116       Объявляет — FStackValue Value;
117       Записывает в Value.ID значение Buffer.ID
118       Записывает в Value.Span значение FValueSpan(ValueHistory.Num(), ValueHistory.Num() + 1)
119       Вызывает PushValue(Value)
120       Выходит из ближайшего цикла или switch — break;
122     Ветка ESemanticOp::Access
124       Объявляет — FReduceOp Op;
125       Записывает в Op.Type значение ESemanticOp::Access
126       Записывает в Op.Precedence значение EPrecedence::Access
127       Вызывает PushOp(Op)
128       Выходит из ближайшего цикла или switch — break;
130     Ветка ESemanticOp::Binary
132       Объявляет — FReduceOp Op;
133       Записывает в Op.Type значение ESemanticOp::Binary
134       Записывает в Op.Precedence значение Buffer.Precedence
135       Записывает в Op.Binary.Op значение Buffer.Binary.Op
136       Вызывает PushOp(Op)
137       Выходит из ближайшего цикла или switch — break;
139     Ветка ESemanticOp::Declare
141       Объявляет — FReduceOp Op;
142       Записывает в Op.Type значение ESemanticOp::Declare
143       Записывает в Op.Precedence значение EPrecedence::Declare
144       Вызывает PushOp(Op)
145       Выходит из ближайшего цикла или switch — break;
147     Ветка ESemanticOp::Drain
149       Объявляет — FReduceOp Op;
150       Записывает в Op.Type значение ESemanticOp::Drain
151       Записывает в Op.Precedence значение Buffer.Precedence
152       Записывает в Op.Drain.Count значение Buffer.Drain.Count
153       Вызывает PushOp(Op)
154       Выходит из ближайшего цикла или switch — break;
156     Ветка ESemanticOp::FramePrologue
158       Объявляет — FFrameHead Head;
159       Записывает в Head.OpHead значение OpStack.Num()
160       Записывает в Head.ValueHead значение ValueStack.Num()
161       Вызывает FrameStack.Add(Head)
162       Выходит из ближайшего цикла или switch — break;
164     Ветка ESemanticOp::FrameEpilogue
166       Объявляет — FFrameHead Head = FrameStack.Pop();
169       Объявляет — int32 PendingOps = OpStack.Num() - Head.OpHead;
170       Вызывает check(PendingOps >= 0)
173       Цикл — for (int32 i = 0; i < PendingOps; i++)
175         Вызывает Reduce()
178       Вызывает check(OpStack.Num() == Head.OpHead)
179       Выходит из ближайшего цикла или switch — break;
185 Цикл с условием — while (!OpStack.IsEmpty())
187   Вызывает Reduce()
191 Цикл — for (int32 i = ValueHistoryBegin; i < ValueHistory.Num(); i++)
193   Объявляет — const FStackValue& Value = ValueHistory[i];
194   Если (!Value.bIsReadSite)
196     Переходит к следующей итерации — continue;
200   Если (Value.Symbol && Value.Symbol->Kind == ESymbolKind::Variable)
202     Операция — Value.Symbol->Variable.RealizedLoadCount++
208 Вызывает check(ValueStack.Num() <= 1)
211 Вызывает OpBuffer.Empty()
212 Вызывает ValueStack.Empty()
213 Вызывает OpStack.Empty()
214 Вызывает FrameStack.Empty()
216 Ветка препроцессора — #if UE_SHADER_SDCE_LOG_ALL
217   Вызывает UE_LOGF(LogTemp, Error, "End of statement")
```

<a id="sym-962268"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::RemoveRealizedLoads

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 222 · function

```
void UE::ShaderMinifier::SDCE::FSemanticContext::RemoveRealizedLoads(const FValueSpan & Span)
```

AST · строки 222–238

```
224 Цикл — for (int32 i = Span.Begin; i < Span.End; i++)
226   Объявляет — FStackValue& Value = ValueHistory[i];
227   Если (!Value.bIsReadSite)
229     Переходит к следующей итерации — continue;
233   Если (Value.Symbol && Value.Symbol->Kind == ESymbolKind::Variable)
235     Операция — Value.Symbol->Variable.RealizedLoadCount--
```

<a id="sym-962269"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::Reduce

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 266 · function

```
void UE::ShaderMinifier::SDCE::FSemanticContext::Reduce()
```

AST · строки 266–489

```
268 Объявляет — FReduceOp Op = OpStack.Pop();
269 Выбор ветви — switch (Op.Type)
271   Ветка default
273     Вызывает checkNoEntry()
275   Ветка ESemanticOp::Access
278     Объявляет — FStackValue RHS = ValueStack.Pop();
279     Объявляет — FStackValue LHS = ValueStack.Pop();
282     Объявляет — FSymbol* LHSSymbol = ResolveValueSymbol(LHS);
283     Если (!LHSSymbol)
285       Ветка препроцессора — #if UE_SHADER_SDCE_LOG_COMPLEX
286         Вызывает UE_LOGF(LogTemp, Error, "LHS Complex: Failed to resolve")
290       Вызывает PushUnresolvedValue(LHS.Span | RHS.Span)
291       Вызывает SymCtx.AddComplexAccessor(RHS.ID)
292       Выходит из ближайшего цикла или switch — break;
296     Если (LHSSymbol->Kind == ESymbolKind::Variable)
299       Если (LHSSymbol->bTagged)
302         Операция — LHSSymbol->Variable.RealizedLoadCount++
306       Записывает в LHSSymbol значение LHSSymbol->Variable.Type
307       Если (!LHSSymbol)
309         Ветка препроцессора — #if UE_SHADER_SDCE_LOG_COMPLEX
310           Вызывает UE_LOGF(LogTemp, Error, "LHS Complex: Failed to resolve variable type")
313         Вызывает PushUnresolvedValue(LHS.Span | RHS.Span)
314         Вызывает SymCtx.AddComplexAccessor(RHS.ID)
315         Выходит из ближайшего цикла или switch — break;
320     Объявляет — FSymbol* ContainedSymbol = SymCtx.LinearCompositeFindSymbol(LHSSymbol, RHS.ID);
323     Объявляет — FStackValue Value;
324     Записывает в Value.Symbol значение ContainedSymbol
325     Записывает в Value.Span значение FValueSpan(ValueHistory.Num(), ValueHistory.Num() + 1)
326     Записывает в Value.Span значение LHS.Span | Value.Span
327     Записывает в Value.bIsReadSite значение true
328     Вызывает PushValue(Value)
330     Ветка препроцессора — #if UE_SHADER_SDCE_LOG_ALL
331       Если (LHSSymbol && ContainedSymbol)
333         Вызывает UE_LOGF(LogTemp, Error, "Access %s . %s", *FParseStringType::ConstructFromPtrSize(LHSSymbol->ID.Begin, LHSSymbol->ID.Length), *FParseStringType::ConstructFromPtrSize(ContainedSymbol->ID.Begin, ContainedSymbol->ID.Length))
337     Выходит из ближайшего цикла или switch — break;
339   Ветка ESemanticOp::Binary
341     Объявляет — FStackValue RHS = ValueStack.Pop();
342     Объявляет — FStackValue LHS = ValueStack.Pop();
345     Объявляет — FSymbol* LHSSymbol = ResolveValueSymbol(LHS);
346     Объявляет — FSymbol* RHSSymbol = ResolveValueSymbolReadSite(RHS);
349     Если (Op.Binary.Op.Type != ETokenType::BinaryEq)
351       Вызывает PushUnresolvedValue(LHS.Span | RHS.Span)
352       Выходит из ближайшего цикла или switch — break;
356     Если (LHSSymbol)
359       Если (!LHSSymbol->bTagged)
361         Вызывает PushUnresolvedValue(LHS.Span | RHS.Span)
362         Выходит из ближайшего цикла или switch — break;
367       Если (IsTrivialNonCompoundAssignment())
369         Объявляет — FMemberStoreSite& Site = SymCtx.StoreSites.Emplace_GetRef();
370         Записывает в Site.AddressSymbol значение LHSSymbol
371         Записывает в Site.ValueSymbol значение RHSSymbol
372         Записывает в Site.AddressSpan значение LHS.Span
373         Записывает в Site.ValueSpan значение RHS.Span
374         Записывает в Site.AssignmentSite.Begin значение CurrentStatementRegion.Begin
375         Записывает в Site.AssignmentSite.Length значение static_cast<uint16_t>(CurrentStatementRegion.Length)
379     Ветка препроцессора — #if UE_SHADER_SDCE_LOG_ALL
380       Если (LHSSymbol && RHSSymbol)
382         Вызывает UE_LOGF(LogTemp, Error, "BINARY %s = %s", *FParseStringType::ConstructFromPtrSize(LHSSymbol->ID.Begin, LHSSymbol->ID.Length), *FParseStringType::ConstructFromPtrSize(RHS.ID.Begin, RHS.ID.Length))
388     Цикл — for (int32 i = LHS.Span.Begin; i < LHS.Span.End; i++)
390       Объявляет — FStackValue& Value = ValueHistory[i];
391       Записывает в Value.bIsReadSite значение false
395     Записывает в LHS.bIsReadSite значение false
398     Вызывает PushValue(LHS)
399     Выходит из ближайшего цикла или switch — break;
401   Ветка ESemanticOp::Declare
403     Объявляет — FSymbolScope& Scope = SymCtx.SymbolStack.Last();
406     Объявляет — FStackValue ID = ValueStack.Pop();
407     Объявляет — FStackValue Type = ValueStack.Pop();
410     Объявляет — FSymbol* TypeSymbol = SymCtx.FindSymbol(Type.ID);
414     Объявляет — bool bTagged = false;
415     Если (Scope.Composite)
417       Обновляет bTagged операцией |= с Scope.Composite->bTagged
419       Если (TypeSymbol)
421         Обновляет bTagged операцией |= с TypeSymbol->bTagged
425     Ветка препроцессора — #if UE_SHADER_SDCE_TAGGED_ONLY
426       Если (!bTagged)
428         Вызывает PushUnresolvedValue()
429         Выходит из ближайшего цикла или switch — break;
434     Объявляет — FSymbol* Symbol = SymCtx.CreateSymbol(ESymbolKind::Variable);
435     Записывает в Symbol->ID значение ID.ID
436     Записывает в Symbol->Variable.Type значение TypeSymbol
437     Записывает в Symbol->bTagged значение bTagged
440     Если (Scope.Composite)
442       Вызывает Scope.Composite->Composite.ContainedSymbols.Add(Symbol)
446     Вызывает Scope.Symbols.Add(ID.ID, Symbol)
448     Ветка препроцессора — #if UE_SHADER_SDCE_LOG_ALL
449       Вызывает UE_LOGF(LogTemp, Error, "DECLARE %s %s", *FParseStringType::ConstructFromPtrSize(Type.ID.Begin, Type.ID.Length), *FParseStringType::ConstructFromPtrSize(ID.ID.Begin, ID.ID.Length))
452     Объявляет — FStackValue Value;
453     Записывает в Value.Symbol значение Symbol
454     Записывает в Value.Span значение FValueSpan(ValueHistory.Num(), ValueHistory.Num() + 1)
455     Вызывает PushValue(Value)
456     Выходит из ближайшего цикла или switch — break;
458   Ветка ESemanticOp::Drain
460     Объявляет — FValueSpan Span;
463     Цикл — for (int32 i = 0; i < Op.Drain.Count; i++)
465       Объявляет — FStackValue Value = ValueStack.Pop();
468       Вызывает ResolveValueSymbolReadSite(Value)
471       Если (i == 0)
473         Записывает в Span значение Value.Span
475       Иначе
477         Обновляет Span операцией |= с Value.Span
482     Если (!ValueStack.IsEmpty())
484       Обновляет ValueStack.Last().Span операцией |= с Span
486     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962270"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::PushOp

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 492 · function

```
void UE::ShaderMinifier::SDCE::FSemanticContext::PushOp(const FReduceOp & Op)
```

AST · строки 492–513

```
495 Объявляет — int32 FrameBoundary = !FrameStack.IsEmpty() ? FrameStack.Last().OpHead : 0;
498 Цикл с условием — while (!OpStack.IsEmpty() && OpStack.Num() > FrameBoundary)
500   Объявляет — FReduceOp& Last = OpStack.Last();
504   Если (Last.Precedence > Op.Precedence)
506     Выходит из ближайшего цикла или switch — break;
509   Вызывает Reduce()
512 Вызывает OpStack.Add(Op)
```

<a id="sym-962271"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::IsTrivialNonCompoundAssignment

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 516 · function

```
bool UE::ShaderMinifier::SDCE::FSemanticContext::IsTrivialNonCompoundAssignment()
```

AST · строки 516–562

```
518 Объявляет — int32 BaseFrameAssignments = 0;
519 Объявляет — int32 FrameCounter = 0;
521 Цикл — for (int32 OpIndex = 0; OpIndex < OpBuffer.Num(); OpIndex++)
523   Объявляет — const FSemanticOp& Buffer = OpBuffer[OpIndex];
526   Выбор ветви — switch (Buffer.Type)
528     Ветка default
530       Выходит из ближайшего цикла или switch — break;
532     Ветка ESemanticOp::FramePrologue
534       Операция — FrameCounter++
535       Переходит к следующей итерации — continue;
537     Ветка ESemanticOp::FrameEpilogue
539       Операция — FrameCounter--
540       Переходит к следующей итерации — continue;
545   Если (FrameCounter > 0)
547     Переходит к следующей итерации — continue;
551   Если (Buffer.Precedence > EPrecedence::BinaryAssign)
553     Возвращает false
557   Обновляет BaseFrameAssignments операцией += с (Buffer.Precedence == EPrecedence::BinaryAssign)
561 Возвращает BaseFrameAssignments == 1
```

<a id="sym-962272"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::ResolveValueSymbol

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 589 · function

```
FSymbol * UE::ShaderMinifier::SDCE::FSemanticContext::ResolveValueSymbol(const FStackValue & Value) const
```

AST · строки 589–602

```
591 Если (Value.Symbol)
593   Возвращает Value.Symbol
596 Если (Value.ID.Begin)
598   Возвращает SymCtx.FindSymbol(Value.ID)
601 Возвращает nullptr
```

<a id="sym-962273"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::ResolveValueSymbolReadSite

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 605 · function

```
FSymbol * UE::ShaderMinifier::SDCE::FSemanticContext::ResolveValueSymbolReadSite(const FStackValue & Value)
```

AST · строки 605–629

```
607 Если (Value.Symbol)
609   Возвращает Value.Symbol
612 Если (Value.ID.Begin)
614   Объявляет — auto Symbol = SymCtx.FindSymbol(Value.ID);
616   Если (Symbol)
618     Вызывает ValueHistory.Add(FStackValue { .Symbol = Symbol, .Span = Value.Span, .bIsReadSite = true })
625   Возвращает Symbol
628 Возвращает nullptr
```

<a id="sym-962274"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::PushValue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 632 · function

```
void UE::ShaderMinifier::SDCE::FSemanticContext::PushValue(const FStackValue & Value)
```

AST · строки 632–636

```
634 Вызывает ValueStack.Add(Value)
635 Вызывает ValueHistory.Add(Value)
```

<a id="sym-962275"></a>

## UE::ShaderMinifier::SDCE::FSemanticContext::PushUnresolvedValue

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESemanticContext.h, строка 639 · function

```
void UE::ShaderMinifier::SDCE::FSemanticContext::PushUnresolvedValue(const FValueSpan & Span)
```

Передаёт управление PushValue с аргументами FStackValue { .Span = Span }. Сам вызов записан как отдельная инструкция.

AST · строки 639–644

```
641 Вызывает PushValue(FStackValue { .Span = Span })
```

<a id="sym-962276"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::FShallowParser

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 30 · function

```
UE::ShaderMinifier::SDCE::FShallowParser::FShallowParser()
```

AST · строки 30–81

```
34 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("texture")))
35 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture1D")))
36 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture1DArray")))
37 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture1D_Array")))
38 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture2D")))
39 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture2DArray")))
40 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture2D_Array")))
41 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture2DMS")))
42 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("MS_Texture2D")))
43 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture2DMSArray")))
44 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("MS_Texture2D_Array")))
45 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Texture3D")))
46 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("TextureCube")))
47 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("TextureCubeArray")))
48 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("TextureCube_Array")))
49 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("Buffer")))
50 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("DataBuffer")))
51 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("AppendStructuredBuffer")))
52 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("AppendRegularBuffer")))
53 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("ByteAddressBuffer")))
54 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("ByteBuffer")))
55 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("ConsumeStructuredBuffer")))
56 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("ConsumeRegularBuffer")))
57 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RWBuffer")))
58 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RW_DataBuffer")))
59 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RWByteAddressBuffer")))
60 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RW_ByteBuffer")))
61 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RWStructuredBuffer")))
62 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RW_RegularBuffer")))
63 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RWTexture1D")))
64 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RW_Texture1D")))
65 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RWTexture1DArray")))
66 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RW_Texture1D_Array")))
67 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RWTexture2D")))
68 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RW_Texture2D")))
69 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RWTexture2DArray")))
70 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RW_Texture2D_Array")))
71 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RasterizerOrderedTexture2D")))
72 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RWTexture3D")))
73 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RW_Texture3D")))
74 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("StructuredBuffer")))
75 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RegularBuffer")))
76 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("ConstantBuffer")))
77 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("RaytracingAccelerationStructure")))
78 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("TriangleStream")))
79 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("ConstantBuffer")))
80 Вызывает TemplatedTypes.Add(FConstSmallStringView::Text(TEXT("vector")))
```

<a id="sym-962277"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseCode

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 87 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseCode(const FParseViewType & Code,T && Visitor)
```

AST · строки 87–192

```
90 Ветка препроцессора — #if 0
91   Записывает в Type значение ECodeChunkType::Function
92   Записывает в Code значение R"()"
96 Объявляет — FShallowTokenizer Tk;
97 Записывает в Tk.Begin значение Code.Begin
98 Записывает в Tk.End значение Code.Begin + Code.Length
99 Вызывает Tk.Next()
102 Цикл с условием — while (!Tk.IsEOS())
104   Вызывает ParseStatement(Tk)
108 Цикл — for (int32 i = 0; i < OpBuffer.Num(); i++)
110   Объявляет — const FVisitOp& Op = OpBuffer[i];
111   Выбор ветви — switch (Op.Type)
113     Ветка default
115       Вызывает checkNoEntry()
116       Выходит из ближайшего цикла или switch — break;
118     Ветка EVisitOp::ID
119       Вызывает Visitor.VisitPrimaryID(Op.ID)
120       Выходит из ближайшего цикла или switch — break;
122     Ветка EVisitOp::ComplexID
123       Вызывает Visitor.VisitComplexID(Op.ID)
124       Выходит из ближайшего цикла или switch — break;
126     Ветка EVisitOp::Type
127       Вызывает Visitor.VisitType(Op.ID)
128       Выходит из ближайшего цикла или switch — break;
130     Ветка EVisitOp::Binary
131       Вызывает Visitor.VisitBinary(Op.Binary.Token)
132       Выходит из ближайшего цикла или switch — break;
134     Ветка EVisitOp::MemberAccess
135       Вызывает Visitor.VisitPrimaryMemberAccess(Op.ID)
136       Выходит из ближайшего цикла или switch — break;
138     Ветка EVisitOp::AggregateComposite
139       Вызывает Visitor.VisitAggregateComposite()
140       Выходит из ближайшего цикла или switch — break;
142     Ветка EVisitOp::Declaration
143       Вызывает Visitor.VisitDeclaration()
144       Выходит из ближайшего цикла или switch — break;
146     Ветка EVisitOp::StatementPrologue
147       Вызывает Visitor.VisitStatementPrologue(Op.Statement.Cursor)
148       Выходит из ближайшего цикла или switch — break;
150     Ветка EVisitOp::StatementEpilogue
151       Вызывает Visitor.VisitStatementEpilogue(Op.Statement.Cursor)
152       Выходит из ближайшего цикла или switch — break;
154     Ветка EVisitOp::StructPrologue
155       Вызывает Visitor.VisitStructPrologue(Op.Struct.ID)
156       Выходит из ближайшего цикла или switch — break;
158     Ветка EVisitOp::StructEpilogue
159       Вызывает Visitor.VisitStructEpilogue()
160       Выходит из ближайшего цикла или switch — break;
162     Ветка EVisitOp::FunctionPrologue
163       Вызывает Visitor.VisitFunctionPrologue()
164       Выходит из ближайшего цикла или switch — break;
166     Ветка EVisitOp::FunctionEpilogue
167       Вызывает Visitor.VisitFunctionEpilogue()
168       Выходит из ближайшего цикла или switch — break;
170     Ветка EVisitOp::FramePrologue
171       Вызывает Visitor.VisitFramePrologue()
172       Выходит из ближайшего цикла или switch — break;
174     Ветка EVisitOp::FrameEpilogue
175       Вызывает Visitor.VisitFrameEpilogue()
176       Выходит из ближайшего цикла или switch — break;
178     Ветка EVisitOp::Alias
179       Вызывает Visitor.VisitAlias()
180       Выходит из ближайшего цикла или switch — break;
182     Ветка EVisitOp::Drain
183       Вызывает Visitor.VisitDrain(Op.Drain.Type, Op.Drain.Reason)
184       Выходит из ближайшего цикла или switch — break;
189 Вызывает OpBuffer.Empty()
191 Записывает в Tk.OpHead значение TokenizerInvalidOpHead
```

<a id="sym-962278"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::WithStatement

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 197 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::WithStatement(FShallowTokenizer & Tk,F && functor)
```

AST · строки 197–204

```
199 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::StatementPrologue, .Statement = { .Cursor = Tk.Token.Begin } })
201 Вызывает functor()
203 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::StatementEpilogue, .Statement = { .Cursor = Tk.Token.Begin + Tk.Token.Length } })
```

<a id="sym-962279"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseStruct

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 206 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseStruct(FShallowTokenizer & Tk)
```

AST · строки 206–234

```
208 Объявляет — bool bIsTemplated = SkipTemplate(Tk);
209 Вызывает SkipAnnotations(Tk)
211 Вызывает check(Tk.IsConsume(ETokenType::Struct))
212 Объявляет — FToken ID = Tk.Next();
215 Если (bIsTemplated)
217   Вызывает TemplatedTypes.Add(FSmallStringView::Get(ID))
220 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::StructPrologue, .Struct = { FSmallStringView::Get(ID) } })
222 Если (!Tk.Is(ETokenType::BodyOpen) && !Tk.Is(ETokenType::EndOfStatement))
225   Вызывает Tk.SkipUntil(TEXT("{;"))
228 Если (Tk.Is(ETokenType::BodyOpen))
230   Вызывает ParseBody(Tk)
233 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::StructEpilogue })
```

<a id="sym-962280"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseBody

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 236 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::ParseBody(FShallowTokenizer & Tk)
```

AST · строки 236–244

```
238 Вызывает check(Tk.Is(ETokenType::BodyOpen))
239 Вызывает Tk.Next()
241 Вызывает ParseBodyInner(Tk)
243 Возвращает Tk.IsConsume(ETokenType::BodyClose)
```

<a id="sym-962281"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseBodyInner

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 246 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseBodyInner(FShallowTokenizer & Tk)
```

AST · строки 246–252

```
248 Цикл с условием — while (!Tk.IsEOS() && !Tk.Is(ETokenType::BodyClose))
250   Вызывает ParseStatement(Tk)
```

<a id="sym-962282"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseStatement

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 254 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseStatement(FShallowTokenizer & Tk,bool bConsumeEOS=true)
```

AST · строки 254–271

```
256 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::StatementPrologue, .Statement = { .Cursor = Tk.Token.Begin } })
258 Если (!TryParseStatementInside(Tk))
260   Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::StatementEpilogue, .Statement = { .Cursor = Tk.Begin } })
261   Вызывает SkipStatement(Tk)
262   Завершает вызов без значения
265 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::StatementEpilogue, .Statement = { .Cursor = Tk.Token.Begin + Tk.Token.Length } })
267 Если (bConsumeEOS)
269   Вызывает Tk.IsConsume(ETokenType::EndOfStatement)
```

<a id="sym-962283"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseReturn

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 273 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseReturn(FShallowTokenizer & Tk)
```

AST · строки 273–285

```
275 Объявляет — int32 DrainAnchor = OpBuffer.Num();
277 Вызывает Tk.Next()
279 Если (!Tk.Is(ETokenType::EndOfStatement))
281   Вызывает TryParseExpression(Tk)
283   Вызывает PushDrain(DrainAnchor, TEXT("Return"))
```

<a id="sym-962284"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseDXCPragma

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 287 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseDXCPragma(FShallowTokenizer & Tk)
```

AST · строки 287–292

```
289 Вызывает Tk.Next()
290 Вызывает Tk.SkipUntil(')')
291 Вызывает Tk.Next()
```

<a id="sym-962285"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseIf

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 294 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::ParseIf(FShallowTokenizer & Tk)
```

AST · строки 294–323

```
296 Объявляет — bool bFirst = true;
298 Цикл с условием — while (bFirst || Tk.IsConsume(ETokenType::Else))
300   Записывает в bFirst значение false
302   Если (Tk.IsConsume(ETokenType::If))
304     Если (!Tk.IsConsume(ETokenType::ParenthesisOpen))
306       Возвращает false
309     Вызывает WithStatement(Tk, [&] { TryParseExpression(Tk); })
311     Если (!Tk.Is(ETokenType::ParenthesisClose))
313       Возвращает false
316     Вызывает Tk.Next()
319   Вызывает ParseStatementBody(Tk)
322 Возвращает true
```

<a id="sym-962286"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseIf::__anonfe4326580102

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 309 · function

```
UE::ShaderMinifier::SDCE::FShallowParser::ParseIf::__anonfe4326580102
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [&]
309 Вызывает TryParseExpression(Tk)
```

<a id="sym-962287"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseWhile

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 325 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::ParseWhile(FShallowTokenizer & Tk)
```

AST · строки 325–343

```
327 Вызывает Tk.Next()
329 Если (!Tk.IsConsume(ETokenType::ParenthesisOpen))
331   Возвращает false
334 Вызывает WithStatement(Tk, [&] { TryParseExpression(Tk); })
336 Если (!Tk.IsConsume(ETokenType::ParenthesisClose))
338   Возвращает false
341 Вызывает ParseStatementBody(Tk)
342 Возвращает true
```

<a id="sym-962288"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseWhile::__anonfe4326580202

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 334 · function

```
UE::ShaderMinifier::SDCE::FShallowParser::ParseWhile::__anonfe4326580202
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — [&]
334 Вызывает TryParseExpression(Tk)
```

<a id="sym-962289"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseFor

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 345 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::ParseFor(FShallowTokenizer & Tk)
```

AST · строки 345–390

```
347 Вызывает Tk.Next()
349 Если (!Tk.IsConsume(ETokenType::ParenthesisOpen))
351   Возвращает false
355 Если (!Tk.IsConsume(ETokenType::EndOfStatement))
357   Вызывает ParseStatement(Tk, false)
359   Если (!Tk.IsConsume(ETokenType::EndOfStatement))
361     Возвращает false
366 Если (!Tk.IsConsume(ETokenType::EndOfStatement))
368   Вызывает ParseStatement(Tk, false)
370   Если (!Tk.IsConsume(ETokenType::EndOfStatement))
372     Возвращает false
377 Если (!Tk.Is(ETokenType::ParenthesisClose))
379   Вызывает ParseStatement(Tk)
382 Если (!Tk.IsConsume(ETokenType::ParenthesisClose))
384   Возвращает false
387 Вызывает ParseStatementBody(Tk)
389 Возвращает true
```

<a id="sym-962290"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseStatementBody

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 392 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseStatementBody(FShallowTokenizer & Tk)
```

AST · строки 392–402

```
394 Если (Tk.Is(ETokenType::BodyOpen))
396   Вызывает ParseBody(Tk)
398 Иначе
400   Вызывает ParseStatement(Tk)
```

<a id="sym-962291"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseSwitch

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 404 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::ParseSwitch(FShallowTokenizer & Tk)
```

AST · строки 404–467

```
406 Вызывает Tk.Next()
408 Если (!Tk.IsConsume(ETokenType::ParenthesisOpen))
410   Возвращает false
413 Объявляет — int32 DrainAnchor = OpBuffer.Num();
415 Вызывает TryParseExpression(Tk)
417 Вызывает PushDrain(DrainAnchor, TEXT("Switch-Cond"))
419 Если (!Tk.IsConsume(ETokenType::ParenthesisClose))
421   Возвращает false
424 Если (!Tk.IsConsume(ETokenType::BodyOpen))
426   Возвращает false
429 Цикл с условием — while (!Tk.IsEOS() && !Tk.Is(ETokenType::BodyClose))
431   Если (Tk.IsConsume(ETokenType::Default))
435   Иначе
435     Если (Tk.IsConsume(ETokenType::Case))
437       Если (!TryParsePrimary(Tk))
439         Выходит из ближайшего цикла или switch — break;
442       Вызывает PushDrain(DrainAnchor, TEXT("Switch-Case"))
444     Иначе
446       Выходит из ближайшего цикла или switch — break;
449   Если (!Tk.IsConsume(ETokenType::Colon))
451     Выходит из ближайшего цикла или switch — break;
455   Если (Tk.Is(ETokenType::Case))
457     Переходит к следующей итерации — continue;
460   Цикл с условием — while (!Tk.Is(ETokenType::BodyClose) && !Tk.Is(ETokenType::Default) && !Tk.Is(ETokenType::Case))
462     Вызывает ParseStatement(Tk)
466 Возвращает Tk.IsConsume(ETokenType::BodyClose)
```

<a id="sym-962292"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseBreak

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 469 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseBreak(FShallowTokenizer & Tk)
```

Передаёт управление Tk.Next без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 469–472

```
471 Вызывает Tk.Next()
```

<a id="sym-962293"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseStatementInside

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 474 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParseStatementInside(FShallowTokenizer & Tk)
```

AST · строки 474–543

```
477 Вызывает SkipAnnotations(Tk)
479 Выбор ветви — switch (Tk.Token.Type)
481   Ветка default
483     Выходит из ближайшего цикла или switch — break;
485   Ветка ETokenType::Return
487     Вызывает ParseReturn(Tk)
488     Возвращает true
490   Ветка ETokenType::If
492     Возвращает ParseIf(Tk)
494   Ветка ETokenType::DXCPragma
496     Вызывает ParseDXCPragma(Tk)
497     Возвращает true
499   Ветка ETokenType::While
501     Возвращает ParseWhile(Tk)
503   Ветка ETokenType::Switch
505     Возвращает ParseSwitch(Tk)
507   Ветка ETokenType::For
509     Возвращает ParseFor(Tk)
511   Ветка ETokenType::Struct
513     Вызывает ParseStruct(Tk)
514     Возвращает true
516   Ветка ETokenType::BodyOpen
518     Возвращает ParseBody(Tk)
520   Ветка ETokenType::Break
522     Вызывает ParseBreak(Tk)
523     Возвращает true
527 Если (TryParseFunction(Tk))
529   Возвращает true
532 Если (TryParseDeclaration(Tk))
534   Возвращает true
537 Если (TryParseExpression(Tk))
539   Возвращает true
542 Возвращает false
```

<a id="sym-962294"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::SkipStatement

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 545 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::SkipStatement(FShallowTokenizer & Tk)
```

AST · строки 545–560

```
547 Если (!Tk.IsConsume(ETokenType::EndOfStatement))
550   Объявляет — FParseCharType* Begin = Tk.Begin;
551   Вызывает Tk.SkipUntil(';')
554   Вызывает MarkIdentifiersAsComplexBase(FParseViewType(Begin, Tk.Begin - Begin))
556   Ветка препроцессора — #if UE_SHADER_SDCE_LOG_COMPLEX
557     Вызывает UE_LOGF(LogTemp, Error, "Skipped complex statement: %s", *FParseStringType::ConstructFromPtrSize(Begin, Tk.Begin - Begin))
```

<a id="sym-962295"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::MarkIdentifiersAsComplexBase

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 562 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::MarkIdentifiersAsComplexBase(const FParseViewType & Region)
```

AST · строки 562–582

```
565 Объявляет — FShallowTokenizer Tk;
566 Записывает в Tk.Begin значение Region.Begin
567 Записывает в Tk.End значение Region.Begin + Region.Length
568 Вызывает Tk.Next()
571 Цикл с условием — while (!Tk.IsEOS())
573   Если (Tk.Is(ETokenType::ID))
575     Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::ComplexID, .ID = FSmallStringView::Get(Tk.Token) })
578   Вызывает Tk.Next()
581 Записывает в Tk.OpHead значение TokenizerInvalidOpHead
```

<a id="sym-962296"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseFunction

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 584 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParseFunction(FShallowTokenizer & TkOuter)
```

AST · строки 584–641

```
586 Объявляет — FShallowTokenizer Tk = Branch(TkOuter);
588 Вызывает SkipTemplate(Tk)
589 Вызывает SkipAnnotations(Tk)
591 Объявляет — FToken ReturnType;
592 Если (!TryParseType(Tk, ReturnType))
594   Вызывает Reject(Tk)
595   Возвращает false
598 Если (!TryParsePrimary(Tk, false))
600   Вызывает Reject(Tk)
601   Возвращает false
604 Если (!Tk.IsConsume(ETokenType::ParenthesisOpen))
606   Вызывает Reject(Tk)
607   Возвращает false
610 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FunctionPrologue })
613 Цикл с условием — while (!Tk.IsEOS() && !Tk.Is(ETokenType::ParenthesisClose))
615   Вызывает SkipQualifiers(Tk)
617   Вызывает WithStatement(Tk, [&] { TryParseDeclaration(Tk, false); })
619   Если (!Tk.IsConsume(ETokenType::Comma))
621     Выходит из ближайшего цикла или switch — break;
625 Если (!Tk.IsConsume(ETokenType::ParenthesisClose))
628   Вызывает Reject(Tk)
629   Возвращает false
632 Если (Tk.Is(ETokenType::BodyOpen))
634   Вызывает ParseBody(Tk)
637 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FunctionEpilogue })
639 Вызывает Accept(TkOuter, Tk)
640 Возвращает true
```

<a id="sym-962297"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseFunction::__anonfe4326580302

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 617 · function

```
UE::ShaderMinifier::SDCE::FShallowParser::TryParseFunction::__anonfe4326580302
```

Лямбда AST · строки 617–617

```
617 Захват лямбды — [&]
617 Вызывает TryParseDeclaration(Tk, false)
```

<a id="sym-962298"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseDeclaration

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 643 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParseDeclaration(FShallowTokenizer & TkOuter,bool bAllowMultiDeclarators=true)
```

AST · строки 643–717

```
645 Объявляет — FShallowTokenizer Tk = Branch(TkOuter);
647 Вызывает SkipTemplate(Tk)
648 Вызывает SkipQualifiers(Tk)
650 Объявляет — int32 TypeStart = OpBuffer.Num();
652 Объявляет — FToken Type;
653 Если (!TryParseType(Tk, Type))
655   Вызывает Reject(Tk)
656   Возвращает false
659 Объявляет — int32 TypeEnd = OpBuffer.Num();
662 Цикл — for (;;)
664   Объявляет — int32 DrainAnchor = OpBuffer.Num();
667   Если (OpBuffer.Num() != TypeEnd)
669     Цикл — for (int i = TypeStart; i < TypeEnd; ++i)
671       Вызывает OpBuffer.Add(OpBuffer[i])
675   Объявляет — FToken ID = Tk.Next();
676   Если (ID.Type != ETokenType::ID)
678     Вызывает Reject(Tk)
679     Возвращает false
682   Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::ID, .ID = FSmallStringView::Get(ID) })
685   Вызывает TryParseTypePostfix(Tk)
688   Вызывает SkipDeclarationBindings(Tk)
690   Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::Declaration })
693   Если (Tk.Is(ETokenType::BinaryEq))
695     Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::Binary, .Binary = { Tk.Token } })
697     Вызывает Tk.Next()
699     Если (!TryParseExpression(Tk, false))
701       Вызывает Reject(Tk)
702       Возвращает false
706   Если (!bAllowMultiDeclarators || !Tk.IsConsume(ETokenType::Comma))
708     Выходит из ближайшего цикла или switch — break;
712   Вызывает PushDrain(DrainAnchor, TEXT("MultiDeclarator"))
715 Вызывает Accept(TkOuter, Tk)
716 Возвращает true
```

<a id="sym-962299"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseType

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 719 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParseType(FShallowTokenizer & Tk,FToken & Type)
```

AST · строки 719–740

```
724 Записывает в Type значение Tk.Next()
725 Если (Type.Type != ETokenType::ID)
727   Возвращает false
730 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::Type, .ID = { FSmallStringView::Get(Type) } })
732 Вызывает TryParseTypePostfix(Tk)
734 Если (TemplatedTypes.Contains(FSmallStringView::Get(Type)))
736   Вызывает SkipTemplateSpecialization(Tk)
739 Возвращает true
```

<a id="sym-962300"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseTypePostfix

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 742 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::TryParseTypePostfix(FShallowTokenizer & TkOuter)
```

AST · строки 742–778

```
744 Объявляет — FShallowTokenizer Tk = Branch(TkOuter);
746 Цикл — for (;;)
748   Если (Tk.IsConsume(ETokenType::SquareOpen))
751     Если (Tk.Is(ETokenType::SquareOpen))
754       Вызывает Reject(Tk)
755       Выходит из ближайшего цикла или switch — break;
759     Если (!Tk.Is(ETokenType::SquareClose))
761       Объявляет — int32 DrainAnchor = OpBuffer.Num();
762       Вызывает TryParseExpression(Tk)
763       Вызывает PushDrain(DrainAnchor, TEXT("TypeArrayDim"))
766     Вызывает check(Tk.Is(ETokenType::SquareClose))
767     Вызывает Tk.Next()
769     Вызывает Accept(TkOuter, Tk)
770     Записывает в Tk значение Branch(TkOuter)
771     Переходит к следующей итерации — continue;
775   Вызывает Reject(Tk)
776   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962301"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::IsUnaryPrimaryValueModifier

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 780 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::IsUnaryPrimaryValueModifier(ETokenType Type)
```

AST · строки 780–794

```
782 Выбор ветви — switch (Type)
784   Ветка default
785     Возвращает false
786   Ветка ETokenType::BinaryAdd
787   Ветка ETokenType::BinarySub
788   Ветка ETokenType::UnaryBitNegate
789   Ветка ETokenType::UnaryNot
790   Ветка ETokenType::UnaryInc
791   Ветка ETokenType::UnaryDec
792     Возвращает true
```

<a id="sym-962302"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseParenthesis

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 796 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::ParseParenthesis(FShallowTokenizer & Tk)
```

AST · строки 796–827

```
798 Вызывает Tk.Next()
800 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FramePrologue, .bPrivate = false })
802 Объявляет — int32 DrainAnchor = OpBuffer.Num();
803 Вызывает TryParseExpression(Tk)
806 Если (!Tk.IsConsume(ETokenType::ParenthesisClose))
808   Возвращает false
812 Если (Tk.Is(ETokenType::ID) || Tk.Is(ETokenType::Numeric) || IsUnaryPrimaryValueModifier(Tk.Token.Type))
814   Вызывает PushDrain(DrainAnchor, TEXT("Cast"))
816   Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FrameEpilogue, .bPrivate = false })
818   Возвращает TryParsePrimary(Tk)
821 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FrameEpilogue, .bPrivate = false })
824 Вызывает TryParsePrimaryAccessors(Tk)
826 Возвращает true
```

<a id="sym-962303"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseTernary

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 829 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::ParseTernary(FShallowTokenizer & Tk,bool bAllowExpressionCarry=true)
```

AST · строки 829–858

```
831 Вызывает check(Tk.Is(ETokenType::Ternary))
832 Вызывает Tk.Next()
836 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FramePrologue, .bPrivate = false })
838 Объявляет — int32 DrainAnchor = OpBuffer.Num();
839 Вызывает TryParseExpression(Tk, bAllowExpressionCarry)
840 Вызывает PushDrain(DrainAnchor, TEXT("TenaryPass"))
842 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FrameEpilogue, .bPrivate = false })
845 Вызывает check(Tk.Is(ETokenType::Colon))
846 Вызывает Tk.Next()
850 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FramePrologue, .bPrivate = false })
852 Объявляет — int32 DrainAnchor = OpBuffer.Num();
853 Вызывает TryParseExpression(Tk, bAllowExpressionCarry)
854 Вызывает PushDrain(DrainAnchor, TEXT("TernaryFail"))
856 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FrameEpilogue, .bPrivate = false })
```

<a id="sym-962304"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseExpression

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 860 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParseExpression(FShallowTokenizer & TkOuter,bool bAllowExpressionCarry=true)
```

AST · строки 860–896

```
862 Объявляет — FShallowTokenizer Tk = Branch(TkOuter);
864 Объявляет — int32 DrainAnchor = OpBuffer.Num();
866 Если (!TryParsePrimary(Tk))
868   Вызывает Reject(Tk)
869   Возвращает false
872 Если (!TryParseBinary(Tk))
874   Вызывает Reject(Tk)
875   Возвращает false
878 Если (Tk.Is(ETokenType::Ternary))
880   Вызывает ParseTernary(Tk, bAllowExpressionCarry)
883 Если (bAllowExpressionCarry && Tk.IsConsume(ETokenType::Comma))
885   Вызывает PushDrain(DrainAnchor, TEXT("CommaCarry"))
887   Если (!TryParseExpression(Tk))
889     Вызывает Reject(Tk)
890     Возвращает false
894 Вызывает Accept(TkOuter, Tk)
895 Возвращает true
```

<a id="sym-962305"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseUnary

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 898 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::ParseUnary(FShallowTokenizer & Tk)
```

AST · строки 898–902

```
900 Вызывает Tk.Next()
901 Возвращает TryParsePrimary(Tk)
```

<a id="sym-962306"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::ParseAggregateInitializer

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 904 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::ParseAggregateInitializer(FShallowTokenizer & Tk)
```

AST · строки 904–929

```
906 Вызывает Tk.Next()
908 Цикл с условием — while (!Tk.IsEOS() && !Tk.Is(ETokenType::BodyClose))
910   Объявляет — int32 DrainAnchor = OpBuffer.Num();
912   Если (!TryParseExpression(Tk, false))
914     Возвращает false
917   Вызывает PushDrain(DrainAnchor, TEXT("AggregateInitMember"))
919   Если (!Tk.IsConsume(ETokenType::Comma))
921     Выходит из ближайшего цикла или switch — break;
926 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::AggregateComposite })
928 Возвращает Tk.IsConsume(ETokenType::BodyClose)
```

<a id="sym-962307"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParsePrimary

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 931 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParsePrimary(FShallowTokenizer & TkOuter,bool bAllowCall=true)
```

AST · строки 931–967

```
933 Если (TkOuter.Is(ETokenType::ParenthesisOpen))
935   Возвращает ParseParenthesis(TkOuter)
938 Если (IsUnaryPrimaryValueModifier(TkOuter.Token.Type))
940   Возвращает ParseUnary(TkOuter)
943 Если (TkOuter.Is(ETokenType::BodyOpen))
945   Возвращает ParseAggregateInitializer(TkOuter)
948 Объявляет — FShallowTokenizer Tk = Branch(TkOuter);
950 Объявляет — FToken PrimID = Tk.Next();
951 Если (PrimID.Type != ETokenType::ID && PrimID.Type != ETokenType::Numeric)
953   Вызывает Reject(Tk)
954   Возвращает false
957 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::ID, .ID = { FSmallStringView::Get(PrimID) } })
959 Если (!TryParsePrimaryAccessors(Tk, bAllowCall))
961   Вызывает Reject(Tk)
962   Возвращает false
965 Вызывает Accept(TkOuter, Tk)
966 Возвращает true
```

<a id="sym-962308"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::PushDrain

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 969 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::PushDrain(int32 Anchor,const TCHAR * Reason)
```

AST · строки 969–1074

```
972 Объявляет — EPrecedence Precedence = EPrecedence::None;
975 Если (Anchor == OpBuffer.Num())
977   Завершает вызов без значения
981 Объявляет — int32 PrivateFrameCounter = 0;
985 Цикл — for (int32 i = Anchor; i < OpBuffer.Num(); i++)
987   Объявляет — EPrecedence VisitPrecedence;
990   Объявляет — const FVisitOp& Op = OpBuffer[i];
991   Выбор ветви — switch (Op.Type)
993     Ветка default
995       Вызывает checkNoEntry()
996       Переходит к следующей итерации — continue;
998     Ветка EVisitOp::ID
1000       Записывает в VisitPrecedence значение EPrecedence::Primary
1001       Выходит из ближайшего цикла или switch — break;
1003     Ветка EVisitOp::Type
1005       Записывает в VisitPrecedence значение EPrecedence::Primary
1006       Выходит из ближайшего цикла или switch — break;
1008     Ветка EVisitOp::Binary
1010       Записывает в VisitPrecedence значение Op.Binary.Token.Type == ETokenType::BinaryEq ? EPrecedence::BinaryAssign : EPrecedence::BinaryGeneric
1011       Выходит из ближайшего цикла или switch — break;
1013     Ветка EVisitOp::MemberAccess
1015       Записывает в VisitPrecedence значение EPrecedence::Access
1016       Выходит из ближайшего цикла или switch — break;
1018     Ветка EVisitOp::Declaration
1020       Записывает в VisitPrecedence значение EPrecedence::Declare
1021       Выходит из ближайшего цикла или switch — break;
1023     Ветка EVisitOp::AggregateComposite
1025       Записывает в VisitPrecedence значение EPrecedence::Primary
1026       Выходит из ближайшего цикла или switch — break;
1028     Ветка EVisitOp::FramePrologue
1030       Если (Op.bPrivate)
1032         Операция — PrivateFrameCounter++
1034       Переходит к следующей итерации — continue;
1036     Ветка EVisitOp::FrameEpilogue
1038       Если (Op.bPrivate)
1040         Операция — PrivateFrameCounter--
1042       Переходит к следующей итерации — continue;
1044     Ветка EVisitOp::StatementPrologue
1045     Ветка EVisitOp::StatementEpilogue
1046     Ветка EVisitOp::StructPrologue
1047     Ветка EVisitOp::StructEpilogue
1048     Ветка EVisitOp::FunctionPrologue
1049     Ветка EVisitOp::FunctionEpilogue
1050     Ветка EVisitOp::Alias
1051     Ветка EVisitOp::Drain
1053       Записывает в VisitPrecedence значение EPrecedence::None
1054       Выходит из ближайшего цикла или switch — break;
1059   Если (PrivateFrameCounter > 0)
1061     Переходит к следующей итерации — continue;
1064   Записывает в Precedence значение FMath::Max(Precedence, VisitPrecedence)
1068 Вызывает check(PrivateFrameCounter == 0)
1071 Вызывает check(Precedence != EPrecedence::None)
1073 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::Drain, .Drain = { Reason, Precedence } })
```

<a id="sym-962309"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParsePrimaryAccessors

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1076 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParsePrimaryAccessors(FShallowTokenizer & Tk,bool bAllowCall=true)
```

AST · строки 1076–1165

```
1078 Цикл — for (;;)
1081   Если (Tk.Is(ETokenType::UnaryInc) || Tk.Is(ETokenType::UnaryDec))
1083     Вызывает Tk.Next()
1084     Переходит к следующей итерации — continue;
1088   Если (Tk.Is(ETokenType::SquareOpen))
1090     Вызывает Tk.Next()
1092     Объявляет — int32 DrainAnchor = OpBuffer.Num();
1094     Если (!TryParseExpression(Tk))
1096       Возвращает false
1099     Вызывает PushDrain(DrainAnchor, TEXT("ArrayAccessor"))
1101     Вызывает check(Tk.Is(ETokenType::SquareClose))
1102     Вызывает Tk.Next()
1104     Переходит к следующей итерации — continue;
1108   Если (Tk.Is(ETokenType::Access) || Tk.Is(ETokenType::NamespaceAccess))
1110     Вызывает Tk.Next()
1112     Объявляет — FToken ID = Tk.Next();
1113     Если (ID.Type != ETokenType::ID)
1115       Возвращает false
1118     Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::MemberAccess, .ID = { FSmallStringView::Get(ID) } })
1120     Переходит к следующей итерации — continue;
1124   Если (bAllowCall && Tk.Is(ETokenType::ParenthesisOpen))
1126     Вызывает Tk.Next()
1128     Цикл с условием — while (!Tk.IsEOS() && !Tk.Is(ETokenType::ParenthesisClose))
1130       Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FramePrologue, .bPrivate = true })
1132       Объявляет — int32 DrainAnchor = OpBuffer.Num();
1134       Если (!TryParseExpression(Tk, false))
1136         Возвращает false
1139       Вызывает PushDrain(DrainAnchor, TEXT("CallArg"))
1141       Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::FrameEpilogue, .bPrivate = true })
1143       Если (!Tk.IsConsume(ETokenType::Comma))
1145         Выходит из ближайшего цикла или switch — break;
1150     Если (!Tk.Is(ETokenType::ParenthesisClose))
1152       Возвращает false
1155     Вызывает Tk.Next()
1156     Переходит к следующей итерации — continue;
1160   Выходит из ближайшего цикла или switch — break;
1164 Возвращает true
```

<a id="sym-962310"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseBinary

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1167 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParseBinary(FShallowTokenizer & Tk)
```

AST · строки 1167–1222

```
1171 Цикл с условием — while (!Tk.IsEOS())
1174   Выбор ветви — switch (Tk.Token.Type)
1176     Ветка default
1178       Возвращает true
1179     Ветка ETokenType::BinaryEq
1180     Ветка ETokenType::BinaryNotEq
1181     Ветка ETokenType::BinaryPlusEq
1182     Ветка ETokenType::BinarySubEq
1183     Ветка ETokenType::BinaryDivEq
1184     Ветка ETokenType::BinaryMulEq
1185     Ветка ETokenType::BinaryModEq
1186     Ветка ETokenType::BinaryXEq
1187     Ветка ETokenType::BinaryOrEq
1188     Ветка ETokenType::BinaryAndEq
1189     Ветка ETokenType::BinaryShlEq
1190     Ветка ETokenType::BinaryShrEq
1191     Ветка ETokenType::LogicalAnd
1192     Ветка ETokenType::LogicalOr
1193     Ветка ETokenType::BinaryLess
1194     Ветка ETokenType::BinaryLessEq
1195     Ветка ETokenType::BinaryGreater
1196     Ветка ETokenType::BinaryGreaterEq
1197     Ветка ETokenType::BinaryLogicalEq
1198     Ветка ETokenType::BinaryAdd
1199     Ветка ETokenType::BinarySub
1200     Ветка ETokenType::BinaryDiv
1201     Ветка ETokenType::BinaryMul
1202     Ветка ETokenType::BinaryMod
1203     Ветка ETokenType::BinaryXor
1204     Ветка ETokenType::BinaryBitOr
1205     Ветка ETokenType::BinaryBitAnd
1206     Ветка ETokenType::BinaryShl
1207     Ветка ETokenType::BinaryShr
1208       Выходит из ближайшего цикла или switch — break;
1211   Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::Binary, .Binary = { Tk.Token } })
1213   Вызывает Tk.Next()
1215   Если (!TryParsePrimary(Tk))
1217     Возвращает false
1221 Возвращает true
```

<a id="sym-962311"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseUsingAlias

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1224 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParseUsingAlias(FShallowTokenizer & Tk)
```

AST · строки 1224–1249

```
1226 Вызывает check(Tk.Is(ETokenType::Using))
1227 Вызывает Tk.Next()
1229 Объявляет — FToken ID = Tk.Next();
1230 Если (ID.Type != ETokenType::ID)
1232   Возвращает false
1235 Если (!Tk.IsConsume(ETokenType::BinaryEq))
1237   Возвращает false
1240 Объявляет — FToken Type;
1241 Если (!TryParseType(Tk, Type))
1243   Возвращает false
1246 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::Alias })
1248 Возвращает true
```

<a id="sym-962312"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::TryParseTypedefAlias

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1251 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::TryParseTypedefAlias(FShallowTokenizer & Tk)
```

AST · строки 1251–1271

```
1253 Вызывает check(Tk.Is(ETokenType::Typedef))
1254 Вызывает Tk.Next()
1256 Объявляет — FToken Type;
1257 Если (!TryParseType(Tk, Type))
1259   Возвращает false
1262 Объявляет — FToken ID = Tk.Next();
1263 Если (ID.Type != ETokenType::ID)
1265   Возвращает false
1268 Вызывает OpBuffer.Add(FVisitOp { .Type = EVisitOp::Alias })
1270 Возвращает true
```

<a id="sym-962313"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::SkipAnnotations

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1273 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::SkipAnnotations(FShallowTokenizer & Tk)
```

AST · строки 1273–1281

```
1275 Цикл с условием — while (Tk.Is(ETokenType::SquareOpen))
1278   Вызывает Tk.SkipUntil(TEXT(']'))
1279   Вызывает Tk.Next()
```

<a id="sym-962314"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::SkipTemplate

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1283 · function

```
bool UE::ShaderMinifier::SDCE::FShallowParser::SkipTemplate(FShallowTokenizer & Tk)
```

AST · строки 1283–1298

```
1285 Если (!Tk.IsConsume(ETokenType::Template))
1287   Возвращает false
1290 Если (!Tk.Is(ETokenType::BinaryGreater))
1293   Вызывает Tk.SkipUntil(TEXT('>'))
1296 Вызывает Tk.Next()
1297 Возвращает true
```

<a id="sym-962315"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::SkipTemplateSpecialization

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1300 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::SkipTemplateSpecialization(FShallowTokenizer & Tk)
```

AST · строки 1300–1314

```
1302 Если (!Tk.IsConsume(ETokenType::BinaryLess))
1304   Завершает вызов без значения
1307 Если (!Tk.Is(ETokenType::BinaryGreater))
1310   Вызывает Tk.SkipUntil(TEXT('>'))
1313 Вызывает Tk.Next()
```

<a id="sym-962316"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::SkipDeclarationBindings

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1316 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::SkipDeclarationBindings(FShallowTokenizer & Tk)
```

AST · строки 1316–1328

```
1318 Если (!Tk.IsConsume(ETokenType::Colon))
1320   Завершает вызов без значения
1324 Если (!Tk.Is(ETokenType::Comma) && !Tk.Is(ETokenType::EndOfStatement) && !Tk.Is(ETokenType::ParenthesisClose))
1326   Вызывает Tk.SkipUntil(TEXT(",;"))
```

<a id="sym-962317"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::SkipQualifiers

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1330 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::SkipQualifiers(FShallowTokenizer & Tk)
```

AST · строки 1330–1357

```
1332 Цикл — for (;;)
1334   Выбор ветви — switch (Tk.Token.Type)
1336     Ветка default
1337       Завершает вызов без значения
1338     Ветка ETokenType::Static
1339     Ветка ETokenType::Const
1340     Ветка ETokenType::In
1341     Ветка ETokenType::Out
1342     Ветка ETokenType::Inout
1343     Ветка ETokenType::NoInterp
1344     Ветка ETokenType::NoInterpolation
1345     Ветка ETokenType::NoPerspective
1346     Ветка ETokenType::GroupShared
1347     Ветка ETokenType::Triangle
1348     Ветка ETokenType::Centroid
1349     Ветка ETokenType::Vertices
1350     Ветка ETokenType::Indices
1351     Ветка ETokenType::Primitives
1352     Ветка ETokenType::Uniform
1353       Вызывает Tk.Next()
1354       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962318"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::Branch

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1360 · function

```
FShallowTokenizer UE::ShaderMinifier::SDCE::FShallowParser::Branch(const FShallowTokenizer & Tk)
```

AST · строки 1360–1365

```
1362 Объявляет — FShallowTokenizer Branch = Tk.Branch();
1363 Записывает в Branch.OpHead значение OpBuffer.Num()
1364 Возвращает MoveTemp(Branch)
```

<a id="sym-962319"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::Reject

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1367 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::Reject(FShallowTokenizer & Tk)
```

AST · строки 1367–1371

```
1369 Вызывает OpBuffer.SetNumNoAlloc(Tk.OpHead)
1370 Записывает в Tk.OpHead значение TokenizerInvalidOpHead
```

<a id="sym-962320"></a>

## UE::ShaderMinifier::SDCE::FShallowParser::Accept

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEShallowParser.h, строка 1373 · function

```
void UE::ShaderMinifier::SDCE::FShallowParser::Accept(FShallowTokenizer & TkOuter,FShallowTokenizer & Tk)
```

Передаёт управление TkOuter.Accept с аргументами Tk. Сам вызов записан как отдельная инструкция.

AST · строки 1373–1376

```
1375 Вызывает TkOuter.Accept(Tk)
```

<a id="sym-962321"></a>

## UE::ShaderMinifier::SDCE::FValueSpan::FValueSpan

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 61 · function

```
UE::ShaderMinifier::SDCE::FValueSpan::FValueSpan()
```

AST · строки 61–64

```
61 Инициализирует — : FValueSpan(0, 0)
62 Пустое тело функции.
```

<a id="sym-962322"></a>

## UE::ShaderMinifier::SDCE::FValueSpan::FValueSpan

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 66 · function

```
UE::ShaderMinifier::SDCE::FValueSpan::FValueSpan(int32 InBegin,int32 InEnd)
```

AST · строки 66–70

```
68 Записывает в Begin значение InBegin
69 Записывает в End значение InEnd
```

<a id="sym-962323"></a>

## UE::ShaderMinifier::SDCE::FValueSpan::operator |

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 72 · function

```
FValueSpan UE::ShaderMinifier::SDCE::FValueSpan::operator |(const FValueSpan & RHS) const
```

AST · строки 72–78

```
74 Объявляет — FValueSpan Span;
75 Записывает в Span.Begin значение FMath::Min(Begin, RHS.Begin)
76 Записывает в Span.End значение FMath::Max(End, RHS.End)
77 Возвращает Span
```

<a id="sym-962324"></a>

## UE::ShaderMinifier::SDCE::FValueSpan::operator |=

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 80 · function

```
FValueSpan & UE::ShaderMinifier::SDCE::FValueSpan::operator |=(const FValueSpan & RHS)
```

Границы Ctags · строки 80–85

```
82 Записывает в Begin значение FMath::Min(Begin, RHS.Begin)
83 Записывает в End значение FMath::Max(End, RHS.End)
84 Возвращает *this
```

<a id="sym-962325"></a>

## UE::ShaderMinifier::SDCE::FSymbolContext::FSymbolContext

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 114 · function

```
UE::ShaderMinifier::SDCE::FSymbolContext::FSymbolContext()
```

Передаёт управление SymbolStack.Emplace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–118

```
117 Вызывает SymbolStack.Emplace()
```

<a id="sym-962326"></a>

## UE::ShaderMinifier::SDCE::FSymbolContext::LinearCompositeFindSymbol

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 121 · function

```
FSymbol * UE::ShaderMinifier::SDCE::FSymbolContext::LinearCompositeFindSymbol(FSymbol * Base,const FSmallStringView & View)
```

AST · строки 121–137

```
123 Если (Base->Kind != ESymbolKind::Composite)
125   Возвращает nullptr
128 Перебор — for (FSymbol* CandidateSymbol : Base->Composite.ContainedSymbols)
130   Если (CandidateSymbol->ID == View)
132     Возвращает CandidateSymbol
136 Возвращает nullptr
```

<a id="sym-962327"></a>

## UE::ShaderMinifier::SDCE::FSymbolContext::FindSymbol

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 140 · function

```
FSymbol * UE::ShaderMinifier::SDCE::FSymbolContext::FindSymbol(const FSmallStringView & View)
```

AST · строки 140–175

```
142 Если (!View.Begin)
144   Возвращает nullptr
149 Объявляет — bool bIsImmediateFirstAggregate = true;
152 Цикл — for (int32 i = SymbolStack.Num() - 1; i >= 0; i--)
154   Объявляет — FSymbolScope& Scope = SymbolStack[i];
156   Если (Scope.Composite)
158     Если (!bIsImmediateFirstAggregate)
161       Переходит к следующей итерации — continue;
165     Записывает в bIsImmediateFirstAggregate значение false
168   Если (FSymbol** It = Scope.Symbols.Find(View))
170     Возвращает *It
174 Возвращает nullptr
```

<a id="sym-962328"></a>

## UE::ShaderMinifier::SDCE::FSymbolContext::CreateSymbol

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 178 · function

```
FSymbol * UE::ShaderMinifier::SDCE::FSymbolContext::CreateSymbol(ESymbolKind Kind)
```

AST · строки 178–183

```
180 Объявляет — FSymbol* Symbol = &Symbols[Symbols.Emplace()];
181 Записывает в Symbol->Kind значение Kind
182 Возвращает Symbol
```

<a id="sym-962329"></a>

## UE::ShaderMinifier::SDCE::FSymbolContext::AddComplexAccessor

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCESymbolContext.h, строка 186 · function

```
void UE::ShaderMinifier::SDCE::FSymbolContext::AddComplexAccessor(FSmallStringView ID)
```

AST · строки 186–196

```
188 Ветка препроцессора — #if UE_SHADER_SDCE_LOG_COMPLEX
189   Вызывает UE_LOGF(LogTemp, Error, "Added complex symbol: %s", *FAnsiString::ConstructFromPtrSize(ID.Begin, ID.Length))
192 Если (ID.Begin)
194   Вызывает ComplexBaseSet.Add(ID)
```

<a id="sym-962330"></a>

## UE::ShaderMinifier::SDCE::FToken::SetIDNoHash

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 111 · function

```
void UE::ShaderMinifier::SDCE::FToken::SetIDNoHash(const FParseViewType & View)
```

AST · строки 111–116

```
113 Записывает в Begin значение View.Begin
114 Записывает в Length значение static_cast<uint16_t>(View.Length)
115 Записывает в XXHash32 значение 0
```

<a id="sym-962331"></a>

## UE::ShaderMinifier::SDCE::FSmallStringView::Get

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 131 · function

```
FSmallStringView UE::ShaderMinifier::SDCE::FSmallStringView::Get(const FToken & Token)
```

AST · строки 131–138

```
133 Возвращает FSmallStringView { Token.Begin, Token.XXHash32, Token.Length }
```

<a id="sym-962332"></a>

## UE::ShaderMinifier::SDCE::FSmallStringView::Hash

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 141 · function

```
uint32_t UE::ShaderMinifier::SDCE::FSmallStringView::Hash(const FParseCharType * Data,uint16 Length)
```

AST · строки 141–146

```
145 Возвращает static_cast<uint32_t>(FXxHash64::HashBuffer(Data, Length * sizeof(FParseCharType)).Hash)
```

<a id="sym-962333"></a>

## UE::ShaderMinifier::SDCE::FSmallStringView::operator ==

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 149 · function

```
bool UE::ShaderMinifier::SDCE::FSmallStringView::operator ==(const FSmallStringView & RHS) const
```

AST · строки 149–154

```
150 Возвращает XXHash32 == RHS.XXHash32 && Length == RHS.Length && !FMemory::Memcmp(Begin, RHS.Begin, sizeof(FParseCharType) * Length)
```

<a id="sym-962334"></a>

## UE::ShaderMinifier::SDCE::FConstSmallStringView::FConstSmallStringView

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 165 · prototype

```
UE::ShaderMinifier::SDCE::FConstSmallStringView::FConstSmallStringView()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962335"></a>

## UE::ShaderMinifier::SDCE::FConstSmallStringView::FConstSmallStringView

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 167 · function

```
UE::ShaderMinifier::SDCE::FConstSmallStringView::FConstSmallStringView(const FSmallStringView & Mutable)
```

AST · строки 167–170

```
167 Инициализирует — : Begin(Mutable.Begin), XXHash32(Mutable.XXHash32), Length(Mutable.Length)
168 Пустое тело функции.
```

<a id="sym-962336"></a>

## UE::ShaderMinifier::SDCE::FConstSmallStringView::Text

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 173 · function

```
FConstSmallStringView UE::ShaderMinifier::SDCE::FConstSmallStringView::Text(const FParseCharType * Data)
```

AST · строки 173–176

```
175 Возвращает Text(Data, FCString::Strlen(Data))
```

<a id="sym-962337"></a>

## UE::ShaderMinifier::SDCE::FConstSmallStringView::Text

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 179 · function

```
FConstSmallStringView UE::ShaderMinifier::SDCE::FConstSmallStringView::Text(const FParseCharType * Data,uint16 Length)
```

AST · строки 179–186

```
181 Объявляет — FConstSmallStringView Out;
182 Записывает в Out.Begin значение Data
183 Записывает в Out.XXHash32 значение FSmallStringView::Hash(Data, Length)
184 Записывает в Out.Length значение Length
185 Возвращает Out
```

<a id="sym-962338"></a>

## UE::ShaderMinifier::SDCE::FConstSmallStringView::operator ==

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 189 · function

```
bool UE::ShaderMinifier::SDCE::FConstSmallStringView::operator ==(const FConstSmallStringView & RHS) const
```

AST · строки 189–194

```
190 Возвращает XXHash32 == RHS.XXHash32 && Length == RHS.Length && !FMemory::Memcmp(Begin, RHS.Begin, sizeof(FParseCharType) * Length)
```

<a id="sym-962339"></a>

## UE::ShaderMinifier::SDCE::TSmallStringKeyFuncs::GetSetKey

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 206 · function

```
T UE::ShaderMinifier::SDCE::TSmallStringKeyFuncs::GetSetKey(T K)
```

AST · строки 206–209

```
208 Возвращает K
```

<a id="sym-962340"></a>

## UE::ShaderMinifier::SDCE::TSmallStringKeyFuncs::GetSetKey

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 212 · function

```
T UE::ShaderMinifier::SDCE::TSmallStringKeyFuncs::GetSetKey(const TPair<T,U> & P)
```

AST · строки 212–215

```
214 Возвращает P.Key
```

<a id="sym-962341"></a>

## UE::ShaderMinifier::SDCE::TSmallStringKeyFuncs::Matches

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 217 · function

```
bool UE::ShaderMinifier::SDCE::TSmallStringKeyFuncs::Matches(T A,T B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 217–220

```
219 Возвращает A == B
```

<a id="sym-962342"></a>

## UE::ShaderMinifier::SDCE::TSmallStringKeyFuncs::GetKeyHash

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCEToken.h, строка 222 · function

```
uint32 UE::ShaderMinifier::SDCE::TSmallStringKeyFuncs::GetKeyHash(T Key)
```

AST · строки 222–225

```
224 Возвращает Key.XXHash32
```

<a id="sym-962343"></a>

## UE::ShaderMinifier::SDCE::FTokenizerStatic::FTokenizerStatic

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 35 · function

```
UE::ShaderMinifier::SDCE::FTokenizerStatic::FTokenizerStatic()
```

AST с фрагментами · строки 35–73

```
38 Операция — #define X(N, S) AddSegment(ETokenType::N, S);
39 Операция — UE_MINIFIER_SDCE_KEYWORD_TABLE
40 Операция — #undef X
43 Цикл — for (char C = '0'; C <= '9'; ++C)
45   Вызывает AddCharBit(AlphaNumericMask, C)
49 Цикл — for (char C = 'a'; C <= 'z'; ++C)
51   Вызывает AddCharBit(AlphaNumericMask, C)
52   Вызывает AddCharBit(AlphaMask, C)
56 Цикл — for (char C = 'A'; C <= 'Z'; ++C)
58   Вызывает AddCharBit(AlphaNumericMask, C)
59   Вызывает AddCharBit(AlphaMask, C)
63 Вызывает AddCharBit(AlphaNumericMask, '_')
64 Вызывает AddCharBit(AlphaMask, '_')
67 Вызывает AddCharBit(SpaceMask, ' ')
68 Вызывает AddCharBit(SpaceMask, '\f')
69 Вызывает AddCharBit(SpaceMask, '\r')
70 Вызывает AddCharBit(SpaceMask, '\n')
71 Вызывает AddCharBit(SpaceMask, '\t')
72 Вызывает AddCharBit(SpaceMask, '\v')
```

<a id="sym-962344"></a>

## UE::ShaderMinifier::SDCE::FTokenizerStatic::AddSegment

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 75 · function

```
void UE::ShaderMinifier::SDCE::FTokenizerStatic::AddSegment(ETokenType Type,const FLookupViewType & Value)
```

AST · строки 75–94

```
77 Объявляет — FTokenizerSegmentAnsiNode* Base = &SegmentRoot;
80 Цикл — for (int32 i = 0; i < Value.Len(); i++)
82   Объявляет — FLookupCharType Char = Value[i];
84   Объявляет — uint8 Index = static_cast<uint8>(Char);
85   Если (!Base->Trees[Index])
87     Записывает в Base->Trees[Index] значение &AnsiNodeAllocator[AnsiNodeAllocator.Emplace()]
90   Записывает в Base значение Base->Trees[Index]
93 Записывает в Base->Type значение Type
```

<a id="sym-962345"></a>

## UE::ShaderMinifier::SDCE::FTokenizerStatic::AddCharBit

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 96 · function

```
void UE::ShaderMinifier::SDCE::FTokenizerStatic::AddCharBit(uint32_t Set[],FLookupCharType Value)
```

AST · строки 96–100

```
98 Объявляет — uint8 Index = static_cast<uint8>(Value);
99 Обновляет Set[Index / 32] операцией |= с 1u << (Index % 32)
```

<a id="sym-962346"></a>

## UE::ShaderMinifier::SDCE::FTokenizerStatic::GetCharBit

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 102 · function

```
bool UE::ShaderMinifier::SDCE::FTokenizerStatic::GetCharBit(uint32_t Set[],FLookupCharType Value)
```

AST · строки 102–106

```
104 Объявляет — uint8 Index = static_cast<uint8>(Value);
105 Возвращает Set[Index / 32] & (1u << (Index % 32))
```

<a id="sym-962347"></a>

## UE::ShaderMinifier::SDCE::FTokenizerStatic::IsDigit

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 108 · function

```
bool UE::ShaderMinifier::SDCE::FTokenizerStatic::IsDigit(FLookupCharType Ch)
```

AST · строки 108–111

```
110 Возвращает Ch >= '0' && Ch <= '9'
```

<a id="sym-962348"></a>

## UE::ShaderMinifier::SDCE::FTokenizerStatic::IsAlphaNumeric

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 113 · function

```
bool UE::ShaderMinifier::SDCE::FTokenizerStatic::IsAlphaNumeric(FLookupCharType Ch)
```

Возвращает результат GetCharBit с аргументами AlphaNumericMask, Ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает GetCharBit(AlphaNumericMask, Ch)
```

<a id="sym-962349"></a>

## UE::ShaderMinifier::SDCE::FTokenizerStatic::IsAlpha

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 118 · function

```
bool UE::ShaderMinifier::SDCE::FTokenizerStatic::IsAlpha(FLookupCharType Ch)
```

Возвращает результат GetCharBit с аргументами AlphaMask, Ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает GetCharBit(AlphaMask, Ch)
```

<a id="sym-962350"></a>

## UE::ShaderMinifier::SDCE::FTokenizerStatic::IsSpace

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 123 · function

```
bool UE::ShaderMinifier::SDCE::FTokenizerStatic::IsSpace(FLookupCharType Ch)
```

Возвращает результат GetCharBit с аргументами SpaceMask, Ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает GetCharBit(SpaceMask, Ch)
```

<a id="sym-962351"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::FShallowTokenizer

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 143 · prototype

```
UE::ShaderMinifier::SDCE::FShallowTokenizer::FShallowTokenizer()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962352"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::FShallowTokenizer

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 146 · function

```
UE::ShaderMinifier::SDCE::FShallowTokenizer::FShallowTokenizer(FShallowTokenizer && rhs)
```

AST · строки 146–150

```
146 Инициализирует — : Token(rhs.Token), OpHead(rhs.OpHead), Begin(rhs.Begin), End(rhs.End)
149 Записывает в rhs.OpHead значение TokenizerInvalidOpHead
```

<a id="sym-962353"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::~FShallowTokenizer

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 152 · function

```
UE::ShaderMinifier::SDCE::FShallowTokenizer::~FShallowTokenizer()
```

Передаёт управление check с аргументами OpHead == TokenizerInvalidOpHead. Сам вызов записан как отдельная инструкция.

AST · строки 152–156

```
155 Вызывает check(OpHead == TokenizerInvalidOpHead)
```

<a id="sym-962354"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::operator =

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 158 · function

```
FShallowTokenizer & UE::ShaderMinifier::SDCE::FShallowTokenizer::operator =(FShallowTokenizer && rhs)
```

Границы Ctags · строки 158–169

```
160 Вызывает checkf(OpHead == TokenizerInvalidOpHead, TEXT("Assignment to a pending tokenizer"))
161 Записывает в Token значение rhs.Token
162 Записывает в OpHead значение rhs.OpHead
163 Записывает в Begin значение rhs.Begin
164 Записывает в End значение rhs.End
167 Записывает в rhs.OpHead значение TokenizerInvalidOpHead
168 Возвращает *this
```

<a id="sym-962355"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::Branch

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 172 · function

```
FShallowTokenizer UE::ShaderMinifier::SDCE::FShallowTokenizer::Branch() const
```

AST · строки 172–180

```
174 Объявляет — FShallowTokenizer Branch;
175 Записывает в Branch.OpHead значение OpHead
176 Записывает в Branch.Token значение Token
177 Записывает в Branch.Begin значение Begin
178 Записывает в Branch.End значение End
179 Возвращает Branch
```

<a id="sym-962356"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::Accept

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 183 · function

```
void UE::ShaderMinifier::SDCE::FShallowTokenizer::Accept(FShallowTokenizer & RHS)
```

AST · строки 183–191

```
186 Записывает в RHS.OpHead значение TokenizerInvalidOpHead
189 Записывает в Token значение RHS.Token
190 Записывает в Begin значение RHS.Begin
```

<a id="sym-962357"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::Is

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 194 · function

```
bool UE::ShaderMinifier::SDCE::FShallowTokenizer::Is(ETokenType Type)
```

Результат определяет оператор == для левого операнда Token.Type и правого операнда Type.

AST · строки 194–197

```
196 Возвращает Token.Type == Type
```

<a id="sym-962358"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::IsConsume

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 200 · function

```
bool UE::ShaderMinifier::SDCE::FShallowTokenizer::IsConsume(ETokenType Type)
```

AST · строки 200–209

```
202 Если (Is(Type))
204   Вызывает Next()
205   Возвращает true
208 Возвращает false
```

<a id="sym-962359"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::Next

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 212 · function

```
FToken UE::ShaderMinifier::SDCE::FShallowTokenizer::Next()
```

AST · строки 212–218

```
214 Объявляет — FToken CurrentToken = Token;
215 Вызывает SkipWhitespace()
216 Вызывает NextInternal()
217 Возвращает CurrentToken
```

<a id="sym-962360"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::NextInternal

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 221 · function

```
void UE::ShaderMinifier::SDCE::FShallowTokenizer::NextInternal()
```

AST · строки 221–369

```
223 Объявляет — FParseCharType* TokenStart = Begin;
224 Если (Begin >= End)
226   Завершает вызов без значения
230 Объявляет — FTokenizerStatic& Static = TokenizerStatic;
233 Если (Static.IsDigit(*Begin) || (*Begin == '.' && Static.IsDigit(PeekInternal(Begin, 1))))
235   Объявляет — bool bHasPunctuation = *Begin == '.';
236   Если (bHasPunctuation)
238     Операция — Begin++
242   Цикл с условием — while (Begin < End && (Static.IsDigit(*Begin) || (!bHasPunctuation && *Begin == '.')))
244     Операция — Begin++
248   Если (Begin < End)
250     Если (*Begin == 'x')
252       Операция — Begin++
253       Цикл с условием — while (Begin < End && Static.IsAlphaNumeric(*Begin))
255         Операция — Begin++
258     Иначе
258       Если (*Begin == 'b')
260         Операция — Begin++
261         Цикл с условием — while (Begin < End && Static.IsDigit(*Begin))
263           Операция — Begin++
266       Иначе
266         Если (*Begin == 'e')
268           Операция — Begin++
270           Если (*Begin == '+' || *Begin == '-')
272             Операция — Begin++
275           Цикл с условием — while (Begin < End && Static.IsDigit(*Begin))
277             Операция — Begin++
280         Иначе
280           Если (*Begin == '#')
282             Операция — Begin++
284             Цикл с условием — while (Begin < End && Static.IsAlpha(*Begin))
286               Операция — Begin++
292   Если (Begin < End)
294     Выбор ветви — switch (std::tolower(static_cast<uint8>(*Begin)))
296       Ветка default
297         Выходит из ближайшего цикла или switch — break;
298       Ветка 'u'
299       Ветка 'f'
300       Ветка 'd'
301         Операция — Begin++
305   Записывает в Token.Type значение ETokenType::Numeric
306   Записывает в Token.Begin значение TokenStart
307   Записывает в Token.Length значение Begin - TokenStart
308   Записывает в Token.XXHash32 значение FSmallStringView::Hash(TokenStart, Token.Length)
309   Завершает вызов без значения
313 Объявляет — FTokenizerSegmentAnsiNode* Tree = &Static.SegmentRoot;
316 Если (Tree->Trees[static_cast<uint8>(*Begin)])
318   Объявляет — FParseCharType* Shadow = Begin;
321   Цикл с условием — while (Shadow < End && Tree->Trees[static_cast<uint8>(*Shadow)])
323     Записывает в Tree значение Tree->Trees[static_cast<uint8>(*Shadow)]
324     Операция — Shadow++
328   Если (!Static.IsAlphaNumeric(*(Shadow - 1)) || (!Static.IsAlphaNumeric(*Shadow)))
330     Если (Tree->Type != ETokenType::Unknown)
332       Записывает в Token значение {}
333       Записывает в Token.Begin значение TokenStart
334       Записывает в Token.Type значение Tree->Type
335       Записывает в Begin значение Shadow
336       Завершает вызов без значения
342 Если (Static.IsAlpha(*Begin))
344   Цикл с условием — while (Begin < End && Static.IsAlphaNumeric(*Begin))
346     Операция — Begin++
349   Записывает в Token.Type значение ETokenType::ID
350   Записывает в Token.Begin значение TokenStart
351   Записывает в Token.Length значение Begin - TokenStart
352   Записывает в Token.XXHash32 значение FSmallStringView::Hash(TokenStart, Token.Length)
353   Завершает вызов без значения
357 Если (Begin >= End)
359   Записывает в Token.Begin значение End - 1
360   Записывает в Token.Type значение ETokenType::Unknown
361   Вызывает Token.SetIDNoHash(FParseViewType(End - 1, 1))
362   Завершает вызов без значения
366 Записывает в Token.Begin значение TokenStart
367 Записывает в Token.Type значение ETokenType::Unknown
368 Вызывает Token.SetIDNoHash(FParseViewType(TokenStart, ++Begin - TokenStart))
```

<a id="sym-962361"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::PeekInternal

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 372 · function

```
FParseCharType UE::ShaderMinifier::SDCE::FShallowTokenizer::PeekInternal(const FParseCharType * Cursor,uint32 Offset=0)
```

AST · строки 372–380

```
374 Если (Cursor + Offset >= End)
376   Возвращает 0
379 Возвращает *(Cursor + Offset)
```

<a id="sym-962362"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::SkipUntil

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 383 · function

```
bool UE::ShaderMinifier::SDCE::FShallowTokenizer::SkipUntil(FParseCharType Ch)
```

AST · строки 383–393

```
385 Цикл с условием — while (Begin < End && *Begin != Ch)
387   Операция — Begin++
390 Объявляет — bool bIs = *Begin == Ch;
391 Вызывает Next()
392 Возвращает bIs
```

<a id="sym-962363"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::SkipUntil

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 396 · function

```
bool UE::ShaderMinifier::SDCE::FShallowTokenizer::SkipUntil(FParseConstViewType ChSet)
```

AST · строки 396–406

```
398 Цикл с условием — while (Begin < End && !IsOneOf(*Begin, ChSet))
400   Операция — Begin++
403 Объявляет — bool bIs = IsOneOf(*Begin, ChSet);
404 Вызывает Next()
405 Возвращает bIs
```

<a id="sym-962364"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::SkipWhitespace

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 409 · function

```
void UE::ShaderMinifier::SDCE::FShallowTokenizer::SkipWhitespace()
```

AST · строки 409–433

```
411 Цикл с условием — while (Begin < End)
413   Если (TokenizerStatic.IsSpace(*Begin))
415     Операция — Begin++
419   Иначе
419     Если (*Begin == '#')
421       Цикл с условием — while (Begin < End && *Begin != '\n')
423         Операция — Begin++
428     Иначе
430       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962365"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::IsEOS

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 436 · function

```
bool UE::ShaderMinifier::SDCE::FShallowTokenizer::IsEOS()
```

AST · строки 436–440

```
438 Вызывает SkipWhitespace()
439 Возвращает Begin >= End
```

<a id="sym-962366"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::IsOneOf

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 443 · function

```
bool UE::ShaderMinifier::SDCE::FShallowTokenizer::IsOneOf(char Ch,FParseConstViewType ChSet)
```

AST · строки 443–454

```
445 Перебор — for (char Set : ChSet)
447   Если (Set == Ch)
449     Возвращает true
453 Возвращает false
```

<a id="sym-962367"></a>

## UE::ShaderMinifier::SDCE::FShallowTokenizer::Offset

Source/Developer/ShaderCompilerCommon/Private/SDCE/SDCETokenizer.h, строка 457 · function

```
uint32_t UE::ShaderMinifier::SDCE::FShallowTokenizer::Offset() const
```

AST · строки 457–460

```
459 Возвращает End - Begin
```

<a id="sym-962368"></a>

## IMPLEMENT_MODULE

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ShaderCompilerCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-962369"></a>

## GetNumUniformBuffersUsed

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 25 · function

```
int16 GetNumUniformBuffersUsed(const FShaderCompilerResourceTable & InSRT)
```

AST · строки 25–47

```
27 Объявляет — auto CountLambda = [&](const TArray<uint32>& In) { int16 LastIndex = -1; for (int32 i = 0; i < In.Num(); ++i) { auto BufferIndex = FRHIResourceTableEntry::GetUniformBufferIndex(In[i]); if (BufferIndex != static_cast<uint16>(FRHIResourceTableEntry::GetEndOfStreamToken()) ) { LastIndex = FMath::Max(LastIndex, (int16)BufferIndex); } } return LastIndex + 1; };
41 Объявляет — int16 Num = CountLambda(InSRT.SamplerMap);
42 Записывает в Num значение FMath::Max(Num, (int16)CountLambda(InSRT.ShaderResourceViewMap))
43 Записывает в Num значение FMath::Max(Num, (int16)CountLambda(InSRT.TextureMap))
44 Записывает в Num значение FMath::Max(Num, (int16)CountLambda(InSRT.UnorderedAccessViewMap))
45 Записывает в Num значение FMath::Max(Num, (int16)CountLambda(InSRT.ResourceCollectionMap))
46 Возвращает Num
```

<a id="sym-962370"></a>

## GetNumUniformBuffersUsed::__anon07e644ba0102

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 28 · function

```
GetNumUniformBuffersUsed::__anon07e644ba0102(const TArray<uint32>& In)
```

Лямбда AST · строки 28–40

```
27 Захват лямбды — [&]
29 Объявляет — int16 LastIndex = -1;
30 Цикл — for (int32 i = 0; i < In.Num(); ++i)
32   Объявляет — auto BufferIndex = FRHIResourceTableEntry::GetUniformBufferIndex(In[i]);
33   Если (BufferIndex != static_cast<uint16>(FRHIResourceTableEntry::GetEndOfStreamToken()) )
35     Записывает в LastIndex значение FMath::Max(LastIndex, (int16)BufferIndex)
39 Возвращает LastIndex + 1
```

<a id="sym-962371"></a>

## BuildResourceTableTokenStream

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 50 · function

```
void BuildResourceTableTokenStream(const TArray<uint32> & InResourceMap,int32 MaxBoundResourceTable,TArray<uint32> & OutTokenStream,bool bGenerateEmptyTokenStreamIfNoResources)
```

AST · строки 50–85

```
52 Если (bGenerateEmptyTokenStreamIfNoResources)
54   Если (InResourceMap.Num() == 0)
56     Завершает вызов без значения
61 Объявляет — TArray<uint32> SortedResourceMap = InResourceMap;
62 Вызывает SortedResourceMap.Sort()
66 Вызывает OutTokenStream.AddZeroed(MaxBoundResourceTable+1)
67 Объявляет — auto LastBufferIndex = FRHIResourceTableEntry::GetEndOfStreamToken();
68 Цикл — for (int32 i = 0; i < SortedResourceMap.Num(); ++i)
70   Объявляет — auto BufferIndex = FRHIResourceTableEntry::GetUniformBufferIndex(SortedResourceMap[i]);
71   Если (BufferIndex != LastBufferIndex)
74     Записывает в OutTokenStream[BufferIndex] значение OutTokenStream.Num()
75     Записывает в LastBufferIndex значение BufferIndex
77   Вызывает OutTokenStream.Add(SortedResourceMap[i])
81 Если (OutTokenStream.Num())
83   Вызывает OutTokenStream.Add(FRHIResourceTableEntry::GetEndOfStreamToken())
```

<a id="sym-962372"></a>

## UE::ShaderCompilerCommon::BuildShaderResourceTable

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 87 · function

```
void UE::ShaderCompilerCommon::BuildShaderResourceTable(const FShaderCompilerResourceTable & GenericSRT,FShaderResourceTable & OutSRT,bool bGenerateEmptyTokenStreamIfNoResources)
```

Границы Ctags · строки 87–100

```
90 Записывает в OutSRT.ResourceTableBits значение GenericSRT.ResourceTableBits
92 Записывает в OutSRT.ResourceTableLayoutHashes значение GenericSRT.ResourceTableLayoutHashes
95 Вызывает BuildResourceTableTokenStream(GenericSRT.TextureMap, GenericSRT.MaxBoundResourceTable, OutSRT.TextureMap, bGenerateEmptyTokenStreamIfNoResources)
96 Вызывает BuildResourceTableTokenStream(GenericSRT.ShaderResourceViewMap, GenericSRT.MaxBoundResourceTable, OutSRT.ShaderResourceViewMap, bGenerateEmptyTokenStreamIfNoResources)
97 Вызывает BuildResourceTableTokenStream(GenericSRT.SamplerMap, GenericSRT.MaxBoundResourceTable, OutSRT.SamplerMap, bGenerateEmptyTokenStreamIfNoResources)
98 Вызывает BuildResourceTableTokenStream(GenericSRT.UnorderedAccessViewMap, GenericSRT.MaxBoundResourceTable, OutSRT.UnorderedAccessViewMap, bGenerateEmptyTokenStreamIfNoResources)
99 Вызывает BuildResourceTableTokenStream(GenericSRT.ResourceCollectionMap, GenericSRT.MaxBoundResourceTable, OutSRT.ResourceCollectionMap, bGenerateEmptyTokenStreamIfNoResources)
```

<a id="sym-962373"></a>

## DoesUniformBufferNeedReflectedMembers

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 102 · function

```
bool DoesUniformBufferNeedReflectedMembers(const TMap<FString,FUniformBufferEntry> & UniformBufferMap,FStringView UniformBufferName)
```

AST · строки 102–112

```
104 Объявляет — FStringView AdjustedUniformBufferName(UE::ShaderCompilerCommon::RemoveConstantBufferPrefix(UniformBufferName));
106 Если (const FUniformBufferEntry* Entry = UniformBufferMap.FindByHash(GetTypeHash(AdjustedUniformBufferName), AdjustedUniformBufferName))
108   Возвращает EnumHasAnyFlags(Entry->Flags, ERHIUniformBufferFlags::NeedsReflectedMembers)
111 Возвращает false
```

<a id="sym-962374"></a>

## BuildResourceTableMapping

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 114 · function

```
bool BuildResourceTableMapping(const FShaderResourceTableMap & ResourceTableMap,const TMap<FString,FUniformBufferEntry> & UniformBufferMap,TBitArray<> & UsedUniformBufferSlots,FShaderParameterMap & ParameterMap,FShaderCompilerResourceTable & OutSRT)
```

AST · строки 114–229

```
121 Вызывает check(OutSRT.ResourceTableBits == 0)
122 Вызывает check(OutSRT.ResourceTableLayoutHashes.Num() == 0)
125 Объявляет — int32 MaxBoundResourceTable = -1;
128 Перебор — for (const FUniformResourceEntry& Entry : ResourceTableMap.Resources)
130   Объявляет — const FString& Name = Entry.UniformBufferMemberName;
133   Если (TOptional<FParameterAllocation> Allocation = ParameterMap.FindAndRemoveParameterAllocation(Name))
135     Объявляет — FStringView UniformBufferName = Entry.GetUniformBufferName();
137     Объявляет — const EShaderParameterType ParameterType = Allocation->Type;
138     Объявляет — const bool bBindlessParameter = IsParameterBindless(ParameterType);
141     Объявляет — const uint16 BaseIndex = bBindlessParameter ? 0 : Allocation->BaseIndex;
143     Если (DoesUniformBufferNeedReflectedMembers(UniformBufferMap, UniformBufferName))
145       Объявляет — FString RenamedMember = Name.Replace(TEXT("_"), TEXT("."));
146       Вызывает ParameterMap.AddParameterAllocation(*RenamedMember, Allocation->BufferIndex, Allocation->BaseIndex, Allocation->Size, Allocation->Type)
149       Вызывает ParameterMap.FindParameterAllocation(RenamedMember)
152     Объявляет — uint16 UniformBufferIndex = INDEX_NONE;
155     Если (TOptional<FParameterAllocation> UniformBufferParameter = ParameterMap.FindParameterAllocation(UniformBufferName))
157       Записывает в UniformBufferIndex значение UniformBufferParameter->BufferIndex
159     Иначе
161       Записывает в UniformBufferIndex значение UsedUniformBufferSlots.FindAndSetFirstZeroBit()
162       Вызывает ParameterMap.AddParameterAllocation(UniformBufferName, UniformBufferIndex, 0, 0, EShaderParameterType::UniformBuffer)
166     Если (UniformBufferIndex >= sizeof(OutSRT.ResourceTableBits) * 8)
168       Возвращает false
170     Обновляет OutSRT.ResourceTableBits операцией |= с (1 << UniformBufferIndex)
173     Записывает в MaxBoundResourceTable значение FMath::Max<int32>(MaxBoundResourceTable, (int32)UniformBufferIndex)
175     Объявляет — auto ResourceMap = FRHIResourceTableEntry::Create(UniformBufferIndex, Entry.ResourceIndex, BaseIndex);
176     Выбор ветви — switch( Entry.Type )
178       Ветка UBMT_TEXTURE
179       Ветка UBMT_RDG_TEXTURE
180         Вызывает OutSRT.TextureMap.Add(ResourceMap)
181         Выходит из ближайшего цикла или switch — break;
182       Ветка UBMT_SAMPLER
183         Вызывает OutSRT.SamplerMap.Add(ResourceMap)
184         Выходит из ближайшего цикла или switch — break;
185       Ветка UBMT_SRV
186       Ветка UBMT_RDG_TEXTURE_SRV
187       Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
188       Ветка UBMT_RDG_BUFFER_SRV
189         Вызывает OutSRT.ShaderResourceViewMap.Add(ResourceMap)
190         Выходит из ближайшего цикла или switch — break;
191       Ветка UBMT_RESOURCE_COLLECTION
192         Вызывает OutSRT.ResourceCollectionMap.Add(ResourceMap)
193         Выходит из ближайшего цикла или switch — break;
194       Ветка UBMT_UAV
195       Ветка UBMT_RDG_TEXTURE_UAV
196       Ветка UBMT_RDG_BUFFER_UAV
197         Вызывает OutSRT.UnorderedAccessViewMap.Add(ResourceMap)
198         Выходит из ближайшего цикла или switch — break;
199       Ветка default
200         Возвращает false
207 Перебор — for (const TPair<FString, FParameterAllocation>& KeyValue : ParameterMap.GetParameterMap())
209   Объявляет — const FString& UniformBufferName = KeyValue.Key;
210   Объявляет — const FParameterAllocation& UniformBufferParameter = KeyValue.Value;
212   Если (UniformBufferParameter.Type == EShaderParameterType::UniformBuffer)
214     Если (OutSRT.ResourceTableLayoutHashes.Num() <= UniformBufferParameter.BufferIndex)
216       Вызывает OutSRT.ResourceTableLayoutHashes.SetNumZeroed(UniformBufferParameter.BufferIndex + 1)
220     Если (const FUniformBufferEntry* UniformBufferEntry = UniformBufferMap.Find(UniformBufferName))
222       Записывает в OutSRT.ResourceTableLayoutHashes[UniformBufferParameter.BufferIndex] значение UniformBufferEntry->LayoutHash
227 Записывает в OutSRT.MaxBoundResourceTable значение MaxBoundResourceTable
228 Возвращает true
```

<a id="sym-962375"></a>

## CullGlobalUniformBuffers

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 231 · function

```
void CullGlobalUniformBuffers(const TMap<FString,FUniformBufferEntry> & UniformBufferMap,FShaderParameterMap & ParameterMap)
```

AST · строки 231–249

```
233 Объявляет — TArray<FString> ParameterNames;
234 Вызывает ParameterMap.GetAllParameterNames(ParameterNames)
236 Перебор — for (const FString& Name : ParameterNames)
238   Если (const FUniformBufferEntry* UniformBufferEntry = UniformBufferMap.Find(*Name))
241     Если (EnumHasAnyFlags(UniformBufferEntry->BindingFlags, EUniformBufferBindingFlags::Shader))
243       Переходит к следующей итерации — continue;
246     Вызывает ParameterMap.RemoveParameterAllocation(Name)
```

<a id="sym-962376"></a>

## IsSpaceOrTabOrEOL

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 252 · function

```
bool IsSpaceOrTabOrEOL(CharType Char)
```

AST · строки 252–255

```
254 Возвращает Char == ' ' || Char == '\t' || Char == '\n' || Char == '\r'
```

<a id="sym-962377"></a>

## FindNextChar

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 258 · function

```
const StrCharType * FindNextChar(const StrCharType * ReadStart,SearchCharType SearchChar)
```

AST · строки 258–266

```
260 Объявляет — const StrCharType* SearchPtr = ReadStart;
261 Цикл с условием — while (*SearchPtr && *SearchPtr != SearchChar)
263   Операция — SearchPtr++
265 Возвращает SearchPtr
```

<a id="sym-962378"></a>

## FindNextWhitespace

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 269 · function

```
const CharType * FindNextWhitespace(const CharType * StringPtr)
```

AST · строки 269–284

```
271 Цикл с условием — while (*StringPtr && !IsSpaceOrTabOrEOL(*StringPtr))
273   Операция — StringPtr++
276 Если (*StringPtr && IsSpaceOrTabOrEOL(*StringPtr))
278   Возвращает StringPtr
280 Иначе
282   Возвращает nullptr
```

<a id="sym-962379"></a>

## FindNextNonWhitespace

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 287 · function

```
const CharType * FindNextNonWhitespace(const CharType * StringPtr)
```

AST · строки 287–300

```
289 Цикл с условием — while (*StringPtr && IsSpaceOrTabOrEOL(*StringPtr))
291   Операция — StringPtr++
294 Если (*StringPtr && !IsSpaceOrTabOrEOL(*StringPtr))
296   Возвращает StringPtr
299 Возвращает nullptr
```

<a id="sym-962380"></a>

## FindPreviousNonWhitespace

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 303 · function

```
const CharType * FindPreviousNonWhitespace(const CharType * StringPtr)
```

AST · строки 303–316

```
305 Тело цикла — do
307   Операция — StringPtr--
305 Условие продолжения — (*StringPtr && IsSpaceOrTabOrEOL(*StringPtr))
310 Если (*StringPtr && !IsSpaceOrTabOrEOL(*StringPtr))
312   Возвращает StringPtr
315 Возвращает nullptr
```

<a id="sym-962381"></a>

## FindMatchingClosingParenthesis

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 319 · function

```
const CharType * FindMatchingClosingParenthesis(const CharType * OpeningCharPtr)
```

AST · строки 319–319

```
319 Возвращает FindMatchingBlock<CharType>(OpeningCharPtr, '(', ')')
```

<a id="sym-962382"></a>

## IsValidHLSLIdentifierCharacter

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 323 · function

```
bool IsValidHLSLIdentifierCharacter(CharType Char)
```

AST · строки 323–329

```
325 Возвращает (Char >= 'a' && Char <= 'z') || (Char >= 'A' && Char <= 'Z') || (Char >= '0' && Char <= '9') || Char == '_'
```

<a id="sym-962383"></a>

## ParseHLSLTypeName

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 331 · function

```
void ParseHLSLTypeName(const TCHAR * SearchString,const TCHAR * & TypeNameStartPtr,const TCHAR * & TypeNameEndPtr)
```

AST · строки 331–365

```
333 Записывает в TypeNameStartPtr значение FindNextNonWhitespace(SearchString)
334 Вызывает check(TypeNameStartPtr)
336 Записывает в TypeNameEndPtr значение TypeNameStartPtr
337 Объявляет — int32 Depth = 0;
339 Объявляет — const TCHAR* NextWhitespace = FindNextWhitespace(TypeNameStartPtr);
340 Объявляет — const TCHAR* PotentialExtraTypeInfoPtr = NextWhitespace ? FindNextNonWhitespace(NextWhitespace) : nullptr;
343 Цикл с условием — while (*TypeNameEndPtr)
345   Если (*TypeNameEndPtr == '<')
347     Операция — Depth++
349   Иначе
349     Если (*TypeNameEndPtr == '>')
351       Операция — Depth--
353     Иначе
353       Если (Depth == 0 && IsSpaceOrTabOrEOL(*TypeNameEndPtr) // If we found a '<', we must not accept any whitespace before it && (!PotentialExtraTypeInfoPtr || *PotentialExtraTypeInfoPtr != '<' || TypeNameEndPtr > PotentialExtraTypeInfoPtr))
358         Выходит из ближайшего цикла или switch — break;
361   Операция — TypeNameEndPtr++
364 Вызывает check(TypeNameEndPtr)
```

<a id="sym-962384"></a>

## ParseHLSLSymbolName

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 368 · function

```
ViewType ParseHLSLSymbolName(const CharType * SearchString)
```

AST · строки 368–380

```
370 Объявляет — const CharType* SymbolNameStartPtr = FindNextNonWhitespace(SearchString);
371 Вызывает check(SymbolNameStartPtr)
373 Объявляет — const CharType* SymbolNameEndPtr = SymbolNameStartPtr;
374 Цикл с условием — while (*SymbolNameEndPtr && IsValidHLSLIdentifierCharacter(*SymbolNameEndPtr))
376   Операция — SymbolNameEndPtr++
379 Возвращает ViewType(SymbolNameStartPtr, SymbolNameEndPtr - SymbolNameStartPtr)
```

<a id="sym-962385"></a>

## ParseHLSLSymbolName

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 382 · function

```
const TCHAR * ParseHLSLSymbolName(const TCHAR * SearchString,FString & SymbolName)
```

AST · строки 382–389

```
384 Объявляет — FStringView Result = ParseHLSLSymbolName<TCHAR, FStringView>(SearchString);
386 Записывает в SymbolName значение FString(Result)
388 Возвращает Result.GetData() + Result.Len()
```

<a id="sym-962386"></a>

## FindNextHLSLDefinitionOfType

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 391 · function

```
FStringView FindNextHLSLDefinitionOfType(FStringView Typename,FStringView StartPos)
```

AST · строки 391–410

```
394 Объявляет — const TCHAR* NextWhitespace;
395 Объявляет — const TCHAR* NextNonWhitespace;
396 Объявляет — FStringView SymbolName;
398 Записывает в NextWhitespace значение FindNextWhitespace(StartPos.GetData())
399 Если (NextWhitespace == StartPos.GetData())
401   Записывает в NextNonWhitespace значение FindNextNonWhitespace(NextWhitespace)
402   Записывает в SymbolName значение ParseHLSLSymbolName<TCHAR, FStringView>(NextNonWhitespace)
403   Записывает в NextNonWhitespace значение FindNextNonWhitespace(NextNonWhitespace + SymbolName.Len())
404   Если (NextNonWhitespace && (*NextNonWhitespace == ';'))
406     Возвращает SymbolName
409 Возвращает {}
```

<a id="sym-962387"></a>

## UE::ShaderCompilerCommon::RemoveConstantBufferPrefix

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 412 · function

```
FStringView UE::ShaderCompilerCommon::RemoveConstantBufferPrefix(FStringView InName)
```

Границы Ctags · строки 412–415

```
414 Возвращает UE::String::RemoveFromStart(InName, FStringView(UE::ShaderCompilerCommon::kUniformBufferConstantBufferPrefix))
```

<a id="sym-962388"></a>

## UE::ShaderCompilerCommon::RemoveConstantBufferPrefix

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 417 · function

```
FString UE::ShaderCompilerCommon::RemoveConstantBufferPrefix(const FString & InName)
```

Границы Ctags · строки 417–420

```
419 Возвращает FString(RemoveConstantBufferPrefix(FStringView(InName)))
```

<a id="sym-962389"></a>

## UE::ShaderCompilerCommon::ValidatePackedResourceCounts

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 422 · function

```
bool UE::ShaderCompilerCommon::ValidatePackedResourceCounts(FShaderCompilerOutput & Output,const FShaderCodePackedResourceCounts & PackedResourceCounts)
```

Границы Ctags · строки 422–459

```
424 Если (Output.bSucceeded)
426   Объявляет — auto GetAllResourcesOfType = [&](EShaderParameterType InType) { const TArray<FStringView> AllNames = Output.ParameterMap.GetAllParameterNamesOfType(InType); if (AllNames.IsEmpty()) { return FString(); } return FString::Join(AllNames, TEXT(", ")); };
436   Если (EnumHasAnyFlags(PackedResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources) && PackedResourceCounts.NumSRVs > 0)
438     Объявляет — const FString Names = GetAllResourcesOfType(EShaderParameterType::SRV);
439     Вызывает Output.AddErrorf(TEXT("Shader is mixing bindless resources with non-bindless resources. %d SRV slots were detected: %s"), PackedResourceCounts.NumSRVs, *Names)
440     Записывает в Output.bSucceeded значение false
443   Если (EnumHasAnyFlags(PackedResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources) && PackedResourceCounts.NumUAVs > 0)
445     Объявляет — const FString Names = GetAllResourcesOfType(EShaderParameterType::UAV);
446     Вызывает Output.AddErrorf(TEXT("Shader is mixing bindless resources with non-bindless resources. %d UAV slots were detected: %s"), PackedResourceCounts.NumUAVs, *Names)
447     Записывает в Output.bSucceeded значение false
450   Если (EnumHasAnyFlags(PackedResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessSamplers) && PackedResourceCounts.NumSamplers > 0)
452     Объявляет — const FString Names = GetAllResourcesOfType(EShaderParameterType::Sampler);
453     Вызывает Output.AddErrorf(TEXT("Shader is mixing bindless samplers with non-bindless samplers. %d sampler slots were detected: %s"), PackedResourceCounts.NumSamplers, *Names)
454     Записывает в Output.bSucceeded значение false
458 Возвращает Output.bSucceeded
```

<a id="sym-962390"></a>

## UE::ShaderCompilerCommon::ValidatePackedResourceCounts::__anon07e644ba0202

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 427 · function

```
UE::ShaderCompilerCommon::ValidatePackedResourceCounts::__anon07e644ba0202(EShaderParameterType InType)
```

Лямбда AST · строки 427–434

```
426 Захват лямбды — [&]
428 Объявляет — const TArray<FStringView> AllNames = Output.ParameterMap.GetAllParameterNamesOfType(InType);
429 Если (AllNames.IsEmpty())
431   Возвращает FString()
433 Возвращает FString::Join(AllNames, TEXT(", "))
```

<a id="sym-962391"></a>

## UE::ShaderCompilerCommon::ParseRayTracingEntryPoint

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 461 · function

```
void UE::ShaderCompilerCommon::ParseRayTracingEntryPoint(const FStringView & Input,FStringView & OutMain,FStringView & OutAnyHit,FStringView & OutIntersection)
```

Границы Ctags · строки 461–494

```
463 Объявляет — auto ParseEntry = [&Input](const FStringView& Marker) { FStringView Result; const int32 BeginIndex = UE::String::FindFirst(Input, Marker, ESearchCase::IgnoreCase); if (BeginIndex != INDEX_NONE) { int32 EndIndex = UE::String::FindFirst(Input.Mid(BeginIndex), TEXTVIEW(" "), ESearchCase::IgnoreCase); if (EndIndex == INDEX_NONE) { EndIndex = Input.Len() + 1; } else { EndIndex += BeginIndex; } const int32 MarkerLen = Marker.Len(); const int32 Count = EndIndex - BeginIndex; Result = Input.Mid(BeginIndex + MarkerLen, Count - MarkerLen); } return Result; };
485 Записывает в OutMain значение ParseEntry(TEXTVIEW("closesthit="))
486 Записывает в OutAnyHit значение ParseEntry(TEXTVIEW("anyhit="))
487 Записывает в OutIntersection значение ParseEntry(TEXTVIEW("intersection="))
490 Если (OutMain.IsEmpty() && OutAnyHit.IsEmpty() && OutIntersection.IsEmpty())
492   Записывает в OutMain значение Input
```

<a id="sym-962392"></a>

## UE::ShaderCompilerCommon::ParseRayTracingEntryPoint::__anon07e644ba0302

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 464 · function

```
UE::ShaderCompilerCommon::ParseRayTracingEntryPoint::__anon07e644ba0302(const FStringView& Marker)
```

Лямбда AST · строки 464–483

```
463 Захват лямбды — [&Input]
465 Объявляет — FStringView Result;
466 Объявляет — const int32 BeginIndex = UE::String::FindFirst(Input, Marker, ESearchCase::IgnoreCase);
467 Если (BeginIndex != INDEX_NONE)
469   Объявляет — int32 EndIndex = UE::String::FindFirst(Input.Mid(BeginIndex), TEXTVIEW(" "), ESearchCase::IgnoreCase);
470   Если (EndIndex == INDEX_NONE)
472     Записывает в EndIndex значение Input.Len() + 1
474   Иначе
476     Обновляет EndIndex операцией += с BeginIndex
478   Объявляет — const int32 MarkerLen = Marker.Len();
479   Объявляет — const int32 Count = EndIndex - BeginIndex;
480   Записывает в Result значение Input.Mid(BeginIndex + MarkerLen, Count - MarkerLen)
482 Возвращает Result
```

<a id="sym-962393"></a>

## UE::ShaderCompilerCommon::ParseRayTracingEntryPoint

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 496 · function

```
void UE::ShaderCompilerCommon::ParseRayTracingEntryPoint(const FString & Input,FString & OutMain,FString & OutAnyHit,FString & OutIntersection)
```

Границы Ctags · строки 496–506

```
498 Объявляет — FStringView OutMainView;
499 Объявляет — FStringView OutAnyHitView;
500 Объявляет — FStringView OutIntersectionView;
501 Вызывает ParseRayTracingEntryPoint(Input, OutMainView, OutAnyHitView, OutIntersectionView)
503 Записывает в OutMain значение OutMainView
504 Записывает в OutAnyHit значение OutAnyHitView
505 Записывает в OutIntersection значение OutIntersectionView
```

<a id="sym-962394"></a>

## UE::ShaderCompilerCommon::RemoveDeadCode

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 509 · function

```
bool UE::ShaderCompilerCommon::RemoveDeadCode(FShaderSource & InOutPreprocessedShaderSource,TConstArrayView<FStringView> InRequiredSymbols,TArray<FShaderCompilerError> & OutErrors)
```

Границы Ctags · строки 509–544

```
511 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveDeadCode)
513 Объявляет — UE::ShaderMinifier::EMinifyShaderFlags ExtraFlags = UE::ShaderMinifier::EMinifyShaderFlags::None;
515 Ветка препроцессора — #if 0 // Extra features that may be useful during development / debugging
516   Обновляет ExtraFlags операцией |= с UE::ShaderMinifier::EMinifyShaderFlags::OutputReasons // Output a comment every struct/function describing why it was included (i.e. which code block uses it) | UE::ShaderMinifier::EMinifyShaderFlags::OutputStats
520 Объявляет — TArray<FShaderSource::FStringType> ConvertedRequiredSymbols;
521 Объявляет — TArray<FShaderSource::FViewType> RequiredSymbolViews;
522 Перебор — for (FStringView InSymbol : InRequiredSymbols)
524   Объявляет — FShaderSource::FStringType& ConvertedString = ConvertedRequiredSymbols.AddDefaulted_GetRef();
525   Вызывает ConvertedString.Append(InSymbol)
526   Вызывает RequiredSymbolViews.Add(FShaderSource::FViewType(ConvertedString))
529 Объявляет — UE::ShaderMinifier::FMinifiedShader Minified = UE::ShaderMinifier::Minify(InOutPreprocessedShaderSource, RequiredSymbolViews, UE::ShaderMinifier::EMinifyShaderFlags::OutputCommentLines // Preserve comments that were left after preprocessing | UE::ShaderMinifier::EMinifyShaderFlags::OutputLines // Emit #line directives | ExtraFlags);
534 Если (Minified.Success())
536   Записывает в InOutPreprocessedShaderSource значение MoveTemp(Minified.Code)
537   Возвращает true
539 Иначе
541   Вызывает OutErrors.Add(TEXT("warning: Shader minification failed."))
542   Возвращает false
```

<a id="sym-962395"></a>

## UE::ShaderCompilerCommon::RemoveDeadCode

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 546 · function

```
bool UE::ShaderCompilerCommon::RemoveDeadCode(FShaderSource & InOutPreprocessedShaderSource,const FString & EntryPoint,TArray<FShaderCompilerError> & OutErrors)
```

Возвращает результат UE::ShaderCompilerCommon::RemoveDeadCode с аргументами InOutPreprocessedShaderSource, EntryPoint, {}, OutErrors. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 546–549

```
548 Возвращает UE::ShaderCompilerCommon::RemoveDeadCode(InOutPreprocessedShaderSource, EntryPoint, {}, OutErrors)
```

<a id="sym-962396"></a>

## UE::ShaderCompilerCommon::RemoveDeadCode

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 551 · function

```
bool UE::ShaderCompilerCommon::RemoveDeadCode(FShaderSource & InOutPreprocessedShaderSource,const FString & EntryPoint,TConstArrayView<FStringView> InRequiredSymbols,TArray<FShaderCompilerError> & OutErrors)
```

Границы Ctags · строки 551–578

```
553 Объявляет — TArray<FStringView> RequiredSymbols;
555 Объявляет — FStringView EntryMain;
556 Объявляет — FStringView EntryAnyHit;
557 Объявляет — FStringView EntryIntersection;
558 Вызывает UE::ShaderCompilerCommon::ParseRayTracingEntryPoint(EntryPoint, EntryMain, EntryAnyHit, EntryIntersection)
560 Вызывает RequiredSymbols.Add(EntryMain)
562 Если (!EntryAnyHit.IsEmpty())
564   Вызывает RequiredSymbols.Add(EntryAnyHit)
567 Если (!EntryIntersection.IsEmpty())
569   Вызывает RequiredSymbols.Add(EntryIntersection)
572 Перебор — for (FStringView Symbol : InRequiredSymbols)
574   Вызывает RequiredSymbols.Add(Symbol)
577 Возвращает UE::ShaderCompilerCommon::RemoveDeadCode(InOutPreprocessedShaderSource, RequiredSymbols, OutErrors)
```

<a id="sym-962397"></a>

## IsDescriptorRangeParameter

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 580 · function

```
bool IsDescriptorRangeParameter(const FShaderParameterParser & ShaderParameterParser,FStringView MemberName)
```

AST · строки 580–587

```
582 Если (const FShaderParameterParser::FParsedShaderParameter* ParsedParameter = ShaderParameterParser.FindParameterInfosUnsafe(MemberName))
584   Возвращает (ParsedParameter->BaseType == UBMT_DESCRIPTOR_RANGE)
586 Возвращает false
```

<a id="sym-962398"></a>

## HandleReflectedGlobalConstantBufferMember

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 589 · function

```
void HandleReflectedGlobalConstantBufferMember(const FShaderCompilerInput & Input,const FShaderParameterParser & ShaderParameterParser,FStringView InMemberName,uint32 ConstantBufferIndex,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & Output)
```

AST · строки 589–614

```
599 Объявляет — FStringView MemberName = InMemberName;
600 Объявляет — EShaderParameterType ParameterType = FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(MemberName);
602 Если (ParameterType == EShaderParameterType::LooseData && IsDescriptorRangeParameter(ShaderParameterParser, MemberName))
604   Записывает в ParameterType значение EShaderParameterType::DescriptorRange
607 Вызывает Output.ParameterMap.AddParameterAllocation( MemberName, ConstantBufferIndex, ReflectionOffset, ReflectionSize, ParameterType )
```

<a id="sym-962399"></a>

## HandleReflectedGlobalConstantBufferMember

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 616 · function

```
void HandleReflectedGlobalConstantBufferMember(FStringView InMemberName,uint32 ConstantBufferIndex,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & Output)
```

AST · строки 616–634

```
624 Объявляет — FStringView MemberName = InMemberName;
625 Объявляет — const EShaderParameterType ParameterType = FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(MemberName);
627 Вызывает Output.ParameterMap.AddParameterAllocation( MemberName, ConstantBufferIndex, ReflectionOffset, ReflectionSize, ParameterType )
```

<a id="sym-962400"></a>

## HandleReflectedUniformBufferConstantBufferMember

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 636 · function

```
void HandleReflectedUniformBufferConstantBufferMember(const FShaderCompilerInput & Input,EUniformBufferMemberReflectionReason Reason,FStringView UniformBufferName,int32 UniformBufferSlot,FStringView InMemberName,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & Output)
```

AST · строки 636–678

```
647 Объявляет — FStringView MemberName = InMemberName;
648 Объявляет — const EShaderParameterType ParameterType = FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(MemberName);
650 Объявляет — bool bAdd = EnumHasAnyFlags(Reason, EUniformBufferMemberReflectionReason::NeedsReflection);
651 Если (EnumHasAnyFlags(Reason, EUniformBufferMemberReflectionReason::Bindless))
653   Обновляет bAdd операцией |= с (ParameterType != EShaderParameterType::LooseData)
656 Если (EnumHasAnyFlags(Reason, EUniformBufferMemberReflectionReason::MaterialUBBindError))
658   Операция — #define SVARG(N) N.Len(), N.GetData()
659   Вызывает Output.AddErrorf(TEXT("%s: Unauthorized to use %.*s from %.*s at frequency %s"), *Input.GenerateShaderName(), SVARG(InMemberName), SVARG(UniformBufferName), GetShaderFrequencyString(Output.Target.GetFrequency()))
664   Операция — #undef SVARG
665   Записывает в Output.bSucceeded значение false
668 Если (bAdd)
670   Вызывает Output.ParameterMap.AddParameterAllocation( MemberName, UniformBufferSlot, ReflectionOffset, 1, ParameterType )
```

<a id="sym-962401"></a>

## HandleReflectedRootConstantBufferMember

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 680 · function

```
void HandleReflectedRootConstantBufferMember(const FShaderCompilerInput & Input,const FShaderParameterParser & ShaderParameterParser,FStringView InMemberName,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & Output)
```

AST · строки 680–710

```
689 Вызывает ShaderParameterParser.ValidateShaderParameterType(Input, InMemberName, ReflectionOffset, ReflectionSize, Output)
691 Объявляет — FStringView MemberName = InMemberName;
692 Объявляет — EShaderParameterType ParameterType = FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(MemberName);
694 Если (ParameterType == EShaderParameterType::LooseData && IsDescriptorRangeParameter(ShaderParameterParser, MemberName))
696   Записывает в ParameterType значение EShaderParameterType::DescriptorRange
700 Если (ParameterType != EShaderParameterType::LooseData)
702   Вызывает Output.ParameterMap.AddParameterAllocation( MemberName, FShaderParametersMetadata::kRootCBufferBindingIndex, ReflectionOffset, 1, ParameterType )
```

<a id="sym-962402"></a>

## HandleReflectedRootConstantBuffer

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 712 · function

```
void HandleReflectedRootConstantBuffer(int32 ConstantBufferSize,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 712–723

```
717 Вызывает CompilerOutput.ParameterMap.AddParameterAllocation( FShaderParametersMetadata::kRootUniformBufferBindingName, FShaderParametersMetadata::kRootCBufferBindingIndex, 0, static_cast<uint16>(ConstantBufferSize), EShaderParameterType::LooseData)
```

<a id="sym-962403"></a>

## VerifyBoundUniform

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 725 · function

```
bool VerifyBoundUniform(const FShaderCompilerInput & Input,FStringView UniformBufferName)
```

AST · строки 725–741

```
727 Объявляет — EShaderFrequency ShaderFrequency = Input.Target.GetFrequency();
728 Объявляет — bool bUsesMaterialVSUB = (ShaderFrequency == SF_Vertex || ShaderFrequency == SF_Mesh);
729 Если (!bUsesMaterialVSUB)
731   Записывает в bUsesMaterialVSUB значение Input.Environment.GetCompileArgument(TEXT("SHADER_USES_ONLY_VERTEX_DATA"), false) && Input.Environment.GetCompileArgument(TEXT("SHADER_SUPPORTS_MATERIAL_VS_UB"), false)
734 Объявляет — const TArray<FString>& DisallowedUniformBufferNames = (bUsesMaterialVSUB) ? Input.VSDisallowedUniformBufferNames : Input.NonVSDisallowedUniformBufferNames;
735 Если (DisallowedUniformBufferNames.Contains(UniformBufferName))
737   Возвращает false
740 Возвращает true
```

<a id="sym-962404"></a>

## HandleReflectedUniformBuffer

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 743 · function

```
void HandleReflectedUniformBuffer(const FShaderCompilerInput & Input,FStringView UniformBufferName,int32 ReflectionSlot,int32 BaseIndex,int32 BufferSize,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 743–776

```
752 Объявляет — FStringView AdjustedUniformBufferName(UE::ShaderCompilerCommon::RemoveConstantBufferPrefix(UniformBufferName));
754 Вызывает CompilerOutput.ParameterMap.AddParameterAllocation( AdjustedUniformBufferName, ReflectionSlot, BaseIndex, BufferSize, EShaderParameterType::UniformBuffer )
762 Если (!VerifyBoundUniform(Input, AdjustedUniformBufferName))
764   Операция — #define SVARG(N) N.Len(), N.GetData()
765   Объявляет — FString ErrorMessage = FString::Printf(TEXT("%s: Unauthorized to use from %.*s at frequency %s"), *Input.GenerateShaderName(), SVARG(AdjustedUniformBufferName), GetShaderFrequencyString(CompilerOutput.Target.GetFrequency()));
769   Операция — #undef SVARG
771   Объявляет — FShaderCompilerError Error(MoveTemp(ErrorMessage));
772   Вызывает CompilerOutput.Errors.Add(Error)
773   Записывает в CompilerOutput.bSucceeded значение false
```

<a id="sym-962405"></a>

## ShouldReflectUniformBufferMembers

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 778 · function

```
EUniformBufferMemberReflectionReason ShouldReflectUniformBufferMembers(const FShaderCompilerInput & Input,FStringView UniformBufferName)
```

AST · строки 778–798

```
780 Объявляет — EUniformBufferMemberReflectionReason Reason{};
782 Если (Input.IsBindlessEnabled())
784   Обновляет Reason операцией |= с EUniformBufferMemberReflectionReason::Bindless
787 Если (DoesUniformBufferNeedReflectedMembers(Input.Environment.UniformBufferMap, UniformBufferName))
789   Обновляет Reason операцией |= с EUniformBufferMemberReflectionReason::NeedsReflection
792 Если (!VerifyBoundUniform(Input, UniformBufferName))
794   Обновляет Reason операцией |= с EUniformBufferMemberReflectionReason::MaterialUBBindError
797 Возвращает Reason
```

<a id="sym-962406"></a>

## HandleReflectedShaderResource

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 800 · function

```
void HandleReflectedShaderResource(FStringView ResourceName,int32 BindOffset,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление CompilerOutput.ParameterMap.AddParameterAllocation с аргументами  ResourceName, BindOffset, ReflectionSlot, BindCount, EShaderParameterType::SRV . Сам вызов записан как отдельная инструкция.

AST · строки 800–815

```
808 Вызывает CompilerOutput.ParameterMap.AddParameterAllocation( ResourceName, BindOffset, ReflectionSlot, BindCount, EShaderParameterType::SRV )
```

<a id="sym-962407"></a>

## UpdateStructuredBufferStride

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 817 · function

```
void UpdateStructuredBufferStride(const FShaderCompilerInput & Input,FStringView ResourceName,uint16 BindPoint,uint16 Stride,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 817–840

```
825 Если (BindPoint <= UINT16_MAX && Stride <= UINT16_MAX)
827   Вызывает CompilerOutput.ParametersStrideToValidate.Add(FShaderCodeValidationStride{ BindPoint, Stride })
829 Иначе
831   Объявляет — FString ErrorMessage = FString::Printf(TEXT("%s: Failed to set stride on parameter %.*s: Bind point %d, Stride %d"), *Input.GenerateShaderName(), ResourceName.Len(), ResourceName.GetData(), BindPoint, Stride );
838   Вызывает CompilerOutput.Errors.Add(FShaderCompilerError(*ErrorMessage))
```

<a id="sym-962408"></a>

## AddShaderValidationSRVType

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 842 · function

```
void AddShaderValidationSRVType(uint16 BindPoint,EShaderCodeResourceBindingType TypeDecl,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 842–850

```
846 Если (BindPoint <= UINT16_MAX)
848   Вызывает CompilerOutput.ParametersSRVTypeToValidate.Add(FShaderCodeValidationType{ BindPoint, TypeDecl })
```

<a id="sym-962409"></a>

## AddShaderValidationUAVType

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 852 · function

```
void AddShaderValidationUAVType(uint16 BindPoint,EShaderCodeResourceBindingType TypeDecl,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 852–860

```
856 Если (BindPoint <= UINT16_MAX)
858   Вызывает CompilerOutput.ParametersUAVTypeToValidate.Add(FShaderCodeValidationType{ BindPoint, TypeDecl })
```

<a id="sym-962410"></a>

## AddShaderValidationUBSize

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 862 · function

```
void AddShaderValidationUBSize(uint16 BindPoint,uint32_t Size,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 862–870

```
866 Если (BindPoint <= UINT16_MAX)
868   Вызывает CompilerOutput.ParametersUBSizeToValidate.Add(FShaderCodeValidationUBSize{ BindPoint, Size })
```

<a id="sym-962411"></a>

## HandleReflectedShaderUAV

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 872 · function

```
void HandleReflectedShaderUAV(FStringView UAVName,int32 BindOffset,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление CompilerOutput.ParameterMap.AddParameterAllocation с аргументами  UAVName, BindOffset, ReflectionSlot, BindCount, EShaderParameterType::UAV . Сам вызов записан как отдельная инструкция.

AST · строки 872–887

```
880 Вызывает CompilerOutput.ParameterMap.AddParameterAllocation( UAVName, BindOffset, ReflectionSlot, BindCount, EShaderParameterType::UAV )
```

<a id="sym-962412"></a>

## HandleReflectedShaderSampler

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 889 · function

```
void HandleReflectedShaderSampler(FStringView SamplerName,int32 BindOffset,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление CompilerOutput.ParameterMap.AddParameterAllocation с аргументами  SamplerName, BindOffset, ReflectionSlot, BindCount, EShaderParameterType::Sampler . Сам вызов записан как отдельная инструкция.

AST · строки 889–904

```
897 Вызывает CompilerOutput.ParameterMap.AddParameterAllocation( SamplerName, BindOffset, ReflectionSlot, BindCount, EShaderParameterType::Sampler )
```

<a id="sym-962413"></a>

## AddNoteToDisplayShaderParameterStructureOnCppSide

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 906 · function

```
void AddNoteToDisplayShaderParameterStructureOnCppSide(const FShaderParametersMetadata * ParametersStructure,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 906–918

```
910 Объявляет — FShaderCompilerError Error;
911 Записывает в Error.StrippedErrorMessage значение FString::Printf( TEXT("Note: Definition of structure %s"), ParametersStructure->GetStructTypeName())
914 Записывает в Error.ErrorVirtualFilePath значение ANSI_TO_TCHAR(ParametersStructure->GetFileName())
915 Записывает в Error.ErrorLineString значение FString::FromInt(ParametersStructure->GetFileLine())
917 Вызывает CompilerOutput.Errors.Add(Error)
```

<a id="sym-962414"></a>

## AddUnboundShaderParameterError

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 920 · function

```
void AddUnboundShaderParameterError(const FShaderCompilerInput & CompilerInput,const FShaderParameterParser & ShaderParameterParser,FStringView ParameterBindingName,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 920–942

```
926 Вызывает check(CompilerInput.RootParametersStructure)
928 Объявляет — const FShaderParameterParser::FParsedShaderParameter& Member = ShaderParameterParser.FindParameterInfos(ParameterBindingName);
929 Вызывает check(!EnumHasAnyFlags(Member.Flags, EParsedShaderParameterFlags::WasInRootParameters))
931 Объявляет — FShaderCompilerError Error(FString::Printf( TEXT("Error: Shader parameter %.*s could not be bound to %s's shader parameter structure %s."), ParameterBindingName.Len(), ParameterBindingName.GetData(), *CompilerInput.ShaderName, CompilerInput.RootParametersStructure->GetStructTypeName()));
936 Вызывает ShaderParameterParser.GetParameterFileAndLine(Member, Error.ErrorVirtualFilePath, Error.ErrorLineString)
938 Вызывает CompilerOutput.Errors.Add(Error)
939 Записывает в CompilerOutput.bSucceeded значение false
941 Вызывает AddNoteToDisplayShaderParameterStructureOnCppSide(CompilerInput.RootParametersStructure, CompilerOutput)
```

<a id="sym-962415"></a>

## FUniformBufferMemberInfoNew::operator <

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 965 · function

```
bool FUniformBufferMemberInfoNew::operator <(const FUniformBufferMemberInfoNew & Other)
```

AST · строки 965–975

```
967 Если (NameAsStructMember.Len() != Other.NameAsStructMember.Len())
969   Возвращает NameAsStructMember.Len() < Other.NameAsStructMember.Len()
971 Иначе
973   Возвращает NameAsStructMember.Compare(Other.NameAsStructMember, ESearchCase::CaseSensitive) < 0
```

<a id="sym-962416"></a>

## CompactCompoundIdentifier

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1002 · function

```
FShaderSource::CharType * CompactCompoundIdentifier(FShaderSource::CharType * Start,FShaderSource::CharType * End)
```

AST · строки 1002–1032

```
1005 Объявляет — FShaderSource::CharType* ReadChar;
1006 Цикл — for (ReadChar = Start; ReadChar < End; ++ReadChar)
1008   Если (IsSpaceOrTabOrEOL(*ReadChar))
1010     Выходит из ближайшего цикла или switch — break;
1013 Если (ReadChar == End)
1016   Возвращает End
1021 Объявляет — FShaderSource::CharType* WriteChar = ReadChar;
1022 Цикл — for (++ReadChar; ReadChar < End; ++ReadChar)
1025   Если (!IsSpaceOrTabOrEOL(*ReadChar))
1027     Вызывает Swap(*ReadChar, *WriteChar)
1028     Операция — WriteChar++
1031 Возвращает WriteChar
```

<a id="sym-962417"></a>

## ParseUniformBufferDefinition

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1034 · function

```
const FShaderSource::CharType * ParseUniformBufferDefinition(const FShaderSource::CharType * ReadStart,TArray<FUniformBufferInfoNew> & UniformBufferInfos,uint64 UniformBufferFilter[64],int32 UniformBuffersByLength[64])
```

AST · строки 1034–1136

```
1038 Объявляет — int32 InfoIndex = UniformBufferInfos.AddDefaulted();
1039 Объявляет — FUniformBufferInfoNew& Info = UniformBufferInfos[InfoIndex];
1041 Записывает в Info.Name значение ParseHLSLSymbolName<FShaderSource::CharType, FShaderSource::FViewType>(ReadStart)
1042 Вызывает check(Info.Name.Len() < 64)
1044 Объявляет — const FShaderSource::CharType* OpeningBrace = FindNextChar(ReadStart, '{');
1045 Объявляет — const FShaderSource::CharType* ClosingBrace = FindMatchingClosingBrace(OpeningBrace + 1);
1047 Объявляет — const FShaderSource::CharType* CurrentParseStart = OpeningBrace + 1;
1048 Объявляет — const FShaderSource::CharType* NextSemicolon = FindNextChar(CurrentParseStart, ';');
1050 Цикл с условием — while (NextSemicolon < ClosingBrace)
1052   Объявляет — const FShaderSource::CharType* NextSeparator = FindNextChar(CurrentParseStart, '=');
1053   Если (NextSeparator < NextSemicolon)
1055     Объявляет — const FShaderSource::CharType* StructStart = CurrentParseStart;
1056     Объявляет — const FShaderSource::CharType* StructEnd = NextSeparator;
1058     Объявляет — const FShaderSource::CharType* GlobalStart = NextSeparator + 1;
1059     Объявляет — const FShaderSource::CharType* GlobalEnd = NextSemicolon;
1061     Цикл с условием — while (IsSpaceOrTabOrEOL(*StructStart))
1063       Операция — StructStart++
1065     Цикл с условием — while (IsSpaceOrTabOrEOL(*GlobalStart))
1067       Операция — GlobalStart++
1070     Записывает в StructEnd значение CompactCompoundIdentifier(const_cast<FShaderSource::CharType*>(StructStart), const_cast<FShaderSource::CharType*>(StructEnd))
1071     Записывает в GlobalEnd значение CompactCompoundIdentifier(const_cast<FShaderSource::CharType*>(GlobalStart), const_cast<FShaderSource::CharType*>(GlobalEnd))
1073     Объявляет — FShaderSource::FViewType StructName(StructStart, StructEnd - StructStart);
1074     Объявляет — FShaderSource::FViewType GlobalName(GlobalStart, GlobalEnd - GlobalStart);
1077     Если (StructName.Len() != GlobalName.Len() || FShaderSource::FCStringType::Strncmp(StructName.GetData(), GlobalName.GetData(), StructName.Len()) != 0)
1079       Объявляет — FUniformBufferMemberInfoNew NewMemberInfo;
1080       Записывает в NewMemberInfo.NameAsStructMember значение StructName
1081       Записывает в NewMemberInfo.GlobalName значение GlobalName
1084       Вызывает check(NewMemberInfo.NameAsStructMember.Len() >= NewMemberInfo.GlobalName.Len())
1086       Вызывает Info.Members.Add(NewMemberInfo)
1090   Записывает в CurrentParseStart значение NextSemicolon + 1
1091   Записывает в NextSemicolon значение FindNextChar(CurrentParseStart, ';')
1094 Объявляет — const FShaderSource::CharType* EndPtr = ClosingBrace;
1097 Цикл с условием — while (*EndPtr && *EndPtr != ';')
1099   Операция — EndPtr++
1102 Если (Info.Members.Num())
1105   Вызывает Algo::Sort(Info.Members)
1107   Объявляет — int32 MaxLen = Info.Members.Last().NameAsStructMember.Len();
1111   Вызывает Info.MembersByLength.SetNumZeroed(MaxLen + 1)
1113   Цикл — for (int32 MemberIndex = Info.Members.Num() - 1; MemberIndex >= 0; MemberIndex--)
1115     Объявляет — int32 CurrentMemberLen = Info.Members[MemberIndex].NameAsStructMember.Len();
1116     Записывает в Info.MembersByLength[CurrentMemberLen].MemberOffset значение MemberIndex
1117     Операция — Info.MembersByLength[CurrentMemberLen].MemberCount++
1123   Обновляет UniformBufferFilter[Info.Name.Len()] операцией |= с 1ull << (Info.Name[0] - 64)
1126   Записывает в Info.NextWithSameLength значение UniformBuffersByLength[Info.Name.Len()]
1127   Записывает в UniformBuffersByLength[Info.Name.Len()] значение InfoIndex
1129 Иначе
1132   Вызывает UniformBufferInfos.RemoveAt(UniformBufferInfos.Num() - 1)
1135 Возвращает EndPtr
```

<a id="sym-962418"></a>

## FindNextCompoundIdentifier

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1180 · function

```
bool FindNextCompoundIdentifier(const FShaderSource::CharType * & Search,const uint64 RootIdentifierFilter[64],FCompoundIdentifierResult & OutResult)
```

AST · строки 1180–1385

```
1182 Объявляет — const FShaderSource::CharType* SearchChar = Search;
1183 Объявляет — uint8 SearchCharFlag = AsciiFlagTable[(uint8)*SearchChar];
1186 Цикл с условием — while (1)
1188   Объявляет — static constexpr uint8 AsciiFlagsEchoVerbatim = (uint8)AsciiFlags::Whitespace | (uint8)AsciiFlags::Other;
1189   Объявляет — static constexpr uint8 AsciiFlagsSymbol = (uint8)AsciiFlags::SymbolStart | (uint8)AsciiFlags::Digit;
1190   Объявляет — static constexpr uint8 AsciiFlagsStartNumberOrDirective = (uint8)AsciiFlags::Digit | (uint8)AsciiFlags::Dot | (uint8)AsciiFlags::Hash;
1191   Объявляет — static constexpr uint8 AsciiFlagsEndNumberOrDirective = (uint8)AsciiFlags::Whitespace | (uint8)AsciiFlags::Other | (uint8)AsciiFlags::Quote | (uint8)AsciiFlags::TerminatorOrSlash;
1194   Если (SearchCharFlag & AsciiFlagsEchoVerbatim)
1196     Операция — SearchChar++
1197     Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1199   Иначе
1199     Если (SearchCharFlag & (uint8)AsciiFlags::SymbolStart)
1201       Записывает в OutResult.Identifier значение SearchChar
1202       Операция — SearchChar++
1203       Цикл с условием — while ((SearchCharFlag = AsciiFlagTable[(uint8)*SearchChar]) & AsciiFlagsSymbol)
1205         Операция — SearchChar++
1209       Записывает в OutResult.IdentifierRootEnd значение SearchChar
1212       Цикл с условием — while (SearchCharFlag & ((uint8)AsciiFlags::Whitespace))
1214         Операция — SearchChar++
1215         Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1219       Если (!(SearchCharFlag & ((uint8)AsciiFlags::Dot)))
1221         Переходит к следующей итерации — continue;
1223       Операция — SearchChar++
1224       Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1229       Объявляет — ptrdiff_t IdentifierRootLen = OutResult.IdentifierRootEnd - OutResult.Identifier;
1230       Если (IdentifierRootLen >= 64 || !(RootIdentifierFilter[IdentifierRootLen] & (1ull << (*OutResult.Identifier - 64))))
1233         Записывает в OutResult.IdentifierRootEnd значение nullptr
1237       Цикл с условием — while (SearchCharFlag & ((uint8)AsciiFlags::Whitespace))
1239         Операция — SearchChar++
1240         Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1244       Если (!(SearchCharFlag & (uint8)AsciiFlags::SymbolStart))
1246         Переходит к следующей итерации — continue;
1250       Цикл с условием — while (1)
1252         Операция — SearchChar++
1253         Цикл с условием — while ((SearchCharFlag = AsciiFlagTable[(uint8)*SearchChar]) & AsciiFlagsSymbol)
1255           Операция — SearchChar++
1259         Записывает в OutResult.IdentifierEnd значение SearchChar
1262         Цикл с условием — while (SearchCharFlag & ((uint8)AsciiFlags::Whitespace))
1264           Операция — SearchChar++
1265           Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1269         Если (!(SearchCharFlag & ((uint8)AsciiFlags::Dot)))
1272           Если (OutResult.IdentifierRootEnd)
1274             Записывает в Search значение SearchChar
1275             Возвращает true
1277           Иначе
1280             Выходит из ближайшего цикла или switch — break;
1285         Операция — SearchChar++
1286         Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1289         Цикл с условием — while (SearchCharFlag & ((uint8)AsciiFlags::Whitespace))
1291           Операция — SearchChar++
1292           Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1296         Если (!(SearchCharFlag & (uint8)AsciiFlags::SymbolStart))
1298           Выходит из ближайшего цикла или switch — break;
1302     Иначе
1302       Если (SearchCharFlag & AsciiFlagsStartNumberOrDirective)
1305         Операция — SearchChar++
1306         Цикл с условием — while (!((SearchCharFlag = AsciiFlagTable[(uint8)*SearchChar]) & AsciiFlagsEndNumberOrDirective))
1308           Операция — SearchChar++
1311       Иначе
1311         Если (SearchCharFlag & (uint8)AsciiFlags::Quote)
1314           Операция — SearchChar++
1315           Цикл с условием — while (*SearchChar && (*SearchChar != '\"' || *(SearchChar - 1) == '\\'))
1317             Операция — SearchChar++
1321           Если (*SearchChar)
1323             Операция — SearchChar++
1325           Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1328         Иначе
1328           Если (*SearchChar == '/')
1333             Если (SearchChar[1] == '*' && SearchChar[2] != 0)
1338               Обновляет SearchChar операцией += с 3
1340               Цикл с условием — while (1)
1342                 Цикл с условием — while ((SearchCharFlag = AsciiFlagTable[(uint8)*SearchChar]) != (uint8)AsciiFlags::TerminatorOrSlash)
1344                   Операция — SearchChar++
1348                 Если (*(SearchChar - 1) == '*')
1350                   Если (*SearchChar)
1352                     Операция — SearchChar++
1353                     Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1354                     Выходит из ближайшего цикла или switch — break;
1357                 Иначе
1360                   Если (*SearchChar)
1362                     Операция — SearchChar++
1364                   Иначе
1366                     Возвращает false
1371             Иначе
1374               Операция — SearchChar++
1375               Записывает в SearchCharFlag значение AsciiFlagTable[(uint8)*SearchChar]
1378           Иначе
1381             Записывает в Search значение SearchChar
1382             Возвращает false
```

<a id="sym-962419"></a>

## FindNextUniformBufferDefinition

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1387 · function

```
FShaderSource::CharType * FindNextUniformBufferDefinition(FShaderSource::CharType * SearchPtr,FShaderSource::CharType * SourceStart,FShaderSource::FViewType UniformBufferStructIdentifier)
```

AST · строки 1387–1406

```
1389 Цикл с условием — while (SearchPtr)
1391   Записывает в SearchPtr значение FShaderSource::FCStringType::Strstr(SearchPtr, UniformBufferStructIdentifier.GetData())
1393   Если (SearchPtr)
1395     Если (SearchPtr > SourceStart && IsSpaceOrTabOrEOL(*(SearchPtr - 1)) && IsSpaceOrTabOrEOL(*(SearchPtr + UniformBufferStructIdentifier.Len())))
1397       Выходит из ближайшего цикла или switch — break;
1399     Иначе
1401       Записывает в SearchPtr значение SearchPtr + 1
1405 Возвращает SearchPtr
```

<a id="sym-962420"></a>

## FindPreviousDot

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1408 · function

```
const FShaderSource::CharType * FindPreviousDot(const FShaderSource::CharType * SearchPtr,const FShaderSource::CharType * SearchMin)
```

AST · строки 1408–1415

```
1410 Цикл с условием — while ((SearchPtr > SearchMin) && (*SearchPtr != '.'))
1412   Операция — SearchPtr--
1414 Возвращает SearchPtr
```

<a id="sym-962421"></a>

## CleanupUniformBufferCode

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1419 · function

```
void CleanupUniformBufferCode(const FShaderCompilerEnvironment & Environment,FShaderSource & PreprocessedShaderSource)
```

AST · строки 1419–1568

```
1421 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CleanupUniformBufferCode)
1423 Объявляет — TArray<FUniformBufferInfoNew> UniformBufferInfos;
1424 Объявляет — TArray<FUniformBufferSpan> UniformBufferSpans;
1425 Объявляет — uint64 UniformBufferFilter[64] = { 0 };
1426 Объявляет — int32 UniformBuffersByLength[64];
1428 Вызывает UniformBufferInfos.Reserve(Environment.UniformBufferMap.Num())
1429 Вызывает UniformBufferSpans.Reserve(Environment.UniformBufferMap.Num())
1430 Вызывает memset(UniformBuffersByLength, 0xff, sizeof(UniformBuffersByLength))
1432 Объявляет — FShaderSource::FViewType UniformBufferStructIdentifier = ANSITEXTVIEW("UniformBuffer");
1434 Объявляет — FShaderSource::CharType* SourceStart = PreprocessedShaderSource.GetData();
1435 Объявляет — FShaderSource::CharType* SearchPtr = SourceStart;
1436 Объявляет — FShaderSource::CharType* EndOfPreviousUniformBuffer = SourceStart;
1437 Объявляет — bool bUniformBufferFound;
1439 Тело цикла — do
1442   Записывает в SearchPtr значение FindNextUniformBufferDefinition(SearchPtr, SourceStart, UniformBufferStructIdentifier)
1444   Если (SearchPtr)
1447     Записывает в bUniformBufferFound значение true
1448     Записывает в *SearchPtr значение 0
1450   Иначе
1452     Записывает в bUniformBufferFound значение false
1457   Если (UniformBufferInfos.Num())
1459     Объявляет — const FShaderSource::CharType* ParsePtr = EndOfPreviousUniformBuffer;
1461     Объявляет — FCompoundIdentifierResult Result;
1462     Цикл с условием — while (FindNextCompoundIdentifier(ParsePtr, UniformBufferFilter, Result))
1465       Объявляет — FShaderSource::FViewType IdentifierRoot(Result.Identifier, Result.IdentifierRootEnd - Result.Identifier);
1466       Цикл — for (int32 UniformInfoIndex = UniformBuffersByLength[IdentifierRoot.Len()]; UniformInfoIndex != INDEX_NONE; UniformInfoIndex = UniformBufferInfos[UniformInfoIndex].NextWithSameLength)
1468         Объявляет — FUniformBufferInfoNew& Info = UniformBufferInfos[UniformInfoIndex];
1469         Если (IdentifierRoot.Equals(Info.Name, ESearchCase::CaseSensitive))
1472           Записывает в Result.IdentifierEnd значение CompactCompoundIdentifier(const_cast<FShaderSource::CharType*>(Result.Identifier), const_cast<FShaderSource::CharType*>(Result.IdentifierEnd))
1475           Объявляет — bool bMatchFound = false;
1477           Цикл — for (; Result.IdentifierEnd > Result.IdentifierRootEnd; Result.IdentifierEnd = FindPreviousDot(Result.IdentifierEnd - 1, Result.IdentifierRootEnd))
1479             Объявляет — FShaderSource::FViewType Identifier(Result.Identifier, Result.IdentifierEnd - Result.Identifier);
1480             Если (Identifier.Len() < Info.MembersByLength.Num())
1482               Объявляет — const FUniformBufferMemberView& MemberView = Info.MembersByLength[Identifier.Len()];
1484               Цикл — for (int32 MemberIndex = MemberView.MemberOffset; MemberIndex < MemberView.MemberOffset + MemberView.MemberCount; MemberIndex++)
1486                 Если (Info.Members[MemberIndex].NameAsStructMember.Equals(Identifier, ESearchCase::CaseSensitive))
1488                   Записывает в bMatchFound значение true
1490                   Объявляет — const int32 OriginalTextLen = Info.Members[MemberIndex].NameAsStructMember.Len();
1491                   Объявляет — const int32 ReplacementTextLen = Info.Members[MemberIndex].GlobalName.Len();
1493                   Объявляет — const FShaderSource::CharType* GlobalNameStart = GetData(Info.Members[MemberIndex].GlobalName);
1494                   Объявляет — FShaderSource::CharType* IdentifierStart = const_cast<FShaderSource::CharType*>(Result.Identifier);
1496                   Объявляет — int32 Index = 0;
1497                   Цикл — for (; Index < ReplacementTextLen; Index++)
1499                     Записывает в IdentifierStart[Index] значение GlobalNameStart[Index]
1501                   Цикл — for (; Index < OriginalTextLen; Index++)
1503                     Записывает в IdentifierStart[Index] значение ' '
1505                   Выходит из ближайшего цикла или switch — break;
1509               Если (bMatchFound)
1511                 Выходит из ближайшего цикла или switch — break;
1516           Выходит из ближайшего цикла или switch — break;
1523   Если (bUniformBufferFound)
1526     Записывает в *SearchPtr значение UniformBufferStructIdentifier[0]
1528     Объявляет — const FShaderSource::CharType* ConstStructEndPtr = ParseUniformBufferDefinition(SearchPtr + UniformBufferStructIdentifier.Len(), UniformBufferInfos, UniformBufferFilter, UniformBuffersByLength);
1529     Объявляет — FShaderSource::CharType* StructEndPtr = &SourceStart[ConstStructEndPtr - &SourceStart[0]];
1532     Записывает в *SearchPtr значение '/'
1533     Записывает в *(SearchPtr + 1) значение '*'
1534     Записывает в *(StructEndPtr - 1) значение '*'
1535     Записывает в *StructEndPtr значение '/'
1537     Вызывает UniformBufferSpans.Add({ (int32)(SearchPtr - SourceStart), (int32)(StructEndPtr + 1 - SearchPtr) })
1539     Записывает в EndOfPreviousUniformBuffer значение StructEndPtr + 1
1540     Записывает в SearchPtr значение StructEndPtr + 1
1439 Условие продолжения — (bUniformBufferFound)
1552 Объявляет — int32 DestOffset = UniformBufferSpans.Num() ? UniformBufferSpans[0].Offset : PreprocessedShaderSource.Len();
1554 Цикл — for (int32 SpanIndex = 0; SpanIndex < UniformBufferSpans.Num(); SpanIndex++)
1558   Объявляет — int32 SourceOffset = UniformBufferSpans[SpanIndex].Offset + UniformBufferSpans[SpanIndex].Length;
1559   Объявляет — int32 MoveCount = (SpanIndex < UniformBufferSpans.Num() - 1 ? UniformBufferSpans[SpanIndex + 1].Offset : PreprocessedShaderSource.Len()) - SourceOffset;
1561   Вызывает check(DestOffset >= 0 && DestOffset < SourceOffset && SourceOffset + MoveCount <= PreprocessedShaderSource.Len())
1563   Вызывает memmove(SourceStart + DestOffset, SourceStart + SourceOffset, MoveCount * sizeof(FShaderSource::CharType))
1564   Обновляет DestOffset операцией += с MoveCount
1566 Вызывает PreprocessedShaderSource.ShrinkToLen(DestOffset, EAllowShrinking::No)
```

<a id="sym-962422"></a>

## CreateShaderConductorCommandLine

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1572 · function

```
FString CreateShaderConductorCommandLine(const FShaderCompilerInput & Input,const FString & SourceFilename,EShaderConductorTarget SCTarget)
```

AST · строки 1572–1600

```
1574 Объявляет — const TCHAR* Stage = nullptr;
1575 Выбор ветви — switch (Input.Target.GetFrequency())
1577   Ветка SF_Vertex
1577     Записывает в Stage значение TEXT("vs")
1577     Выходит из ближайшего цикла или switch — break;
1578   Ветка SF_Pixel
1578     Записывает в Stage значение TEXT("ps")
1578     Выходит из ближайшего цикла или switch — break;
1579   Ветка SF_Geometry
1579     Записывает в Stage значение TEXT("gs")
1579     Выходит из ближайшего цикла или switch — break;
1580   Ветка SF_Compute
1580     Записывает в Stage значение TEXT("cs")
1580     Выходит из ближайшего цикла или switch — break;
1581   Ветка default
1581     Возвращает FString()
1584 Объявляет — const TCHAR* Target = nullptr;
1585 Выбор ветви — switch (SCTarget)
1587   Ветка EShaderConductorTarget::Dxil
1587     Записывает в Target значение TEXT("dxil")
1587     Выходит из ближайшего цикла или switch — break;
1588   Ветка EShaderConductorTarget::Spirv
1588     Записывает в Target значение TEXT("spirv")
1588     Выходит из ближайшего цикла или switch — break;
1589   Ветка default
1589     Возвращает FString()
1592 Объявляет — FString CmdLine = TEXT("-E ") + Input.EntryPointName;
1594 Обновляет CmdLine операцией += с TEXT(" -S ") + FString(Stage)
1595 Обновляет CmdLine операцией += с TEXT(" -T ")
1596 Обновляет CmdLine операцией += с Target
1597 Обновляет CmdLine операцией += с TEXT(" -I ") + (Input.DumpDebugInfoPath / SourceFilename)
1599 Возвращает CmdLine
```

<a id="sym-962423"></a>

## WriteShaderConductorCommandLine

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1602 · function

```
void WriteShaderConductorCommandLine(const FShaderCompilerInput & Input,const FString & SourceFilename,EShaderConductorTarget Target)
```

AST · строки 1602–1613

```
1604 Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*(Input.DumpDebugInfoPath / TEXT("ShaderConductorCmdLine.txt")));
1605 Если (FileWriter)
1607   Объявляет — FString CmdLine = CreateShaderConductorCommandLine(Input, SourceFilename, Target);
1609   Вызывает FileWriter->Serialize(TCHAR_TO_ANSI(*CmdLine), CmdLine.Len())
1610   Вызывает FileWriter->Close()
1611   Операция — delete FileWriter
```

<a id="sym-962424"></a>

## OfflineCompiler_ExtractStats

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1615 · function

```
uint32 OfflineCompiler_ExtractStats(const FString & CompilerOutput,const TArray<FString> & InstructionStrings)
```

AST · строки 1615–1665

```
1617 Объявляет — uint32 ReturnedNum = 0;
1620 Объявляет — int32 InstructionStringLength = 0, InstructionsIndex = 0;
1621 Перебор — for (const FString& InstrStr : InstructionStrings)
1623   Записывает в InstructionStringLength значение InstrStr.Len()
1624   Записывает в InstructionsIndex значение CompilerOutput.Find(*InstrStr)
1625   Если (InstructionsIndex != INDEX_NONE)
1627     Выходит из ближайшего цикла или switch — break;
1631 Если (InstructionsIndex != INDEX_NONE && InstructionsIndex + InstructionStringLength < CompilerOutput.Len())
1633   Объявляет — const int32 EndIndex = CompilerOutput.Find(TEXT("\n"), ESearchCase::IgnoreCase, ESearchDir::FromStart, InstructionsIndex + InstructionStringLength);
1635   Если (EndIndex != INDEX_NONE)
1637     Объявляет — int32 StartIndex = InstructionsIndex + InstructionStringLength;
1639     Объявляет — bool bFoundNrStart = false;
1640     Объявляет — int32 NumberIndex = 0;
1642     Цикл с условием — while (StartIndex < EndIndex)
1644       Если (FChar::IsDigit(CompilerOutput[StartIndex]) && !bFoundNrStart)
1647         Записывает в bFoundNrStart значение true
1648         Записывает в NumberIndex значение StartIndex
1650       Иначе
1650         Если (FChar::IsWhitespace(CompilerOutput[StartIndex]) && bFoundNrStart)
1653           Записывает в bFoundNrStart значение false
1654           Объявляет — const FString NumberString = CompilerOutput.Mid(NumberIndex, StartIndex - NumberIndex);
1655           Объявляет — const float fNrInstructions = FCString::Atof(*NumberString);
1656           Обновляет ReturnedNum операцией += с (uint32)FMath::Max(0.0, ceil(fNrInstructions))
1659       Операция — ++StartIndex
1664 Возвращает ReturnedNum
```

<a id="sym-962425"></a>

## OfflineCompiler_ExtractErrors

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1667 · function

```
FString OfflineCompiler_ExtractErrors(const FString & CompilerOutput)
```

AST · строки 1667–1689

```
1669 Объявляет — FString ReturnedErrors;
1671 Объявляет — const int32 GlobalErrorIndex = CompilerOutput.Find(TEXT("Compilation failed."));
1674 Если (GlobalErrorIndex != INDEX_NONE)
1676   Объявляет — int32 CompilationErrorIndex = CompilerOutput.Find(TEXT("ERROR:"));
1677   Цикл с условием — while (CompilationErrorIndex != INDEX_NONE)
1679     Объявляет — int32 EndLineIndex = CompilerOutput.Find(TEXT("\n"), ESearchCase::CaseSensitive, ESearchDir::FromStart, CompilationErrorIndex + 1);
1680     Записывает в EndLineIndex значение EndLineIndex == INDEX_NONE ? CompilerOutput.Len() - 1 : EndLineIndex
1682     Обновляет ReturnedErrors операцией += с CompilerOutput.Mid(CompilationErrorIndex, EndLineIndex - CompilationErrorIndex + 1)
1684     Записывает в CompilationErrorIndex значение CompilerOutput.Find(TEXT("ERROR:"), ESearchCase::CaseSensitive, ESearchDir::FromStart, EndLineIndex)
1688 Возвращает ReturnedErrors
```

<a id="sym-962426"></a>

## FOfflineShaderCompilerOptions::GetFrequenceName

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1729 · function

```
FString FOfflineShaderCompilerOptions::GetFrequenceName(EShaderFrequency Freq)
```

AST · строки 1729–1748

```
1731 Объявляет — static FString FrequencyName[SF_NumFrequencies] = { TEXT("VS"), // SF_Vertex TEXT("MS"), // SF_Mesh TEXT("AS"), // SF_Amplification TEXT("FS"), // SF_Pixel TEXT("GS"), // SF_Geometry TEXT("CS") // SF_Compute };
1740 Если (Freq <= SF_Compute)
1742   Возвращает FrequencyName[Freq]
1744 Иначе
1746   Возвращает FString("Unknown")
```

<a id="sym-962427"></a>

## CompileShaderOffline

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1751 · function

```
void CompileShaderOffline(const FShaderCompilerInput & Input,FShaderCompilerOutput & ShaderOutput,const ANSICHAR * ShaderSource,const int32 SourceSize,bool bVulkanSpirV,const FOfflineShaderCompilerOptions & Options,const ANSICHAR * VulkanSpirVEntryPoint)
```

AST · строки 1751–1922

```
1759 Объявляет — const auto Frequency = (EShaderFrequency)Input.Target.Frequency;
1760 Объявляет — const FString WorkingDir(FPlatformProcess::ShaderDir());
1762 Объявляет — FString CompilerPath = Input.ExtraSettings.OfflineCompilerPath;
1765 Объявляет — auto ProcID = FPlatformProcess::GetCurrentProcessId();
1766 Объявляет — auto ThreadID = FPlatformTLS::GetCurrentThreadId();
1768 Объявляет — auto GetFileName = [&](FString FileType, FString Ext, int NumInst = 0) { return WorkingDir / FOfflineShaderCompilerOptions::GetFrequenceName(Frequency) + (NumInst ? TEXT("-") + FString::FromInt(NumInst) : TEXT("")) + FString::Printf(TEXT("-%s"), (VulkanSpirVEntryPoint ? ANSI_TO_TCHAR(VulkanSpirVEntryPoint) : TEXT(""))) + *FileType + TEXT("-") + FString::FromInt(ProcID) + TEXT("-") + FString::FromInt(ThreadID) + *Ext; };
1777 Объявляет — FString ShaderSrcExt;
1778 Если (bVulkanSpirV)
1780   Записывает в ShaderSrcExt значение Options.SpirVExt
1782 Иначе
1784   Если (const FString* Ext = Options.FrequencyGLSLExts.Find(Frequency))
1786     Записывает в ShaderSrcExt значение *Ext
1788   Иначе
1790     Записывает в ShaderSrcExt значение Options.DefaultGLSLExt
1794 Объявляет — FString ShaderSourceFile = GetFileName(FString("-Source"), ShaderSrcExt);
1795 Объявляет — FString CompilerCommand = Options.CommonOptions;
1796 Если (!Options.GPUTargetOption.IsEmpty())
1798   Объявляет — FString GPUTarget = Input.ExtraSettings.GPUTarget;
1799   Если (GPUTarget.IsEmpty())
1801     Записывает в GPUTarget значение Options.DefaultGPUTarget
1803   Обновляет CompilerCommand операцией += с FString::Printf(TEXT("%s=%s"), *Options.GPUTargetOption, *GPUTarget)
1806 Если (Input.ExtraSettings.bMobileMultiView)
1808   Обновляет CompilerCommand операцией += с Options.MultiViewOption
1811 Обновляет CompilerCommand операцией += с Options.FrequencyOptions[Frequency]
1813 Если (bVulkanSpirV)
1815   Обновляет CompilerCommand операцией += с FString::Printf(TEXT("%s %s"), *Options.FrequencyEntryPoints[Frequency], ANSI_TO_TCHAR(VulkanSpirVEntryPoint))
1818 Если (const FString* ExtraOption = Options.FrequencyExtraOption.Find(Frequency))
1820   Обновляет CompilerCommand операцией += с *ExtraOption
1823 Объявляет — FArchive* Ar = IFileManager::Get().CreateFileWriter(*ShaderSourceFile, FILEWRITE_EvenIfReadOnly);
1825 Если (Ar == nullptr)
1827   Завершает вызов без значения
1831 Вызывает Ar->Serialize((void*)ShaderSource, SourceSize)
1832 Операция — delete Ar
1834 Объявляет — FString StdOut;
1835 Объявляет — FString StdErr;
1836 Объявляет — int32 ReturnCode = 0;
1839 Объявляет — FString CompilerWorkingDirectory = FPaths::GetPath(CompilerPath);
1841 Если (!CompilerWorkingDirectory.IsEmpty() && FPaths::DirectoryExists(CompilerWorkingDirectory))
1844   Обновляет CompilerCommand операцией += с " " + FPaths::ConvertRelativePathToFull(ShaderSourceFile)
1847   Вызывает FPlatformProcess::ExecProcess(*CompilerPath, *CompilerCommand, &ReturnCode, &StdOut, &StdErr, *CompilerWorkingDirectory)
1849 Иначе
1851   Записывает в StdErr значение "Couldn't find offline compiler at " + CompilerPath
1855 Записывает в ShaderOutput.bSucceeded значение (ReturnCode >= 0)
1856 Если (ShaderOutput.bSucceeded)
1859   Если (StdErr.Len())
1861     Записывает в ShaderOutput.bSucceeded значение false
1863     Объявляет — FShaderCompilerError& NewError = ShaderOutput.Errors.AddDefaulted_GetRef();
1864     Записывает в NewError.StrippedErrorMessage значение TEXT("[Offline Complier]\n") + StdErr
1866   Иначе
1868     Объявляет — FString Errors = OfflineCompiler_ExtractErrors(StdOut);
1870     Если (Errors.Len())
1872       Объявляет — FShaderCompilerError& NewError = ShaderOutput.Errors.AddDefaulted_GetRef();
1873       Записывает в NewError.StrippedErrorMessage значение TEXT("[Offline Complier]\n") + Errors
1874       Записывает в ShaderOutput.bSucceeded значение false
1879   Если (ShaderOutput.bSucceeded)
1881     Записывает в ShaderOutput.NumInstructions значение OfflineCompiler_ExtractStats(StdOut, Options.NumInstructionNames)
1882     Объявляет — FString OutputStatsFile = GetFileName(FString("-Stats"), FString(".txt"), ShaderOutput.NumInstructions);
1883     Перебор — for (auto& StatNames : Options.StatsNames)
1885       Если (StatNames.Num())
1887         Вызывает ShaderOutput.AddStatistic<uint32>(*StatNames[0], OfflineCompiler_ExtractStats(StdOut, StatNames))
1890     Если (Input.ExtraSettings.bSaveCompilerStatsFiles)
1892       Объявляет — FArchive* ArOutput = IFileManager::Get().CreateFileWriter(*OutputStatsFile, FILEWRITE_EvenIfReadOnly);
1893       Если (ArOutput == nullptr)
1895         Завершает вызов без значения
1897       Если (!Options.DumpAll.IsEmpty())
1899         Обновляет CompilerCommand операцией += с Options.DumpAll
1902         Вызывает FPlatformProcess::ExecProcess(*CompilerPath, *CompilerCommand, &ReturnCode, &StdOut, &StdErr, *CompilerWorkingDirectory)
1904       Объявляет — FString StatsOutput = CompilerCommand + FString("\n") + StdOut;
1905       Объявляет — const int32 StatsLen = StatsOutput.Len();
1906       Объявляет — TSharedPtr<ANSICHAR> ShaderStats = MakeShareable(new ANSICHAR[StatsLen + 1]);
1907       Вызывает FCStringAnsi::Strncpy(ShaderStats.Get(), TCHAR_TO_ANSI(*StatsOutput), StatsLen + 1)
1908       Вызывает ArOutput->Serialize((void*)ShaderStats.Get(), StatsLen)
1909       Операция — delete ArOutput
1915 Если (Input.ExtraSettings.bSaveCompilerStatsFiles)
1917   Объявляет — FString DstShaderSourceFile = GetFileName(FString("-Source"), ShaderSrcExt, ShaderOutput.NumInstructions);
1918   Вызывает IFileManager::Get().Move(*DstShaderSourceFile, *ShaderSourceFile, true, true)
1919   Вызывает IFileManager::Get().Delete(*ShaderSourceFile, true, true)
1921 Вызывает IFileManager::Get().Delete(*ShaderSourceFile, true, true)
```

<a id="sym-962428"></a>

## CompileShaderOffline::__anon07e644ba0402

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1769 · function

```
CompileShaderOffline::__anon07e644ba0402(FString FileType, FString Ext, int NumInst = 0)
```

Лямбда AST · строки 1769–1775

```
1768 Захват лямбды — [&]
1770 Возвращает WorkingDir / FOfflineShaderCompilerOptions::GetFrequenceName(Frequency) + (NumInst ? TEXT("-") + FString::FromInt(NumInst) : TEXT("")) + FString::Printf(TEXT("-%s"), (VulkanSpirVEntryPoint ? ANSI_TO_TCHAR(VulkanSpirVEntryPoint) : TEXT(""))) + *FileType + TEXT("-") + FString::FromInt(ProcID) + TEXT("-") + FString::FromInt(ThreadID) + *Ext
```

<a id="sym-962429"></a>

## CompileShaderOffline_Mali

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1924 · function

```
void CompileShaderOffline_Mali(const FShaderCompilerInput & Input,FShaderCompilerOutput & ShaderOutput,const ANSICHAR * ShaderSource,const int32 SourceSize,bool bVulkanSpirV,const ANSICHAR * VulkanSpirVEntryPoint)
```

AST · строки 1924–1965

```
1931 Объявляет — static FOfflineShaderCompilerOptions Options;
1932 Если (bVulkanSpirV)
1934   Записывает в Options.CommonOptions значение TEXT(" -p")
1936 Иначе
1938   Записывает в Options.CommonOptions значение TEXT(" -s")
1941 Если (Options.SpirVExt.IsEmpty())
1943   Записывает в Options.SpirVExt значение TEXT(".spv")
1944   Записывает в Options.DefaultGLSLExt значение TEXT(".shd")
1945   Вызывает Options.FrequencyGLSLExts.Emplace(SF_Vertex, TEXT(".vert"))
1946   Вызывает Options.FrequencyGLSLExts.Emplace(SF_Pixel, TEXT(".frag"))
1947   Вызывает Options.FrequencyGLSLExts.Emplace(SF_Geometry, TEXT(".geom"))
1948   Вызывает Options.FrequencyGLSLExts.Emplace(SF_Compute, TEXT(".comp"))
1950   Вызывает Options.FrequencyOptions.Emplace(SF_Vertex, FString(" -v"))
1951   Вызывает Options.FrequencyOptions.Emplace(SF_Pixel, FString(" -f"))
1952   Вызывает Options.FrequencyOptions.Emplace(SF_Geometry, FString(" -g"))
1953   Вызывает Options.FrequencyOptions.Emplace(SF_Compute, FString(" -C"))
1955   Вызывает Options.FrequencyEntryPoints.Emplace(SF_Vertex, TEXT(" -y"))
1956   Вызывает Options.FrequencyEntryPoints.Emplace(SF_Pixel, TEXT(" -y"))
1957   Вызывает Options.FrequencyEntryPoints.Emplace(SF_Geometry, TEXT(" -y"))
1958   Вызывает Options.FrequencyEntryPoints.Emplace(SF_Compute, TEXT(" -y"))
1960   Вызывает Options.NumInstructionNames.Add("Instructions Emitted:")
1961   Вызывает Options.NumInstructionNames.Add("Total instruction cycles:")
1964 Вызывает CompileShaderOffline(Input, ShaderOutput, ShaderSource, SourceSize, bVulkanSpirV, Options, VulkanSpirVEntryPoint)
```

<a id="sym-962430"></a>

## CompileShaderOffline_Adreno

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 1967 · function

```
void CompileShaderOffline_Adreno(const FShaderCompilerInput & Input,FShaderCompilerOutput & ShaderOutput,const ANSICHAR * ShaderSource,const int32 SourceSize,bool bVulkanSpirV,const ANSICHAR * VulkanSpirVEntryPoint)
```

AST · строки 1967–2036

```
1974 Объявляет — static FOfflineShaderCompilerOptions Options;
1975 Если (bVulkanSpirV)
1977   Записывает в Options.CommonOptions значение TEXT(" -api=Vulkan")
1980 Если (Options.MultiViewOption.IsEmpty())
1982   Записывает в Options.MultiViewOption значение TEXT(" -view_mask=0x3")
1983   Записывает в Options.GPUTargetOption значение TEXT(" -arch")
1984   Записывает в Options.DefaultGPUTarget значение TEXT("a650")
1986   Записывает в Options.SpirVExt значение TEXT(".spv")
1987   Записывает в Options.DefaultGLSLExt значение TEXT(".shd")
1988   Вызывает Options.FrequencyGLSLExts.Emplace(SF_Vertex, TEXT(".vert"))
1989   Вызывает Options.FrequencyGLSLExts.Emplace(SF_Pixel, TEXT(".frag"))
1990   Вызывает Options.FrequencyGLSLExts.Emplace(SF_Geometry, TEXT(".geom"))
1991   Вызывает Options.FrequencyGLSLExts.Emplace(SF_Compute, TEXT(".comp"))
1993   Вызывает Options.FrequencyOptions.Emplace(SF_Vertex, FString(" -vs"))
1994   Вызывает Options.FrequencyOptions.Emplace(SF_Pixel, FString(" -fs"))
1995   Вызывает Options.FrequencyOptions.Emplace(SF_Geometry, FString(" -gs"))
1996   Вызывает Options.FrequencyOptions.Emplace(SF_Compute, FString(" -cs"))
1998   Вызывает Options.FrequencyEntryPoints.Emplace(SF_Vertex, TEXT(" -entry_point_vs"))
1999   Вызывает Options.FrequencyEntryPoints.Emplace(SF_Pixel, TEXT(" -entry_point_ps"))
2000   Вызывает Options.FrequencyEntryPoints.Emplace(SF_Geometry, TEXT(" -entry_point_gs"))
2001   Вызывает Options.FrequencyEntryPoints.Emplace(SF_Compute, TEXT(" -entry_point_cs"))
2003   Вызывает Options.FrequencyExtraOption.Emplace(SF_Vertex, TEXT(" -link_with_fs"))
2005   Вызывает Options.NumInstructionNames.Add("Total instruction count")
2007   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("ALU instruction count - 32 bit")})
2008   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("ALU instruction count - 16 bit")})
2009   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Complex instruction count - 32 bit")})
2010   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Complex instruction count - 16 bit")})
2011   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Flow control instruction count")})
2012   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Barrier and fence Instruction count")})
2013   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Short latency sync instruction count")})
2014   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Long latency sync instruction count")})
2015   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Texture read instruction count")})
2016   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Memory read instruction count")})
2017   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Memory write instruction count")})
2018   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Miscellaneous instruction count")})
2019   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Full precision register footprint per shader instance")})
2020   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Half precision register footprint per shader instance")})
2021   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Overall register footprint per shader instance")})
2022   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Scratch memory usage per shader instance")})
2023   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Loop count")})
2024   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Output component count")})
2025   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("Input component count")})
2026   Вызывает Options.StatsNames.Add(TArray<FString>{TEXT("ALU fiber occupancy percentage")})
2030 Если (Input.ExtraSettings.bDumpAll)
2032   Записывает в Options.DumpAll значение " -dump=all"
2035 Вызывает CompileShaderOffline(Input, ShaderOutput, ShaderSource, SourceSize, bVulkanSpirV, Options, VulkanSpirVEntryPoint)
```

<a id="sym-962431"></a>

## CompileShaderOffline

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2038 · function

```
void CompileShaderOffline(const FShaderCompilerInput & Input,FShaderCompilerOutput & ShaderOutput,const ANSICHAR * ShaderSource,const int32 SourceSize,bool bVulkanSpirV,const ANSICHAR * VulkanSpirVEntryPoint)
```

AST · строки 2038–2064

```
2045 Объявляет — const bool bCompilerExecutableExists = FPaths::FileExists(Input.ExtraSettings.OfflineCompilerPath);
2046 Если (!bCompilerExecutableExists)
2048   Завершает вызов без значения
2050 Объявляет — EOfflineShaderCompilerType OfflineCompiler = Input.ExtraSettings.OfflineCompiler;
2051 Выбор ветви — switch (OfflineCompiler)
2053   Ветка EOfflineShaderCompilerType::Mali
2054     Вызывает CompileShaderOffline_Mali(Input, ShaderOutput, ShaderSource, SourceSize, bVulkanSpirV, VulkanSpirVEntryPoint)
2055     Выходит из ближайшего цикла или switch — break;
2056   Ветка EOfflineShaderCompilerType::Adreno
2057     Вызывает CompileShaderOffline_Adreno(Input, ShaderOutput, ShaderSource, SourceSize, bVulkanSpirV, VulkanSpirVEntryPoint)
2058     Выходит из ближайшего цикла или switch — break;
2059   Ветка EOfflineShaderCompilerType::Num
2060     Выходит из ближайшего цикла или switch — break;
2061   Ветка default
2062     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962432"></a>

## GetDebugFileName

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2067 · function

```
const FString GetDebugFileName(const FShaderCompilerInput & Input,const UE::ShaderCompilerCommon::FDebugShaderDataOptions & Options,const TCHAR * BaseFilename,const TCHAR * Suffix=nullptr)
```

AST · строки 2067–2086

```
2073 Объявляет — TStringBuilder<512> PathBuilder;
2074 Объявляет — const TCHAR* Prefix = (Options.FilenamePrefix && *Options.FilenamePrefix) ? Options.FilenamePrefix : TEXT("");
2075 Объявляет — FStringView Filename = (BaseFilename && *BaseFilename) ? BaseFilename : Input.GetSourceFilenameView();
2076 Объявляет — FStringView Ext = FPathViews::GetExtension(Filename, true);
2077 Объявляет — FStringView FilenameNoExt = Filename.LeftChop(Ext.Len());
2078 Вызывает FPathViews::Append(PathBuilder, Input.DumpDebugInfoPath, Prefix)
2079 Операция — PathBuilder << FilenameNoExt
2080 Если (Suffix)
2082   Операция — PathBuilder << Suffix
2084 Операция — PathBuilder << Ext
2085 Возвращает PathBuilder.ToString()
```

<a id="sym-962433"></a>

## UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2090 · function

```
bool UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps(FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & Environment,const FShaderCompilerDefinitions & AdditionalDefines)
```

AST · строки 2090–2114

```
2097 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBaseShaderFormat_PreprocessShader)
2099 Вызывает check(CheckVirtualShaderFilePath(Input.VirtualSourceFilePath))
2101 Объявляет — bool bSuccess = ::PreprocessShader(PreprocessOutput, Input, Environment, AdditionalDefines);
2102 Если (bSuccess)
2104   Вызывает CleanupUniformBufferCode(Environment, PreprocessOutput.EditSource())
2106   Если (Input.Environment.CompilerFlags.Contains(CFLAG_RemoveDeadCode))
2108     Объявляет — const TArray<FStringView> RequiredSymbols(MakeArrayView(Input.RequiredSymbols));
2109     Вызывает UE::ShaderCompilerCommon::RemoveDeadCode(PreprocessOutput.EditSource(), Input.EntryPointName, RequiredSymbols, PreprocessOutput.EditErrors())
2113 Возвращает bSuccess
```

<a id="sym-962434"></a>

## UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2116 · function

```
bool UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps(FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & Environment)
```

AST · строки 2116–2124

```
2123 Возвращает ExecuteShaderPreprocessingSteps(PreprocessOutput, Input, Environment, FShaderCompilerDefinitions())
```

<a id="sym-962435"></a>

## UE::ShaderCompilerCommon::FDebugShaderDataOptions::GetDebugShaderPath

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2126 · function

```
FString UE::ShaderCompilerCommon::FDebugShaderDataOptions::GetDebugShaderPath(const FShaderCompilerInput & Input,const TCHAR * Suffix) const
```

Возвращает результат GetDebugFileName с аргументами Input, *this, OverrideBaseFilename, Suffix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2126–2129

```
2128 Возвращает GetDebugFileName(Input, *this, OverrideBaseFilename, Suffix)
```

<a id="sym-962436"></a>

## UE::ShaderCompilerCommon::FBaseShaderFormat::PreprocessShader

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2131 · function

```
bool UE::ShaderCompilerCommon::FBaseShaderFormat::PreprocessShader(const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & Environment,FShaderPreprocessOutput & PreprocessOutput) const
```

Возвращает результат ExecuteShaderPreprocessingSteps с аргументами PreprocessOutput, Input, Environment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2131–2137

```
2136 Возвращает ExecuteShaderPreprocessingSteps(PreprocessOutput, Input, Environment)
```

<a id="sym-962437"></a>

## UE::ShaderCompilerCommon::FBaseShaderFormat::OutputDebugData

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2139 · function

```
void UE::ShaderCompilerCommon::FBaseShaderFormat::OutputDebugData(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerOutput & Output,FShaderDebugDataContext & Ctx) const
```

Передаёт управление DumpExtendedDebugShaderData с аргументами Input, PreprocessOutput, Output, Ctx. Сам вызов записан как отдельная инструкция.

AST · строки 2139–2146

```
2145 Вызывает DumpExtendedDebugShaderData(Input, PreprocessOutput, Output, Ctx)
```

<a id="sym-962438"></a>

## UE::ShaderCompilerCommon::DumpDebugShaderDataInternal

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2148 · function

```
void UE::ShaderCompilerCommon::DumpDebugShaderDataInternal(const FShaderCompilerInput & Input,FStringView PreprocessedSource,FShaderDebugDataContext & Ctx,const FDebugShaderDataOptions & Options,const TCHAR * Suffix)
```

AST · строки 2148–2160

```
2150 Если (!Input.DumpDebugInfoEnabled())
2152   Завершает вызов без значения
2155 Объявляет — FString Contents = UE::ShaderCompilerCommon::GetDebugShaderContents(Input, PreprocessedSource, Options, Suffix);
2156 Объявляет — FString DebugSourcePath = Options.GetDebugShaderPath(Input, Suffix);
2157 Вызывает FFileHelper::SaveStringToFile(Contents, *DebugSourcePath)
2159 Вызывает Ctx.DebugSourceFiles.Add({ Input.Target.GetFrequency(), MoveTemp(DebugSourcePath) })
```

<a id="sym-962439"></a>

## UE::ShaderCompilerCommon::FBaseShaderFormat::OutputDebugDataMinimal

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2162 · function

```
void UE::ShaderCompilerCommon::FBaseShaderFormat::OutputDebugDataMinimal(const FShaderCompilerInput & Input,FShaderDebugDataContext & Ctx) const
```

AST · строки 2162–2169

```
2164 Объявляет — const FStringView FailedSourceStr = TEXTVIEW(R"(
// Preprocessing failed for shader; defines used can be seen above.
// ShaderCompileWorker can be run via the debugger using the commandline args in DebugCompileArgs.txt to inspect the contents of the FShaderCompilerInput/FShaderCompilerEnvironment.)");
2168 Вызывает DumpDebugShaderDataInternal(Input, FailedSourceStr, Ctx, FDebugShaderDataOptions(), nullptr)
```

<a id="sym-962440"></a>

## UE::ShaderCompilerCommon::DumpExtendedDebugShaderData

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2172 · function

```
void UE::ShaderCompilerCommon::DumpExtendedDebugShaderData(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerOutput & Output,const FDebugShaderDataOptions & Options)
```

AST · строки 2172–2179

```
2177 Пустое тело функции.
```

<a id="sym-962441"></a>

## UE::ShaderCompilerCommon::DumpExtendedDebugShaderData

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2181 · function

```
void UE::ShaderCompilerCommon::DumpExtendedDebugShaderData(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerOutput & Output,FShaderDebugDataContext & Ctx,const FDebugShaderDataOptions & Options)
```

AST · строки 2181–2280

```
2188 Если (!Input.Environment.CompilerFlags.Contains(CFLAG_DisableSourceStripping) && EnumHasAnyFlags(Input.DebugInfoFlags, EShaderDebugInfoFlags::DetailedSource))
2190   Объявляет — const TCHAR* StrippedSuffix = TEXT("_Stripped");
2191   Вызывает FFileHelper::SaveStringToFile(GetDebugShaderContents(Input, PreprocessOutput.GetSourceViewWide(), Options, StrippedSuffix), *Options.GetDebugShaderPath(Input, StrippedSuffix))
2194 Объявляет — bool bHasModifiedSource = !Output.ModifiedShaderSource.IsEmpty();
2195 Если (bHasModifiedSource)
2199   Вызывает FFileHelper::SaveStringToFile(Output.ModifiedShaderSource, *Options.GetDebugShaderPath(Input))
2205 Вызывает DumpDebugShaderDataInternal(Input, PreprocessOutput.GetUnstrippedSourceView(), Ctx, Options, bHasModifiedSource ? TEXT("_DebugCompile") : nullptr)
2207 Если (EnumHasAnyFlags(Input.DebugInfoFlags, EShaderDebugInfoFlags::ShaderCodePlatformHashes))
2210   Объявляет — const FGenericShaderStat* Hash = Output.ShaderStatistics.FindByPredicate([](const FGenericShaderStat& Stat) { return Stat.StatName == kPlatformHashStatName; });
2214   Если (Hash)
2216     Вызывает FFileHelper::SaveStringToFile(Hash->Value.Get<FString>(), *GetDebugFileName(Input, Options, TEXT("PlatformHash.txt")), FFileHelper::EEncodingOptions::ForceAnsi)
2220 Вызывает FFileHelper::SaveStringToFile(Output.OutputHash.ToString(), *GetDebugFileName(Input, Options, TEXT("OutputHash.txt")), FFileHelper::EEncodingOptions::ForceAnsi)
2222 Если (EnumHasAnyFlags(Input.DebugInfoFlags, EShaderDebugInfoFlags::Diagnostics))
2224   Объявляет — FString Merged;
2225   Перебор — for (const FShaderCompilerError& Diag : Output.Errors)
2227     Обновляет Merged операцией += с Diag.GetErrorStringWithLineMarker() + "\n"
2229   Если (!Merged.IsEmpty())
2231     Вызывает FFileHelper::SaveStringToFile(Merged, *GetDebugFileName(Input, Options, TEXT("Diagnostics.txt")), FFileHelper::EEncodingOptions::ForceAnsi)
2236 Вызывает IFileManager::Get().IterateDirectory(*Input.DumpDebugInfoPath, [](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (!bIsDirectory) { FStringView Filename = FPathViews::GetCleanFilename(FilenameOrDirectory); if (Filename.StartsWith(GetShaderSourceDebugHashPrefixWide())) { IFileManager::Get().Delete(FilenameOrDirectory); } } return true; })
2249 Если (EnumHasAnyFlags(Input.DebugInfoFlags, EShaderDebugInfoFlags::InputHash) || Output.CompileTime > 0.0f)
2255   Объявляет — FString InputHashStr = LexToString(Input.Hash);
2256   Вызывает FFileHelper::SaveStringToFile(FStringView(), *GetDebugFileName(Input, Options, GetShaderSourceDebugHashPrefixWide().GetData(), *InputHashStr))
2259 Если (EnumHasAnyFlags(Input.DebugInfoFlags, EShaderDebugInfoFlags::ShaderCodeBinary))
2261   Объявляет — FString ShaderCodeFileName = *GetDebugFileName(Input, Options, TEXT("ShaderCode.bin"));
2262   Если (Output.ShaderCode.IsCompressed())
2265     Объявляет — TArray<uint8> DecompressedCode;
2266     Вызывает DecompressedCode.SetNum(Output.ShaderCode.GetUncompressedSize())
2267     Объявляет — bool bSucceed = FCompression::UncompressMemory(NAME_Oodle, DecompressedCode.GetData(), DecompressedCode.Num(), Output.ShaderCode.GetReadView().GetData(), Output.ShaderCode.GetShaderCodeSize());
2268     Вызывает FFileHelper::SaveArrayToFile(DecompressedCode, *ShaderCodeFileName)
2270   Иначе
2272     Вызывает FFileHelper::SaveArrayToFile(Output.ShaderCode.GetReadView(), *ShaderCodeFileName)
2276 Перебор — for (const FDebugShaderDataOptions::FAdditionalOutput& AdditionalOutput : Options.AdditionalOutputs)
2278   Вызывает FFileHelper::SaveStringToFile(AdditionalOutput.Data, *GetDebugFileName(Input, Options, AdditionalOutput.BaseFileName), FFileHelper::EEncodingOptions::ForceAnsi)
```

<a id="sym-962442"></a>

## UE::ShaderCompilerCommon::DumpExtendedDebugShaderData::__anon07e644ba0502

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2211 · function

```
UE::ShaderCompilerCommon::DumpExtendedDebugShaderData::__anon07e644ba0502(const FGenericShaderStat& Stat)
```

Лямбда AST · строки 2211–2213

```
2210 Захват лямбды — []
2212 Возвращает Stat.StatName == kPlatformHashStatName
```

<a id="sym-962443"></a>

## UE::ShaderCompilerCommon::DumpExtendedDebugShaderData::__anon07e644ba0602

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2237 · function

```
UE::ShaderCompilerCommon::DumpExtendedDebugShaderData::__anon07e644ba0602(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 2237–2247

```
2236 Захват лямбды — []
2238 Если (!bIsDirectory)
2240   Объявляет — FStringView Filename = FPathViews::GetCleanFilename(FilenameOrDirectory);
2241   Если (Filename.StartsWith(GetShaderSourceDebugHashPrefixWide()))
2243     Вызывает IFileManager::Get().Delete(FilenameOrDirectory)
2246 Возвращает true
```

<a id="sym-962444"></a>

## UE::ShaderCompilerCommon::SerializeEnvironmentToBase64

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2286 · function

```
FString UE::ShaderCompilerCommon::SerializeEnvironmentToBase64(const FShaderCompilerEnvironment & Env)
```

AST · строки 2286–2291

```
2289 Объявляет — static FString Empty;
2290 Возвращает Empty
```

<a id="sym-962445"></a>

## UE::ShaderCompilerCommon::SerializeEnvironmentFromBase64

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2293 · function

```
void UE::ShaderCompilerCommon::SerializeEnvironmentFromBase64(FShaderCompilerEnvironment & Env,const FString & DebugShaderSource)
```

AST · строки 2293–2296

```
2294 Пустое тело функции.
```

<a id="sym-962446"></a>

## UE::ShaderCompilerCommon::GetDebugShaderContents

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2298 · function

```
FString UE::ShaderCompilerCommon::GetDebugShaderContents(const FShaderCompilerInput & Input,FStringView PreprocessedSource,const FDebugShaderDataOptions & Options,const TCHAR * Suffix)
```

AST · строки 2298–2330

```
2301 Объявляет — FShaderCompilerEnvironment MergedEnvironment(Input.Environment);
2302 Если (IsValidRef(Input.SharedEnvironment))
2304   Вызывает MergedEnvironment.Merge(*Input.SharedEnvironment)
2307 Объявляет — FString Contents = MergedEnvironment.GetDefinitionsAsCommentedCode();
2309 Если (Options.AppendPreSource)
2311   Обновляет Contents операцией += с Options.AppendPreSource()
2314 Обновляет Contents операцией += с PreprocessedSource
2316 Если (Options.AppendPostSource)
2318   Обновляет Contents операцией += с Options.AppendPostSource()
2321 Обновляет Contents операцией += с TEXT("\n")
2322 Если (!Input.DebugDescription.IsEmpty())
2324   Обновляет Contents операцией += с TEXT("//")
2325   Обновляет Contents операцией += с Input.DebugDescription
2326   Обновляет Contents операцией += с TEXT("\n")
2329 Возвращает Contents
```

<a id="sym-962447"></a>

## DumpDebugShaderText

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2333 · function

```
void DumpDebugShaderText(const FShaderCompilerInput & Input,const FString & InSource,const FString & FileExtension)
```

AST · строки 2333–2344

```
2335 Объявляет — FTCHARToUTF8 StringConverter(InSource.GetCharArray().GetData(), InSource.Len());
2338 Объявляет — TArray<ANSICHAR> SourceAnsi;
2339 Вызывает SourceAnsi.SetNum(InSource.Len() + 1)
2340 Вызывает FCStringAnsi::Strncpy(SourceAnsi.GetData(), (ANSICHAR*)StringConverter.Get(), SourceAnsi.Num())
2343 Вызывает DumpDebugShaderText(Input, SourceAnsi.GetData(), InSource.Len(), FileExtension)
```

<a id="sym-962448"></a>

## DumpDebugShaderText

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2346 · function

```
void DumpDebugShaderText(const FShaderCompilerInput & Input,ANSICHAR * InSource,int32 InSourceLength,const FString & FileExtension)
```

AST · строки 2346–2349

```
2348 Вызывает DumpDebugShaderBinary(Input, InSource, InSourceLength * sizeof(ANSICHAR), FileExtension)
```

<a id="sym-962449"></a>

## DumpDebugShaderText

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2351 · function

```
void DumpDebugShaderText(const FShaderCompilerInput & Input,ANSICHAR * InSource,int32 InSourceLength,const FString & FileName,const FString & FileExtension)
```

AST · строки 2351–2354

```
2353 Вызывает DumpDebugShaderBinary(Input, InSource, InSourceLength * sizeof(ANSICHAR), FileName, FileExtension)
```

<a id="sym-962450"></a>

## DumpDebugShaderBinary

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2356 · function

```
void DumpDebugShaderBinary(const FShaderCompilerInput & Input,void * InData,int32 InDataByteSize,const FString & FileExtension)
```

AST · строки 2356–2367

```
2358 Если (InData != nullptr && InDataByteSize > 0 && !FileExtension.IsEmpty())
2360   Объявляет — const FString Filename = Input.DumpDebugInfoPath / FPaths::GetBaseFilename(Input.GetSourceFilename()) + TEXT(".") + FileExtension;
2361   Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*Filename)))
2363     Вызывает FileWriter->Serialize(InData, InDataByteSize)
2364     Вызывает FileWriter->Close()
```

<a id="sym-962451"></a>

## DumpDebugShaderBinary

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2369 · function

```
void DumpDebugShaderBinary(const FShaderCompilerInput & Input,void * InData,int32 InDataByteSize,const FString & FileName,const FString & FileExtension)
```

AST · строки 2369–2380

```
2371 Если (InData != nullptr && InDataByteSize > 0 && !FileExtension.IsEmpty())
2373   Объявляет — const FString Filename = Input.DumpDebugInfoPath / FileName + TEXT(".") + FileExtension;
2374   Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*Filename)))
2376     Вызывает FileWriter->Serialize(InData, InDataByteSize)
2377     Вызывает FileWriter->Close()
```

<a id="sym-962452"></a>

## DumpDebugShaderDisassembled

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2382 · function

```
void DumpDebugShaderDisassembled(const FShaderCompilerInput & Input,CrossCompiler::EShaderConductorIR Language,void * InData,int32 InDataByteSize,const FString & FileExtension)
```

AST · строки 2382–2393

```
2384 Если (InData != nullptr && InDataByteSize > 0 && !FileExtension.IsEmpty())
2386   Объявляет — TArray<ANSICHAR> AssemblyText;
2387   Если (CrossCompiler::FShaderConductorContext::Disassemble(Language, InData, InDataByteSize, AssemblyText))
2390     Вызывает DumpDebugShaderText(Input, AssemblyText.GetData(), AssemblyText.Num() - 1, FileExtension)
```

<a id="sym-962453"></a>

## DumpDebugShaderDisassembledSpirv

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2395 · function

```
void DumpDebugShaderDisassembledSpirv(const FShaderCompilerInput & Input,void * InData,int32 InDataByteSize,const FString & FileExtension)
```

Передаёт управление DumpDebugShaderDisassembled с аргументами Input, CrossCompiler::EShaderConductorIR::Spirv, InData, InDataByteSize, FileExtension. Сам вызов записан как отдельная инструкция.

AST · строки 2395–2398

```
2397 Вызывает DumpDebugShaderDisassembled(Input, CrossCompiler::EShaderConductorIR::Spirv, InData, InDataByteSize, FileExtension)
```

<a id="sym-962454"></a>

## DumpDebugShaderDisassembledDxil

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2400 · function

```
void DumpDebugShaderDisassembledDxil(const FShaderCompilerInput & Input,void * InData,int32 InDataByteSize,const FString & FileExtension)
```

Передаёт управление DumpDebugShaderDisassembled с аргументами Input, CrossCompiler::EShaderConductorIR::Dxil, InData, InDataByteSize, FileExtension. Сам вызов записан как отдельная инструкция.

AST · строки 2400–2403

```
2402 Вызывает DumpDebugShaderDisassembled(Input, CrossCompiler::EShaderConductorIR::Dxil, InData, InDataByteSize, FileExtension)
```

<a id="sym-962455"></a>

## CrossCompiler::ParseHlslccError

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2412 · function

```
void CrossCompiler::ParseHlslccError(TArray<FShaderCompilerError> & OutErrors,const FString & InLine,bool bUseAbsolutePaths)
```

AST · строки 2412–2443

```
2414 Объявляет — const TCHAR* p = *InLine;
2415 Объявляет — FShaderCompilerError& Error = OutErrors.AddDefaulted_GetRef();
2418 Цикл с условием — while (*p && *p != TEXT('('))
2420   Обновляет Error.ErrorVirtualFilePath операцией += с (*p++)
2423 Если (!bUseAbsolutePaths)
2425   Записывает в Error.ErrorVirtualFilePath значение ParseVirtualShaderFilename(Error.ErrorVirtualFilePath)
2427 Операция — p++
2430 Объявляет — int32 LineNumber = 0;
2431 Цикл с условием — while (*p && *p >= TEXT('0') && *p <= TEXT('9'))
2433   Записывает в LineNumber значение 10 * LineNumber + (*p++ - TEXT('0'))
2435 Записывает в Error.ErrorLineString значение *FString::Printf(TEXT("%d"), LineNumber)
2438 Цикл с условием — while (*p && (*p == TEXT(')') || *p == TEXT(':') || *p == TEXT(' ') || *p == TEXT('\t')))
2440   Операция — p++
2442 Записывает в Error.StrippedErrorMessage значение p
```

<a id="sym-962456"></a>

## CrossCompiler::GetFrequencyName

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2466 · function

```
const TCHAR * CrossCompiler::GetFrequencyName(EShaderFrequency Frequency)
```

AST · строки 2466–2470

```
2468 Вызывает check((int32)Frequency >= 0 && Frequency < SF_NumFrequencies)
2469 Возвращает FrequencyStringTable[Frequency]
```

<a id="sym-962457"></a>

## CrossCompiler::FHlslccHeader::FHlslccHeader

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2472 · function

```
CrossCompiler::FHlslccHeader::FHlslccHeader()
```

AST · строки 2472–2476

```
2472 Инициализирует — : Name(TEXT(""))
2475 Записывает в NumThreads[0] значение NumThreads[1] = NumThreads[2] = 0
```

<a id="sym-962458"></a>

## CrossCompiler::FHlslccHeader::Read

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 2478 · function

```
bool CrossCompiler::FHlslccHeader::Read(const ANSICHAR * & ShaderSource,int32 SourceLen)
```

AST · строки 2478–3089

```
2480 Операция — #define DEF_PREFIX_STR(Str) \ static const ANSICHAR* Str##Prefix = "// @" #Str ": "; \ static const int32 Str##PrefixLen = FCStringAnsi::Strlen(Str##Prefix)
2483 Вызывает DEF_PREFIX_STR(Inputs)
2484 Вызывает DEF_PREFIX_STR(Outputs)
2485 Вызывает DEF_PREFIX_STR(UniformBlocks)
2486 Вызывает DEF_PREFIX_STR(Uniforms)
2487 Вызывает DEF_PREFIX_STR(PackedGlobals)
2488 Вызывает DEF_PREFIX_STR(PackedUB)
2489 Вызывает DEF_PREFIX_STR(PackedUBCopies)
2490 Вызывает DEF_PREFIX_STR(PackedUBGlobalCopies)
2491 Вызывает DEF_PREFIX_STR(Samplers)
2492 Вызывает DEF_PREFIX_STR(UAVs)
2493 Вызывает DEF_PREFIX_STR(SamplerStates)
2494 Вызывает DEF_PREFIX_STR(AccelerationStructures)
2495 Вызывает DEF_PREFIX_STR(NumThreads)
2496 Операция — #undef DEF_PREFIX_STR
2499 Цикл с условием — while (FCStringAnsi::Strncmp(ShaderSource, "//", 2) == 0 && FCStringAnsi::Strncmp(ShaderSource + 2, " !", 2) != 0 && FCStringAnsi::Strncmp(ShaderSource + 2, " @", 2) != 0)
2503   Обновляет ShaderSource операцией += с 2
2504   Цикл с условием — while (*ShaderSource && *ShaderSource++ != '\n')
2511 Если (FCStringAnsi::Strncmp(ShaderSource, "// !", 4) == 0)
2513   Обновляет ShaderSource операцией += с 4
2514   Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
2516     Обновляет Name операцией += с (TCHAR)*ShaderSource
2517     Операция — ++ShaderSource
2520   Если (*ShaderSource == '\n')
2522     Операция — ++ShaderSource
2527 Цикл с условием — while (FCStringAnsi::Strncmp(ShaderSource, "//", 2) == 0 && FCStringAnsi::Strncmp(ShaderSource + 2, " @", 2) != 0)
2530   Обновляет ShaderSource операцией += с 2
2531   Цикл с условием — while (*ShaderSource && *ShaderSource++ != '\n')
2537 Если (FCStringAnsi::Strncmp(ShaderSource, InputsPrefix, InputsPrefixLen) == 0)
2539   Обновляет ShaderSource операцией += с InputsPrefixLen
2541   Если (!ReadInOut(ShaderSource, Inputs))
2543     Возвращает false
2547 Если (FCStringAnsi::Strncmp(ShaderSource, OutputsPrefix, OutputsPrefixLen) == 0)
2549   Обновляет ShaderSource операцией += с OutputsPrefixLen
2551   Если (!ReadInOut(ShaderSource, Outputs))
2553     Возвращает false
2557 Если (FCStringAnsi::Strncmp(ShaderSource, UniformBlocksPrefix, UniformBlocksPrefixLen) == 0)
2559   Обновляет ShaderSource операцией += с UniformBlocksPrefixLen
2561   Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
2563     Объявляет — FAttribute UniformBlock;
2564     Если (!ParseIdentifier(ShaderSource, UniformBlock.Name))
2566       Возвращает false
2569     Если (!Match(ShaderSource, '('))
2571       Возвращает false
2574     Если (!ParseIntegerNumber(ShaderSource, UniformBlock.Index))
2576       Возвращает false
2579     Если (!Match(ShaderSource, ')'))
2581       Возвращает false
2584     Вызывает UniformBlocks.Add(UniformBlock)
2586     Если (Match(ShaderSource, '\n'))
2588       Выходит из ближайшего цикла или switch — break;
2591     Если (Match(ShaderSource, ','))
2593       Переходит к следующей итерации — continue;
2598     Возвращает false
2602 Если (FCStringAnsi::Strncmp(ShaderSource, UniformsPrefix, UniformsPrefixLen) == 0)
2605   Вызывает check(0)
2606   Возвращает false
2655 Если (FCStringAnsi::Strncmp(ShaderSource, PackedGlobalsPrefix, PackedGlobalsPrefixLen) == 0)
2657   Обновляет ShaderSource операцией += с PackedGlobalsPrefixLen
2658   Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
2660     Объявляет — FPackedGlobal PackedGlobal;
2661     Если (!ParseIdentifier(ShaderSource, PackedGlobal.Name))
2663       Возвращает false
2666     Если (!Match(ShaderSource, '('))
2668       Возвращает false
2671     Записывает в PackedGlobal.PackedType значение *ShaderSource++
2673     Если (!Match(ShaderSource, ':'))
2675       Возвращает false
2678     Если (!ParseIntegerNumber(ShaderSource, PackedGlobal.Offset))
2680       Возвращает false
2683     Если (!Match(ShaderSource, ','))
2685       Возвращает false
2688     Если (!ParseIntegerNumber(ShaderSource, PackedGlobal.Count))
2690       Возвращает false
2693     Если (!Match(ShaderSource, ')'))
2695       Возвращает false
2698     Вызывает PackedGlobals.Add(PackedGlobal)
2701     Если (Match(ShaderSource, '\n'))
2703       Выходит из ближайшего цикла или switch — break;
2707     Если (Match(ShaderSource, ','))
2709       Переходит к следующей итерации — continue;
2714     Возвращает false
2720 Цикл с условием — while (FCStringAnsi::Strncmp(ShaderSource, PackedUBPrefix, PackedUBPrefixLen) == 0)
2722   Обновляет ShaderSource операцией += с PackedUBPrefixLen
2724   Объявляет — FPackedUB PackedUB;
2726   Если (!ParseIdentifier(ShaderSource, PackedUB.Attribute.Name))
2728     Возвращает false
2731   Если (!Match(ShaderSource, '('))
2733     Возвращает false
2736   Если (!ParseIntegerNumber(ShaderSource, PackedUB.Attribute.Index))
2738     Возвращает false
2741   Если (!Match(ShaderSource, ')'))
2743     Возвращает false
2746   Если (!Match(ShaderSource, ':'))
2748     Возвращает false
2751   Если (!Match(ShaderSource, ' '))
2753     Возвращает false
2756   Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
2758     Объявляет — FPackedUB::FMember Member;
2759     Вызывает ParseIdentifier(ShaderSource, Member.Name)
2760     Если (!Match(ShaderSource, '('))
2762       Возвращает false
2765     Если (!ParseIntegerNumber(ShaderSource, Member.Offset))
2767       Возвращает false
2770     Если (!Match(ShaderSource, ','))
2772       Возвращает false
2775     Если (!ParseIntegerNumber(ShaderSource, Member.Count))
2777       Возвращает false
2780     Если (!Match(ShaderSource, ')'))
2782       Возвращает false
2785     Вызывает PackedUB.Members.Add(Member)
2788     Если (Match(ShaderSource, '\n'))
2790       Выходит из ближайшего цикла или switch — break;
2794     Если (Match(ShaderSource, ','))
2796       Переходит к следующей итерации — continue;
2801     Возвращает false
2804   Вызывает PackedUBs.Add(PackedUB)
2808 Если (FCStringAnsi::Strncmp(ShaderSource, PackedUBCopiesPrefix, PackedUBCopiesPrefixLen) == 0)
2810   Обновляет ShaderSource операцией += с PackedUBCopiesPrefixLen
2811   Если (!ReadCopies(ShaderSource, false, PackedUBCopies))
2813     Возвращает false
2818 Если (FCStringAnsi::Strncmp(ShaderSource, PackedUBGlobalCopiesPrefix, PackedUBGlobalCopiesPrefixLen) == 0)
2820   Обновляет ShaderSource операцией += с PackedUBGlobalCopiesPrefixLen
2821   Если (!ReadCopies(ShaderSource, true, PackedUBGlobalCopies))
2823     Возвращает false
2827 Если (FCStringAnsi::Strncmp(ShaderSource, SamplersPrefix, SamplersPrefixLen) == 0)
2829   Обновляет ShaderSource операцией += с SamplersPrefixLen
2831   Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
2833     Объявляет — FSampler Sampler;
2835     Если (!ParseIdentifier(ShaderSource, Sampler.Name))
2837       Возвращает false
2840     Если (!Match(ShaderSource, '('))
2842       Возвращает false
2845     Если (!ParseIntegerNumber(ShaderSource, Sampler.Offset))
2847       Возвращает false
2850     Если (!Match(ShaderSource, ':'))
2852       Возвращает false
2855     Если (!ParseIntegerNumber(ShaderSource, Sampler.Count))
2857       Возвращает false
2860     Если (Match(ShaderSource, '['))
2863       Тело цикла — do
2865         Объявляет — FString SamplerState;
2867         Если (!ParseIdentifier(ShaderSource, SamplerState))
2869           Возвращает false
2872         Вызывает Sampler.SamplerStates.Add(SamplerState)
2863       Условие продолжения — (Match(ShaderSource, ','))
2876       Если (!Match(ShaderSource, ']'))
2878         Возвращает false
2882     Если (!Match(ShaderSource, ')'))
2884       Возвращает false
2887     Вызывает Samplers.Add(Sampler)
2890     Если (Match(ShaderSource, '\n'))
2892       Выходит из ближайшего цикла или switch — break;
2896     Если (Match(ShaderSource, ','))
2898       Переходит к следующей итерации — continue;
2903     Возвращает false
2907 Если (FCStringAnsi::Strncmp(ShaderSource, UAVsPrefix, UAVsPrefixLen) == 0)
2909   Обновляет ShaderSource операцией += с UAVsPrefixLen
2911   Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
2913     Объявляет — FUAV UAV;
2915     Если (!ParseIdentifier(ShaderSource, UAV.Name))
2917       Возвращает false
2920     Если (!Match(ShaderSource, '('))
2922       Возвращает false
2925     Если (!ParseIntegerNumber(ShaderSource, UAV.Offset))
2927       Возвращает false
2930     Если (!Match(ShaderSource, ':'))
2932       Возвращает false
2935     Если (!ParseIntegerNumber(ShaderSource, UAV.Count))
2937       Возвращает false
2940     Если (!Match(ShaderSource, ')'))
2942       Возвращает false
2945     Вызывает UAVs.Add(UAV)
2948     Если (Match(ShaderSource, '\n'))
2950       Выходит из ближайшего цикла или switch — break;
2954     Если (Match(ShaderSource, ','))
2956       Переходит к следующей итерации — continue;
2961     Возвращает false
2965 Если (FCStringAnsi::Strncmp(ShaderSource, SamplerStatesPrefix, SamplerStatesPrefixLen) == 0)
2967   Обновляет ShaderSource операцией += с SamplerStatesPrefixLen
2968   Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
2970     Объявляет — FAttribute SamplerState;
2971     Если (!ParseIntegerNumber(ShaderSource, SamplerState.Index))
2973       Возвращает false
2976     Если (!Match(ShaderSource, ':'))
2978       Возвращает false
2981     Если (!ParseIdentifier(ShaderSource, SamplerState.Name))
2983       Возвращает false
2986     Вызывает SamplerStates.Add(SamplerState)
2989     Если (Match(ShaderSource, '\n'))
2991       Выходит из ближайшего цикла или switch — break;
2995     Если (Match(ShaderSource, ','))
2997       Переходит к следующей итерации — continue;
3002     Возвращает false
3006 Если (FCStringAnsi::Strncmp(ShaderSource, AccelerationStructuresPrefix, AccelerationStructuresPrefixLen) == 0)
3008   Обновляет ShaderSource операцией += с AccelerationStructuresPrefixLen
3010   Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
3012     Объявляет — FAccelerationStructure AccelerationStructure;
3014     Если (!ParseIntegerNumber(ShaderSource, AccelerationStructure.Offset))
3016       Возвращает false
3019     Если (!Match(ShaderSource, ':'))
3021       Возвращает false
3024     Если (!ParseIdentifier(ShaderSource, AccelerationStructure.Name))
3026       Возвращает false
3029     Вызывает AccelerationStructures.Add(AccelerationStructure)
3031     Если (Match(ShaderSource, '\n'))
3033       Выходит из ближайшего цикла или switch — break;
3036     Если (Match(ShaderSource, ','))
3038       Переходит к следующей итерации — continue;
3041     Возвращает false
3045 Если (FCStringAnsi::Strncmp(ShaderSource, NumThreadsPrefix, NumThreadsPrefixLen) == 0)
3047   Обновляет ShaderSource операцией += с NumThreadsPrefixLen
3048   Если (!ParseIntegerNumber(ShaderSource, NumThreads[0]))
3050     Возвращает false
3052   Если (!Match(ShaderSource, ','))
3054     Возвращает false
3057   Если (!Match(ShaderSource, ' '))
3059     Возвращает false
3062   Если (!ParseIntegerNumber(ShaderSource, NumThreads[1]))
3064     Возвращает false
3067   Если (!Match(ShaderSource, ','))
3069     Возвращает false
3072   Если (!Match(ShaderSource, ' '))
3074     Возвращает false
3077   Если (!ParseIntegerNumber(ShaderSource, NumThreads[2]))
3079     Возвращает false
3082   Если (!Match(ShaderSource, '\n'))
3084     Возвращает false
3088 Возвращает ParseCustomHeaderEntries(ShaderSource)
```

<a id="sym-962459"></a>

## CrossCompiler::FHlslccHeader::ReadCopies

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 3091 · function

```
bool CrossCompiler::FHlslccHeader::ReadCopies(const ANSICHAR * & ShaderSource,bool bGlobals,TArray<FPackedUBCopy> & OutCopies)
```

AST · строки 3091–3173

```
3093 Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
3095   Объявляет — FPackedUBCopy PackedUBCopy;
3096   Записывает в PackedUBCopy.DestUB значение 0
3098   Если (!ParseIntegerNumber(ShaderSource, PackedUBCopy.SourceUB))
3100     Возвращает false
3103   Если (!Match(ShaderSource, ':'))
3105     Возвращает false
3108   Если (!ParseIntegerNumber(ShaderSource, PackedUBCopy.SourceOffset))
3110     Возвращает false
3113   Если (!Match(ShaderSource, '-'))
3115     Возвращает false
3118   Если (!bGlobals)
3120     Если (!ParseIntegerNumber(ShaderSource, PackedUBCopy.DestUB))
3122       Возвращает false
3125     Если (!Match(ShaderSource, ':'))
3127       Возвращает false
3131   Записывает в PackedUBCopy.DestPackedType значение *ShaderSource++
3133   Если (!Match(ShaderSource, ':'))
3135     Возвращает false
3138   Если (!ParseIntegerNumber(ShaderSource, PackedUBCopy.DestOffset))
3140     Возвращает false
3143   Если (!Match(ShaderSource, ':'))
3145     Возвращает false
3148   Если (!ParseIntegerNumber(ShaderSource, PackedUBCopy.Count))
3150     Возвращает false
3153   Вызывает OutCopies.Add(PackedUBCopy)
3156   Если (Match(ShaderSource, '\n'))
3158     Выходит из ближайшего цикла или switch — break;
3162   Если (Match(ShaderSource, ','))
3164     Переходит к следующей итерации — continue;
3169   Возвращает false
3172 Возвращает true
```

<a id="sym-962460"></a>

## CrossCompiler::FHlslccHeader::ReadInOut

Source/Developer/ShaderCompilerCommon/Private/ShaderCompilerCommon.cpp, строка 3175 · function

```
bool CrossCompiler::FHlslccHeader::ReadInOut(const ANSICHAR * & ShaderSource,TArray<FInOut> & OutAttributes)
```

AST · строки 3175–3257

```
3177 Цикл с условием — while (*ShaderSource && *ShaderSource != '\n')
3179   Объявляет — FInOut Attribute;
3181   Если (!ParseIdentifier(ShaderSource, Attribute.Type))
3183     Возвращает false
3186   Если (Match(ShaderSource, '['))
3188     Если (!ParseIntegerNumber(ShaderSource, Attribute.ArrayCount))
3190       Возвращает false
3193     Если (!Match(ShaderSource, ']'))
3195       Возвращает false
3198   Иначе
3200     Записывает в Attribute.ArrayCount значение 0
3203   Если (Match(ShaderSource, ';'))
3205     Если (!ParseSignedNumber(ShaderSource, Attribute.Index))
3207       Возвращает false
3211   Если (!Match(ShaderSource, ':'))
3213     Возвращает false
3216   Если (!ParseIdentifier(ShaderSource, Attribute.Name))
3218     Возвращает false
3222   Если (Match(ShaderSource, '['))
3224     Обновляет Attribute.Name операцией += с '['
3225     Цикл с условием — while (*ShaderSource)
3227       Обновляет Attribute.Name операцией += с *ShaderSource
3228       Если (Match(ShaderSource, ']'))
3230         Выходит из ближайшего цикла или switch — break;
3232       Операция — ++ShaderSource
3236   Вызывает OutAttributes.Add(Attribute)
3239   Если (Match(ShaderSource, '\n'))
3241     Возвращает true
3245   Если (Match(ShaderSource, ','))
3247     Переходит к следующей итерации — continue;
3252   Возвращает false
3256 Возвращает Match(ShaderSource, '\n')
```

<a id="sym-962461"></a>

## CrossCompiler::FShaderConductorOptions::ApplyCommonCompilerFlags

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 22 · function

```
void CrossCompiler::FShaderConductorOptions::ApplyCommonCompilerFlags(const FShaderCompilerFlags & InCompilerFlags)
```

AST · строки 22–35

```
25 Записывает в bWarningsAsErrors значение InCompilerFlags.Contains(CFLAG_WarningsAsErrors)
28 Записывает в bEnableDebugInfo значение InCompilerFlags.Contains(CFLAG_ForceSpirvDebugInfo)
31 Если (InCompilerFlags.Contains(CFLAG_HLSL2021))
33   Записывает в HlslVersion значение 2021
```

<a id="sym-962462"></a>

## CrossCompiler::ScRewriteWrapper

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 37 · function

```
void CrossCompiler::ScRewriteWrapper(const ShaderConductor::Compiler::SourceDesc & InSourceDesc,const ShaderConductor::Compiler::Options & InOptions,ShaderConductor::Compiler::ResultDesc & OutResultDesc)
```

AST · строки 37–43

```
42 Записывает в OutResultDesc значение ShaderConductor::Compiler::Rewrite(InSourceDesc, InOptions)
```

<a id="sym-962463"></a>

## CrossCompiler::ScCompileWrapper

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 45 · function

```
void CrossCompiler::ScCompileWrapper(const ShaderConductor::Compiler::SourceDesc & InSourceDesc,const ShaderConductor::Compiler::Options & InOptions,const ShaderConductor::Compiler::TargetDesc & InTargetDesc,ShaderConductor::Compiler::ResultDesc & OutResultDesc)
```

AST · строки 45–52

```
51 Записывает в OutResultDesc значение ShaderConductor::Compiler::Compile(InSourceDesc, InOptions, InTargetDesc)
```

<a id="sym-962464"></a>

## CrossCompiler::ScConvertBinaryWrapper

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 54 · function

```
void CrossCompiler::ScConvertBinaryWrapper(const ShaderConductor::Compiler::ResultDesc & InBinaryDesc,const ShaderConductor::Compiler::SourceDesc & InSourceDesc,const ShaderConductor::Compiler::TargetDesc & InTargetDesc,const ShaderConductor::Compiler::Options & InOptions,ShaderConductor::Compiler::ResultDesc & OutResultDesc)
```

AST · строки 54–62

```
61 Записывает в OutResultDesc значение ShaderConductor::Compiler::ConvertBinary(InBinaryDesc, InSourceDesc, InOptions, InTargetDesc)
```

<a id="sym-962465"></a>

## CrossCompiler::ConvertScBlobToFString

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 65 · function

```
bool CrossCompiler::ConvertScBlobToFString(ShaderConductor::Blob * Blob,FString & OutString)
```

AST · строки 65–73

```
67 Если (Blob && Blob->Size() > 0)
69   Записывает в OutString значение StringCast<TCHAR>(reinterpret_cast<const ANSICHAR*>(Blob->Data()), Blob->Size())
70   Возвращает true
72 Возвращает false
```

<a id="sym-962466"></a>

## CrossCompiler::ToShaderConductorShaderStage

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 75 · function

```
ShaderConductor::ShaderStage CrossCompiler::ToShaderConductorShaderStage(EShaderFrequency Frequency)
```

AST · строки 75–95

```
77 Вызывает check(Frequency >= SF_Vertex && Frequency <= SF_RayCallable)
78 Выбор ветви — switch (Frequency)
80   Ветка SF_Vertex
80     Возвращает ShaderConductor::ShaderStage::VertexShader
81   Ветка SF_Mesh
81     Возвращает ShaderConductor::ShaderStage::MeshShader
82   Ветка SF_Amplification
82     Возвращает ShaderConductor::ShaderStage::AmplificationShader
83   Ветка SF_Pixel
83     Возвращает ShaderConductor::ShaderStage::PixelShader
84   Ветка SF_Geometry
84     Возвращает ShaderConductor::ShaderStage::GeometryShader
85   Ветка SF_Compute
85     Возвращает ShaderConductor::ShaderStage::ComputeShader
87   Ветка SF_RayGen
87     Возвращает ShaderConductor::ShaderStage::RayGen
88   Ветка SF_RayMiss
88     Возвращает ShaderConductor::ShaderStage::RayMiss
89   Ветка SF_RayHitGroup
89     Возвращает ShaderConductor::ShaderStage::RayHitGroup
90   Ветка SF_RayCallable
90     Возвращает ShaderConductor::ShaderStage::RayCallable
92   Ветка default
92     Выходит из ближайшего цикла или switch — break;
94 Возвращает ShaderConductor::ShaderStage::NumShaderStages
```

<a id="sym-962467"></a>

## CrossCompiler::FOptionalConvertedAnsiString::operator =

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 99 · function

```
FOptionalConvertedAnsiString & CrossCompiler::FOptionalConvertedAnsiString::operator =(FStringView WideView)
```

Границы Ctags · строки 99–105

```
101 Вызывает Storage.Empty()
102 Вызывает Storage.Append(WideView)
103 Записывает в AnsiView значение FAnsiStringView(Storage)
104 Возвращает *this
```

<a id="sym-962468"></a>

## CrossCompiler::FOptionalConvertedAnsiString::operator =

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 107 · function

```
FOptionalConvertedAnsiString & CrossCompiler::FOptionalConvertedAnsiString::operator =(FAnsiStringView InAnsiView)
```

Границы Ctags · строки 107–111

```
109 Записывает в AnsiView значение InAnsiView
110 Возвращает *this
```

<a id="sym-962469"></a>

## CrossCompiler::FOptionalConvertedAnsiString::CopyAnsi

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 113 · function

```
void CrossCompiler::FOptionalConvertedAnsiString::CopyAnsi(FAnsiStringView InAnsiView)
```

AST · строки 113–117

```
115 Записывает в Storage значение InAnsiView
116 Записывает в AnsiView значение FAnsiStringView(Storage)
```

<a id="sym-962470"></a>

## CrossCompiler::FShaderConductorContext::FShaderConductorIntermediates::FShaderConductorIntermediates

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 126 · function

```
CrossCompiler::FShaderConductorContext::FShaderConductorIntermediates::FShaderConductorIntermediates()
```

AST · строки 126–129

```
127 Инициализирует — : Stage(ShaderConductor::ShaderStage::NumShaderStages)
128 Пустое тело функции.
```

<a id="sym-962471"></a>

## CrossCompiler::ConvertScSourceDesc

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 145 · function

```
void CrossCompiler::ConvertScSourceDesc(const FShaderConductorContext::FShaderConductorIntermediates & Intermediates,ShaderConductor::Compiler::SourceDesc & OutSourceDesc)
```

AST · строки 145–162

```
148 Записывает в OutSourceDesc.source значение Intermediates.ShaderSource.AnsiView.GetData()
149 Записывает в OutSourceDesc.fileName значение Intermediates.Filename.AnsiView.GetData()
150 Записывает в OutSourceDesc.entryPoint значение Intermediates.EntryPoint.AnsiView.GetData()
151 Записывает в OutSourceDesc.stage значение Intermediates.Stage
152 Если (Intermediates.DefineRefs.Num() > 0)
154   Записывает в OutSourceDesc.defines значение Intermediates.DefineRefs.GetData()
155   Записывает в OutSourceDesc.numDefines значение static_cast<uint32>(Intermediates.DefineRefs.Num())
157 Иначе
159   Записывает в OutSourceDesc.defines значение nullptr
160   Записывает в OutSourceDesc.numDefines значение 0
```

<a id="sym-962472"></a>

## CrossCompiler::GetHlslVersionString

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 164 · function

```
const ANSICHAR * CrossCompiler::GetHlslVersionString(int32 Version)
```

AST · строки 164–178

```
166 Выбор ветви — switch (Version)
168   Ветка 50
168     Возвращает "50"
169   Ветка 60
169     Возвращает "60"
170   Ветка 61
170     Возвращает "61"
171   Ветка 62
171     Возвращает "62"
172   Ветка 63
172     Возвращает "63"
173   Ветка 64
173     Возвращает "64"
174   Ветка 65
174     Возвращает "65"
175   Ветка 66
175     Возвращает "66"
176   Ветка default
176     Возвращает nullptr
```

<a id="sym-962473"></a>

## CrossCompiler::ConvertScTargetDescLanguageHlsl

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 180 · function

```
void CrossCompiler::ConvertScTargetDescLanguageHlsl(const FShaderConductorTarget & InTarget,ShaderConductor::Compiler::TargetDesc & OutTargetDesc)
```

AST · строки 180–185

```
182 Записывает в OutTargetDesc.language значение ShaderConductor::ShadingLanguage::Hlsl
183 Записывает в OutTargetDesc.version значение GetHlslVersionString(InTarget.Version)
184 Вызывает checkf(OutTargetDesc.version!=nullptr, TEXT("Unsupported target shader version for HLSL: SM%d.%d"), InTarget.Version / 10, InTarget.Version % 10)
```

<a id="sym-962474"></a>

## CrossCompiler::GetGlslFamilyVersionString

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 187 · function

```
const ANSICHAR * CrossCompiler::GetGlslFamilyVersionString(int32 Version)
```

AST · строки 187–202

```
189 Выбор ветви — switch (Version)
192   Ветка 310
192     Возвращает "310"
193   Ветка 320
193     Возвращает "320"
195   Ветка 330
195     Возвращает "330"
196   Ветка 430
196     Возвращает "430"
197   Ветка 440
197     Возвращает "440"
198   Ветка 450
198     Возвращает "450"
199   Ветка 460
199     Возвращает "460"
200   Ветка default
200     Возвращает nullptr
```

<a id="sym-962475"></a>

## CrossCompiler::ConvertScTargetDescLanguageGlslFamily

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 204 · function

```
void CrossCompiler::ConvertScTargetDescLanguageGlslFamily(const FShaderConductorTarget & InTarget,ShaderConductor::Compiler::TargetDesc & OutTargetDesc)
```

AST · строки 204–209

```
206 Записывает в OutTargetDesc.language значение (InTarget.Language == EShaderConductorLanguage::Glsl ? ShaderConductor::ShadingLanguage::Glsl : ShaderConductor::ShadingLanguage::Essl)
207 Записывает в OutTargetDesc.version значение GetGlslFamilyVersionString(InTarget.Version)
208 Вызывает checkf(OutTargetDesc.version!=nullptr, TEXT("Unsupported target shader version for GLSL family: %d"), InTarget.Version)
```

<a id="sym-962476"></a>

## CrossCompiler::GetMetalFamilyVersionString

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 211 · function

```
const ANSICHAR * CrossCompiler::GetMetalFamilyVersionString(int32 Version)
```

AST · строки 211–227

```
213 Выбор ветви — switch (Version)
215   Ветка 30100
215     Возвращает "30100"
216   Ветка 30000
216     Возвращает "30000"
217   Ветка 20400
217     Возвращает "20400"
218   Ветка 20300
218     Возвращает "20300"
219   Ветка 20200
219     Возвращает "20200"
220   Ветка 20100
220     Возвращает "20100"
221   Ветка 20000
221     Возвращает "20000"
222   Ветка 10200
222     Возвращает "10200"
223   Ветка 10100
223     Возвращает "10100"
224   Ветка 10000
224     Возвращает "10000"
225   Ветка default
225     Возвращает nullptr
```

<a id="sym-962477"></a>

## CrossCompiler::ConvertScTargetDescLanguageMetalFamily

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 229 · function

```
void CrossCompiler::ConvertScTargetDescLanguageMetalFamily(const FShaderConductorTarget & InTarget,ShaderConductor::Compiler::TargetDesc & OutTargetDesc)
```

AST · строки 229–234

```
231 Записывает в OutTargetDesc.language значение (InTarget.Language == EShaderConductorLanguage::Metal_macOS ? ShaderConductor::ShadingLanguage::Msl_macOS : ShaderConductor::ShadingLanguage::Msl_iOS)
232 Записывает в OutTargetDesc.version значение GetMetalFamilyVersionString(InTarget.Version)
233 Вызывает checkf(OutTargetDesc.version!=nullptr, TEXT("Unsupported target shader version for Metal family: %d"), InTarget.Version)
```

<a id="sym-962478"></a>

## CrossCompiler::ConvertStringArrayToAnsiArray

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 237 · function

```
void CrossCompiler::ConvertStringArrayToAnsiArray(const TArray<FString> & InPairs,TArray<FAnsiString> & OutPairs,TArray<const char * > & OutPairRefs)
```

AST · строки 237–252

```
240 Объявляет — TArray<ANSICHAR> Value;
241 Перебор — for (const FString& Iter : InPairs)
243   Вызывает OutPairs.Emplace(Iter)
247 Вызывает OutPairRefs.SetNum(OutPairs.Num())
248 Цикл — for (int32 Index = 0; Index < OutPairs.Num(); ++Index)
250   Записывает в OutPairRefs[Index] значение *OutPairs[Index]
```

<a id="sym-962479"></a>

## CrossCompiler::ConvertDefineMapToMacroDefines

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 255 · function

```
void CrossCompiler::ConvertDefineMapToMacroDefines(const FShaderCompilerDefinitions & Definitions,TArray<TPair<FAnsiString,FAnsiString>> & OutPairs,TArray<ShaderConductor::MacroDefine> & OutPairRefs)
```

AST · строки 255–270

```
258 Цикл — for (FShaderCompilerDefinitions::FConstIterator Iter(Definitions); Iter; ++Iter)
260   Вызывает OutPairs.Emplace(Iter.Key(), Iter.Value())
264 Вызывает OutPairRefs.SetNum(OutPairs.Num())
265 Цикл — for (int32 Index = 0; Index < OutPairs.Num(); ++Index)
267   Записывает в OutPairRefs[Index].name значение *OutPairs[Index].Key
268   Записывает в OutPairRefs[Index].value значение *OutPairs[Index].Value
```

<a id="sym-962480"></a>

## CrossCompiler::ConvertScTargetDesc

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 272 · function

```
void CrossCompiler::ConvertScTargetDesc(FShaderConductorContext::FShaderConductorIntermediates & Intermediates,const FShaderConductorTarget & InTarget,ShaderConductor::Compiler::TargetDesc & OutTargetDesc)
```

AST · строки 272–319

```
275 Вызывает FMemory::Memzero(OutTargetDesc)
277 Вызывает Intermediates.Flags.Empty()
278 Вызывает Intermediates.FlagRefs.Empty()
280 Выбор ветви — switch (InTarget.Language)
282   Ветка EShaderConductorLanguage::Hlsl
283     Вызывает ConvertScTargetDescLanguageHlsl(InTarget, OutTargetDesc)
284     Выходит из ближайшего цикла или switch — break;
285   Ветка EShaderConductorLanguage::Glsl
286   Ветка EShaderConductorLanguage::Essl
287     Вызывает ConvertScTargetDescLanguageGlslFamily(InTarget, OutTargetDesc)
288     Выходит из ближайшего цикла или switch — break;
289   Ветка EShaderConductorLanguage::Metal_macOS
290   Ветка EShaderConductorLanguage::Metal_iOS
291     Вызывает ConvertScTargetDescLanguageMetalFamily(InTarget, OutTargetDesc)
292     Выходит из ближайшего цикла или switch — break;
296 Вызывает ConvertDefineMapToMacroDefines(*InTarget.CompileFlags, Intermediates.Flags, Intermediates.FlagRefs)
298 Записывает в OutTargetDesc.options значение Intermediates.FlagRefs.GetData()
299 Записывает в OutTargetDesc.numOptions значение static_cast<uint32>(Intermediates.FlagRefs.Num())
302 Если (InTarget.VariableTypeRenameCallback)
304   Записывает в OutTargetDesc.variableTypeRenameCallback значение [InnerCallback = InTarget.VariableTypeRenameCallback](const char* VariableName, const char* TypeName) -> ShaderConductor::Blob { // Forward callback to public interface callback FString RenamedTypeName; if (InnerCallback(FAnsiStringView(VariableName), FAnsiStringView(TypeName), RenamedTypeName)) { if (!RenamedTypeName.IsEmpty()) { // Convert renamed type name from FString to ShaderConductor::Blob return ShaderConductor::Blob(TCHAR_TO_ANSI(*RenamedTypeName), RenamedTypeName.Len() + 1); } } return ShaderConductor::Blob{}; }
```

<a id="sym-962481"></a>

## CrossCompiler::ConvertScTargetDesc::__anon2985b02c0102

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 305 · function

```
ShaderConductor::Blob CrossCompiler::ConvertScTargetDesc::__anon2985b02c0102(const char* VariableName, const char* TypeName)
```

Лямбда AST · строки 305–317

```
304 Захват лямбды — [InnerCallback = InTarget.VariableTypeRenameCallback]
307 Объявляет — FString RenamedTypeName;
308 Если (InnerCallback(FAnsiStringView(VariableName), FAnsiStringView(TypeName), RenamedTypeName))
310   Если (!RenamedTypeName.IsEmpty())
313     Возвращает ShaderConductor::Blob(TCHAR_TO_ANSI(*RenamedTypeName), RenamedTypeName.Len() + 1)
316 Возвращает ShaderConductor::Blob{}
```

<a id="sym-962482"></a>

## CrossCompiler::SelectSpirvCustomOptimizationPasses

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 373 · function

```
const TCHAR * CrossCompiler::SelectSpirvCustomOptimizationPasses(const FString & OptimizationPasses)
```

AST · строки 373–384

```
375 Если (OptimizationPasses == TEXT("preset(relax-nested-expr)"))
377   Возвращает GSpirvTools_OptPasses_PresetRelaxNestedExpr
379 Иначе
382   Возвращает *OptimizationPasses
```

<a id="sym-962483"></a>

## CrossCompiler::AppendDxcArguments

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 386 · function

```
void CrossCompiler::AppendDxcArguments(const FShaderConductorOptions & InOptions,TArray<const ANSICHAR * > & DxcArguments,bool bGenerateSpirv=true)
```

AST · строки 386–481

```
388 Если (bGenerateSpirv)
390   Вызывает DxcArguments.Add("-spirv")
393 Вызывает DxcArguments.Add("-Qunused-arguments")
395 Выбор ветви — switch (InOptions.HlslVersion)
397   Ветка 2015
398     Вызывает DxcArguments.Add("-HV")
399     Вызывает DxcArguments.Add("2015")
400     Выходит из ближайшего цикла или switch — break;
401   Ветка 2016
402     Вызывает DxcArguments.Add("-HV")
403     Вызывает DxcArguments.Add("2016")
404     Выходит из ближайшего цикла или switch — break;
405   Ветка 2017
406     Вызывает DxcArguments.Add("-HV")
407     Вызывает DxcArguments.Add("2017")
408     Выходит из ближайшего цикла или switch — break;
409   Ветка 2018
410     Вызывает DxcArguments.Add("-HV")
411     Вызывает DxcArguments.Add("2018")
412     Выходит из ближайшего цикла или switch — break;
413   Ветка 2021
414     Вызывает DxcArguments.Add("-HV")
415     Вызывает DxcArguments.Add("2021")
416     Выходит из ближайшего цикла или switch — break;
417   Ветка default
418     Вызывает checkf(false, TEXT("Invalid HLSL version: expected 2015, 2016, 2017, 2018, or 2021 but %u was specified"), InOptions.HlslVersion)
419     Выходит из ближайшего цикла или switch — break;
423 Вызывает DxcArguments.Add("-Wno-unknown-attributes")
426 Если (InOptions.bWarningsAsErrors)
428   Вызывает DxcArguments.Add("-WX")
432 Если (!InOptions.bDisableScalarBlockLayout)
434   Вызывает DxcArguments.Add("-fvk-use-scalar-layout")
436 Если (InOptions.bPreserveStorageInput)
438   Вызывает DxcArguments.Add("-fspv-preserve-storage-input")
440 Если (InOptions.bForceStorageImageFormat)
442   Вызывает DxcArguments.Add("-fvk-force-storage-image-format")
444 Если (InOptions.bSvPositionImplicitInvariant)
446   Вызывает DxcArguments.Add("-fspv-svposition-implicit-invariant")
448 Если (InOptions.bSupportPreciseOutputs)
450   Вызывает DxcArguments.Add("-fspv-support-precise-outputs")
453 Операция — using ETargetEnvironment = CrossCompiler::FShaderConductorOptions::ETargetEnvironment;
454 Если (InOptions.bEnable16bitTypes)
456   Вызывает DxcArguments.Add("-fspv-target-env=universal1.5")
459   Вызывает DxcArguments.Add("-enable-16bit-types")
461 Иначе
463   Выбор ветви — switch (InOptions.TargetEnvironment)
465     Ветка default
466       Вызывает checkf(false, TEXT("Unexpected SPIR-V target environment: %d"), (uint32)InOptions.TargetEnvironment)
467     Ветка ETargetEnvironment::Vulkan_1_0
468       Вызывает DxcArguments.Add("-fspv-target-env=vulkan1.0")
469       Выходит из ближайшего цикла или switch — break;
470     Ветка ETargetEnvironment::Vulkan_1_1
471       Вызывает DxcArguments.Add("-fspv-target-env=vulkan1.1")
472       Выходит из ближайшего цикла или switch — break;
473     Ветка ETargetEnvironment::Vulkan_1_2
474       Вызывает DxcArguments.Add("-fspv-target-env=vulkan1.2")
475       Выходит из ближайшего цикла или switch — break;
476     Ветка ETargetEnvironment::Vulkan_1_3
477       Вызывает DxcArguments.Add("-fspv-target-env=vulkan1.3")
478       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962484"></a>

## CrossCompiler::ConvertScOptions

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 483 · function

```
void CrossCompiler::ConvertScOptions(FShaderConductorContext::FShaderConductorIntermediates & Intermediates,const FShaderConductorOptions & InOptions,ShaderConductor::Compiler::Options & OutOptions,bool bIgnoreCustomDxcArgs=false,bool bGenerateSpirv=true)
```

AST · строки 483–539

```
486 Вызывает checkf( (!InOptions.bEnable16bitTypes || InOptions.ShaderModel >= FHlslShaderModel{ 6, 2 }), TEXT("DXC option '-enable-16bit-types' only supported with SM6.2+ but SM%u.%u was specified"), InOptions.ShaderModel.Major, InOptions.ShaderModel.Minor )
492 Записывает в OutOptions.removeUnusedGlobals значение InOptions.bRemoveUnusedGlobals
493 Записывает в OutOptions.packMatricesInRowMajor значение InOptions.bPackMatricesInRowMajor
494 Записывает в OutOptions.enable16bitTypes значение InOptions.bEnable16bitTypes
495 Записывает в OutOptions.enableDebugInfo значение InOptions.bEnableDebugInfo
496 Записывает в OutOptions.disableOptimizations значение InOptions.bDisableOptimizations
497 Записывает в OutOptions.enableFMAPass значение InOptions.bEnableFMAPass
498 Записывает в OutOptions.enableSeparateSamplers значение InOptions.bEnableSeparateSamplersInGlsl
499 Записывает в OutOptions.shaderModel значение ShaderConductor::Compiler::ShaderModel { static_cast<uint8>(InOptions.ShaderModel.Major), static_cast<uint8>(InOptions.ShaderModel.Minor) }
505 Объявляет — TArray<ANSICHAR const*>& DxcArgRefs = Intermediates.DxcArgRefs;
507 Вызывает DxcArgRefs.Empty()
509 Вызывает AppendDxcArguments(InOptions, DxcArgRefs, bGenerateSpirv)
511 Если (!InOptions.SpirvCustomOptimizationPasses.IsEmpty())
513   Записывает в Intermediates.InternalDxcArgs значение FAnsiString::Printf("-Oconfig=%ls", SelectSpirvCustomOptimizationPasses(InOptions.SpirvCustomOptimizationPasses))
514   Вызывает DxcArgRefs.Add(*Intermediates.InternalDxcArgs)
517 Если (DxcArgRefs.Num() > 0)
520   Если (!bIgnoreCustomDxcArgs)
522     Вызывает DxcArgRefs.Append(Intermediates.CustomDxcArgRefs)
524   Записывает в OutOptions.numDXCArgs значение DxcArgRefs.Num()
525   Записывает в OutOptions.DXCArgs значение (const char**)DxcArgRefs.GetData()
527 Иначе
527   Если (!bIgnoreCustomDxcArgs)
530     Записывает в OutOptions.numDXCArgs значение Intermediates.CustomDxcArgRefs.Num()
531     Записывает в OutOptions.DXCArgs значение (const char**)Intermediates.CustomDxcArgRefs.GetData()
533   Иначе
536     Записывает в OutOptions.numDXCArgs значение 0
537     Записывает в OutOptions.DXCArgs значение nullptr
```

<a id="sym-962485"></a>

## CrossCompiler::IsTextLineDxcLineMarker

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 542 · function

```
bool CrossCompiler::IsTextLineDxcLineMarker(const FString & Line)
```

AST · строки 542–559

```
544 Объявляет — bool bContainsLineMarkerChars = false;
545 Перебор — for (TCHAR Char : Line)
547   Если (Char == TCHAR('~') || Char == TCHAR('^'))
550     Записывает в bContainsLineMarkerChars значение true
552   Иначе
552     Если (!(Char == TCHAR(' ') || Char == TCHAR('\t')))
555       Возвращает false
558 Возвращает bContainsLineMarkerChars
```

<a id="sym-962486"></a>

## CrossCompiler::ConvertScCompileErrors

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 562 · function

```
void CrossCompiler::ConvertScCompileErrors(ShaderConductor::Blob & ErrorBlob,TArray<FShaderCompilerError> & OutErrors)
```

AST · строки 562–568

```
564 Объявляет — FAnsiStringView ErrorString(static_cast<const ANSICHAR*>(ErrorBlob.Data()), ErrorBlob.Size());
567 Вызывает FShaderConductorContext::ConvertCompileErrors(ErrorString, OutErrors)
```

<a id="sym-962487"></a>

## CrossCompiler::FShaderConductorTarget::FShaderConductorTarget

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 570 · function

```
CrossCompiler::FShaderConductorTarget::FShaderConductorTarget()
```

AST · строки 570–573

```
572 Записывает в CompileFlags значение MakePimpl<FShaderCompilerDefinitions>()
```

<a id="sym-962488"></a>

## CrossCompiler::FShaderConductorContext::FShaderConductorContext

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 575 · function

```
CrossCompiler::FShaderConductorContext::FShaderConductorContext()
```

AST · строки 575–581

```
576 Инициализирует — : Intermediates(new FShaderConductorIntermediates())
578 Ветка препроцессора — #if PLATFORM_WINDOWS
579   Вызывает ShaderConductor::Compiler::OverrideAllocator(UE::ShaderCompilerCommon::GetDxcMalloc())
```

<a id="sym-962489"></a>

## CrossCompiler::FShaderConductorContext::~FShaderConductorContext

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 583 · function

```
CrossCompiler::FShaderConductorContext::~FShaderConductorContext()
```

AST · строки 583–586

```
585 Операция — delete Intermediates
```

<a id="sym-962490"></a>

## CrossCompiler::FShaderConductorContext::FShaderConductorContext

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 588 · function

```
CrossCompiler::FShaderConductorContext::FShaderConductorContext(FShaderConductorContext && Rhs)
```

AST · строки 588–593

```
589 Инициализирует — : Errors(MoveTemp(Rhs.Errors)) , Intermediates(Rhs.Intermediates)
592 Записывает в Rhs.Intermediates значение nullptr
```

<a id="sym-962491"></a>

## CrossCompiler::FShaderConductorContext::operator =

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 595 · function

```
FShaderConductorContext & CrossCompiler::FShaderConductorContext::operator =(FShaderConductorContext && Rhs)
```

Границы Ctags · строки 595–602

```
597 Записывает в Errors значение MoveTemp(Rhs.Errors)
598 Операция — delete Intermediates
599 Записывает в Intermediates значение Rhs.Intermediates
600 Записывает в Rhs.Intermediates значение nullptr
601 Возвращает *this
```

<a id="sym-962492"></a>

## CrossCompiler::FShaderConductorContext::LoadSource

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 604 · function

```
bool CrossCompiler::FShaderConductorContext::LoadSource(FStringView ShaderSource,const FString & Filename,const FString & EntryPoint,EShaderFrequency ShaderStage,const FShaderCompilerDefinitions * Definitions,const TArray<FString> * ExtraDxcArgs)
```

AST · строки 604–626

```
607 Записывает в Intermediates->ShaderSource значение ShaderSource
608 Записывает в Intermediates->Filename значение Filename
609 Записывает в Intermediates->EntryPoint значение EntryPoint
612 Если (Definitions != nullptr)
614   Вызывает ConvertDefineMapToMacroDefines(*Definitions, Intermediates->Defines, Intermediates->DefineRefs)
617 Если (ExtraDxcArgs && ExtraDxcArgs->Num() > 0)
619   Вызывает ConvertStringArrayToAnsiArray(*ExtraDxcArgs, Intermediates->CustomDxcArgs, Intermediates->CustomDxcArgRefs)
623 Записывает в Intermediates->Stage значение ToShaderConductorShaderStage(ShaderStage)
625 Возвращает true
```

<a id="sym-962493"></a>

## CrossCompiler::FShaderConductorContext::LoadSource

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 628 · function

```
bool CrossCompiler::FShaderConductorContext::LoadSource(FAnsiStringView ShaderSource,const FString & Filename,const FString & EntryPoint,EShaderFrequency ShaderStage,const FShaderCompilerDefinitions * Definitions,const TArray<FString> * ExtraDxcArgs)
```

AST · строки 628–649

```
630 Записывает в Intermediates->ShaderSource значение ShaderSource
631 Записывает в Intermediates->Filename значение Filename
632 Записывает в Intermediates->EntryPoint значение EntryPoint
635 Если (Definitions != nullptr)
637   Вызывает ConvertDefineMapToMacroDefines(*Definitions, Intermediates->Defines, Intermediates->DefineRefs)
640 Если (ExtraDxcArgs && ExtraDxcArgs->Num() > 0)
642   Вызывает ConvertStringArrayToAnsiArray(*ExtraDxcArgs, Intermediates->CustomDxcArgs, Intermediates->CustomDxcArgRefs)
646 Записывает в Intermediates->Stage значение ToShaderConductorShaderStage(ShaderStage)
648 Возвращает true
```

<a id="sym-962494"></a>

## CrossCompiler::FShaderConductorContext::LoadSource

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 651 · function

```
bool CrossCompiler::FShaderConductorContext::LoadSource(const ANSICHAR * ShaderSource,const ANSICHAR * Filename,const ANSICHAR * EntryPoint,EShaderFrequency ShaderStage,const FShaderCompilerDefinitions * Definitions,const TArray<FString> * ExtraDxcArgs)
```

AST · строки 651–672

```
653 Записывает в Intermediates->ShaderSource значение ShaderSource
654 Записывает в Intermediates->Filename значение Filename
655 Записывает в Intermediates->EntryPoint значение EntryPoint
658 Если (Definitions != nullptr)
660   Вызывает ConvertDefineMapToMacroDefines(*Definitions, Intermediates->Defines, Intermediates->DefineRefs)
663 Если (ExtraDxcArgs && ExtraDxcArgs->Num() > 0)
665   Вызывает ConvertStringArrayToAnsiArray(*ExtraDxcArgs, Intermediates->CustomDxcArgs, Intermediates->CustomDxcArgRefs)
669 Записывает в Intermediates->Stage значение ToShaderConductorShaderStage(ShaderStage)
671 Возвращает true
```

<a id="sym-962495"></a>

## CrossCompiler::FShaderConductorContext::CompileHlslToDxil

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 674 · function

```
bool CrossCompiler::FShaderConductorContext::CompileHlslToDxil(const FShaderConductorOptions & Options,TArray<uint32> & OutDxil)
```

AST · строки 674–709

```
676 Объявляет — constexpr bool bGenerateSpirv = false;
679 Объявляет — ShaderConductor::Compiler::SourceDesc ScSourceDesc;
680 Вызывает ConvertScSourceDesc(*Intermediates, ScSourceDesc)
682 Объявляет — ShaderConductor::Compiler::TargetDesc ScTargetDesc;
683 Вызывает FMemory::Memzero(ScTargetDesc)
684 Записывает в ScTargetDesc.language значение ShaderConductor::ShadingLanguage::Dxil
686 Объявляет — ShaderConductor::Compiler::Options ScOptions;
687 Вызывает ConvertScOptions(*Intermediates, Options, ScOptions, false, bGenerateSpirv)
690 Объявляет — bool bSucceeded = false;
691 Объявляет — ShaderConductor::Compiler::ResultDesc ResultDesc;
692 Вызывает ScCompileWrapper(ScSourceDesc, ScOptions, ScTargetDesc, ResultDesc)
694 Если (!ResultDesc.hasError && ResultDesc.target.Size() > 0)
697   Записывает в OutDxil значение TArray<uint32>(reinterpret_cast<const uint32*>(ResultDesc.target.Data()), ResultDesc.target.Size() / 4)
698   Записывает в bSucceeded значение true
700 Иначе
702   Записывает в bSucceeded значение false
706 Вызывает ConvertScCompileErrors(ResultDesc.errorWarningMsg, Errors)
708 Возвращает bSucceeded
```

<a id="sym-962496"></a>

## CrossCompiler::FShaderConductorContext::CompileHlslToSpirv

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 711 · function

```
bool CrossCompiler::FShaderConductorContext::CompileHlslToSpirv(const FShaderConductorOptions & Options,TArray<uint32> & OutSpirv)
```

AST · строки 711–740

```
714 Объявляет — ShaderConductor::Compiler::SourceDesc ScSourceDesc;
715 Вызывает ConvertScSourceDesc(*Intermediates, ScSourceDesc)
717 Объявляет — ShaderConductor::Compiler::TargetDesc ScTargetDesc;
718 Вызывает FMemory::Memzero(ScTargetDesc)
719 Записывает в ScTargetDesc.language значение ShaderConductor::ShadingLanguage::SpirV
721 Объявляет — ShaderConductor::Compiler::Options ScOptions;
722 Вызывает ConvertScOptions(*Intermediates, Options, ScOptions)
725 Объявляет — bool bSucceeded = false;
726 Объявляет — ShaderConductor::Compiler::ResultDesc ResultDesc;
727 Вызывает ScCompileWrapper(ScSourceDesc, ScOptions, ScTargetDesc, ResultDesc)
729 Если (!ResultDesc.hasError && ResultDesc.target.Size() > 0)
732   Записывает в OutSpirv значение TArray<uint32>(reinterpret_cast<const uint32*>(ResultDesc.target.Data()), ResultDesc.target.Size() / 4)
733   Записывает в bSucceeded значение true
737 Вызывает ConvertScCompileErrors(ResultDesc.errorWarningMsg, Errors)
739 Возвращает bSucceeded
```

<a id="sym-962497"></a>

## CrossCompiler::FShaderConductorContext::RemoveLineDirectives

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 742 · function

```
void CrossCompiler::FShaderConductorContext::RemoveLineDirectives()
```

AST · строки 742–750

```
744 Если (!Intermediates || GetSourceLength() == 0)
746   Завершает вызов без значения
749 Вызывает Intermediates->ShaderSource.Storage.ReplaceInline("#line", "//ine")
```

<a id="sym-962498"></a>

## CrossCompiler::FShaderConductorContext::OptimizeSpirv

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 752 · function

```
bool CrossCompiler::FShaderConductorContext::OptimizeSpirv(TArray<uint32> & Spirv,const ANSICHAR * const * OptConfigs,int32 OptConfigCount)
```

AST · строки 752–787

```
755 Если (OptConfigCount > 0)
757   Вызывает check(OptConfigs != nullptr)
760   Объявляет — ShaderConductor::Compiler::ResultDesc SpirvInput;
761   Записывает в SpirvInput.target значение ShaderConductor::Blob(Spirv.GetData(), Spirv.Num() * sizeof(uint32))
762   Записывает в SpirvInput.isText значение false
763   Записывает в SpirvInput.hasError значение false
766   Объявляет — ShaderConductor::Compiler::ResultDesc SpirvOutput = ShaderConductor::Compiler::Optimize(SpirvInput, OptConfigs, static_cast<uint32_t>(OptConfigCount));
767   Если (!SpirvOutput.hasError && SpirvOutput.target.Size() > 0)
770     Записывает в Spirv значение TArray<uint32>(reinterpret_cast<const uint32*>(SpirvOutput.target.Data()), SpirvOutput.target.Size() / 4)
772   Иначе
775     Если (SpirvOutput.errorWarningMsg.Size() > 0)
777       Объявляет — FString ErrorString;
778       Если (ConvertScBlobToFString(&SpirvOutput.errorWarningMsg, ErrorString))
780         Вызывает Errors.Add(*ErrorString)
783     Возвращает false
786 Возвращает true
```

<a id="sym-962499"></a>

## CrossCompiler::FShaderConductorContext::CompileSpirvToSource

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 789 · function

```
bool CrossCompiler::FShaderConductorContext::CompileSpirvToSource(const FShaderConductorOptions & Options,const FShaderConductorTarget & Target,const void * InSpirv,uint32 InSpirvByteSize,FString & OutSource)
```

AST · строки 789–800

```
791 Возвращает CompileSpirvToSourceBuffer( Options, Target, InSpirv, InSpirvByteSize, [&OutSource](const void* Data, uint32 Size) { // Convert source buffer to FString FString Converted = FString::ConstructFromPtrSize(reinterpret_cast<const ANSICHAR*>(Data), Size); OutSource = MoveTemp(Converted); } )
```

<a id="sym-962500"></a>

## CrossCompiler::FShaderConductorContext::CompileSpirvToSource::__anon2985b02c0202

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 794 · function

```
CrossCompiler::FShaderConductorContext::CompileSpirvToSource::__anon2985b02c0202(const void* Data, uint32 Size)
```

Лямбда AST · строки 794–798

```
793 Захват лямбды — [&OutSource]
796 Объявляет — FString Converted = FString::ConstructFromPtrSize(reinterpret_cast<const ANSICHAR*>(Data), Size);
797 Записывает в OutSource значение MoveTemp(Converted)
```

<a id="sym-962501"></a>

## CrossCompiler::FShaderConductorContext::CompileSpirvToSourceAnsi

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 802 · function

```
bool CrossCompiler::FShaderConductorContext::CompileSpirvToSourceAnsi(const FShaderConductorOptions & Options,const FShaderConductorTarget & Target,const void * InSpirv,uint32 InSpirvByteSize,TArray<ANSICHAR> & OutSource)
```

AST · строки 802–813

```
804 Возвращает CompileSpirvToSourceBuffer( Options, Target, InSpirv, InSpirvByteSize, [&OutSource](const void* Data, uint32 Size) { // Convert source buffer to ANSI string FAnsiString Copy = FAnsiString::ConstructFromPtrSize(reinterpret_cast<const ANSICHAR*>(Data), Size); OutSource = MoveTemp(Copy.GetCharArray()); } )
```

<a id="sym-962502"></a>

## CrossCompiler::FShaderConductorContext::CompileSpirvToSourceAnsi::__anon2985b02c0302

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 807 · function

```
CrossCompiler::FShaderConductorContext::CompileSpirvToSourceAnsi::__anon2985b02c0302(const void* Data, uint32 Size)
```

Лямбда AST · строки 807–811

```
806 Захват лямбды — [&OutSource]
809 Объявляет — FAnsiString Copy = FAnsiString::ConstructFromPtrSize(reinterpret_cast<const ANSICHAR*>(Data), Size);
810 Записывает в OutSource значение MoveTemp(Copy.GetCharArray())
```

<a id="sym-962503"></a>

## CrossCompiler::FShaderConductorContext::CompileSpirvToSourceBuffer

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 815 · function

```
bool CrossCompiler::FShaderConductorContext::CompileSpirvToSourceBuffer(const FShaderConductorOptions & Options,const FShaderConductorTarget & Target,const void * InSpirv,uint32 InSpirvByteSize,const TFunction<void (const void * Data,uint32 Size)> & OutputCallback)
```

AST · строки 815–860

```
817 Вызывает check(OutputCallback != nullptr)
818 Вызывает check(InSpirv != nullptr)
819 Вызывает check(InSpirvByteSize > 0)
820 Вызывает checkf(InSpirvByteSize % 4 == 0, TEXT("SPIR-V code unaligned. Size must be a multiple of 4, but %u was specified."), InSpirvByteSize)
823 Объявляет — ShaderConductor::Compiler::SourceDesc ScSourceDesc;
824 Вызывает ConvertScSourceDesc(*Intermediates, ScSourceDesc)
826 Объявляет — ShaderConductor::Compiler::TargetDesc ScTargetDesc;
827 Вызывает ConvertScTargetDesc(*Intermediates, Target, ScTargetDesc)
829 Объявляет — ShaderConductor::Compiler::Options ScOptions;
830 Вызывает ConvertScOptions(*Intermediates, Options, ScOptions)
832 Объявляет — ShaderConductor::Compiler::ResultDesc ScBinaryDesc;
833 Вызывает ScBinaryDesc.target.Reset(InSpirv, InSpirvByteSize)
834 Записывает в ScBinaryDesc.isText значение false
835 Записывает в ScBinaryDesc.hasError значение false
838 Объявляет — bool bSucceeded = false;
839 Объявляет — ShaderConductor::Compiler::ResultDesc ResultDesc;
840 Вызывает ScConvertBinaryWrapper(ScBinaryDesc, ScSourceDesc, ScTargetDesc, ScOptions, ResultDesc)
842 Если (!ResultDesc.hasError && ResultDesc.target.Size() > 0)
845   Вызывает OutputCallback(ResultDesc.target.Data(), ResultDesc.target.Size())
846   Записывает в bSucceeded значение true
850 Если (ResultDesc.errorWarningMsg.Size() > 0)
852   Объявляет — FString ErrorString;
853   Если (ConvertScBlobToFString(&ResultDesc.errorWarningMsg, ErrorString))
855     Вызывает Errors.Add(*ErrorString)
859 Возвращает bSucceeded
```

<a id="sym-962504"></a>

## CrossCompiler::FShaderConductorContext::FlushErrors

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 862 · function

```
void CrossCompiler::FShaderConductorContext::FlushErrors(TArray<FShaderCompilerError> & OutErrors)
```

AST · строки 862–878

```
864 Если (OutErrors.Num() > 0)
867   Перебор — for (const FShaderCompilerError& ErrorEntry : Errors)
869     Вызывает OutErrors.Add(ErrorEntry)
871   Вызывает Errors.Empty()
873 Иначе
876   Записывает в OutErrors значение MoveTemp(Errors)
```

<a id="sym-962505"></a>

## CrossCompiler::FShaderConductorContext::GetSourceString

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 880 · function

```
const ANSICHAR * CrossCompiler::FShaderConductorContext::GetSourceString() const
```

AST · строки 880–883

```
882 Возвращает (Intermediates->ShaderSource.AnsiView.Len() > 0 ? Intermediates->ShaderSource.AnsiView.GetData() : nullptr)
```

<a id="sym-962506"></a>

## CrossCompiler::FShaderConductorContext::GetSourceLength

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 885 · function

```
int32 CrossCompiler::FShaderConductorContext::GetSourceLength() const
```

Возвращает результат Intermediates->ShaderSource.AnsiView.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–888

```
887 Возвращает Intermediates->ShaderSource.AnsiView.Len()
```

<a id="sym-962507"></a>

## CrossCompiler::GetHlslShaderModelProfile

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 890 · function

```
const TCHAR * CrossCompiler::GetHlslShaderModelProfile(ShaderConductor::ShaderStage Stage)
```

AST · строки 890–902

```
892 Выбор ветви — switch (Stage)
894   Ветка ShaderConductor::ShaderStage::VertexShader
894     Возвращает TEXT("vs")
895   Ветка ShaderConductor::ShaderStage::PixelShader
895     Возвращает TEXT("ps")
896   Ветка ShaderConductor::ShaderStage::GeometryShader
896     Возвращает TEXT("gs")
897   Ветка ShaderConductor::ShaderStage::HullShader
897     Возвращает TEXT("hl")
898   Ветка ShaderConductor::ShaderStage::DomainShader
898     Возвращает TEXT("ds")
899   Ветка ShaderConductor::ShaderStage::ComputeShader
899     Возвращает TEXT("cs")
900   Ветка default
900     Возвращает TEXT("lib")
```

<a id="sym-962508"></a>

## CrossCompiler::FShaderConductorContext::GenerateDxcArguments

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 904 · function

```
FString CrossCompiler::FShaderConductorContext::GenerateDxcArguments(const FShaderConductorOptions & Options) const
```

AST · строки 904–921

```
906 Объявляет — FString CmdLineArgs = FString::Printf( TEXT("-E %hs -T %s_%d_%d"), Intermediates->EntryPoint.AnsiView.GetData(), GetHlslShaderModelProfile(Intermediates->Stage), (int32)Options.ShaderModel.Major, (int32)Options.ShaderModel.Minor );
911 Объявляет — TArray<const ANSICHAR*> DxcArguments;
912 Вызывает AppendDxcArguments(Options, DxcArguments)
914 Перебор — for (const ANSICHAR* Argument : DxcArguments)
916   Обновляет CmdLineArgs операцией += с TEXT(" ")
917   Обновляет CmdLineArgs операцией += с ANSI_TO_TCHAR(Argument)
920 Возвращает CmdLineArgs
```

<a id="sym-962509"></a>

## CrossCompiler::FShaderConductorContext::ConvertCompileErrors

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 923 · function

```
void CrossCompiler::FShaderConductorContext::ConvertCompileErrors(FAnsiStringView ErrorsString,TArray<FShaderCompilerError> & OutErrors)
```

AST · строки 923–975

```
925 Объявляет — auto ScanPastDigits = [](const ANSICHAR*& Ptr) { while (FChar::IsDigit(*(++Ptr))) {} };
931 Если (ErrorsString.EndsWith(0))
933   Вызывает ErrorsString.LeftChopInline(1)
936 Объявляет — const ANSICHAR* ErrorBlobAnsiStart = ErrorsString.GetData();
937 Объявляет — const ANSICHAR* ErrorBlobAnsiCur = ErrorBlobAnsiStart;
938 Объявляет — const ANSICHAR* ErrorBlobAnsiEnd = ErrorBlobAnsiCur + ErrorsString.Len();
939 Объявляет — const ANSICHAR* LastLineStart = ErrorBlobAnsiStart;
940 Объявляет — const ANSICHAR* CurErrorStart = nullptr;
941 Объявляет — int32 ColonCount = 0;
945 Цикл с условием — while (ErrorBlobAnsiCur < ErrorBlobAnsiEnd)
947   Если (*ErrorBlobAnsiCur == '\n')
949     Записывает в LastLineStart значение ErrorBlobAnsiCur + 1
951   Иначе
951     Если (*ErrorBlobAnsiCur == ':')
953       Вызывает ScanPastDigits(ErrorBlobAnsiCur)
954       Если (*ErrorBlobAnsiCur++ == ':')
956         Вызывает ScanPastDigits(ErrorBlobAnsiCur)
957         Если (*ErrorBlobAnsiCur++ == ':')
959           Если (CurErrorStart != nullptr)
961             Вызывает OutErrors.Add(FString(FAnsiStringView(CurErrorStart, LastLineStart - CurErrorStart).TrimStartAndEnd()))
963           Записывает в CurErrorStart значение LastLineStart
967   Операция — ErrorBlobAnsiCur++
971 Если (CurErrorStart != nullptr)
973   Вызывает OutErrors.Add(FString(FAnsiStringView(CurErrorStart, ErrorBlobAnsiEnd - CurErrorStart).TrimStartAndEnd()))
```

<a id="sym-962510"></a>

## CrossCompiler::FShaderConductorContext::ConvertCompileErrors::__anon2985b02c0402

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 926 · function

```
CrossCompiler::FShaderConductorContext::ConvertCompileErrors::__anon2985b02c0402(const ANSICHAR*& Ptr)
```

Лямбда AST · строки 926–928

```
925 Захват лямбды — []
927 Цикл с условием — while (FChar::IsDigit(*(++Ptr)))
```

<a id="sym-962511"></a>

## CrossCompiler::FShaderConductorContext::Disassemble

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 977 · function

```
bool CrossCompiler::FShaderConductorContext::Disassemble(EShaderConductorIR Language,const void * Binary,uint32 BinaryByteSize,TArray<ANSICHAR> & OutAssemblyText)
```

AST · строки 977–1004

```
980 Объявляет — ShaderConductor::Compiler::DisassembleDesc BinaryDesc;
981 Выбор ветви — switch (Language)
983   Ветка EShaderConductorIR::Spirv
984     Записывает в BinaryDesc.language значение ShaderConductor::ShadingLanguage::SpirV
985     Выходит из ближайшего цикла или switch — break;
986   Ветка EShaderConductorIR::Dxil
987     Записывает в BinaryDesc.language значение ShaderConductor::ShadingLanguage::Dxil
988     Выходит из ближайшего цикла или switch — break;
990 Записывает в BinaryDesc.binary значение reinterpret_cast<const uint8_t*>(Binary)
991 Записывает в BinaryDesc.binarySize значение BinaryByteSize
994 Объявляет — ShaderConductor::Compiler::ResultDesc TextOutput = ShaderConductor::Compiler::Disassemble(BinaryDesc);
995 Если (TextOutput.isText && !TextOutput.hasError)
998   Объявляет — FAnsiString Copy = FAnsiString::ConstructFromPtrSize(reinterpret_cast<const ANSICHAR*>(TextOutput.target.Data()), TextOutput.target.Size());
999   Записывает в OutAssemblyText значение MoveTemp(Copy.GetCharArray())
1000   Возвращает true
1003 Возвращает false
```

<a id="sym-962512"></a>

## CrossCompiler::FShaderConductorContext::IsIntermediateSpirvOutputVariable

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 1100 · function

```
bool CrossCompiler::FShaderConductorContext::IsIntermediateSpirvOutputVariable(const ANSICHAR * SpirvVariableName)
```

AST · строки 1100–1104

```
1103 Возвращает (SpirvVariableName != nullptr && FCStringAnsi::Strcmp(SpirvVariableName, FShaderConductorContext::GetIdentifierTable().IntermediateTessControlOutput) == 0)
```

<a id="sym-962513"></a>

## CrossCompiler::FShaderConductorContext::GetIdentifierTable

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 1106 · function

```
const FShaderConductorIdentifierTable & CrossCompiler::FShaderConductorContext::GetIdentifierTable()
```

Границы Ctags · строки 1106–1116

```
1108 Объявляет — static const FShaderConductorIdentifierTable IdentifierTable { /*InputAttribute:*/ "in.var.ATTRIBUTE", /*GlobalsUniformBuffer:*/ "$Globals", /*IntermediateTessControlOutput:*/ "temp.var.hullMainRetVal", /*DummySampler:*/ "SPIRV_Cross_DummySampler", };
1115 Возвращает IdentifierTable
```

<a id="sym-962514"></a>

## CrossCompiler::GetGlslShaderFileExt

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 1118 · function

```
const TCHAR * CrossCompiler::GetGlslShaderFileExt(EShaderFrequency ShaderStage)
```

AST · строки 1118–1134

```
1120 Выбор ветви — switch (ShaderStage)
1122   Ветка SF_Vertex
1122     Возвращает TEXT("vert")
1123   Ветка SF_Mesh
1123     Возвращает TEXT("mesh")
1124   Ветка SF_Amplification
1124     Возвращает TEXT("task")
1125   Ветка SF_Pixel
1125     Возвращает TEXT("frag")
1126   Ветка SF_Geometry
1126     Возвращает TEXT("geom")
1127   Ветка SF_Compute
1127     Возвращает TEXT("comp")
1128   Ветка SF_RayGen
1128     Возвращает TEXT("rgen")
1129   Ветка SF_RayMiss
1129     Возвращает TEXT("rmiss")
1130   Ветка SF_RayHitGroup
1130     Возвращает TEXT("rahit")
1131   Ветка SF_RayCallable
1131     Возвращает TEXT("rcall")
1132   Ветка default
1132     Возвращает TEXT("glsl")
```

<a id="sym-962515"></a>

## CrossCompiler::FShaderConductorContext::GetShaderFileExt

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 1136 · function

```
const TCHAR * CrossCompiler::FShaderConductorContext::GetShaderFileExt(EShaderConductorLanguage Language,EShaderFrequency ShaderStage)
```

AST · строки 1136–1147

```
1138 Выбор ветви — switch (Language)
1140   Ветка EShaderConductorLanguage::Hlsl
1140     Возвращает TEXT("hlsl")
1141   Ветка EShaderConductorLanguage::Glsl
1141     Операция — [[fallthrough]];
1142   Ветка EShaderConductorLanguage::Essl
1142     Возвращает GetGlslShaderFileExt(ShaderStage)
1143   Ветка EShaderConductorLanguage::Metal_macOS
1143     Операция — [[fallthrough]];
1144   Ветка EShaderConductorLanguage::Metal_iOS
1144     Возвращает TEXT("metal")
1145   Ветка default
1145     Возвращает TEXT("")
```

<a id="sym-962516"></a>

## CrossCompiler::LexToString

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 1149 · function

```
const TCHAR * CrossCompiler::LexToString(EShaderConductorIR Language)
```

AST · строки 1149–1157

```
1151 Выбор ветви — switch (Language)
1153   Ветка EShaderConductorIR::Spirv
1153     Возвращает TEXT("SPIR-V")
1154   Ветка EShaderConductorIR::Dxil
1154     Возвращает TEXT("DXIL")
1155   Ветка default
1155     Возвращает TEXT("")
```

<a id="sym-962517"></a>

## CrossCompiler::FShaderConductorContext::Disassemble

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 1159 · function

```
bool CrossCompiler::FShaderConductorContext::Disassemble(EShaderConductorIR Language,const void * Binary,uint32 BinaryByteSize,FGenericShaderStat & OutShaderStat)
```

AST · строки 1159–1171

```
1161 Объявляет — TArray<ANSICHAR> AssemblyText;
1162 Если (FShaderConductorContext::Disassemble(Language, Binary, BinaryByteSize, AssemblyText))
1164   Записывает в OutShaderStat.StatName значение LexToString(Language)
1165   Вызывает OutShaderStat.Value.Set<FString>(ANSI_TO_TCHAR(AssemblyText.GetData()))
1166   Записывает в OutShaderStat.Flags значение FGenericShaderStat::EFlags::Hidden
1167   Записывает в OutShaderStat.TagName значение FShaderStatTagNames::AnalysisArtifactsName
1168   Возвращает true
1170 Возвращает false
```

<a id="sym-962518"></a>

## CrossCompiler::FShaderConductorContext::Shutdown

Source/Developer/ShaderCompilerCommon/Private/ShaderConductorContext.cpp, строка 1173 · function

```
void CrossCompiler::FShaderConductorContext::Shutdown()
```

AST · строки 1173–1178

```
1175 Ветка препроцессора — #if PLATFORM_LINUX
1176   Вызывает ShaderConductor::Compiler::Shutdown()
```

<a id="sym-962519"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogShaderMinifier,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-962520"></a>

## UE::ShaderMinifier::SubStrView

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 31 · function

```
FShaderSource::FViewType UE::ShaderMinifier::SubStrView(FShaderSource::FViewType S,int32 Start)
```

AST · строки 31–36

```
33 Записывает в Start значение FMath::Min(Start, S.Len())
34 Объявляет — int32 Len = S.Len() - Start;
35 Возвращает FShaderSource::FViewType(S.GetData() + Start, Len)
```

<a id="sym-962521"></a>

## UE::ShaderMinifier::SubStrView

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 38 · function

```
FShaderSource::FViewType UE::ShaderMinifier::SubStrView(FShaderSource::FViewType S,int32 Start,int32 Len)
```

AST · строки 38–43

```
40 Записывает в Start значение FMath::Min(Start, S.Len())
41 Записывает в Len значение FMath::Min(Len, S.Len() - Start)
42 Возвращает FShaderSource::FViewType(S.GetData() + Start, Len)
```

<a id="sym-962522"></a>

## UE::ShaderMinifier::SkipUntil

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 46 · function

```
FShaderSource::FViewType UE::ShaderMinifier::SkipUntil(FShaderSource::FViewType Source,TCondition Cond)
```

AST · строки 46–59

```
48 Объявляет — int32 Cursor = 0;
49 Объявляет — const int32 SourceLen = Source.Len();
50 Цикл с условием — while (Cursor < SourceLen)
52   Если (Cond(FShaderSource::FViewType(Source.GetData() + Cursor, SourceLen - Cursor)))
54     Выходит из ближайшего цикла или switch — break;
56   Операция — ++Cursor
58 Возвращает FShaderSource::FViewType(Source.GetData() + Cursor, SourceLen - Cursor)
```

<a id="sym-962523"></a>

## UE::ShaderMinifier::Equals

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 61 · function

```
bool UE::ShaderMinifier::Equals(FShaderSource::FViewType A,FShaderSource::FViewType B)
```

AST · строки 61–78

```
63 Объявляет — int32 Len = A.Len();
64 Если (Len != B.Len())
66   Возвращает false
68 Объявляет — const FShaderSource::CharType* DataA = A.GetData();
69 Объявляет — const FShaderSource::CharType* DataB = B.GetData();
70 Цикл — for (int32 I = 0; I < Len; ++I)
72   Если (DataA[I] != DataB[I])
74     Возвращает false
77 Возвращает true
```

<a id="sym-962524"></a>

## UE::ShaderMinifier::StartsWith

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 80 · function

```
bool UE::ShaderMinifier::StartsWith(FShaderSource::FViewType Source,FShaderSource::FViewType Prefix)
```

AST · строки 80–90

```
82 Объявляет — const int32 SourceLen = Source.Len();
83 Объявляет — const int32 PrefixLen = Prefix.Len();
84 Если (PrefixLen > SourceLen)
86   Возвращает false
88 Объявляет — FShaderSource::FViewType SourceView(Source.GetData(), PrefixLen);
89 Возвращает Equals(SourceView, Prefix)
```

<a id="sym-962525"></a>

## UE::ShaderMinifier::FCharacterFlags::FCharacterFlags

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 104 · function

```
UE::ShaderMinifier::FCharacterFlags::FCharacterFlags()
```

AST · строки 104–137

```
106 Цикл — for (char C = '0'; C <= '9'; ++C)
108   Обновляет Flags[uint8(C)] операцией |= с Number
111 Цикл — for (char C = 'a'; C <= 'z'; ++C)
113   Обновляет Flags[uint8(C)] операцией |= с Letter
116 Цикл — for (char C = 'A'; C <= 'Z'; ++C)
118   Обновляет Flags[uint8(C)] операцией |= с Letter
121 Обновляет Flags[uint8('_')] операцией |= с (Underscore | Special)
123 Обновляет Flags[uint8(' ')] операцией |= с Space
124 Обновляет Flags[uint8('\f')] операцией |= с Space
125 Обновляет Flags[uint8('\r')] операцией |= с Space
126 Обновляет Flags[uint8('\n')] операцией |= с Space
127 Обновляет Flags[uint8('\t')] операцией |= с Space
128 Обновляет Flags[uint8('\v')] операцией |= с Space
130 Обновляет Flags[uint8('\\')] операцией |= с Special
131 Обновляет Flags[uint8('/')] операцией |= с Special
132 Обновляет Flags[uint8('#')] операцией |= с Special
133 Обновляет Flags[uint8('{')] операцией |= с Special
134 Обновляет Flags[uint8('}')] операцией |= с Special
135 Обновляет Flags[uint8('(')] операцией |= с Special
136 Обновляет Flags[uint8(')')] операцией |= с Special
```

<a id="sym-962526"></a>

## UE::ShaderMinifier::FCharacterFlags::IsSpace

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 139 · function

```
bool UE::ShaderMinifier::FCharacterFlags::IsSpace(FShaderSource::CharType C) const
```

AST · строки 139–142

```
141 Возвращает (Flags[uint8(C)] & Space) != 0
```

<a id="sym-962527"></a>

## UE::ShaderMinifier::FCharacterFlags::IsNumber

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 144 · function

```
bool UE::ShaderMinifier::FCharacterFlags::IsNumber(FShaderSource::CharType C) const
```

AST · строки 144–147

```
146 Возвращает (Flags[uint8(C)] & Number) != 0
```

<a id="sym-962528"></a>

## UE::ShaderMinifier::FCharacterFlags::IsPossibleIdentifierCharacter

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 149 · function

```
bool UE::ShaderMinifier::FCharacterFlags::IsPossibleIdentifierCharacter(FShaderSource::CharType C) const
```

AST · строки 149–152

```
151 Возвращает (Flags[uint8(C)] & PossibleIdentifierMask) != 0
```

<a id="sym-962529"></a>

## UE::ShaderMinifier::FCharacterFlags::IsSpecial

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 154 · function

```
bool UE::ShaderMinifier::FCharacterFlags::IsSpecial(FShaderSource::CharType C) const
```

AST · строки 154–157

```
156 Возвращает (Flags[uint8(C)] & Special) != 0
```

<a id="sym-962530"></a>

## UE::ShaderMinifier::IsSpace

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 164 · function

```
bool UE::ShaderMinifier::IsSpace(FShaderSource::CharType C)
```

Возвращает результат GCharacterFlags.IsSpace с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает GCharacterFlags.IsSpace(C)
```

<a id="sym-962531"></a>

## UE::ShaderMinifier::IsNumber

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 169 · function

```
bool UE::ShaderMinifier::IsNumber(FShaderSource::CharType C)
```

Возвращает результат GCharacterFlags.IsNumber с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает GCharacterFlags.IsNumber(C)
```

<a id="sym-962532"></a>

## UE::ShaderMinifier::IsPossibleIdentifierCharacter

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 174 · function

```
bool UE::ShaderMinifier::IsPossibleIdentifierCharacter(FShaderSource::CharType C)
```

Возвращает результат GCharacterFlags.IsPossibleIdentifierCharacter с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает GCharacterFlags.IsPossibleIdentifierCharacter(C)
```

<a id="sym-962533"></a>

## UE::ShaderMinifier::ExtractOperator

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 179 · function

```
FShaderSource::FViewType UE::ShaderMinifier::ExtractOperator(FShaderSource::FViewType Source)
```

AST · строки 179–245

```
181 Объявляет — FShaderSource::FViewType Result;
183 Если (Source.IsEmpty() || IsPossibleIdentifierCharacter(Source[0]))
185   Возвращает Result
189 Объявляет — static const FShaderSource::FViewType SupportedOperators[] = { // three-character operators ANSITEXTVIEW("<<="), ANSITEXTVIEW(">>="), ANSITEXTVIEW("->*"), // two-character operators ANSITEXTVIEW("+="), ANSITEXTVIEW("++"), ANSITEXTVIEW("-="), ANSITEXTVIEW("--"), ANSITEXTVIEW("->"), ANSITEXTVIEW("*="), ANSITEXTVIEW("/="), ANSITEXTVIEW("%="), ANSITEXTVIEW("^="), ANSITEXTVIEW("&="), ANSITEXTVIEW("&&"), ANSITEXTVIEW("|="), ANSITEXTVIEW("||"), ANSITEXTVIEW("<<"), ANSITEXTVIEW("<="), ANSITEXTVIEW(">>"), ANSITEXTVIEW(">="), ANSITEXTVIEW("=="), ANSITEXTVIEW("!="), ANSITEXTVIEW("()"), ANSITEXTVIEW("[]"), // single character operators ANSITEXTVIEW("+"), ANSITEXTVIEW("-"), ANSITEXTVIEW("*"), ANSITEXTVIEW("/"), ANSITEXTVIEW("%"), ANSITEXTVIEW("^"), ANSITEXTVIEW("&"), ANSITEXTVIEW("|"), ANSITEXTVIEW("~"), ANSITEXTVIEW("!"), ANSITEXTVIEW("="), ANSITEXTVIEW("<"), ANSITEXTVIEW(">"), };
235 Перебор — for (FShaderSource::FViewType Operator : SupportedOperators)
237   Если (StartsWith(Source, Operator))
239     Записывает в Result значение Source.SubStr(0, Operator.Len())
240     Выходит из ближайшего цикла или switch — break;
244 Возвращает Result
```

<a id="sym-962534"></a>

## UE::ShaderMinifier::ScanPastCharactersSimd

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 249 · function

```
int32 UE::ShaderMinifier::ScanPastCharactersSimd(const FShaderSource::CharType * Source,int32 SourceLen,__m128i NeedleVec)
```

AST · строки 249–265

```
251 Объявляет — constexpr int32 Mode = _SIDD_UBYTE_OPS | CompareType | _SIDD_MASKED_NEGATIVE_POLARITY;
252 Объявляет — int32 Cursor = 0;
253 Цикл с условием — while (Cursor < SourceLen)
255   Объявляет — __m128i Chunk = _mm_loadu_si128(reinterpret_cast<const __m128i*>(Source + Cursor));
256   Объявляет — const int32 CompareResult = _mm_cmpistrc(NeedleVec, Chunk, Mode);
257   Если (CompareResult)
259     Обновляет Cursor операцией += с _mm_cmpistri(NeedleVec, Chunk, Mode)
260     Выходит из ближайшего цикла или switch — break;
262   Обновляет Cursor операцией += с 16
264 Возвращает Cursor
```

<a id="sym-962535"></a>

## UE::ShaderMinifier::SkipUntilNonIdentifierCharacter

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 268 · function

```
FShaderSource::FViewType UE::ShaderMinifier::SkipUntilNonIdentifierCharacter(FShaderSource::FViewType Source)
```

AST · строки 268–289

```
270 Объявляет — const int32 SourceLen = Source.Len();
271 Объявляет — int32 Cursor = 0;
272 Объявляет — const FShaderSource::CharType* SourceData = Source.GetData();
274 Ветка препроцессора — #if UE_SHADER_MINIFIER_SSE
275   Объявляет — const __m128i NeedleVec = _mm_setr_epi8('0', '9', 'a', 'z', 'A', 'Z', '_', '_', 0, 0, 0, 0, 0, 0, 0, 0);
277   Записывает в Cursor значение ScanPastCharactersSimd<_SIDD_CMP_RANGES>(SourceData, SourceLen, NeedleVec)
278   Ветка препроцессора — #else
279     Цикл с условием — while (Cursor < SourceLen)
281       Если (!IsPossibleIdentifierCharacter(SourceData[Cursor]))
283         Выходит из ближайшего цикла или switch — break;
285       Операция — ++Cursor
288 Возвращает FShaderSource::FViewType(SourceData + Cursor, FMath::Max(SourceLen - Cursor, 0))
```

<a id="sym-962536"></a>

## UE::ShaderMinifier::SkipUntilNonNumber

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 291 · function

```
FShaderSource::FViewType UE::ShaderMinifier::SkipUntilNonNumber(FShaderSource::FViewType Source)
```

AST · строки 291–305

```
293 Объявляет — const int32 SourceLen = Source.Len();
294 Объявляет — int32 Cursor = 0;
295 Объявляет — const FShaderSource::CharType* SourceData = Source.GetData();
296 Цикл с условием — while (Cursor < SourceLen)
298   Если (!IsNumber(SourceData[Cursor]))
300     Выходит из ближайшего цикла или switch — break;
302   Операция — ++Cursor
304 Возвращает FShaderSource::FViewType(SourceData + Cursor, SourceLen - Cursor)
```

<a id="sym-962537"></a>

## UE::ShaderMinifier::SkipSpace

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 307 · function

```
FShaderSource::FViewType UE::ShaderMinifier::SkipSpace(FShaderSource::FViewType Source)
```

AST · строки 307–328

```
309 Объявляет — const int32 SourceLen = Source.Len();
310 Объявляет — int32 Cursor = 0;
311 Объявляет — const FShaderSource::CharType* SourceData = Source.GetData();
313 Ветка препроцессора — #if UE_SHADER_MINIFIER_SSE
314   Объявляет — const __m128i NeedleVec = _mm_setr_epi8(' ', '\f', '\r', '\n', '\t', '\v', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
316   Записывает в Cursor значение ScanPastCharactersSimd<_SIDD_CMP_EQUAL_ANY>(SourceData, SourceLen, NeedleVec)
317   Ветка препроцессора — #else
318     Цикл с условием — while (Cursor < SourceLen)
320       Если (!IsSpace(SourceData[Cursor]))
322         Выходит из ближайшего цикла или switch — break;
324       Операция — ++Cursor
327 Возвращает FShaderSource::FViewType(SourceData + Cursor, FMath::Max(SourceLen - Cursor, 0))
```

<a id="sym-962538"></a>

## UE::ShaderMinifier::TrimSpace

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 330 · function

```
FShaderSource::FViewType UE::ShaderMinifier::TrimSpace(FShaderSource::FViewType Source)
```

AST · строки 330–356

```
332 Объявляет — int32 CursorBegin = 0;
333 Объявляет — int32 CursorEnd = Source.Len();
335 Цикл с условием — while (CursorBegin != CursorEnd)
337   Если (!IsSpace(Source[CursorBegin]))
339     Выходит из ближайшего цикла или switch — break;
341   Операция — ++CursorBegin
344 Цикл с условием — while (CursorBegin != CursorEnd)
346   Если (!IsSpace(Source[CursorEnd-1]))
348     Выходит из ближайшего цикла или switch — break;
350   Операция — --CursorEnd
353 Объявляет — FShaderSource::FViewType Result = SubStrView(Source, CursorBegin, CursorEnd-CursorBegin);
355 Возвращает Result
```

<a id="sym-962539"></a>

## UE::ShaderMinifier::SkipUntilNextLine

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 358 · function

```
FShaderSource::FViewType UE::ShaderMinifier::SkipUntilNextLine(FShaderSource::FViewType Source)
```

AST · строки 358–369

```
360 Объявляет — int32 Index = INDEX_NONE;
361 Если (Source.FindChar('\n', Index))
363   Возвращает FShaderSource::FViewType(Source.GetData() + Index, Source.Len() - Index)
365 Иначе
367   Возвращает FShaderSource::FViewType {}
```

<a id="sym-962540"></a>

## UE::ShaderMinifier::SkipUntilStr

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 371 · function

```
FShaderSource::FViewType UE::ShaderMinifier::SkipUntilStr(FShaderSource::FViewType Haystack,FShaderSource::FViewType Needle)
```

AST · строки 371–374

```
373 Возвращает SkipUntil(Haystack, [Needle](FShaderSource::FViewType S) { return StartsWith(S, Needle); })
```

<a id="sym-962541"></a>

## UE::ShaderMinifier::SkipUntilStr::__anon12c78de90102

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 373 · function

```
UE::ShaderMinifier::SkipUntilStr::__anon12c78de90102(FShaderSource::FViewType S)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [Needle]
373 Возвращает StartsWith(S, Needle)
```

<a id="sym-962542"></a>

## UE::ShaderMinifier::ExtractBlock

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 376 · function

```
FShaderSource::FViewType UE::ShaderMinifier::ExtractBlock(FShaderSource::FViewType Source,FShaderSource::CharType DelimBegin,FShaderSource::CharType DelimEnd,TArray<FShaderSource::FViewType> & OutLineDirectives)
```

AST · строки 376–471

```
381 Объявляет — int32 PosEnd = INDEX_NONE;
382 Объявляет — int32 Stack = 0;
383 Объявляет — const int32 SourceLen = Source.Len();
384 Объявляет — const FShaderSource::CharType* SourceData = Source.GetData();
386 Объявляет — int32 Cursor = 0;
388 Операция — enum class EStatus { Finished, Continue, }
394 Объявляет — EStatus Status = EStatus::Continue;
396 Объявляет — auto ProcessCharacter = [&Stack, &PosEnd, &OutLineDirectives, SourceData, SourceLen, DelimBegin, DelimEnd](int32 Cursor) -> EStatus { FShaderSource::CharType C = SourceData[Cursor]; if (C == DelimBegin) { Stack++; } else if (C == DelimEnd) { if (Stack == 0) { // delimiter mismatch return EStatus::Finished; } Stack--; if (Stack == 0) { PosEnd = Cursor; return EStatus::Finished; } } else if (C == '#') { FShaderSource::FViewType Source(SourceData + Cursor, SourceLen - Cursor); if (StartsWith(Source, ANSITEXTVIEW("#line"))) { FShaderSource::FViewType Remainder = SkipUntilNextLine(Source); FShaderSource::FViewType Block = SubStrView(Source, 0, Source.Len() - Remainder.Len()); OutLineDirectives.Add(Block); } } return EStatus::Continue; };
434 Ветка препроцессора — #if UE_SHADER_MINIFIER_SSE
435   Объявляет — const __m128i NeedleVec = _mm_setr_epi8(DelimBegin, DelimEnd, '#', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
437   Цикл с условием — while (Cursor < SourceLen && Status != EStatus::Finished)
439     Объявляет — __m128i Chunk = _mm_loadu_si128(reinterpret_cast<const __m128i*>(SourceData + Cursor));
440     Объявляет — constexpr int32 Mode = _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY | _SIDD_MOST_SIGNIFICANT;
441     Объявляет — const int32 CompareResult = _mm_cmpistrc(NeedleVec, Chunk, Mode);
442     Если (CompareResult)
444       Объявляет — __m128i MaskVec = _mm_cmpistrm(NeedleVec, Chunk, Mode);
445       Объявляет — uint32 Mask = _mm_movemask_epi8(MaskVec);
446       Цикл с условием — while (Mask != 0 && Status != EStatus::Finished)
448         Объявляет — const uint32 BitIndex = FMath::CountTrailingZeros(Mask);
449         Объявляет — const uint32 ChunkCharIndex = BitIndex / sizeof(FShaderSource::CharType);
450         Записывает в Status значение ProcessCharacter(Cursor + ChunkCharIndex)
451         Обновляет Mask операцией &= с ~(1u << BitIndex)
454     Обновляет Cursor операцией += с 16
456   Ветка препроцессора — #else
457     Цикл с условием — while (Cursor < SourceLen && Status != EStatus::Finished)
459       Записывает в Status значение ProcessCharacter(Cursor)
460       Операция — ++Cursor
463 Если (Stack == 0 && PosEnd != INDEX_NONE)
465   Возвращает FShaderSource::FViewType(Source.GetData(), PosEnd + 1)
467 Иначе
469   Возвращает FShaderSource::FViewType{}
```

<a id="sym-962543"></a>

## UE::ShaderMinifier::ExtractBlock::__anon12c78de90202

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 397 · function

```
EStatus UE::ShaderMinifier::ExtractBlock::__anon12c78de90202(int32 Cursor)
```

Лямбда AST · строки 397–432

```
396 Захват лямбды — [&Stack, &PosEnd, &OutLineDirectives, SourceData, SourceLen, DelimBegin, DelimEnd]
398 Объявляет — FShaderSource::CharType C = SourceData[Cursor];
400 Если (C == DelimBegin)
402   Операция — Stack++
404 Иначе
404   Если (C == DelimEnd)
406     Если (Stack == 0)
409       Возвращает EStatus::Finished
412     Операция — Stack--
414     Если (Stack == 0)
416       Записывает в PosEnd значение Cursor
417       Возвращает EStatus::Finished
420   Иначе
420     Если (C == '#')
422       Объявляет — FShaderSource::FViewType Source(SourceData + Cursor, SourceLen - Cursor);
423       Если (StartsWith(Source, ANSITEXTVIEW("#line")))
425         Объявляет — FShaderSource::FViewType Remainder = SkipUntilNextLine(Source);
426         Объявляет — FShaderSource::FViewType Block = SubStrView(Source, 0, Source.Len() - Remainder.Len());
427         Вызывает OutLineDirectives.Add(Block)
431 Возвращает EStatus::Continue
```

<a id="sym-962544"></a>

## UE::ShaderMinifier::FCodeBlock::operator FShaderSource::FViewType

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 500 · function

```
UE::ShaderMinifier::FCodeBlock::operator FShaderSource::FViewType() const
```

Возвращает результат GetCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 500–503

```
502 Возвращает GetCode()
```

<a id="sym-962545"></a>

## UE::ShaderMinifier::FCodeBlock::operator ==

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 505 · function

```
bool UE::ShaderMinifier::FCodeBlock::operator ==(const FShaderSource::FViewType S) const
```

AST · строки 505–508

```
507 Возвращает Equals(GetCode(), S)
```

<a id="sym-962546"></a>

## UE::ShaderMinifier::FCodeBlock::SetCode

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 510 · function

```
void UE::ShaderMinifier::FCodeBlock::SetCode(FShaderSource::FViewType Code)
```

AST · строки 510–514

```
512 Записывает в CodePtr значение Code.GetData()
513 Записывает в CodeLen значение Code.Len()
```

<a id="sym-962547"></a>

## UE::ShaderMinifier::FCodeBlock::GetCode

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 516 · function

```
FShaderSource::FViewType UE::ShaderMinifier::FCodeBlock::GetCode() const
```

Возвращает результат FShaderSource::FViewType с аргументами CodePtr, CodeLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает FShaderSource::FViewType(CodePtr, CodeLen)
```

<a id="sym-962548"></a>

## UE::ShaderMinifier::FNamespace::FNamespace

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 542 · prototype

```
UE::ShaderMinifier::FNamespace::FNamespace()
```

Явное объявление · строки 542–542

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962549"></a>

## UE::ShaderMinifier::FNamespace::FNamespace

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 543 · function

```
UE::ShaderMinifier::FNamespace::FNamespace(TConstArrayView<FShaderSource::FViewType> InStack)
```

AST · строки 543–555

```
545 Если (!InStack.IsEmpty())
547   Перебор — for (const FShaderSource::FViewType& Part : InStack)
549     Обновляет FullName операцией += с Part
550     Обновляет FullName операцией += с "::"
552   Вызывает FullName.LeftChopInline(2)
554 Записывает в Stack значение InStack
```

<a id="sym-962550"></a>

## UE::ShaderMinifier::FCodeChunk::FindFirstBlockByType

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 575 · function

```
FShaderSource::FViewType UE::ShaderMinifier::FCodeChunk::FindFirstBlockByType(EBlockType InType) const
```

AST · строки 575–585

```
577 Перебор — for (const FCodeBlock& Block : Blocks)
579   Если (Block.Type == InType)
581     Возвращает Block
584 Возвращает {}
```

<a id="sym-962551"></a>

## UE::ShaderMinifier::FCodeChunk::GetCode

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 588 · function

```
FShaderSource::FViewType UE::ShaderMinifier::FCodeChunk::GetCode() const
```

AST · строки 588–602

```
590 Если (Blocks.IsEmpty())
592   Возвращает {}
594 Иначе
596   Объявляет — const FCodeBlock& FirstBlock = Blocks[0];
597   Объявляет — const FCodeBlock& LastBlock = Blocks[Blocks.Num()-1];
598   Объявляет — const FShaderSource::CharType* Begin = FirstBlock.CodePtr;
599   Объявляет — const FShaderSource::CharType* End = LastBlock.CodePtr + LastBlock.CodeLen;
600   Возвращает FShaderSource::FViewType(Begin, int32(End-Begin))
```

<a id="sym-962552"></a>

## UE::ShaderMinifier::FNamespaceTracker::FNamespaceTracker

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 620 · prototype

```
UE::ShaderMinifier::FNamespaceTracker::FNamespaceTracker()
```

Явное объявление · строки 620–620

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962553"></a>

## UE::ShaderMinifier::FNamespaceTracker::Push

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 622 · function

```
void UE::ShaderMinifier::FNamespaceTracker::Push(FShaderSource::FViewType Name)
```

AST · строки 622–633

```
624 Вызывает NamespaceStack.Push(Name)
625 Объявляет — FNamespace NamespaceEntry(NamespaceStack);
626 Объявляет — int32& EntryIndex = UniqueNamespaceMap.FindOrAdd(NamespaceEntry.FullName, INDEX_NONE);
627 Если (EntryIndex == INDEX_NONE)
629   Записывает в EntryIndex значение UniqueNamespaceArray.Num()
630   Вызывает UniqueNamespaceArray.Add(MoveTemp(NamespaceEntry))
632 Вызывает NamespaceIdStack.Push(EntryIndex)
```

<a id="sym-962554"></a>

## UE::ShaderMinifier::FNamespaceTracker::Pop

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 635 · function

```
bool UE::ShaderMinifier::FNamespaceTracker::Pop()
```

AST · строки 635–647

```
637 Если (NamespaceStack.IsEmpty())
639   Возвращает false
641 Иначе
643   Вызывает NamespaceStack.Pop()
644   Вызывает NamespaceIdStack.Pop()
645   Возвращает true
```

<a id="sym-962555"></a>

## UE::ShaderMinifier::FNamespaceTracker::CurrentId

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 649 · function

```
int32 UE::ShaderMinifier::FNamespaceTracker::CurrentId() const
```

AST · строки 649–652

```
651 Возвращает NamespaceIdStack.IsEmpty() ? INDEX_NONE : NamespaceIdStack.Last()
```

<a id="sym-962556"></a>

## UE::ShaderMinifier::ExtractNextIdentifier

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 655 · function

```
FShaderSource::FViewType UE::ShaderMinifier::ExtractNextIdentifier(FShaderSource::FViewType Source)
```

AST · строки 655–660

```
657 Объявляет — FShaderSource::FViewType Remainder = SkipUntilNonIdentifierCharacter(Source);
658 Объявляет — FShaderSource::FViewType Identifier = SubStrView(Source, 0, Source.Len() - Remainder.Len());
659 Возвращает Identifier
```

<a id="sym-962557"></a>

## UE::ShaderMinifier::ParseShader

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 662 · function

```
FParsedShader UE::ShaderMinifier::ParseShader(const FShaderSource & InSource,FDiagnostics & Output)
```

AST · строки 662–1310

```
664 Объявляет — FParsedShader Result;
666 Записывает в Result.Source значение InSource.GetView()
668 Объявляет — FShaderSource::FViewType Source = InSource.GetView();
669 Объявляет — FCodeBlockArray PendingBlocks;
670 Объявляет — TArray<FCodeChunk> Chunks;
672 Объявляет — ECodeChunkType ChunkType = ECodeChunkType::Unknown;
673 Объявляет — bool bFoundBody = false;
674 Объявляет — bool bFoundColon = false;
675 Объявляет — bool bFoundIdentifier = false;
676 Объявляет — bool bFoundAssignment = false;
678 Объявляет — int32 ArgsBlockIndex = INDEX_NONE;
679 Объявляет — int32 CbufferBlockIndex = INDEX_NONE;
680 Объявляет — int32 StructBlockIndex = INDEX_NONE;
681 Объявляет — int32 EnumBlockIndex = INDEX_NONE;
682 Объявляет — int32 BodyBlockIndex = INDEX_NONE;
683 Объявляет — int32 ExpressionBlockIndex = INDEX_NONE;
684 Объявляет — int32 OperatorKeywordBlockIndex = INDEX_NONE;
686 Объявляет — FNamespaceTracker NamespaceTracker;
687 Объявляет — FShaderSource::FViewType PendingNamespace;
689 Объявляет — auto AddDiagnostic = [InSource, &Source](TArray<FDiagnosticMessage>& Output, FStringView Message) { FDiagnosticMessage Diagnostic; Diagnostic.Message = FString(Message); Diagnostic.Offset = int32(Source.GetData() - InSource.GetView().GetData()); // Diagnostic.Line = ...; // TODO // Diagnostic.Column = ...; // TODO Output.Add(MoveTemp(Diagnostic)); };
701 Объявляет — auto AddBlock = [&PendingBlocks](EBlockType Type, FShaderSource::FViewType Code) { FCodeBlock NewBlock; NewBlock.Type = Type; NewBlock.SetCode(Code); PendingBlocks.Push(NewBlock); };
709 Объявляет — auto FinalizeChunk = [&]() { const bool bFoundArgs = ArgsBlockIndex >= 0; bool bHasType = false; bool bHasName = false; if (!PendingBlocks.IsEmpty()) { if (ChunkType == ECodeChunkType::Unknown) { if (bFoundIdentifier && bFoundArgs && bFoundBody) { ChunkType = ECodeChunkType::Function; } else if (bFoundIdentifier) { ChunkType = ECodeChunkType::Variable; } } int32 NameBlockIndex = INDEX_NONE; if (ChunkType == ECodeChunkType::Struct) { check(StructBlockIndex >= 0); PendingBlocks[StructBlockIndex].Type = EBlockType::Keyword; int32 TypeBlockIndex = StructBlockIndex + 1; if (TypeBlockIndex != BodyBlockIndex && TypeBlockIndex < PendingBlocks.Num()) { PendingBlocks[TypeBlockIndex].Type = EBlockType::Type; bHasType = true; } // If struct body is not the last block, it must be followed by a variable name // i.e. `struct Foo { ... } Blah;` or `struct { ... } Blah;` or `struct Foo { ... } Blah = { expression };` if (BodyBlockIndex > 0 && BodyBlockIndex + 1 < PendingBlocks.Num()) { NameBlockIndex = BodyBlockIndex + 1; PendingBlocks[NameBlockIndex].Type = EBlockType::Name; bHasName = true; } // If there is an expression block, we expect a named variable to also exist // i.e. `struct Foo { ... } Blah = { expression };` if (ExpressionBlockIndex > 0 && NameBlockIndex == INDEX_NONE) { AddDiagnostic(Output.Errors, TEXTVIEW("Initialized struct variables must be named")); return; } } else if (ChunkType == ECodeChunkType::CBuffer) { check(CbufferBlockIndex >= 0); PendingBlocks[CbufferBlockIndex].Type = EBlockType::Keyword; int32 TypeBlockIndex = CbufferBlockIndex + 1; if (TypeBlockIndex != BodyBlockIndex && TypeBlockIndex < PendingBlocks.Num()) { PendingBlocks[TypeBlockIndex].Type = EBlockType::Type; } } else if (ChunkType == ECodeChunkType::Enum) { check(EnumBlockIndex >= 0); PendingBlocks[EnumBlockIndex].Type = EBlockType::Keyword; if (BodyBlockIndex > 1) { PendingBlocks[BodyBlockIndex - 1].Type = EBlockType::Type; } } else if (ChunkType == ECodeChunkType::Function) { NameBlockIndex = ArgsBlockIndex - 1; if (NameBlockIndex >= 0) { PendingBlocks[NameBlockIndex].Type = EBlockType::Name; } } else if (ChunkType == ECodeChunkType::Variable) { // TODO: tag name / type / binding } else if (ChunkType == ECodeChunkType::Typedef) { NameBlockIndex = PendingBlocks.Num() - 1; for (int32 Index = 1; Index < NameBlockIndex; Index++) { PendingBlocks[Index].Type = EBlockType::Type; } PendingBlocks[NameBlockIndex].Type = EBlockType::Name; } else if (ChunkType == ECodeChunkType::Operator) { // Treat any uncategorized blocks as part of the type for (int32 Index = 0; Index < OperatorKeywordBlockIndex; Index++) { if (PendingBlocks[Index].Type == EBlockType::Unknown) { PendingBlocks[Index].Type = EBlockType::Type; } } } if (ChunkType == ECodeChunkType::Struct && bHasName && !bHasType) { ChunkType = ECodeChunkType::Variable; } const int32 Namespace = NamespaceTracker.CurrentId(); if (ChunkType == ECodeChunkType::Struct && bHasName && bHasType) { // Handle simultaneous struct type and variable declaration FCodeChunk StructChunk; StructChunk.Type = ECodeChunkType::Struct; StructChunk.bVerbatim = false; for (int32 i = int32(StructBlockIndex); i < NameBlockIndex; ++i) { StructChunk.Blocks.Push(PendingBlocks[i]); } FCodeChunk VarChunk; VarChunk.Type = ECodeChunkType::Variable; VarChunk.bVerbatim = false; for (int32 i = 0; i < PendingBlocks.Num(); ++i) { if (i == StructBlockIndex || i == BodyBlockIndex) { continue; } VarChunk.Blocks.Push(PendingBlocks[i]); } StructChunk.Namespace = Namespace; VarChunk.Namespace = Namespace; Chunks.Push(StructChunk); Chunks.Push(VarChunk); } else { FCodeChunk Chunk; Chunk.Type = ChunkType; Chunk.Namespace = Namespace; Swap(Chunk.Blocks, PendingBlocks); Chunks.Push(Chunk); } ChunkType = ECodeChunkType::Unknown; ArgsBlockIndex = INDEX_NONE; CbufferBlockIndex = INDEX_NONE; StructBlockIndex = INDEX_NONE; EnumBlockIndex = INDEX_NONE; BodyBlockIndex = INDEX_NONE; ExpressionBlockIndex = INDEX_NONE; OperatorKeywordBlockIndex = INDEX_NONE; bFoundBody = false; bFoundColon = false; bFoundIdentifier = false; bFoundAssignment = false; PendingBlocks.Reset(); } };
883 Цикл с условием — while (Output.Errors.IsEmpty())
885   Записывает в Source значение SkipSpace(Source)
887   Если (Source.IsEmpty())
889     Выходит из ближайшего цикла или switch — break;
892   Объявляет — const FShaderSource::CharType FirstChar = *Source.GetData();
894   Если (GCharacterFlags.IsSpecial(FirstChar))
896     Если (FirstChar == '/')
898       Если (StartsWith(Source, ANSITEXTVIEW("//")))
900         Объявляет — FShaderSource::FViewType Remainder = SkipUntilNextLine(Source);
903         Если (PendingBlocks.IsEmpty())
905           Объявляет — FShaderSource::FViewType Block = SubStrView(Source, 0, Source.Len() - Remainder.Len());
906           Вызывает AddBlock(EBlockType::Unknown, Block)
907           Записывает в ChunkType значение ECodeChunkType::CommentLine
908           Вызывает FinalizeChunk()
911         Записывает в Source значение Remainder
913         Переходит к следующей итерации — continue;
915       Иначе
915         Если (StartsWith(Source, ANSITEXTVIEW("/*")))
917           Записывает в Source значение SkipUntilStr(Source, ANSITEXTVIEW("*/"))
918           Если (Source.Len() >= 2)
920             Записывает в Source значение SubStrView(Source, 2)
922           Переходит к следующей итерации — continue;
925     Иначе
925       Если (FirstChar == '#')
927         Если (StartsWith(Source, ANSITEXTVIEW("#line")))
929           Объявляет — FShaderSource::FViewType Remainder = SkipUntilNextLine(Source);
930           Объявляет — FShaderSource::FViewType Block = SubStrView(Source, 0, Source.Len() - Remainder.Len());
931           Вызывает Result.LineDirectives.Add(Block)
932           Записывает в Source значение Remainder
933           Переходит к следующей итерации — continue;
935         Иначе
935           Если (StartsWith(Source, ANSITEXTVIEW("#pragma")))
937             Объявляет — FShaderSource::FViewType Remainder = SkipUntilNextLine(Source);
938             Объявляет — FShaderSource::FViewType Block = SubStrView(Source, 0, Source.Len() - Remainder.Len());
939             Вызывает AddBlock(EBlockType::Directive, Block)
940             Записывает в ChunkType значение ECodeChunkType::Pragma
941             Вызывает FinalizeChunk()
942             Записывает в Source значение Remainder
943             Переходит к следующей итерации — continue;
945           Иначе
945             Если (StartsWith(Source, ANSITEXTVIEW("#define")))
948               Объявляет — FShaderSource::FViewType Remainder = SkipUntilNextLine(Source);
949               Объявляет — FShaderSource::FViewType Block = SubStrView(Source, 0, Source.Len() - Remainder.Len());
950               Вызывает AddBlock(EBlockType::Directive, Block)
951               Записывает в ChunkType значение ECodeChunkType::Define
952               Вызывает FinalizeChunk()
953               Записывает в Source значение Remainder
954               Переходит к следующей итерации — continue;
956             Иначе
956               Если (StartsWith(Source, ANSITEXTVIEW("#if 0")))
958                 Записывает в Source значение SkipUntilStr(Source, ANSITEXTVIEW("#endif"))
959                 Если (Source.Len() >= 6)
961                   Записывает в Source значение SubStrView(Source, 6)
963                 Переходит к следующей итерации — continue;
966       Иначе
966         Если (FirstChar == '_' && StartsWith(Source, ANSITEXTVIEW("_Pragma")))
968           Объявляет — FShaderSource::FViewType PragmaStart = Source;
969           Объявляет — FShaderSource::FViewType Remainder = Source;
972           Цикл с условием — while (PragmaStart.Len() > 0)
974             Записывает в Remainder значение SkipUntilStr(Remainder, ANSITEXTVIEW(")"))
975             Если (Remainder.Len() >= 1)
977               Записывает в Remainder значение SubStrView(Remainder, 1)
980             Объявляет — FShaderSource::FViewType NextLine = SkipUntilNextLine(Remainder);
981             Объявляет — FShaderSource::FViewType LineRemainder = SubStrView(Remainder, 0, Remainder.Len() - NextLine.Len());
982             Записывает в PragmaStart значение SkipUntilStr(LineRemainder, ANSITEXTVIEW("_Pragma"))
983             Если (PragmaStart.Len() > 0)
985               Записывает в Remainder значение SkipUntilStr(Remainder, ANSITEXTVIEW("_Pragma"))
989           Объявляет — FShaderSource::FViewType Block = SubStrView(Source, 0, Source.Len() - Remainder.Len());
990           Вызывает AddBlock(EBlockType::Directive, Block)
991           Записывает в ChunkType значение ECodeChunkType::Pragma
992           Вызывает FinalizeChunk()
993           Записывает в Source значение Remainder
994           Переходит к следующей итерации — continue;
996         Иначе
996           Если (PendingBlocks.IsEmpty() && (FirstChar == '{' || FirstChar == '}'))
998             Если (StartsWith(Source, ANSITEXTVIEW("{")))
1000               Если (ChunkType == ECodeChunkType::Namespace)
1002                 Если (PendingNamespace.IsEmpty())
1004                   Вызывает AddDiagnostic(Output.Errors, TEXTVIEW("HLSL does not support anonymous namespaces"))
1005                   Выходит из ближайшего цикла или switch — break;
1007                 Иначе
1009                   Вызывает NamespaceTracker.Push(PendingNamespace)
1010                   Записывает в ChunkType значение ECodeChunkType::Unknown
1011                   Записывает в PendingNamespace значение {}
1012                   Записывает в Source значение Source.Mid(1)
1014                 Переходит к следующей итерации — continue;
1016               Иначе
1018                 Вызывает AddDiagnostic(Output.Errors, TEXTVIEW("Expected token '{'"))
1020               Переходит к следующей итерации — continue;
1022             Иначе
1022               Если (StartsWith(Source, ANSITEXTVIEW("}")))
1024                 Если (NamespaceTracker.Pop())
1026                   Записывает в Source значение Source.Mid(1)
1027                   Переходит к следующей итерации — continue;
1029                 Иначе
1031                   Вызывает AddDiagnostic(Output.Errors, TEXTVIEW("Expected token '}'"))
1032                   Выходит из ближайшего цикла или switch — break;
1038   Если (ChunkType == ECodeChunkType::Operator && !PendingBlocks.IsEmpty() && OperatorKeywordBlockIndex == (PendingBlocks.Num()-1))
1044     Объявляет — FShaderSource::FViewType OperatorName = ExtractOperator(Source);
1046     Если (OperatorName.IsEmpty())
1048       Вызывает AddDiagnostic(Output.Errors, TEXTVIEW("Unexpected operator overload type"))
1049       Выходит из ближайшего цикла или switch — break;
1052     Вызывает AddBlock(EBlockType::OperatorName, OperatorName)
1053     Записывает в Source значение SubStrView(Source, OperatorName.Len())
1055     Переходит к следующей итерации — continue;
1058   Объявляет — FShaderSource::FViewType Remainder = SkipUntilNonIdentifierCharacter(Source);
1059   Объявляет — FShaderSource::FViewType Identifier = SubStrView(Source, 0, Source.Len() - Remainder.Len());
1061   Если (Identifier.Len())
1063     Если (ChunkType == ECodeChunkType::Unknown)
1065       Если (Equals(Identifier, ANSITEXTVIEW("struct")))
1067         Записывает в ChunkType значение ECodeChunkType::Struct
1068         Записывает в StructBlockIndex значение PendingBlocks.Num()
1070       Иначе
1070         Если (Equals(Identifier, ANSITEXTVIEW("cbuffer")) || Equals(Identifier, ANSITEXTVIEW("ConstantBuffer")))
1072           Записывает в ChunkType значение ECodeChunkType::CBuffer
1073           Записывает в CbufferBlockIndex значение PendingBlocks.Num()
1075         Иначе
1075           Если (Equals(Identifier, ANSITEXTVIEW("enum")))
1077             Записывает в ChunkType значение ECodeChunkType::Enum
1078             Записывает в EnumBlockIndex значение PendingBlocks.Num()
1080           Иначе
1080             Если (Equals(Identifier, ANSITEXTVIEW("namespace")))
1082               Записывает в ChunkType значение ECodeChunkType::Namespace
1083               Записывает в Source значение Remainder
1084               Переходит к следующей итерации — continue;
1086             Иначе
1086               Если (Equals(Identifier, ANSITEXTVIEW("using")))
1088                 Записывает в ChunkType значение ECodeChunkType::Using
1089                 Записывает в Source значение Remainder
1090                 Вызывает AddBlock(EBlockType::Keyword, Identifier)
1091                 Переходит к следующей итерации — continue;
1093               Иначе
1093                 Если (Equals(Identifier, ANSITEXTVIEW("typedef")))
1095                   Записывает в ChunkType значение ECodeChunkType::Typedef
1096                   Записывает в Source значение Remainder
1097                   Вызывает AddBlock(EBlockType::Keyword, Identifier)
1098                   Переходит к следующей итерации — continue;
1100                 Иначе
1100                   Если (Equals(Identifier, ANSITEXTVIEW("template")))
1102                     Записывает в Source значение Remainder
1103                     Вызывает AddBlock(EBlockType::Keyword, Identifier)
1104                     Переходит к следующей итерации — continue;
1106                   Иначе
1106                     Если (Equals(Identifier, ANSITEXTVIEW("operator")))
1108                       Записывает в ChunkType значение ECodeChunkType::Operator
1109                       Записывает в Source значение Remainder
1110                       Записывает в OperatorKeywordBlockIndex значение PendingBlocks.Num()
1111                       Вызывает AddBlock(EBlockType::Keyword, Identifier)
1112                       Переходит к следующей итерации — continue;
1115     Иначе
1115       Если (ChunkType == ECodeChunkType::Namespace)
1117         Записывает в PendingNamespace значение Identifier
1118         Записывает в Source значение Remainder
1119         Переходит к следующей итерации — continue;
1122     Объявляет — EBlockType BlockType = EBlockType::Unknown;
1124     Если (bFoundColon)
1126       Если (ChunkType == ECodeChunkType::Struct)
1128         Записывает в BlockType значение EBlockType::Base
1130       Иначе
1132         Записывает в BlockType значение EBlockType::Binding
1135       Записывает в bFoundColon значение false
1138     Вызывает AddBlock(BlockType, Identifier)
1140     Записывает в Source значение Remainder
1141     Записывает в bFoundIdentifier значение true
1143     Переходит к следующей итерации — continue;
1146   Объявляет — FShaderSource::FViewType Block;
1148   Объявляет — FShaderSource::CharType C = Source[0];
1150   Объявляет — EBlockType BlockType = EBlockType::Unknown;
1152   Если (StartsWith(Source, ANSITEXTVIEW("==")))
1154     Вызывает AddDiagnostic(Output.Errors, TEXTVIEW("Unexpected sequence '=='"))
1155     Выходит из ближайшего цикла или switch — break;
1157   Иначе
1157     Если (StartsWith(Source, ANSITEXTVIEW("::")))
1159       Записывает в Block значение SubStrView(Source, 0, 2)
1160       Записывает в Source значение SubStrView(Source, 2)
1162       Вызывает AddBlock(EBlockType::NamespaceDelimiter, Block)
1164       Переходит к следующей итерации — continue;
1166     Иначе
1166       Если (C == '=')
1168         Записывает в bFoundAssignment значение true
1170         Записывает в Source значение SkipSpace(Source.Mid(1))
1172         Объявляет — char C2 = Source[0];
1174         Если (C2 == '{')
1177           Переходит к следующей итерации — continue;
1179         Иначе
1181           Объявляет — int32 Pos = INDEX_NONE;
1183           Если (!Source.FindChar(FShaderSource::CharType(';'), Pos))
1185             Вызывает AddDiagnostic(Output.Errors, TEXTVIEW("Expected semicolon after assignment expression"))
1186             Выходит из ближайшего цикла или switch — break;
1189           Записывает в Block значение SubStrView(Source, 0, Pos)
1190           Записывает в Block значение TrimSpace(Block)
1192           Объявляет — int32 BlockOffset = int32(Block.GetData() - Source.GetData());
1193           Записывает в Source значение SubStrView(Source, BlockOffset)
1195           Записывает в BlockType значение EBlockType::Expression
1196           Записывает в ExpressionBlockIndex значение int32(PendingBlocks.Num())
1199       Иначе
1199         Если (C == ':')
1201           Записывает в Source значение SubStrView(Source, 1)
1202           Записывает в bFoundColon значение true
1203           Переходит к следующей итерации — continue;
1205         Иначе
1205           Если (C == '(')
1207             Записывает в Block значение ExtractBlock(Source, '(', ')', Result.LineDirectives)
1208             Записывает в BlockType значение EBlockType::Args
1210             Если (ArgsBlockIndex < 0)
1212               Записывает в ArgsBlockIndex значение PendingBlocks.Num()
1215           Иначе
1215             Если (C == '{')
1217               Записывает в Block значение ExtractBlock(Source, '{', '}', Result.LineDirectives)
1219               Если (BodyBlockIndex == INDEX_NONE && !bFoundAssignment)
1221                 Записывает в BlockType значение EBlockType::Body
1222                 Записывает в BodyBlockIndex значение PendingBlocks.Num()
1223                 Записывает в bFoundBody значение true
1225               Иначе
1225                 Если (bFoundAssignment)
1227                   Записывает в BlockType значение EBlockType::Expression
1228                   Записывает в ExpressionBlockIndex значение PendingBlocks.Num()
1231             Иначе
1231               Если (C == '[')
1233                 Записывает в Block значение ExtractBlock(Source, '[', ']', Result.LineDirectives)
1235                 Если (bFoundIdentifier)
1237                   Записывает в BlockType значение EBlockType::Subscript
1239                 Иначе
1239                   Если (Block.Contains(ANSITEXTVIEW("NodeID")))
1241                     Записывает в BlockType значение EBlockType::NodeId
1243                   Иначе
1245                     Записывает в BlockType значение EBlockType::Attribute
1248               Иначе
1248                 Если (C == '<')
1250                   Записывает в Block значение ExtractBlock(Source, '<', '>', Result.LineDirectives)
1251                   Записывает в BlockType значение EBlockType::TemplateArgs
1253                   Если (ChunkType == ECodeChunkType::CBuffer)
1256                     Записывает в ChunkType значение ECodeChunkType::Variable
1259                 Иначе
1259                   Если (C == ';')
1261                     Вызывает FinalizeChunk()
1262                     Записывает в Source значение SubStrView(Source, 1)
1263                     Переходит к следующей итерации — continue;
1265                   Иначе
1265                     Если ((C == '*' || C == '&') && !PendingBlocks.IsEmpty())
1267                       Записывает в Block значение SubStrView(Source, 0, 1)
1268                       Записывает в Source значение SubStrView(Source, 1)
1270                       Вызывает AddBlock(EBlockType::PtrOrRef, Block)
1272                       Переходит к следующей итерации — continue;
1274                     Иначе
1276                       Вызывает AddDiagnostic(Output.Errors, FString::Printf(TEXT("Unexpected character '%c'"), C))
1277                       Выходит из ближайшего цикла или switch — break;
1280   Если (Block.IsEmpty())
1282     Вызывает AddDiagnostic(Output.Errors, TEXTVIEW("Failed to extract code block"))
1283     Выходит из ближайшего цикла или switch — break;
1285   Иначе
1287     Вызывает AddBlock(BlockType, Block)
1289     Записывает в Source значение SubStrView(Source, Block.Len())
1291     Если (BlockType == EBlockType::Body && ArgsBlockIndex != INDEX_NONE)
1293       Вызывает FinalizeChunk()
1295     Иначе
1295       Если (BlockType == EBlockType::Body && CbufferBlockIndex != INDEX_NONE)
1297         Вызывает FinalizeChunk()
1299       Иначе
1299         Если (BlockType == EBlockType::Expression)
1301           Вызывает FinalizeChunk()
1306 Вызывает Swap(Result.Chunks, Chunks)
1307 Вызывает Swap(Result.Namespaces, NamespaceTracker.UniqueNamespaceArray)
1309 Возвращает Result
```

<a id="sym-962558"></a>

## UE::ShaderMinifier::ParseShader::__anon12c78de90302

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 690 · function

```
UE::ShaderMinifier::ParseShader::__anon12c78de90302(TArray<FDiagnosticMessage>& Output, FStringView Message)
```

Лямбда AST · строки 690–699

```
689 Захват лямбды — [InSource, &Source]
691 Объявляет — FDiagnosticMessage Diagnostic;
693 Записывает в Diagnostic.Message значение FString(Message)
694 Записывает в Diagnostic.Offset значение int32(Source.GetData() - InSource.GetView().GetData())
698 Вызывает Output.Add(MoveTemp(Diagnostic))
```

<a id="sym-962559"></a>

## UE::ShaderMinifier::ParseShader::__anon12c78de90402

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 702 · function

```
UE::ShaderMinifier::ParseShader::__anon12c78de90402(EBlockType Type, FShaderSource::FViewType Code)
```

Лямбда AST · строки 702–707

```
701 Захват лямбды — [&PendingBlocks]
703 Объявляет — FCodeBlock NewBlock;
704 Записывает в NewBlock.Type значение Type
705 Вызывает NewBlock.SetCode(Code)
706 Вызывает PendingBlocks.Push(NewBlock)
```

<a id="sym-962560"></a>

## UE::ShaderMinifier::ParseShader::__anon12c78de90502

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 710 · function

```
UE::ShaderMinifier::ParseShader::__anon12c78de90502()
```

Лямбда AST · строки 710–881

```
709 Захват лямбды — [&]
711 Объявляет — const bool bFoundArgs = ArgsBlockIndex >= 0;
713 Объявляет — bool bHasType = false;
714 Объявляет — bool bHasName = false;
716 Если (!PendingBlocks.IsEmpty())
718   Если (ChunkType == ECodeChunkType::Unknown)
720     Если (bFoundIdentifier && bFoundArgs && bFoundBody)
722       Записывает в ChunkType значение ECodeChunkType::Function
724     Иначе
724       Если (bFoundIdentifier)
726         Записывает в ChunkType значение ECodeChunkType::Variable
730   Объявляет — int32 NameBlockIndex = INDEX_NONE;
732   Если (ChunkType == ECodeChunkType::Struct)
734     Вызывает check(StructBlockIndex >= 0)
736     Записывает в PendingBlocks[StructBlockIndex].Type значение EBlockType::Keyword
738     Объявляет — int32 TypeBlockIndex = StructBlockIndex + 1;
739     Если (TypeBlockIndex != BodyBlockIndex && TypeBlockIndex < PendingBlocks.Num())
741       Записывает в PendingBlocks[TypeBlockIndex].Type значение EBlockType::Type
742       Записывает в bHasType значение true
747     Если (BodyBlockIndex > 0 && BodyBlockIndex + 1 < PendingBlocks.Num())
749       Записывает в NameBlockIndex значение BodyBlockIndex + 1
750       Записывает в PendingBlocks[NameBlockIndex].Type значение EBlockType::Name
751       Записывает в bHasName значение true
756     Если (ExpressionBlockIndex > 0 && NameBlockIndex == INDEX_NONE)
758       Вызывает AddDiagnostic(Output.Errors, TEXTVIEW("Initialized struct variables must be named"))
759       Завершает вызов без значения
762   Иначе
762     Если (ChunkType == ECodeChunkType::CBuffer)
764       Вызывает check(CbufferBlockIndex >= 0)
766       Записывает в PendingBlocks[CbufferBlockIndex].Type значение EBlockType::Keyword
768       Объявляет — int32 TypeBlockIndex = CbufferBlockIndex + 1;
769       Если (TypeBlockIndex != BodyBlockIndex && TypeBlockIndex < PendingBlocks.Num())
771         Записывает в PendingBlocks[TypeBlockIndex].Type значение EBlockType::Type
774     Иначе
774       Если (ChunkType == ECodeChunkType::Enum)
776         Вызывает check(EnumBlockIndex >= 0)
778         Записывает в PendingBlocks[EnumBlockIndex].Type значение EBlockType::Keyword
780         Если (BodyBlockIndex > 1)
782           Записывает в PendingBlocks[BodyBlockIndex - 1].Type значение EBlockType::Type
785       Иначе
785         Если (ChunkType == ECodeChunkType::Function)
787           Записывает в NameBlockIndex значение ArgsBlockIndex - 1
788           Если (NameBlockIndex >= 0)
790             Записывает в PendingBlocks[NameBlockIndex].Type значение EBlockType::Name
793         Иначе
793           Если (ChunkType == ECodeChunkType::Variable)
797           Иначе
797             Если (ChunkType == ECodeChunkType::Typedef)
799               Записывает в NameBlockIndex значение PendingBlocks.Num() - 1
800               Цикл — for (int32 Index = 1; Index < NameBlockIndex; Index++)
802                 Записывает в PendingBlocks[Index].Type значение EBlockType::Type
804               Записывает в PendingBlocks[NameBlockIndex].Type значение EBlockType::Name
806             Иначе
806               Если (ChunkType == ECodeChunkType::Operator)
809                 Цикл — for (int32 Index = 0; Index < OperatorKeywordBlockIndex; Index++)
811                   Если (PendingBlocks[Index].Type == EBlockType::Unknown)
813                     Записывает в PendingBlocks[Index].Type значение EBlockType::Type
818   Если (ChunkType == ECodeChunkType::Struct && bHasName && !bHasType)
820     Записывает в ChunkType значение ECodeChunkType::Variable
823   Объявляет — const int32 Namespace = NamespaceTracker.CurrentId();
825   Если (ChunkType == ECodeChunkType::Struct && bHasName && bHasType)
829     Объявляет — FCodeChunk StructChunk;
830     Записывает в StructChunk.Type значение ECodeChunkType::Struct
831     Записывает в StructChunk.bVerbatim значение false
833     Цикл — for (int32 i = int32(StructBlockIndex); i < NameBlockIndex; ++i)
835       Вызывает StructChunk.Blocks.Push(PendingBlocks[i])
838     Объявляет — FCodeChunk VarChunk;
839     Записывает в VarChunk.Type значение ECodeChunkType::Variable
840     Записывает в VarChunk.bVerbatim значение false
842     Цикл — for (int32 i = 0; i < PendingBlocks.Num(); ++i)
844       Если (i == StructBlockIndex || i == BodyBlockIndex)
846         Переходит к следующей итерации — continue;
848       Вызывает VarChunk.Blocks.Push(PendingBlocks[i])
851     Записывает в StructChunk.Namespace значение Namespace
852     Записывает в VarChunk.Namespace значение Namespace
854     Вызывает Chunks.Push(StructChunk)
855     Вызывает Chunks.Push(VarChunk)
857   Иначе
859     Объявляет — FCodeChunk Chunk;
860     Записывает в Chunk.Type значение ChunkType
861     Записывает в Chunk.Namespace значение Namespace
862     Вызывает Swap(Chunk.Blocks, PendingBlocks)
863     Вызывает Chunks.Push(Chunk)
866   Записывает в ChunkType значение ECodeChunkType::Unknown
867   Записывает в ArgsBlockIndex значение INDEX_NONE
868   Записывает в CbufferBlockIndex значение INDEX_NONE
869   Записывает в StructBlockIndex значение INDEX_NONE
870   Записывает в EnumBlockIndex значение INDEX_NONE
871   Записывает в BodyBlockIndex значение INDEX_NONE
872   Записывает в ExpressionBlockIndex значение INDEX_NONE
873   Записывает в OperatorKeywordBlockIndex значение INDEX_NONE
874   Записывает в bFoundBody значение false
875   Записывает в bFoundColon значение false
876   Записывает в bFoundIdentifier значение false
877   Записывает в bFoundAssignment значение false
879   Вызывает PendingBlocks.Reset()
```

<a id="sym-962561"></a>

## UE::ShaderMinifier::FindChunksByIdentifier

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1313 · function

```
void UE::ShaderMinifier::FindChunksByIdentifier(TConstArrayView<FCodeChunk> Chunks,FShaderSource::FViewType Identifier,CallbackT Callback)
```

AST · строки 1313–1325

```
1315 Перебор — for (const FCodeChunk& Chunk : Chunks)
1317   Перебор — for (const FCodeBlock& Block : Chunk.Blocks)
1319     Если (Block == Identifier)
1321       Вызывает Callback(Chunk)
```

<a id="sym-962562"></a>

## UE::ShaderMinifier::SplitByChar

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1327 · function

```
TArray<FShaderSource::FViewType> UE::ShaderMinifier::SplitByChar(FShaderSource::FViewType Source,FShaderSource::CharType Delimiter)
```

AST · строки 1327–1352

```
1329 Объявляет — TArray<FShaderSource::FViewType> Result;
1331 Объявляет — int32 Start = 0;
1332 Объявляет — const int32 SourceLen = Source.Len();
1334 Цикл — for (int32 I = 0; I < SourceLen; ++I)
1336   Объявляет — FShaderSource::CharType C = Source[I];
1337   Если (C == Delimiter)
1339     Объявляет — size_t Len = I - Start;
1340     Вызывает Result.Push(SubStrView(Source, Start, Len))
1341     Записывает в Start значение I + 1
1345 Если (Start != Source.Len())
1347   Объявляет — int32 Len = Source.Len() - Start;
1348   Вызывает Result.Push(SubStrView(Source, Start, Len))
1351 Возвращает Result
```

<a id="sym-962563"></a>

## UE::ShaderMinifier::ExtractIdentifiers

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1354 · function

```
void UE::ShaderMinifier::ExtractIdentifiers(FShaderSource::FViewType InSource,TArray<FShaderSource::FViewType,FMemStackAllocator> & Result)
```

AST · строки 1354–1423

```
1356 Объявляет — FShaderSource::FViewType Source = InSource;
1358 Цикл с условием — while (!Source.IsEmpty())
1360   Объявляет — FShaderSource::CharType FirstChar = Source.GetData()[0];
1362   Если (FirstChar == '#')
1364     Если (StartsWith(Source, ANSITEXTVIEW("#line")) || StartsWith(Source, ANSITEXTVIEW("#pragma")))
1367       Записывает в Source значение SkipUntilNextLine(Source)
1368       Записывает в Source значение SkipSpace(Source)
1369       Переходит к следующей итерации — continue;
1371     Иначе
1371       Если (StartsWith(Source, ANSITEXTVIEW("#if 0")))
1373         Записывает в Source значение SkipUntilStr(Source, ANSITEXTVIEW("#endif"))
1374         Если (Source.Len() >= 6)
1376           Записывает в Source значение SubStrView(Source, 6)
1378         Записывает в Source значение SkipSpace(Source)
1379         Переходит к следующей итерации — continue;
1382   Иначе
1382     Если (FirstChar == '/')
1384       Если (StartsWith(Source, ANSITEXTVIEW("//")))
1386         Записывает в Source значение SkipUntilNextLine(Source)
1387         Записывает в Source значение SkipSpace(Source)
1388         Переходит к следующей итерации — continue;
1390       Иначе
1390         Если (StartsWith(Source, ANSITEXTVIEW("/*")))
1392           Записывает в Source значение SkipUntilStr(Source, ANSITEXTVIEW("*/"))
1393           Если (Source.Len() >= 2)
1395             Записывает в Source значение SubStrView(Source, 2)
1397           Записывает в Source значение SkipSpace(Source)
1398           Переходит к следующей итерации — continue;
1402   Объявляет — FShaderSource::FViewType Remainder = SkipUntilNonIdentifierCharacter(Source);
1404   Объявляет — FShaderSource::FViewType Identifier = SubStrView(Source, 0, Source.Len() - Remainder.Len());
1406   Если (Identifier.IsEmpty())
1408     Если (!Remainder.IsEmpty())
1410       Записывает в Remainder значение SubStrView(Remainder, 1)
1413   Иначе
1415     Если (!IsNumber(Identifier[0]))
1417       Вызывает Result.Push(Identifier)
1421   Записывает в Source значение SkipSpace(Remainder)
```

<a id="sym-962564"></a>

## UE::ShaderMinifier::ExtractIdentifiers

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1425 · function

```
void UE::ShaderMinifier::ExtractIdentifiers(const FCodeChunk & Chunk,TArray<FShaderSource::FViewType,FMemStackAllocator> & Result)
```

AST · строки 1425–1431

```
1427 Перебор — for (const FCodeBlock& Block : Chunk.Blocks)
1429   Вызывает ExtractIdentifiers(Block, Result)
```

<a id="sym-962565"></a>

## UE::ShaderMinifier::OutputChunk

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1433 · function

```
void UE::ShaderMinifier::OutputChunk(const FCodeChunk & Chunk,FShaderSource::FStringType & OutputStream)
```

AST · строки 1433–1486

```
1435 Если (Chunk.Blocks.IsEmpty())
1437   Завершает вызов без значения
1440 Если (Chunk.bVerbatim)
1443   Вызывает OutputStream.Append(Chunk.GetCode())
1445 Иначе
1447   Объявляет — int32 Index = 0;
1448   Перебор — for (const FCodeBlock& Block : Chunk.Blocks)
1450     Если (Index != 0)
1452       Вызывает OutputStream.AppendChar(' ')
1455     Если (Block.Type == EBlockType::Expression)
1457       Вызывает OutputStream.Append(ANSITEXTVIEW("= "))
1459     Иначе
1459       Если (Block.Type == EBlockType::Body)
1461         Вызывает OutputStream.AppendChar('\n')
1464     Если (Block.Type == EBlockType::Binding || Block.Type == EBlockType::Base)
1466       Вызывает OutputStream.Append(ANSITEXTVIEW(": "))
1469     Вызывает OutputStream.Append(Block.GetCode())
1471     Операция — ++Index
1475 Если (Chunk.Type != ECodeChunkType::Function && Chunk.Type != ECodeChunkType::Operator && Chunk.Type != ECodeChunkType::CBuffer && Chunk.Type != ECodeChunkType::Pragma && Chunk.Type != ECodeChunkType::Define && Chunk.Type != ECodeChunkType::CommentLine)
1482   Вызывает OutputStream.AppendChar(';')
1485 Вызывает OutputStream.AppendChar('\n')
```

<a id="sym-962566"></a>

## UE::ShaderMinifier::FCasedStringViewKeyFuncs::GetSetKey

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1490 · function

```
FShaderSource::FViewType UE::ShaderMinifier::FCasedStringViewKeyFuncs::GetSetKey(FShaderSource::FViewType K)
```

Границы Ctags · строки 1490–1490

```
1490 Возвращает K
```

<a id="sym-962567"></a>

## UE::ShaderMinifier::FCasedStringViewKeyFuncs::GetSetKey

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1492 · function

```
FShaderSource::FViewType UE::ShaderMinifier::FCasedStringViewKeyFuncs::GetSetKey(const TPair<FShaderSource::FViewType,T> & P)
```

Границы Ctags · строки 1492–1492

```
1492 Возвращает P.Key
```

<a id="sym-962568"></a>

## UE::ShaderMinifier::FCasedStringViewKeyFuncs::Matches

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1493 · function

```
bool UE::ShaderMinifier::FCasedStringViewKeyFuncs::Matches(FShaderSource::FViewType A,FShaderSource::FViewType B)
```

Возвращает результат Equals с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1493–1493

```
1493 Возвращает Equals(A, B)
```

<a id="sym-962569"></a>

## UE::ShaderMinifier::FCasedStringViewKeyFuncs::GetKeyHash

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1494 · function

```
uint32 UE::ShaderMinifier::FCasedStringViewKeyFuncs::GetKeyHash(FShaderSource::FViewType Key)
```

AST · строки 1494–1497

```
1496 Возвращает FXxHash64::HashBuffer(Key.GetData(), Key.Len() * sizeof(*Key.GetData())).Hash
```

<a id="sym-962570"></a>

## UE::ShaderMinifier::BuildLineBreakMap

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1500 · function

```
void UE::ShaderMinifier::BuildLineBreakMap(FShaderSource::FViewType Source,TArray<int32,FMemStackAllocator> & OutLineBreakMap)
```

AST · строки 1500–1537

```
1502 Вызывает OutLineBreakMap.Reset()
1504 Вызывает OutLineBreakMap.Add(0)
1506 Объявляет — const int32 SourceLen = Source.Len();
1507 Объявляет — const FShaderSource::CharType* Chars = Source.GetData();
1509 Объявляет — int32 Cursor = 0;
1511 Ветка препроцессора — #if UE_SHADER_MINIFIER_SSE
1512   Объявляет — const __m128i Needle = _mm_set1_epi8('\n');
1513   Цикл с условием — while (Cursor < SourceLen)
1515     Объявляет — __m128i Chunk = _mm_loadu_si128(reinterpret_cast<const __m128i*>(Chars + Cursor));
1516     Объявляет — __m128i MaskVec = _mm_cmpeq_epi8(Chunk, Needle);
1517     Объявляет — uint32 Mask = _mm_movemask_epi8(MaskVec);
1518     Цикл с условием — while (Mask != 0)
1520       Объявляет — const uint32 BitIndex = FMath::CountTrailingZeros(Mask);
1521       Объявляет — const uint32 ChunkCharIndex = BitIndex / sizeof(FShaderSource::CharType);
1522       Вызывает OutLineBreakMap.Add(Cursor + ChunkCharIndex)
1523       Обновляет Mask операцией &= с ~(1u << BitIndex)
1525     Обновляет Cursor операцией += с 16
1527   Ветка препроцессора — #else
1528     Цикл с условием — while (Cursor < SourceLen)
1530       Если (Chars[Cursor] == FShaderSource::CharType('\n'))
1532         Вызывает OutLineBreakMap.Add(Cursor)
1534       Операция — ++Cursor
```

<a id="sym-962571"></a>

## UE::ShaderMinifier::FindLineDirective

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1539 · function

```
int32 UE::ShaderMinifier::FindLineDirective(const TArray<FShaderSource::FViewType> & LineDirectives,const FShaderSource::CharType * Ptr)
```

AST · строки 1539–1553

```
1541 Объявляет — int32 FoundIndex = Algo::UpperBoundBy(LineDirectives, Ptr, [](FShaderSource::FViewType Item) { return Item.GetData(); });
1546 Если (FoundIndex < 1 || FoundIndex > LineDirectives.Num())
1548   Возвращает INDEX_NONE
1552 Возвращает FoundIndex - 1
```

<a id="sym-962572"></a>

## UE::ShaderMinifier::FindLineDirective::__anon12c78de90602

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1542 · function

```
UE::ShaderMinifier::FindLineDirective::__anon12c78de90602(FShaderSource::FViewType Item)
```

Лямбда AST · строки 1542–1544

```
1541 Захват лямбды — []
1543 Возвращает Item.GetData()
```

<a id="sym-962573"></a>

## UE::ShaderMinifier::FindLineNumber

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1555 · function

```
int32 UE::ShaderMinifier::FindLineNumber(FShaderSource::FViewType Source,const TArray<int32,FMemStackAllocator> & LineBreakMap,const FShaderSource::CharType * Ptr)
```

AST · строки 1555–1567

```
1557 Если (Ptr < Source.GetData() || Ptr >= Source.GetData() + Source.Len())
1559   Возвращает INDEX_NONE
1562 Объявляет — const int32 Index = int32(Ptr - Source.GetData());
1564 Объявляет — int32 FoundLineNumber = Algo::UpperBound(LineBreakMap, Index);
1566 Возвращает FoundLineNumber
```

<a id="sym-962574"></a>

## UE::ShaderMinifier::ParseLineDirective

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1569 · function

```
bool UE::ShaderMinifier::ParseLineDirective(FShaderSource::FViewType Input,int32 & OutLineNumber,FShaderSource::FViewType & OutFileName)
```

AST · строки 1569–1602

```
1571 Если (!StartsWith(Input, ANSITEXTVIEW("#line")))
1573   Возвращает false
1576 Записывает в Input значение Input.Mid(5)
1577 Записывает в Input значение SkipSpace(Input)
1579 Если (Input.IsEmpty() || !IsNumber(Input[0]))
1581   Возвращает false
1584 Записывает в OutLineNumber значение FShaderSource::FCStringType::Atoi(Input.GetData())
1586 Объявляет — int32 FileNameBeginIndex = INDEX_NONE;
1587 Если (Input.FindChar(FShaderSource::CharType('"'), FileNameBeginIndex))
1589   Объявляет — int32 FileNameEndIndex = INDEX_NONE;
1590   Вызывает Input.MidInline(FileNameBeginIndex + 1)
1591   Если (Input.FindChar(FShaderSource::CharType('"'), FileNameEndIndex))
1593     Записывает в OutFileName значение Input.Mid(0, FileNameEndIndex)
1595   Иначе
1597     Возвращает false
1601 Возвращает true
```

<a id="sym-962575"></a>

## UE::ShaderMinifier::OpenNamespace

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1604 · function

```
void UE::ShaderMinifier::OpenNamespace(FShaderSource::FStringType & OutputStream,const FNamespace & Namespace)
```

AST · строки 1604–1612

```
1606 Перебор — for (const FShaderSource::FViewType& Name : Namespace.Stack)
1608   Вызывает OutputStream.Append(ANSITEXTVIEW("namespace "))
1609   Вызывает OutputStream.Append(Name)
1610   Вызывает OutputStream.Append(ANSITEXTVIEW(" { "))
```

<a id="sym-962576"></a>

## UE::ShaderMinifier::CloseNamespace

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1614 · function

```
void UE::ShaderMinifier::CloseNamespace(FShaderSource::FStringType & OutputStream,const FNamespace & Namespace)
```

AST · строки 1614–1623

```
1616 Перебор — for (const FShaderSource::FViewType& Name : Namespace.Stack)
1618   Вызывает OutputStream.AppendChar('}')
1621 Вызывает OutputStream.Append(ANSITEXTVIEW(" // namespace "))
1622 Вызывает OutputStream.Append(Namespace.FullName)
```

<a id="sym-962577"></a>

## UE::ShaderMinifier::MinifyShader

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1625 · function

```
FShaderSource::FStringType UE::ShaderMinifier::MinifyShader(const FParsedShader & Parsed,TConstArrayView<FShaderSource::FViewType> RequiredSymbols,EMinifyShaderFlags Flags,FDiagnostics & Diagnostics)
```

AST · строки 1625–2116

```
1627 Объявляет — FMemMark Mark(FMemStack::Get());
1629 Объявляет — FShaderSource::FStringType OutputStream;
1631 Вызывает OutputStream.Reserve(Parsed.Source.Len() / 3)
1633 Объявляет — TSet<FShaderSource::FViewType, FCasedStringViewKeyFuncs, FMemStackSetAllocator> RelevantIdentifiers;
1635 Объявляет — TSet<const FCodeChunk*, DefaultKeyFuncs<const FCodeChunk*>, FMemStackSetAllocator> RelevantChunks;
1636 Объявляет — TSet<FShaderSource::FViewType, FCasedStringViewKeyFuncs, FMemStackSetAllocator> ProcessedIdentifiers;
1638 Объявляет — TArray<const FCodeChunk*, FMemStackAllocator> PendingChunks;
1640 Перебор — for (FShaderSource::FViewType Entry : RequiredSymbols)
1642   Вызывает RelevantIdentifiers.Add(Entry)
1643   Вызывает ProcessedIdentifiers.Add(Entry)
1644   Вызывает FindChunksByIdentifier(Parsed.Chunks, Entry, [&PendingChunks](const FCodeChunk& Chunk) { PendingChunks.Push(&Chunk); })
1647 Перебор — for (const FCodeChunk* Chunk : PendingChunks)
1649   Вызывает RelevantChunks.Add(Chunk)
1654 Вызывает ProcessedIdentifiers.Add("asfloat")
1655 Вызывает ProcessedIdentifiers.Add("asint")
1656 Вызывает ProcessedIdentifiers.Add("asuint")
1657 Вызывает ProcessedIdentifiers.Add("bool")
1658 Вызывает ProcessedIdentifiers.Add("bool2")
1659 Вызывает ProcessedIdentifiers.Add("bool3")
1660 Вызывает ProcessedIdentifiers.Add("bool4")
1661 Вызывает ProcessedIdentifiers.Add("break")
1662 Вызывает ProcessedIdentifiers.Add("cbuffer")
1663 Вызывает ProcessedIdentifiers.Add("const")
1664 Вызывает ProcessedIdentifiers.Add("else")
1665 Вызывает ProcessedIdentifiers.Add("extern")
1666 Вызывает ProcessedIdentifiers.Add("false")
1667 Вызывает ProcessedIdentifiers.Add("float")
1668 Вызывает ProcessedIdentifiers.Add("float2")
1669 Вызывает ProcessedIdentifiers.Add("float3")
1670 Вызывает ProcessedIdentifiers.Add("float3x3")
1671 Вызывает ProcessedIdentifiers.Add("float3x4")
1672 Вызывает ProcessedIdentifiers.Add("float4")
1673 Вызывает ProcessedIdentifiers.Add("float4x4")
1674 Вызывает ProcessedIdentifiers.Add("for")
1675 Вызывает ProcessedIdentifiers.Add("groupshared")
1676 Вызывает ProcessedIdentifiers.Add("if")
1677 Вызывает ProcessedIdentifiers.Add("in")
1678 Вызывает ProcessedIdentifiers.Add("inout")
1679 Вызывает ProcessedIdentifiers.Add("int")
1680 Вызывает ProcessedIdentifiers.Add("int2")
1681 Вызывает ProcessedIdentifiers.Add("int3")
1682 Вызывает ProcessedIdentifiers.Add("int4")
1683 Вызывает ProcessedIdentifiers.Add("interface")
1684 Вызывает ProcessedIdentifiers.Add("out")
1685 Вызывает ProcessedIdentifiers.Add("packoffset")
1686 Вызывает ProcessedIdentifiers.Add("precise")
1687 Вызывает ProcessedIdentifiers.Add("register")
1688 Вызывает ProcessedIdentifiers.Add("return")
1689 Вызывает ProcessedIdentifiers.Add("static")
1690 Вызывает ProcessedIdentifiers.Add("struct")
1691 Вызывает ProcessedIdentifiers.Add("switch")
1692 Вызывает ProcessedIdentifiers.Add("tbuffer")
1693 Вызывает ProcessedIdentifiers.Add("true")
1694 Вызывает ProcessedIdentifiers.Add("uint")
1695 Вызывает ProcessedIdentifiers.Add("uint2")
1696 Вызывает ProcessedIdentifiers.Add("uint3")
1697 Вызывает ProcessedIdentifiers.Add("uint4")
1698 Вызывает ProcessedIdentifiers.Add("void")
1699 Вызывает ProcessedIdentifiers.Add("while")
1700 Вызывает ProcessedIdentifiers.Add("typedef")
1701 Вызывает ProcessedIdentifiers.Add("template")
1702 Вызывает ProcessedIdentifiers.Add("operator")
1703 Вызывает ProcessedIdentifiers.Add("enum")
1706 Вызывает ProcessedIdentifiers.Add("TextureCubeArray")
1707 Вызывает ProcessedIdentifiers.Add("TextureCube")
1708 Вызывает ProcessedIdentifiers.Add("TextureBuffer")
1709 Вызывает ProcessedIdentifiers.Add("Texture3D")
1710 Вызывает ProcessedIdentifiers.Add("Texture2DMSArray")
1711 Вызывает ProcessedIdentifiers.Add("Texture2DMS")
1712 Вызывает ProcessedIdentifiers.Add("Texture2DArray")
1713 Вызывает ProcessedIdentifiers.Add("Texture2D")
1714 Вызывает ProcessedIdentifiers.Add("Texture1DArray")
1715 Вызывает ProcessedIdentifiers.Add("Texture1D")
1716 Вызывает ProcessedIdentifiers.Add("StructuredBuffer")
1717 Вызывает ProcessedIdentifiers.Add("SamplerState")
1718 Вызывает ProcessedIdentifiers.Add("SamplerComparisonState")
1719 Вызывает ProcessedIdentifiers.Add("RWTextureCubeArray")
1720 Вызывает ProcessedIdentifiers.Add("RWTextureCube")
1721 Вызывает ProcessedIdentifiers.Add("RWTexture3D")
1722 Вызывает ProcessedIdentifiers.Add("RWTexture2DMSArray")
1723 Вызывает ProcessedIdentifiers.Add("RWTexture2DMS")
1724 Вызывает ProcessedIdentifiers.Add("RWTexture2DArray")
1725 Вызывает ProcessedIdentifiers.Add("RWTexture2D")
1726 Вызывает ProcessedIdentifiers.Add("RWTexture1DArray")
1727 Вызывает ProcessedIdentifiers.Add("RWTexture1D")
1728 Вызывает ProcessedIdentifiers.Add("RWStructuredBuffer")
1729 Вызывает ProcessedIdentifiers.Add("RWByteAddressBuffer")
1730 Вызывает ProcessedIdentifiers.Add("RWBuffer")
1731 Вызывает ProcessedIdentifiers.Add("RaytracingAccelerationStructure")
1732 Вызывает ProcessedIdentifiers.Add("RasterizerOrderedTexture3D")
1733 Вызывает ProcessedIdentifiers.Add("RasterizerOrderedTexture2DArray")
1734 Вызывает ProcessedIdentifiers.Add("RasterizerOrderedTexture2D")
1735 Вызывает ProcessedIdentifiers.Add("RasterizerOrderedTexture1DArray")
1736 Вызывает ProcessedIdentifiers.Add("RasterizerOrderedTexture1D")
1737 Вызывает ProcessedIdentifiers.Add("RasterizerOrderedStructuredBuffer")
1738 Вызывает ProcessedIdentifiers.Add("RasterizerOrderedByteAddressBuffer")
1739 Вызывает ProcessedIdentifiers.Add("RasterizerOrderedBuffer")
1740 Вызывает ProcessedIdentifiers.Add("FeedbackTexture2DArray")
1741 Вызывает ProcessedIdentifiers.Add("FeedbackTexture2D")
1742 Вызывает ProcessedIdentifiers.Add("ConsumeStructuredBuffer")
1743 Вызывает ProcessedIdentifiers.Add("ConstantBuffer")
1744 Вызывает ProcessedIdentifiers.Add("ByteAddressBuffer")
1745 Вызывает ProcessedIdentifiers.Add("Buffer")
1746 Вызывает ProcessedIdentifiers.Add("AppendStructuredBuffer")
1749 Вызывает ProcessedIdentifiers.Add("AppendRegularBuffer")
1750 Вызывает ProcessedIdentifiers.Add("ByteBuffer")
1751 Вызывает ProcessedIdentifiers.Add("ConsumeRegularBuffer")
1752 Вызывает ProcessedIdentifiers.Add("DataBuffer")
1753 Вызывает ProcessedIdentifiers.Add("MS_Texture2D")
1754 Вызывает ProcessedIdentifiers.Add("MS_Texture2D_Array")
1755 Вызывает ProcessedIdentifiers.Add("RegularBuffer")
1756 Вызывает ProcessedIdentifiers.Add("RW_ByteBuffer")
1757 Вызывает ProcessedIdentifiers.Add("RW_DataBuffer")
1758 Вызывает ProcessedIdentifiers.Add("RW_RegularBuffer")
1759 Вызывает ProcessedIdentifiers.Add("RW_Texture1D")
1760 Вызывает ProcessedIdentifiers.Add("RW_Texture1D_Array")
1761 Вызывает ProcessedIdentifiers.Add("RW_Texture2D")
1762 Вызывает ProcessedIdentifiers.Add("RW_Texture2D_Array")
1763 Вызывает ProcessedIdentifiers.Add("RW_Texture3D")
1764 Вызывает ProcessedIdentifiers.Add("RW_TextureCube")
1765 Вызывает ProcessedIdentifiers.Add("Texture1D_Array")
1766 Вызывает ProcessedIdentifiers.Add("Texture2D_Array")
1767 Вызывает ProcessedIdentifiers.Add("TextureBuffer")
1768 Вызывает ProcessedIdentifiers.Add("TextureCube_Array")
1791 Если (PendingChunks.IsEmpty())
1794   Возвращает {}
1797 Объявляет — TArray<FShaderSource::FViewType, FMemStackAllocator> TempIdentifiers;
1799 Объявляет — TMap<FShaderSource::FViewType, TArray<const FCodeChunk*, FMemStackAllocator>, FMemStackSetAllocator, FCasedStringViewKeyFuncs> ChunksByIdentifier;
1800 Перебор — for (const FCodeChunk& Chunk : Parsed.Chunks)
1802   Перебор — for (const FCodeBlock& Block : Chunk.Blocks)
1804     Если (Block.Type == EBlockType::Keyword)
1806       Переходит к следующей итерации — continue;
1809     Если (Chunk.Type == ECodeChunkType::Function && Block.Type != EBlockType::Name && Block.Type != EBlockType::NodeId)
1811       Переходит к следующей итерации — continue;
1814     Если (Chunk.Type == ECodeChunkType::Struct && Block.Type != EBlockType::Type)
1816       Переходит к следующей итерации — continue;
1819     Если (Chunk.Type == ECodeChunkType::Typedef && Block.Type != EBlockType::Name)
1821       Переходит к следующей итерации — continue;
1824     Если (Chunk.Type == ECodeChunkType::Operator && Block.Type != EBlockType::Type && Block.Type != EBlockType::Args)
1828       Переходит к следующей итерации — continue;
1831     Объявляет — bool bExtractIdentifiers = (Chunk.Type == ECodeChunkType::CBuffer && Block.Type == EBlockType::Body);
1832     Обновляет bExtractIdentifiers операцией |= с (Chunk.Type == ECodeChunkType::Enum && Block.Type == EBlockType::Body)
1833     Обновляет bExtractIdentifiers операцией |= с (Chunk.Type == ECodeChunkType::Function && Block.Type == EBlockType::NodeId)
1835     Если (bExtractIdentifiers)
1837       Вызывает TempIdentifiers.Reset()
1838       Вызывает ExtractIdentifiers(Block, TempIdentifiers)
1839       Перебор — for (FShaderSource::FViewType Identifier : TempIdentifiers)
1841         Вызывает ChunksByIdentifier.FindOrAdd(Identifier).Push(&Chunk)
1844       Переходит к следующей итерации — continue;
1847     Вызывает ChunksByIdentifier.FindOrAdd(Block).Push(&Chunk)
1851 Объявляет — TMap<const FCodeChunk*, const FCodeChunk*, FMemStackSetAllocator> ChunkRequestedBy;
1853 Цикл с условием — while (!PendingChunks.IsEmpty())
1855   Вызывает TempIdentifiers.Reset()
1857   Объявляет — const FCodeChunk* CurrentChunk = PendingChunks.Last();
1858   Вызывает PendingChunks.Pop()
1860   Вызывает ExtractIdentifiers(*CurrentChunk, TempIdentifiers)
1862   Перебор — for (FShaderSource::FViewType Identifier : TempIdentifiers)
1864     Объявляет — bool bIdentifierWasAlreadyInSet = false;
1865     Вызывает ProcessedIdentifiers.Add(Identifier, &bIdentifierWasAlreadyInSet)
1866     Если (!bIdentifierWasAlreadyInSet)
1868       Объявляет — auto FoundChunks = ChunksByIdentifier.Find(Identifier);
1869       Если (FoundChunks == nullptr)
1871         Переходит к следующей итерации — continue;
1873       Перебор — for (const FCodeChunk* Chunk : *FoundChunks)
1875         Если (Chunk == CurrentChunk)
1877           Переходит к следующей итерации — continue;
1880         Объявляет — bool bChunkWasAlreadyInSet = false;
1881         Вызывает RelevantChunks.Add(Chunk, &bChunkWasAlreadyInSet)
1882         Если (!bChunkWasAlreadyInSet)
1884           Вызывает PendingChunks.Push(Chunk)
1886           Если (Chunk->Type == ECodeChunkType::Function || Chunk->Type == ECodeChunkType::Struct || Chunk->Type == ECodeChunkType::CBuffer || Chunk->Type == ECodeChunkType::Variable)
1891             Записывает в ChunkRequestedBy.FindOrAdd(Chunk) значение CurrentChunk
1899 Объявляет — uint32 NumFunctions = 0;
1900 Объявляет — uint32 NumStructs = 0;
1901 Объявляет — uint32 NumVariables = 0;
1902 Объявляет — uint32 NumCBuffers = 0;
1903 Объявляет — uint32 NumOtherChunks = 0;
1905 Перебор — for (const FCodeChunk& Chunk : Parsed.Chunks)
1907   Если (RelevantChunks.Find(&Chunk) == nullptr)
1909     Переходит к следующей итерации — continue;
1912   Если (Chunk.Type == ECodeChunkType::Function)
1914     Обновляет NumFunctions операцией += с 1
1916   Иначе
1916     Если (Chunk.Type == ECodeChunkType::Struct)
1918       Обновляет NumStructs операцией += с 1
1920     Иначе
1920       Если (Chunk.Type == ECodeChunkType::Variable)
1922         Обновляет NumVariables операцией += с 1
1924       Иначе
1924         Если (Chunk.Type == ECodeChunkType::CBuffer)
1926           Обновляет NumCBuffers операцией += с 1
1928         Иначе
1930           Обновляет NumOtherChunks операцией += с 1
1934 Если (EnumHasAnyFlags(Flags, EMinifyShaderFlags::OutputStats))
1936   Вызывает OutputStream.Append(ANSITEXTVIEW("// Total code chunks: "))
1937   Вызывает OutputStream.AppendInt(RelevantChunks.Num())
1938   Вызывает OutputStream.AppendChar('\n')
1940   Вызывает OutputStream.Append(ANSITEXTVIEW("// - Functions: "))
1941   Вызывает OutputStream.AppendInt(NumFunctions)
1942   Вызывает OutputStream.AppendChar('\n')
1944   Вызывает OutputStream.Append(ANSITEXTVIEW("// - Structs: "))
1945   Вызывает OutputStream.AppendInt(NumStructs)
1946   Вызывает OutputStream.AppendChar('\n')
1948   Вызывает OutputStream.Append(ANSITEXTVIEW("// - CBuffers: "))
1949   Вызывает OutputStream.AppendInt(NumCBuffers)
1950   Вызывает OutputStream.AppendChar('\n')
1952   Вызывает OutputStream.Append(ANSITEXTVIEW("// - Variables: "))
1953   Вызывает OutputStream.AppendInt(NumVariables)
1954   Вызывает OutputStream.AppendChar('\n')
1956   Вызывает OutputStream.Append(ANSITEXTVIEW("// - Other: "))
1957   Вызывает OutputStream.AppendInt(NumOtherChunks)
1958   Вызывает OutputStream.AppendChar('\n')
1960   Вызывает OutputStream.AppendChar('\n')
1963 Объявляет — TArray<int32, FMemStackAllocator> LineBreakMap;
1964 Объявляет — const TArray<FShaderSource::FViewType>& LineDirectives = Parsed.LineDirectives;
1965 Если (EnumHasAnyFlags(Flags, EMinifyShaderFlags::OutputLines))
1967   Вызывает BuildLineBreakMap(Parsed.Source, LineBreakMap)
1970 Объявляет — const FNamespace* CurrentNamespace = nullptr;
1972 Объявляет — int32 LastLineNumber = -1;
1973 Объявляет — FShaderSource::FViewType LastLineFileName;
1975 Перебор — for (const FCodeChunk& Chunk : Parsed.Chunks)
1977   Объявляет — auto ShouldSkipChunk = [&RelevantChunks, &Chunk, Flags]() { // Pragmas and defines that remain after preprocessing must be preserved as they may control important compiler behaviors. if (Chunk.Type == ECodeChunkType::Pragma || Chunk.Type == ECodeChunkType::Define) { return false; } // The preprocessed shader may have auto-generated comments such as `// #define FOO 123` that may be useful to keep for debugging. if (Chunk.Type == ECodeChunkType::CommentLine && EnumHasAnyFlags(Flags, EMinifyShaderFlags::OutputCommentLines)) { return false; } // Always include `using` statements if they are present in the global scope if (Chunk.Type == ECodeChunkType::Using) { return false; } if (RelevantChunks.Find(&Chunk)) { return false; } return true; };
2005   Если (ShouldSkipChunk())
2007     Переходит к следующей итерации — continue;
2010   Объявляет — const FNamespace* PendingNamespace = Chunk.Namespace != INDEX_NONE ? &Parsed.Namespaces[Chunk.Namespace] : nullptr;
2012   Если (PendingNamespace != CurrentNamespace)
2014     Если (CurrentNamespace)
2016       Вызывает CloseNamespace(OutputStream, *CurrentNamespace)
2017       Вызывает OutputStream.Append(ANSITEXTVIEW("\n\n"))
2020     Если (PendingNamespace)
2022       Вызывает OpenNamespace(OutputStream, *PendingNamespace)
2023       Вызывает OutputStream.Append(ANSITEXTVIEW("\n\n"))
2026     Записывает в CurrentNamespace значение PendingNamespace
2029   Если (EnumHasAnyFlags(Flags, EMinifyShaderFlags::OutputReasons))
2031     Объявляет — auto RequestedBy = ChunkRequestedBy.Find(&Chunk);
2032     Если (RequestedBy != nullptr)
2034       Объявляет — const FCodeChunk* RequestedByChunk = *RequestedBy;
2035       Объявляет — FShaderSource::FViewType RequestedByName = RequestedByChunk->FindFirstBlockByType(EBlockType::Name);
2036       Если (!RequestedByName.IsEmpty())
2038         Вызывает OutputStream.Append(ANSITEXTVIEW("// REASON: "))
2039         Вызывает OutputStream.Append(RequestedByName)
2040         Вызывает OutputStream.AppendChar('\n')
2045   Если (EnumHasAnyFlags(Flags, EMinifyShaderFlags::OutputLines))
2047     Объявляет — const FShaderSource::FViewType ChunkCode = Chunk.Blocks[0];
2048     Объявляет — int32 LineDirectiveIndex = FindLineDirective(LineDirectives, ChunkCode.GetData());
2049     Объявляет — int32 ChunkLine = FindLineNumber(Parsed.Source, LineBreakMap, ChunkCode.GetData());
2051     Если (ChunkLine != INDEX_NONE && LineDirectiveIndex == INDEX_NONE)
2054       Если (ChunkLine > LastLineNumber + 1 || !LastLineFileName.IsEmpty())
2056         Вызывает OutputStream.Append(ANSITEXTVIEW("#line "))
2057         Вызывает OutputStream.AppendInt(ChunkLine)
2058         Вызывает OutputStream.AppendChar('\n')
2061       Записывает в LastLineNumber значение ChunkLine
2062       Записывает в LastLineFileName значение FShaderSource::FViewType()
2064     Иначе
2064       Если (ChunkLine != INDEX_NONE && LineDirectiveIndex != INDEX_NONE)
2070         Объявляет — FShaderSource::FViewType LineDirective = LineDirectives[LineDirectiveIndex];
2071         Объявляет — int32 LineDirectiveLine = FindLineNumber(Parsed.Source, LineBreakMap, LineDirective.GetData());
2072         Объявляет — int32 ParsedLineNumber = INDEX_NONE;
2073         Объявляет — FShaderSource::FViewType ParsedFileName;
2074         Если (LineDirectiveLine != INDEX_NONE && ParseLineDirective(LineDirective, ParsedLineNumber, ParsedFileName))
2076           Объявляет — int32 OffsetFromLineDirective = ChunkLine - (LineDirectiveLine + 1);
2077           Объявляет — int32 PatchedLineNumber = ParsedLineNumber + OffsetFromLineDirective;
2079           Если (PatchedLineNumber > LastLineNumber + 1 || LastLineFileName != ParsedFileName)
2082             Если (OutputStream.Len())
2084               Вызывает OutputStream.AppendChar('\n')
2087             Вызывает OutputStream.Append(ANSITEXTVIEW("#line "))
2088             Вызывает OutputStream.AppendInt(PatchedLineNumber)
2090             Если (!ParsedFileName.IsEmpty())
2092               Вызывает OutputStream.Append(ANSITEXTVIEW(" \""))
2093               Вызывает OutputStream.Append(ParsedFileName)
2094               Вызывает OutputStream.AppendChar('\"')
2096             Вызывает OutputStream.AppendChar('\n')
2099           Записывает в LastLineNumber значение PatchedLineNumber
2100           Записывает в LastLineFileName значение ParsedFileName
2105   Вызывает OutputChunk(Chunk, OutputStream)
2108 Если (CurrentNamespace)
2110   Вызывает CloseNamespace(OutputStream, *CurrentNamespace)
2111   Вызывает OutputStream.AppendChar('\n')
2112   Записывает в CurrentNamespace значение nullptr
2115 Возвращает OutputStream
```

<a id="sym-962578"></a>

## UE::ShaderMinifier::MinifyShader::__anon12c78de90702

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1644 · function

```
UE::ShaderMinifier::MinifyShader::__anon12c78de90702(const FCodeChunk& Chunk)
```

Лямбда AST · строки 1644–1644

```
1644 Захват лямбды — [&PendingChunks]
1644 Вызывает PendingChunks.Push(&Chunk)
```

<a id="sym-962579"></a>

## UE::ShaderMinifier::MinifyShader::__anon12c78de90802

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 1978 · function

```
UE::ShaderMinifier::MinifyShader::__anon12c78de90802()
```

Лямбда AST · строки 1978–2003

```
1977 Захват лямбды — [&RelevantChunks, &Chunk, Flags]
1980 Если (Chunk.Type == ECodeChunkType::Pragma || Chunk.Type == ECodeChunkType::Define)
1982   Возвращает false
1986 Если (Chunk.Type == ECodeChunkType::CommentLine && EnumHasAnyFlags(Flags, EMinifyShaderFlags::OutputCommentLines))
1988   Возвращает false
1992 Если (Chunk.Type == ECodeChunkType::Using)
1994   Возвращает false
1997 Если (RelevantChunks.Find(&Chunk))
1999   Возвращает false
2002 Возвращает true
```

<a id="sym-962580"></a>

## UE::ShaderMinifier::MinifyShader

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 2118 · function

```
FShaderSource::FStringType UE::ShaderMinifier::MinifyShader(const FParsedShader & Parsed,FShaderSource::FViewType EntryPoint,EMinifyShaderFlags Flags,FDiagnostics & Diagnostics)
```

AST · строки 2118–2122

```
2120 Объявляет — TArray<FShaderSource::FViewType> RequiredSymbols = SplitByChar(EntryPoint, ';');
2121 Возвращает MinifyShader(Parsed, RequiredSymbols, Flags, Diagnostics)
```

<a id="sym-962581"></a>

## UE::ShaderMinifier::Minify

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 2124 · function

```
FMinifiedShader UE::ShaderMinifier::Minify(const FShaderSource & PreprocessedShader,TConstArrayView<FShaderSource::FViewType> RequiredSymbols,EMinifyShaderFlags Flags)
```

AST · строки 2124–2136

```
2126 Объявляет — FMinifiedShader Result;
2128 Объявляет — FParsedShader Parsed = ParseShader(PreprocessedShader, Result.Diagnostics);
2130 Если (!Parsed.Chunks.IsEmpty())
2132   Записывает в Result.Code значение MinifyShader(Parsed, RequiredSymbols, Flags, Result.Diagnostics)
2135 Возвращает Result
```

<a id="sym-962582"></a>

## UE::ShaderMinifier::Minify

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 2138 · function

```
FMinifiedShader UE::ShaderMinifier::Minify(const FShaderSource & PreprocessedShader,const FShaderSource::FViewType EntryPoint,EMinifyShaderFlags Flags)
```

AST · строки 2138–2141

```
2140 Возвращает Minify(PreprocessedShader, MakeArrayView(&EntryPoint, 1), Flags)
```

<a id="sym-962583"></a>

## UE::ShaderMinifier::ParseShader

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 2150 · function

```
FParsedShader UE::ShaderMinifier::ParseShader(const FShaderSource & InSource)
```

AST · строки 2150–2154

```
2152 Объявляет — FDiagnostics Diagnostics;
2153 Возвращает ParseShader(InSource, Diagnostics)
```

<a id="sym-962584"></a>

## Mark

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 2199 · prototype

```
FMemMark Mark(FMemStack::Get ())
```

Реализация для этой записи пока не установлена.

<a id="sym-962585"></a>

## Mark

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 2212 · prototype

```
FMemMark Mark(FMemStack::Get ())
```

Реализация для этой записи пока не установлена.

<a id="sym-962586"></a>

## __anon12c78de90902

Source/Developer/ShaderCompilerCommon/Private/ShaderMinifier.cpp, строка 2709 · function

```
__anon12c78de90902(const FParsedShader& Parsed, FShaderSource::FViewType Name)
```

Лямбда AST · строки 2709–2721

```
2708 Захват лямбды — []
2710 Перебор — for (const FCodeChunk& Chunk : Parsed.Chunks)
2712   Перебор — for (const FCodeBlock& Block : Chunk.Blocks)
2714     Если (Block == Name)
2716       Возвращает true
2720 Возвращает false
```

<a id="sym-962587"></a>

## UE::ShaderMinifier::SDCE::MinifyInPlace

Source/Developer/ShaderCompilerCommon/Private/ShaderSDCE.cpp, строка 8 · function

```
void UE::ShaderMinifier::SDCE::MinifyInPlace(const TConstArrayView<FStringView> & DCESymbols,FString & Code)
```

AST · строки 8–18

```
10 Объявляет — FMemMark Mark(FMemStack::Get());
11 Объявляет — FContext SDCEContext(DCESymbols);
14 Вызывает SDCEContext.Analyze(Code)
17 Вызывает SDCEContext.MinifyInPlace()
```

<a id="sym-962588"></a>

## UE::ShaderMinifier::SDCE::MinifyInPlace

Source/Developer/ShaderCompilerCommon/Private/ShaderSDCE.cpp, строка 20 · function

```
bool UE::ShaderMinifier::SDCE::MinifyInPlace(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FString & Code)
```

AST · строки 20–62

```
22 Объявляет — TArray<FString, TInlineAllocator<32>> DCESymbols;
25 Вызывает PreprocessOutput.VisitDirectivesWithPrefix(ShaderMetadataPrefix, [&DCESymbols](const FString* Value) { DCESymbols.Add(Value->RightChop(FCString::Strlen(ShaderMetadataPrefix))); })
31 Объявляет — FString SDCESymbolsStr;
32 Если (Input.Environment.GetCompileArgument(TEXT("UESHADERMETADATA_SDCE"), SDCESymbolsStr))
34   Объявляет — TArray<FString> EnvironmentSymbols;
35   Вызывает SDCESymbolsStr.ParseIntoArray(EnvironmentSymbols, TEXT(";"))
36   Вызывает DCESymbols.Append(EnvironmentSymbols)
40 Если (IsValidRef(Input.SharedEnvironment) && Input.SharedEnvironment->GetCompileArgument(TEXT("UESHADERMETADATA_SDCE"), SDCESymbolsStr))
42   Объявляет — TArray<FString> EnvironmentSymbols;
43   Вызывает SDCESymbolsStr.ParseIntoArray(EnvironmentSymbols, TEXT(";"))
44   Вызывает DCESymbols.Append(EnvironmentSymbols)
48 Если (DCESymbols.IsEmpty())
50   Возвращает false
54 Объявляет — TArray<FStringView, TInlineAllocator<32>> DCESymbolViews;
55 Перебор — for (const FParseStringType& Symbol : DCESymbols)
57   Вызывает DCESymbolViews.Add(Symbol)
60 Вызывает MinifyInPlace(DCESymbolViews, Code)
61 Возвращает true
```

<a id="sym-962589"></a>

## UE::ShaderMinifier::SDCE::MinifyInPlace::__anonf9a747550102

Source/Developer/ShaderCompilerCommon/Private/ShaderSDCE.cpp, строка 26 · function

```
UE::ShaderMinifier::SDCE::MinifyInPlace::__anonf9a747550102(const FString* Value)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [&DCESymbols]
27 Вызывает DCESymbols.Add(Value->RightChop(FCString::Strlen(ShaderMetadataPrefix)))
```

<a id="sym-962590"></a>

## DECLARE_LOG_CATEGORY_CLASS

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogShaderSymbolExport,Display,Display)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-962591"></a>

## FShaderSymbolExport::FShaderSymbolExport

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 23 · function

```
FShaderSymbolExport::FShaderSymbolExport(FName InShaderFormat)
```

AST · строки 23–26

```
24 Инициализирует — : ShaderFormat(InShaderFormat)
25 Пустое тело функции.
```

<a id="sym-962592"></a>

## FShaderSymbolExport::~FShaderSymbolExport

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 28 · prototype

```
FShaderSymbolExport::~FShaderSymbolExport()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962593"></a>

## DeleteExisting

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 30 · function

```
void DeleteExisting(IPlatformFile & PlatformFile,const FString & Directory,const FString & BaseLeafName,const TCHAR * Extension)
```

AST · строки 30–47

```
32 Объявляет — TArray<FString> ExistingZips;
33 Вызывает PlatformFile.FindFiles(ExistingZips, *Directory, Extension)
36 Объявляет — FString BaseLeafRoot = BaseLeafName + TEXT(".");
37 Объявляет — FString BaseLeafWorker = BaseLeafName + TEXT("_");
39 Перебор — for (const FString& ZipFile : ExistingZips)
41   Объявляет — const FStringView Leaf = FPathViews::GetPathLeaf(ZipFile);
42   Если (Leaf.StartsWith(BaseLeafRoot) || Leaf.StartsWith(BaseLeafWorker))
44     Вызывает PlatformFile.DeleteFile(*ZipFile)
```

<a id="sym-962594"></a>

## CreateNameAndDeleteOld

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 49 · function

```
FString CreateNameAndDeleteOld(uint32 MultiprocessId,IPlatformFile & PlatformFile,const FString & ExportPath,const FString & BaseLeafName,const TCHAR * Extension)
```

AST · строки 49–62

```
51 Объявляет — FString Name;
52 Если (MultiprocessId == 0)
54   Вызывает DeleteExisting(PlatformFile, ExportPath, BaseLeafName, Extension)
55   Записывает в Name значение FString::Printf(TEXT("%s%s"), *BaseLeafName, Extension)
57 Иначе
59   Записывает в Name значение FString::Printf(TEXT("%s_%d%s"), *BaseLeafName, MultiprocessId, Extension)
61 Возвращает Name
```

<a id="sym-962595"></a>

## FShaderSymbolExport::Initialize

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 64 · function

```
void FShaderSymbolExport::Initialize()
```

AST · строки 64–146

```
66 Объявляет — const bool bSymbolsEnabled = ShouldWriteShaderSymbols(ShaderFormat);
67 Объявляет — const bool bForceSymbols = FParse::Value(FCommandLine::Get(), TEXT("-ShaderSymbolsExport="), ExportPath);
68 Объявляет — const bool bSymbolsInfoEnabled = ShouldGenerateShaderSymbolsInfo(ShaderFormat);
70 Если (bSymbolsEnabled || bForceSymbols || bSymbolsInfoEnabled)
73   Если (ExportPath.IsEmpty())
75     Если (GetShaderSymbolPathOverride(ExportPath, ShaderFormat))
77       Записывает в ExportPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*ExportPath)
82   Если (ExportPath.IsEmpty())
84     Записывает в ExportPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite( *(FPaths::ProjectSavedDir() / TEXT("ShaderSymbols") / ShaderFormat.ToString()))
89   Записывает в ExportFileName значение TEXT("ShaderSymbols")
90   Вызывает GetShaderFileNameOverride(ExportFileName, TEXT("r.Shaders.SymbolFileNameOverride"), ShaderFormat, ShaderFormat)
92   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
93   Записывает в bExportShaderSymbols значение PlatformFile.CreateDirectoryTree(*ExportPath)
95   Если (!bExportShaderSymbols)
97     Вызывает UE_LOGF(LogShaderSymbolExport, Error, "Failed to create shader symbols output directory. Shader symbol export will be disabled.")
99   Иначе
102     Объявляет — uint32 MultiprocessId = UE::GetMultiprocessId();
103     Записывает в bMultiprocessOwner значение MultiprocessId == 0
106     Объявляет — const EWriteShaderSymbols WriteShaderSymbolsOptions = GetWriteShaderSymbolsOptions(ShaderFormat);
107     Объявляет — const bool bExportAsZip = WriteShaderSymbolsOptions != EWriteShaderSymbols::Disable;
109     Если (bSymbolsEnabled && (bExportAsZip || FParse::Param(FCommandLine::Get(), TEXT("ShaderSymbolsExportZip"))))
111       Объявляет — FString LeafName = CreateNameAndDeleteOld(MultiprocessId, PlatformFile, ExportPath, ExportFileName, ZipFileExtension);
112       Объявляет — FString SingleFilePath = ExportPath / LeafName;
114       Объявляет — IFileHandle* OutputZipFile = PlatformFile.OpenWrite(*SingleFilePath);
115       Если (!OutputZipFile)
117         Вызывает UE_LOGF(LogShaderSymbolExport, Error, "Failed to create shader symbols output file \"%ls\". Shader symbol export will be disabled.", *SingleFilePath)
118         Записывает в bExportShaderSymbols значение false
120       Иначе
123         Объявляет — EZipArchiveOptions ZipOptions = (WriteShaderSymbolsOptions == EWriteShaderSymbols::Compress && bMultiprocessOwner) ? EZipArchiveOptions::Deflate : EZipArchiveOptions::None;
124         Обновляет ZipOptions операцией |= с EZipArchiveOptions::RemoveDuplicate
125         Записывает в ZipWriter значение MakeUnique<FZipArchiveWriter>(OutputZipFile, ZipOptions)
129     Если (bSymbolsInfoEnabled)
132       Объявляет — FString LeafName = CreateNameAndDeleteOld(MultiprocessId, PlatformFile, ExportPath, ExportFileName, InfoFileExtension);
133       Записывает в InfoFilePath значение ExportPath / LeafName
138 Если (bExportShaderSymbols)
140   Вызывает UE_LOGF(LogShaderSymbolExport, Display, "Shader symbol export enabled. Output directory: \"%ls\"", *ExportPath)
141   Если (ZipWriter)
143     Вызывает UE_LOGF(LogShaderSymbolExport, Display, "Shader symbol zip mode enabled. Shader symbols will be archived in a single (uncompressed) zip file.")
```

<a id="sym-962596"></a>

## FShaderSymbolExport::WriteSymbolData

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 148 · function

```
void FShaderSymbolExport::WriteSymbolData(const FString & Filename,const FString & DebugData,TConstArrayView<uint8> Contents)
```

AST · строки 148–267

```
150 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderSymbolExport::WriteSymbolData)
153 Если (Filename.IsEmpty())
155   Завершает вызов без значения
164 Объявляет — bool bDeterministicSymbols = ZipWriter == nullptr && !ShouldGenerateShaderSymbolsInfo(ShaderFormat);
168 Объявляет — uint64 NewSymbolHash = bDeterministicSymbols ? CityHash64(reinterpret_cast<const char*>(Contents.GetData()), Contents.Num()) : 0u;
172 Объявляет — FRWScopeLock ReadLock(SymbolWriteLock, SLT_ReadOnly);
173 Если (ExportedShaders.Contains(Filename))
175   Если (!bDeterministicSymbols)
179     Вызывает DuplicateSymbols.fetch_add(1, std::memory_order_relaxed)
180     Завершает вызов без значения
185   Объявляет — const FSymbolFileInfo* PrevExportedSymbolInfo = ExportedSymbolInfo.Find(Filename);
186   Вызывает check(PrevExportedSymbolInfo)
187   Вызывает check(NewSymbolHash != 0u)
188   Если (NewSymbolHash >= PrevExportedSymbolInfo->Hash)
190     Вызывает DuplicateSymbols.fetch_add(1, std::memory_order_relaxed)
191     Завершает вызов без значения
199 Объявляет — bool bShouldWriteSymbols = ShouldWriteShaderSymbols(ShaderFormat) && Contents.Num();
200 Объявляет — bool bShouldWriteToZip = ZipWriter != nullptr;
202 Объявляет — FRWScopeLock WriteLock(SymbolWriteLock, SLT_Write);
204 Объявляет — bool bAlreadyInSet = false;
205 Вызывает ExportedShaders.Add(Filename, &bAlreadyInSet)
207 Если (bAlreadyInSet)
210   Вызывает DuplicateSymbols.fetch_add(1, std::memory_order_relaxed)
211   Если (!bDeterministicSymbols)
213     Завершает вызов без значения
216   Объявляет — FSymbolFileInfo* PrevExportedSymbolInfo = ExportedSymbolInfo.Find(Filename);
217   Вызывает check(PrevExportedSymbolInfo)
218   Вызывает check(NewSymbolHash != 0u)
219   Если (NewSymbolHash >= PrevExportedSymbolInfo->Hash)
221     Завершает вызов без значения
225   Обновляет TotalSymbolDataBytes операцией -= с PrevExportedSymbolInfo->Size
226   Операция — TotalSymbolData--
229 Если (bDeterministicSymbols)
231   Вызывает ExportedSymbolInfo.Add(Filename, { NewSymbolHash, Contents.Num() })
235 Объявляет — static uint64 LastReport = 0;
236 Обновляет TotalSymbolDataBytes операцией += с Contents.Num()
237 Операция — TotalSymbolData++
239 Если ((TotalSymbolDataBytes - LastReport) >= (64 * 1024 * 1024))
241   Вызывает UE_LOGF(LogShaderSymbolExport, Display, "Shader symbols export size: %.2f MB, count: %llu", double(TotalSymbolDataBytes) / (1024.0 * 1024.0), TotalSymbolData)
243   Записывает в LastReport значение TotalSymbolDataBytes
246 Если (ShouldGenerateShaderSymbolsInfo(ShaderFormat) && !DebugData.IsEmpty())
249   Объявляет — FString FilenameNoExt = FPaths::GetBaseFilename(Filename);
250   Вызывает ShaderInfos.Add({ FilenameNoExt, DebugData })
253 Если (bShouldWriteSymbols && bShouldWriteToZip)
256   Вызывает ZipWriter->AddFile(Filename, Contents, FDateTime::Now())
260 Если (bShouldWriteSymbols && !bShouldWriteToZip)
265   Вызывает WriteFile(Filename, Contents, bDeterministicSymbols)
```

<a id="sym-962597"></a>

## FShaderSymbolExport::WriteFile

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 269 · function

```
void FShaderSymbolExport::WriteFile(const FString & Filename,const TConstArrayView<uint8> & Contents,bool bAllowRetry)
```

AST · строки 269–311

```
271 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderSymbolExport::WriteFile)
272 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
275 Объявляет — const FString OutputPath = ExportPath / Filename;
276 Объявляет — const FString Directory = FPaths::GetPath(OutputPath);
279 Если (!PlatformFile.CreateDirectoryTree(*Directory))
281   Вызывает UE_LOGF(LogShaderSymbolExport, Error, "Failed to create shader symbol directory \"%ls\".", *Directory)
283 Иначе
285   Объявляет — FFileOpenResult FileResult = PlatformFile.OpenWrite(*OutputPath, IPlatformFile::EOpenWriteFlags::None);
287   Объявляет — const int MaxRetries = 10;
288   Объявляет — int Retries = 0;
289   Цикл с условием — while (FileResult.HasError() && bAllowRetry && (Retries++ < MaxRetries))
291     Вызывает FPlatformProcess::Sleep(0.0f)
292     Объявляет — FRWScopeLock WriteLock(SymbolWriteLock, SLT_Write);
293     Записывает в FileResult значение PlatformFile.OpenWrite(*OutputPath, IPlatformFile::EOpenWriteFlags::None)
296   Если (FileResult.HasError())
298     Объявляет — FFileSystemError& Error = FileResult.GetError();
299     Объявляет — FString ErrorMessage = Error.GetMessage();
300     Вызывает UE_LOGF(LogShaderSymbolExport, Error, "Failed to open shader symbols file \"%ls\":", *OutputPath)
301     Вызывает UE_LOGF(LogShaderSymbolExport, Error, "%ls", *ErrorMessage)
302     Завершает вызов без значения
305   Объявляет — TUniquePtr<IFileHandle> File = FileResult.StealValue();
306   Если (!File->Write(Contents.GetData(), Contents.Num()))
308     Вызывает UE_LOGF(LogShaderSymbolExport, Error, "Failed to write shader symbols \"%ls\".", *OutputPath)
```

<a id="sym-962598"></a>

## FShaderSymbolExport::NotifyShaderCompilersShutdown

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 313 · function

```
void FShaderSymbolExport::NotifyShaderCompilersShutdown()
```

AST · строки 313–462

```
316 Вызывает AllTasksDoneEvent->Reset()
317 Если (PendingTaskCount.load(std::memory_order_acquire) > 0)
319   Вызывает AllTasksDoneEvent->Wait()
323 Объявляет — const FString WorkerName = ExportFileName + TEXT("_");
325 Если (ShaderInfos.Num())
327   Если (InfoFilePath.Len())
329     Объявляет — IFileManager& FileManager = IFileManager::Get();
330     Если (bMultiprocessOwner)
335       Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
336       Объявляет — TArray<FString> FilesToMergeIn;
337       Вызывает PlatformFile.FindFiles(FilesToMergeIn, *ExportPath, InfoFileExtension)
338       Вызывает FilesToMergeIn.RemoveAll([&WorkerName](const FString& FileName) { return !FPathViews::GetPathLeaf(FileName).StartsWith(WorkerName); })
343       Перебор — for (const FString& InfoFile : FilesToMergeIn)
345         Объявляет — TUniquePtr<FArchive> Reader = TUniquePtr<FArchive>(FileManager.CreateFileReader(*InfoFile));
346         Если (Reader.IsValid())
348           Объявляет — int64 Size = Reader->TotalSize();
349           Объявляет — TArray<uint8> RawData;
350           Вызывает RawData.AddUninitialized(Size)
351           Вызывает Reader->Serialize(RawData.GetData(), Size)
352           Вызывает Reader->Close()
354           Объявляет — TArray<FString> Lines;
355           Вызывает FString(StringCast<TCHAR>(reinterpret_cast<const ANSICHAR*>(RawData.GetData())).Get()).ParseIntoArrayLines(Lines)
357           Перебор — for (const FString& Line : Lines)
359             Объявляет — int32 Space;
360             Вызывает Line.FindChar(TEXT(' '), Space)
361             Если (Space != INDEX_NONE)
363               Объявляет — FString Filename = Line.Left(Space);
366               Объявляет — bool bAlreadyInSet = false;
367               Вызывает ExportedShaders.Add(Filename, &bAlreadyInSet)
368               Если (bAlreadyInSet)
371                 Операция — DuplicateSymbols++
373               Иначе
375                 Объявляет — FString DebugData = Line.Right(Line.Len() - Space - 1);
376                 Вызывает ShaderInfos.Add({ Filename, DebugData })
381         Вызывает PlatformFile.DeleteFile(*InfoFile)
386     Вызывает ShaderInfos.KeySort([](const FString& A, const FString& B) { return A < B; })
388     Объявляет — TArray<uint8> Output;
389     Перебор — for (TPair<FString, FString> Info : ShaderInfos)
391       Объявляет — auto TmpHash = StringCast<ANSICHAR>(*Info.Key);
392       Объявляет — auto TmpData = StringCast<ANSICHAR>(*Info.Value);
393       Вызывает Output.Append((const uint8*)TmpHash.Get(), TmpHash.Length())
394       Вызывает Output.Add(' ')
395       Вызывает Output.Append((const uint8*)TmpData.Get(), TmpData.Length())
396       Вызывает Output.Add('\n')
399     Объявляет — TUniquePtr<FArchive> Writer = TUniquePtr<FArchive>(FileManager.CreateFileWriter(*InfoFilePath));
400     Если (Writer.IsValid())
402       Вызывает Writer->Serialize(Output.GetData(), Output.Num())
403       Вызывает Writer->Close()
404       Вызывает UE_LOGF(LogShaderSymbolExport, Display, "Wrote %d records into shader symbols info output file \"%ls\".", ShaderInfos.Num(), *InfoFilePath)
405       Объявляет — const uint32 NumDuplicates = DuplicateSymbols.load(std::memory_order_relaxed);
406       Объявляет — const uint32 TotalShaders = ShaderInfos.Num() + NumDuplicates;
407       Вызывает UE_LOGF(LogShaderSymbolExport, Display, "%d total shaders, %d shaders after platform deduplication. %d duplicates (%4.1f%%).", TotalShaders, TotalShaders - NumDuplicates, NumDuplicates, (float)NumDuplicates / TotalShaders * 100.0f)
410     Иначе
412       Вызывает UE_LOGF(LogShaderSymbolExport, Error, "Failed to create shader symbols output file \"%ls\".", *InfoFilePath)
417 Если (ZipWriter && bMultiprocessOwner)
419   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
420   Объявляет — TArray<FString> ZipsToMergeIn;
421   Вызывает PlatformFile.FindFiles(ZipsToMergeIn, *ExportPath, ZipFileExtension)
422   Вызывает ZipsToMergeIn.RemoveAll([&WorkerName](const FString& FileName) { return !FPathViews::GetPathLeaf(FileName).StartsWith(WorkerName); })
427   Ветка препроцессора — #if WITH_EDITOR // FZipArchiveReader is only available in editor
428     Перебор — for (const FString& ZipFile : ZipsToMergeIn)
431       Объявляет — FZipArchiveReader Reader(PlatformFile.OpenRead(*ZipFile));
432       Объявляет — bool bAllValid = false;
433       Если (Reader.IsValid())
435         Записывает в bAllValid значение true
436         Перебор — for (const FString& EmbeddedFileName : Reader.GetFileNames())
438           Объявляет — TArray<uint8> Contents;
439           Если (!Reader.TryReadFile(EmbeddedFileName, Contents))
441             Записывает в bAllValid значение false
442             Переходит к следующей итерации — continue;
444           Вызывает ZipWriter->AddFile(EmbeddedFileName, Contents, FDateTime::Now())
447       Если (!bAllValid)
449         Вызывает UE_LOGF(LogShaderSymbolExport, Error, "Failed to read from CookWorker shader symbols output file \"%ls\". Some shader symbols will be missing.", *ZipFile)
454       Вызывает PlatformFile.DeleteFile(*ZipFile)
456     Ветка препроцессора — #else
457       Вызывает UE_CLOGF(!ZipsToMergeIn.IsEmpty(), LogShaderSymbolExport, Error, "Cannot merge zips from multiprocess instances in %ls; merging is only available in editor.", *ExportPath)
461 Вызывает ZipWriter.Reset()
```

<a id="sym-962599"></a>

## FShaderSymbolExport::NotifyShaderCompilersShutdown::__anon4918e36e0102

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 339 · function

```
FShaderSymbolExport::NotifyShaderCompilersShutdown::__anon4918e36e0102(const FString& FileName)
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [&WorkerName]
340 Возвращает !FPathViews::GetPathLeaf(FileName).StartsWith(WorkerName)
```

<a id="sym-962600"></a>

## FShaderSymbolExport::NotifyShaderCompilersShutdown::__anon4918e36e0202

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 386 · function

```
FShaderSymbolExport::NotifyShaderCompilersShutdown::__anon4918e36e0202(const FString& A, const FString& B)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — []
386 Возвращает A < B
```

<a id="sym-962601"></a>

## FShaderSymbolExport::NotifyShaderCompilersShutdown::__anon4918e36e0302

Source/Developer/ShaderCompilerCommon/Private/ShaderSymbolExport.cpp, строка 423 · function

```
FShaderSymbolExport::NotifyShaderCompilersShutdown::__anon4918e36e0302(const FString& FileName)
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [&WorkerName]
424 Возвращает !FPathViews::GetPathLeaf(FileName).StartsWith(WorkerName)
```

<a id="sym-962602"></a>

## SpirvBuiltinToString

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 5 · function

```
const TCHAR * SpirvBuiltinToString(const SpvBuiltIn BuiltIn)
```

AST · строки 5–85

```
7 Выбор ветви — switch (BuiltIn)
9   Ветка SpvBuiltInPosition
9     Возвращает TEXT("gl_Position")
10   Ветка SpvBuiltInPointSize
10     Возвращает TEXT("gl_PointSize")
11   Ветка SpvBuiltInClipDistance
11     Возвращает TEXT("gl_ClipDistance")
12   Ветка SpvBuiltInCullDistance
12     Возвращает TEXT("gl_CullDistance")
13   Ветка SpvBuiltInVertexId
13     Возвращает TEXT("gl_VertexID")
14   Ветка SpvBuiltInInstanceId
14     Возвращает TEXT("gl_InstanceID")
15   Ветка SpvBuiltInPrimitiveId
15     Возвращает TEXT("gl_PrimitiveID")
16   Ветка SpvBuiltInInvocationId
16     Возвращает TEXT("gl_InvocationID")
17   Ветка SpvBuiltInLayer
17     Возвращает TEXT("gl_Layer")
18   Ветка SpvBuiltInViewportIndex
18     Возвращает TEXT("gl_ViewportIndex")
19   Ветка SpvBuiltInTessLevelOuter
19     Возвращает TEXT("gl_TessLevelOuter")
20   Ветка SpvBuiltInTessLevelInner
20     Возвращает TEXT("gl_TessLevelInner")
21   Ветка SpvBuiltInTessCoord
21     Возвращает TEXT("gl_TessCoord")
22   Ветка SpvBuiltInPatchVertices
22     Возвращает TEXT("gl_PatchVertices")
23   Ветка SpvBuiltInFragCoord
23     Возвращает TEXT("gl_FragCoord")
24   Ветка SpvBuiltInPointCoord
24     Возвращает TEXT("gl_PointCoord")
25   Ветка SpvBuiltInFrontFacing
25     Возвращает TEXT("gl_FrontFacing")
26   Ветка SpvBuiltInSampleId
26     Возвращает TEXT("gl_SampleID")
27   Ветка SpvBuiltInSamplePosition
27     Возвращает TEXT("gl_SamplePosition")
28   Ветка SpvBuiltInSampleMask
28     Возвращает TEXT("gl_SampleMask")
29   Ветка SpvBuiltInFragDepth
29     Возвращает TEXT("gl_FragDepth")
30   Ветка SpvBuiltInHelperInvocation
30     Возвращает TEXT("gl_HelperInvocation")
31   Ветка SpvBuiltInNumWorkgroups
31     Возвращает TEXT("gl_NumWorkgroups")
32   Ветка SpvBuiltInWorkgroupSize
32     Возвращает TEXT("gl_WorkgroupSize")
33   Ветка SpvBuiltInWorkgroupId
33     Возвращает TEXT("gl_WorkgroupID")
34   Ветка SpvBuiltInLocalInvocationId
34     Возвращает TEXT("gl_LocalInvocationID")
35   Ветка SpvBuiltInGlobalInvocationId
35     Возвращает TEXT("gl_GlobalInvocationID")
36   Ветка SpvBuiltInLocalInvocationIndex
36     Возвращает TEXT("gl_LocalInvocationIndex")
37   Ветка SpvBuiltInWorkDim
37     Возвращает TEXT("gl_WorkDim")
38   Ветка SpvBuiltInGlobalSize
38     Возвращает TEXT("gl_GlobalSize")
39   Ветка SpvBuiltInEnqueuedWorkgroupSize
39     Возвращает TEXT("gl_EnqueuedWorkgroupSize")
40   Ветка SpvBuiltInGlobalOffset
40     Возвращает TEXT("gl_GlobalOffset")
41   Ветка SpvBuiltInGlobalLinearId
41     Возвращает TEXT("gl_GlobalLinearID")
42   Ветка SpvBuiltInSubgroupSize
42     Возвращает TEXT("gl_SubgroupSize")
43   Ветка SpvBuiltInSubgroupMaxSize
43     Возвращает TEXT("gl_SubgroupMaxSize")
44   Ветка SpvBuiltInNumSubgroups
44     Возвращает TEXT("gl_NumSubgroups")
45   Ветка SpvBuiltInNumEnqueuedSubgroups
45     Возвращает TEXT("gl_NumEnqueuedSubgroups")
46   Ветка SpvBuiltInSubgroupId
46     Возвращает TEXT("gl_SubgroupID")
47   Ветка SpvBuiltInSubgroupLocalInvocationId
47     Возвращает TEXT("gl_SubgroupLocalInvocationID")
48   Ветка SpvBuiltInVertexIndex
48     Возвращает TEXT("gl_VertexIndex")
49   Ветка SpvBuiltInInstanceIndex
49     Возвращает TEXT("gl_InstanceIndex")
50   Ветка SpvBuiltInSubgroupEqMask
50     Возвращает TEXT("gl_SubgroupEqMask")
51   Ветка SpvBuiltInSubgroupGeMask
51     Возвращает TEXT("gl_SubgroupGeMask")
52   Ветка SpvBuiltInSubgroupGtMask
52     Возвращает TEXT("gl_SubgroupGtMask")
53   Ветка SpvBuiltInSubgroupLeMask
53     Возвращает TEXT("gl_SubgroupLeMask")
54   Ветка SpvBuiltInSubgroupLtMask
54     Возвращает TEXT("gl_SubgroupLtMask")
55   Ветка SpvBuiltInBaseVertex
55     Возвращает TEXT("gl_BaseVertex")
56   Ветка SpvBuiltInBaseInstance
56     Возвращает TEXT("gl_BaseInstance")
57   Ветка SpvBuiltInDrawIndex
57     Возвращает TEXT("gl_DrawIndex")
58   Ветка SpvBuiltInDeviceIndex
58     Возвращает TEXT("gl_DeviceIndex")
59   Ветка SpvBuiltInViewIndex
59     Возвращает TEXT("gl_ViewIndex")
62   Ветка SpvBuiltInLaunchIdKHR
62     Возвращает TEXT("gl_LaunchIDEXT")
63   Ветка SpvBuiltInLaunchSizeKHR
63     Возвращает TEXT("gl_LaunchSizeEXT")
64   Ветка SpvBuiltInInstanceCustomIndexKHR
64     Возвращает TEXT("gl_InstanceCustomIndexEXT")
65   Ветка SpvBuiltInRayGeometryIndexKHR
65     Возвращает TEXT("gl_GeometryIndexEXT")
66   Ветка SpvBuiltInWorldRayOriginKHR
66     Возвращает TEXT("gl_WorldRayOriginEXT")
67   Ветка SpvBuiltInWorldRayDirectionKHR
67     Возвращает TEXT("gl_WorldRayDirectionEXT")
68   Ветка SpvBuiltInObjectRayOriginKHR
68     Возвращает TEXT("gl_ObjectRayOriginEXT")
69   Ветка SpvBuiltInObjectRayDirectionKHR
69     Возвращает TEXT("gl_ObjectRayDirectionEXT")
70   Ветка SpvBuiltInRayTminKHR
70     Возвращает TEXT("gl_RayTminEXT")
71   Ветка SpvBuiltInRayTmaxKHR
71     Возвращает TEXT("gl_RayTmaxEXT")
72   Ветка SpvBuiltInIncomingRayFlagsKHR
72     Возвращает TEXT("gl_IncomingRayFlagsEXT")
73   Ветка SpvBuiltInHitKindKHR
73     Возвращает TEXT("gl_HitKindEXT")
74   Ветка SpvBuiltInObjectToWorldKHR
74     Возвращает TEXT("gl_ObjectToWorldEXT")
75   Ветка SpvBuiltInWorldToObjectKHR
75     Возвращает TEXT("gl_WorldToObjectEXT")
78   Ветка SpvBuiltInPrimitiveIndicesNV
78     Возвращает TEXT("gl_PrimitiveIndicesNV")
79   Ветка SpvBuiltInPrimitiveCountNV
79     Возвращает TEXT("gl_PrimitiveCountNV")
82   Ветка SpvBuiltInPrimitiveTriangleIndicesEXT
82     Возвращает TEXT("gl_PrimitiveTriangleIndicesEXT")
84 Возвращает nullptr
```

<a id="sym-962603"></a>

## FindOffsetToFirstSpirvEntryPoint

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 87 · function

```
int32 FindOffsetToFirstSpirvEntryPoint(const FSpirv & Spirv)
```

AST · строки 87–106

```
90 Цикл — for (FSpirvConstIterator Iter = Spirv.begin(); Iter != Spirv.end(); ++Iter)
92   Выбор ветви — switch (Iter.Opcode())
94     Ветка SpvOpEntryPoint
98       Объявляет — const ANSICHAR* Name = Iter.OperandAsString(3);
100       Возвращает (int32)Spirv.GetWordOffset(Iter, 3)
105 Возвращает -1
```

<a id="sym-962604"></a>

## FindOffsetToSpirvEntryPoint

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 108 · function

```
void FindOffsetToSpirvEntryPoint(const FSpirv & Spirv,const ANSICHAR * EntryPointName,uint32 & OutWordOffsetToEntryPoint,uint32 & OutWordOffsetToMainName)
```

AST · строки 108–152

```
111 Цикл — for (FSpirvConstIterator Iter = Spirv.begin(); Iter != Spirv.end(); ++Iter)
113   Выбор ветви — switch (Iter.Opcode())
115     Ветка SpvOpEntryPoint
119       Объявляет — const ANSICHAR* Name = Iter.OperandAsString(3);
120       Если (FCStringAnsi::Strcmp(Name, EntryPointName) == 0)
123         Вызывает check(OutWordOffsetToEntryPoint == 0)
124         Записывает в OutWordOffsetToEntryPoint значение Spirv.GetWordOffset(Iter, 3)
127       Выходит из ближайшего цикла или switch — break;
129     Ветка SpvOpName
131       Объявляет — const ANSICHAR* Name = Iter.OperandAsString(2);
132       Если (FCStringAnsi::Strcmp(Name, EntryPointName) == 0)
135         Вызывает check(OutWordOffsetToMainName == 0)
136         Записывает в OutWordOffsetToMainName значение Spirv.GetWordOffset(Iter, 2)
139       Выходит из ближайшего цикла или switch — break;
141     Ветка SpvOpDecorate
142     Ветка SpvOpMemberDecorate
143     Ветка SpvOpFunction
148       Завершает вызов без значения
```

<a id="sym-962605"></a>

## RenameFixedSizeSpirvString

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 156 · function

```
void RenameFixedSizeSpirvString(FSpirv & Spirv,uint32 WordOffsetToString,uint32 CRC)
```

AST · строки 156–162

```
158 Объявляет — char* TargetString = reinterpret_cast<char*>(Spirv.Data.GetData() + WordOffsetToString);
159 Вызывает check(!FCStringAnsi::Strcmp(TargetString, GSpirvPlaceholderEntryPointName))
160 Объявляет — const uint32 SpirvByteSize = static_cast<uint32>(Spirv.GetByteSize());
161 Вызывает FCStringAnsi::Sprintf(TargetString, "main_%0.8x_%0.8x", SpirvByteSize, CRC)
```

<a id="sym-962606"></a>

## FindSpirvEntryPoint

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 165 · function

```
const ANSICHAR * FindSpirvEntryPoint(const FSpirv & Spirv)
```

AST · строки 165–173

```
167 Объявляет — int32 OffsetToEntryPoint = FindOffsetToFirstSpirvEntryPoint(Spirv);
168 Если (OffsetToEntryPoint == -1)
170   Возвращает nullptr
172 Возвращает reinterpret_cast<const ANSICHAR*>(Spirv.Data.GetData() + OffsetToEntryPoint)
```

<a id="sym-962607"></a>

## PatchSpirvEntryPointWithCRC

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 175 · function

```
const ANSICHAR * PatchSpirvEntryPointWithCRC(FSpirv & Spirv,uint32 & OutCRC)
```

AST · строки 175–190

```
178 Объявляет — uint32 OffsetToEntryPoint = 0, OffsetToMainName = 0;
179 Вызывает FindOffsetToSpirvEntryPoint(Spirv, GSpirvPlaceholderEntryPointName, OffsetToEntryPoint, OffsetToMainName)
180 Записывает в OutCRC значение FCrc::MemCrc32(Spirv.GetByteData(), Spirv.GetByteSize())
183 Вызывает RenameFixedSizeSpirvString(Spirv, OffsetToEntryPoint, OutCRC)
184 Если (OffsetToMainName != 0)
186   Вызывает RenameFixedSizeSpirvString(Spirv, OffsetToMainName, OutCRC)
189 Возвращает reinterpret_cast<const ANSICHAR*>(Spirv.Data.GetData() + OffsetToEntryPoint)
```

<a id="sym-962608"></a>

## ParseSpirvVariableIDs

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 199 · function

```
void ParseSpirvVariableIDs(const FSpirv & Spirv,SpvStorageClass StorageClass,TArray<FSpirvVariableIdAndName> & OutVariables)
```

AST · строки 199–223

```
201 Цикл — for (FSpirvConstIterator Iter = Spirv.begin(); Iter != Spirv.end(); ++Iter)
203   Выбор ветви — switch (Iter.Opcode())
205     Ветка SpvOpVariable
207       Объявляет — const SpvStorageClass VariableStorageClass = Iter.OperandAs<SpvStorageClass>(3);
208       Если (VariableStorageClass == StorageClass)
210         Объявляет — const uint32 VariableID = Iter.Operand(2);
211         Вызывает OutVariables.Add({ VariableID, nullptr })
214       Выходит из ближайшего цикла или switch — break;
216     Ветка SpvOpFunction
219       Завершает вызов без значения
```

<a id="sym-962609"></a>

## ParseSpirvVariableNames

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 225 · function

```
void ParseSpirvVariableNames(const FSpirv & Spirv,TArray<FSpirvVariableIdAndName> & InOutVariables)
```

AST · строки 225–273

```
227 Цикл — for (FSpirvConstIterator Iter = Spirv.begin(); Iter != Spirv.end(); ++Iter)
229   Выбор ветви — switch (Iter.Opcode())
231     Ветка SpvOpName
234       Объявляет — const uint32 Target = Iter.Operand(1);
235       Перебор — for (FSpirvVariableIdAndName& Variable : InOutVariables)
237         Если (Variable.Id == Target)
239           Записывает в Variable.AnsiName значение Iter.OperandAsString(2)
240           Выходит из ближайшего цикла или switch — break;
244       Выходит из ближайшего цикла или switch — break;
246     Ветка SpvOpDecorate
249       Объявляет — const SpvDecoration Decoration = Iter.OperandAs<SpvDecoration>(2);
250       Если (Decoration == SpvDecorationBuiltIn)
252         Объявляет — const uint32 Target = Iter.Operand(1);
253         Перебор — for (FSpirvVariableIdAndName& Variable : InOutVariables)
255           Если (Variable.Id == Target)
257             Объявляет — const SpvBuiltIn BuiltIn = Iter.OperandAs<SpvBuiltIn>(3);
258             Записывает в Variable.WideName значение SpirvBuiltinToString(BuiltIn)
259             Выходит из ближайшего цикла или switch — break;
264       Выходит из ближайшего цикла или switch — break;
266     Ветка SpvOpFunction
269       Завершает вызов без значения
```

<a id="sym-962610"></a>

## SanitizeSpirvName

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 276 · function

```
FString SanitizeSpirvName(const ANSICHAR * Name)
```

AST · строки 276–287

```
278 Объявляет — FString NameStr = ANSI_TO_TCHAR(Name);
279 Перебор — for (TCHAR& Chr : NameStr)
281   Если (Chr == TEXT('.'))
283     Записывает в Chr значение TEXT('_')
286 Возвращает NameStr
```

<a id="sym-962611"></a>

## ParseSpirvGlobalVariables

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 289 · function

```
void ParseSpirvGlobalVariables(const FSpirv & Spirv,SpvStorageClass StorageClass,TArray<FString> & OutVariableNames)
```

AST · строки 289–319

```
291 Вызывает checkf(StorageClass != SpvStorageClassFunction, TEXT("StorageClass must not be SpvStorageClassFunction"))
294 Объявляет — TArray<FSpirvVariableIdAndName> IntermediateVariables;
295 Вызывает ParseSpirvVariableIDs(Spirv, StorageClass, IntermediateVariables)
298 Вызывает ParseSpirvVariableNames(Spirv, IntermediateVariables)
301 Вызывает OutVariableNames.Reserve(IntermediateVariables.Num())
302 Перебор — for (const FSpirvVariableIdAndName& Variable : IntermediateVariables)
304   Если (const ANSICHAR* AnsiName = Variable.AnsiName)
307     Вызывает OutVariableNames.Add(SanitizeSpirvName(AnsiName))
309   Иначе
309     Если (const TCHAR* WideName = Variable.WideName)
312       Вызывает OutVariableNames.Add(WideName)
314     Иначе
316       Вызывает checkf(0, TEXT("FSpirvVariableIdAndName entry with invalid name fields (ID = %u)"), Variable.Id)
```

<a id="sym-962612"></a>

## ParseSpirvStructureMembers

Source/Developer/ShaderCompilerCommon/Private/SpirvCommon.cpp, строка 322 · function

```
TArray<FSpirvStructureMemberData> ParseSpirvStructureMembers(const FSpirv & Spirv,FAnsiStringView StructureName)
```

AST · строки 322–447

```
324 Объявляет — uint32_t StructureId = MAX_uint32;
326 Объявляет — TArray<FSpirvStructureMemberData> Members;
328 Объявляет — TMap<uint32, uint32> TypeSizes;
330 Объявляет — bool bReachedBody = false;
331 Цикл — for (FSpirvConstIterator Iter = Spirv.begin(); Iter != Spirv.end() && !bReachedBody; ++Iter)
333   Выбор ветви — switch (Iter.Opcode())
337     Ветка SpvOpName
343       Если (StructureId == MAX_uint32)
345         Объявляет — FAnsiStringView NameStr = FAnsiStringView(Iter.OperandAsString(2));
346         Если (NameStr.EndsWith(StructureName))
348           Записывает в StructureId значение Iter.Operand(1)
352       Выходит из ближайшего цикла или switch — break;
356     Ветка SpvOpMemberName
363       Если (Iter.Operand(1) == StructureId)
365         Объявляет — const uint32_t Index = Iter.Operand(2);
366         Если (Index >= (uint32)Members.Num())
368           Вызывает Members.SetNum(Index + 1)
370         Записывает в Members[Index].Name значение FString(Iter.OperandAsString(3))
372       Выходит из ближайшего цикла или switch — break;
376     Ветка SpvOpMemberDecorate
384       Если (Iter.Operand(1) == StructureId)
386         Если (Iter.Operand(3) == SpvDecorationOffset)
388           Объявляет — const uint32_t Index = Iter.Operand(2);
389           Записывает в Members[Index].Offset значение Iter.Operand(4)
392       Выходит из ближайшего цикла или switch — break;
395     Ветка SpvOpTypeInt
396     Ветка SpvOpTypeFloat
403       Вызывает TypeSizes.Add(Iter.Operand(1), Iter.Operand(2) / 8)
404       Выходит из ближайшего цикла или switch — break;
407     Ветка SpvOpTypeVector
414       Если (TypeSizes.Contains(Iter.Operand(1)))
416         Объявляет — const uint32 ComponentSize = TypeSizes[Iter.Operand(2)];
417         Вызывает TypeSizes.Add(Iter.Operand(1), Iter.Operand(3) * ComponentSize)
419       Выходит из ближайшего цикла или switch — break;
422     Ветка SpvOpTypeStruct
428       Если (Iter.Operand(1) == StructureId)
430         Объявляет — const uint32 OperandStartIndex = 2;
431         Цикл — for (uint32 OperandIndex = OperandStartIndex; OperandIndex < Iter.WordCount(); ++OperandIndex)
433           Записывает в Members[OperandIndex - OperandStartIndex].Size значение TypeSizes[Iter.Operand(OperandIndex)]
436       Выходит из ближайшего цикла или switch — break;
440     Ветка SpvOpFunction
441       Записывает в bReachedBody значение true
442       Выходит из ближайшего цикла или switch — break;
446 Возвращает Members
```

<a id="sym-962613"></a>

## FSpirvReflectBindings::AddDescriptorBinding

Source/Developer/ShaderCompilerCommon/Private/SpirvReflectCommon.cpp, строка 5 · function

```
void FSpirvReflectBindings::AddDescriptorBinding(SpvReflectDescriptorBinding * InBinding)
```

AST · строки 5–118

```
7 Вызывает check(InBinding != nullptr)
8 Выбор ветви — switch (InBinding->resource_type)
10   Ветка SPV_REFLECT_RESOURCE_FLAG_SAMPLER
12     Вызывает check(InBinding->descriptor_type == SPV_REFLECT_DESCRIPTOR_TYPE_SAMPLER)
13     Если (InBinding->accessed)
15       Вызывает Samplers.Add(InBinding)
17     Выходит из ближайшего цикла или switch — break;
19   Ветка SPV_REFLECT_RESOURCE_FLAG_CBV
21     Вызывает check(InBinding->descriptor_type == SPV_REFLECT_DESCRIPTOR_TYPE_UNIFORM_BUFFER)
22     Если (InBinding->accessed)
24       Вызывает UniformBuffers.Add(InBinding)
26     Выходит из ближайшего цикла или switch — break;
28   Ветка SPV_REFLECT_RESOURCE_FLAG_SRV
30     Выбор ветви — switch (InBinding->descriptor_type)
40       Ветка SPV_REFLECT_DESCRIPTOR_TYPE_SAMPLED_IMAGE
41         Если (InBinding->accessed)
43           Вызывает TextureSRVs.Add(InBinding)
45         Выходит из ближайшего цикла или switch — break;
47       Ветка SPV_REFLECT_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
48         Если (InBinding->accessed)
50           Вызывает TBufferSRVs.Add(InBinding)
52         Выходит из ближайшего цикла или switch — break;
54       Ветка SPV_REFLECT_DESCRIPTOR_TYPE_STORAGE_BUFFER
55         Если (InBinding->accessed)
57           Вызывает SBufferSRVs.Add(InBinding)
59         Выходит из ближайшего цикла или switch — break;
61       Ветка SPV_REFLECT_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
62         Если (InBinding->accessed)
64           Вызывает AccelerationStructures.Add(InBinding)
66         Выходит из ближайшего цикла или switch — break;
68       Ветка default
70         Выходит из ближайшего цикла или switch — break;
72     Выходит из ближайшего цикла или switch — break;
74   Ветка SPV_REFLECT_RESOURCE_FLAG_UAV
75     Если (InBinding->uav_counter_binding)
77       Вызывает AtomicCounters.Add(InBinding->uav_counter_binding)
80     Выбор ветви — switch (InBinding->descriptor_type)
82       Ветка SPV_REFLECT_DESCRIPTOR_TYPE_STORAGE_IMAGE
83         Вызывает TextureUAVs.Add(InBinding)
84         Выходит из ближайшего цикла или switch — break;
86       Ветка SPV_REFLECT_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
87         Вызывает TBufferUAVs.Add(InBinding)
88         Выходит из ближайшего цикла или switch — break;
90       Ветка SPV_REFLECT_DESCRIPTOR_TYPE_STORAGE_BUFFER
91         Если (!AtomicCounters.Contains(InBinding) || InBinding->accessed)
93           Вызывает SBufferUAVs.Add(InBinding)
95         Выходит из ближайшего цикла или switch — break;
97       Ветка default
98         Выходит из ближайшего цикла или switch — break;
100     Выходит из ближайшего цикла или switch — break;
102   Ветка default
104     Выбор ветви — switch (InBinding->descriptor_type)
106       Ветка SPV_REFLECT_DESCRIPTOR_TYPE_INPUT_ATTACHMENT
107         Если (InBinding->accessed)
109           Вызывает InputAttachments.Add(InBinding)
111         Выходит из ближайшего цикла или switch — break;
113       Ветка default
114         Выходит из ближайшего цикла или switch — break;
116     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962614"></a>

## FSpirvReflectBindings::GatherDescriptorBindings

Source/Developer/ShaderCompilerCommon/Private/SpirvReflectCommon.cpp, строка 120 · function

```
void FSpirvReflectBindings::GatherDescriptorBindings(const spv_reflect::ShaderModule & SpirvReflection)
```

AST · строки 120–141

```
123 Объявляет — uint32 NumBindings = 0;
124 Объявляет — SpvReflectResult SpvResult = SpirvReflection.EnumerateDescriptorBindings(&NumBindings, nullptr);
125 Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
127 Если (NumBindings > 0)
129   Объявляет — TArray<SpvReflectDescriptorBinding*> Bindings;
130   Вызывает Bindings.SetNum(NumBindings)
131   Записывает в SpvResult значение SpirvReflection.EnumerateDescriptorBindings(&NumBindings, Bindings.GetData())
132   Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
136   Перебор — for (SpvReflectDescriptorBinding* BindingEntry : Bindings)
138     Вызывает AddDescriptorBinding(BindingEntry)
```

<a id="sym-962615"></a>

## FSpirvReflectBindings::GatherInputAttributes

Source/Developer/ShaderCompilerCommon/Private/SpirvReflectCommon.cpp, строка 143 · function

```
void FSpirvReflectBindings::GatherInputAttributes(const spv_reflect::ShaderModule & SpirvReflection)
```

AST · строки 143–156

```
146 Объявляет — uint32 NumInputAttributes = 0;
147 Объявляет — SpvReflectResult SpvResult = SpirvReflection.EnumerateEntryPointInputVariables(SpirvReflection.GetEntryPointName(), &NumInputAttributes, nullptr);
148 Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
150 Если (NumInputAttributes > 0)
152   Вызывает InputAttributes.SetNum(NumInputAttributes)
153   Записывает в SpvResult значение SpirvReflection.EnumerateEntryPointInputVariables(SpirvReflection.GetEntryPointName(), &NumInputAttributes, InputAttributes.GetData())
154   Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
```

<a id="sym-962616"></a>

## FSpirvReflectBindings::GatherOutputAttributes

Source/Developer/ShaderCompilerCommon/Private/SpirvReflectCommon.cpp, строка 158 · function

```
void FSpirvReflectBindings::GatherOutputAttributes(const spv_reflect::ShaderModule & SpirvReflection)
```

AST · строки 158–171

```
161 Объявляет — uint32 NumOutputAttributes = 0;
162 Объявляет — SpvReflectResult SpvResult = SpirvReflection.EnumerateEntryPointOutputVariables(SpirvReflection.GetEntryPointName(), &NumOutputAttributes, nullptr);
163 Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
165 Если (NumOutputAttributes > 0)
167   Вызывает OutputAttributes.SetNum(NumOutputAttributes)
168   Записывает в SpvResult значение SpirvReflection.EnumerateEntryPointOutputVariables(SpirvReflection.GetEntryPointName(), &NumOutputAttributes, OutputAttributes.GetData())
169   Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
```

<a id="sym-962617"></a>

## FSpirvReflectBindings::GatherPushConstants

Source/Developer/ShaderCompilerCommon/Private/SpirvReflectCommon.cpp, строка 173 · function

```
void FSpirvReflectBindings::GatherPushConstants(const spv_reflect::ShaderModule & SpirvReflection)
```

AST · строки 173–197

```
176 Объявляет — uint32 NumVariables = 0;
177 Объявляет — SpvReflectResult SpvResult = SpirvReflection.EnumerateEntryPointInterfaceVariables(SpirvReflection.GetEntryPointName(), &NumVariables, nullptr);
178 Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
180 Если (NumVariables > 0)
182   Объявляет — TArray<SpvReflectInterfaceVariable*> AllVariables;
183   Вызывает AllVariables.SetNum(NumVariables)
185   Записывает в SpvResult значение SpirvReflection.EnumerateEntryPointInterfaceVariables(SpirvReflection.GetEntryPointName(), &NumVariables, AllVariables.GetData())
186   Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
189   Перебор — for (SpvReflectInterfaceVariable* Variable : AllVariables)
191     Если (Variable && Variable->storage_class == SpvStorageClassPushConstant)
193       Вызывает PushConstants.Emplace(Variable)
```

<a id="sym-962618"></a>

## ParseSemanticIndex

Source/Developer/ShaderCompilerCommon/Private/SpirvReflectCommon.cpp, строка 200 · function

```
bool ParseSemanticIndex(const ANSICHAR * InName,int32 & OutSemanticIndex)
```

AST · строки 200–226

```
202 Если (!InName)
204   Возвращает false
207 Цикл — for (int32 NameLen = FCStringAnsi::Strlen(InName), Index = NameLen; Index > 0; --Index)
209   Если (!FChar::IsDigit(InName[Index - 1]))
211     Если (Index == NameLen)
214       Возвращает false
216     Иначе
219       Записывает в OutSemanticIndex значение FCStringAnsi::Atoi(InName + Index)
220       Возвращает true
225 Возвращает false
```

<a id="sym-962619"></a>

## FSpirvReflectBindings::AssignInputAttributeLocationsBySemanticIndex

Source/Developer/ShaderCompilerCommon/Private/SpirvReflectCommon.cpp, строка 228 · function

```
void FSpirvReflectBindings::AssignInputAttributeLocationsBySemanticIndex(spv_reflect::ShaderModule & SpirvReflection,const ANSICHAR * SemanticName)
```

AST · строки 228–242

```
230 Объявляет — const int32 SemanticNameLen = FCStringAnsi::Strlen(SemanticName);
231 Перебор — for (SpvReflectInterfaceVariable* InterfaceVar : InputAttributes)
233   Если (InterfaceVar->built_in == -1 && InterfaceVar->name && FCStringAnsi::Strncmp(InterfaceVar->name, SemanticName, SemanticNameLen) == 0)
235     Объявляет — int32 Location = 0;
236     Если (ParseSemanticIndex(InterfaceVar->name, Location))
238       Вызывает SpirvReflection.ChangeInputVariableLocation(InterfaceVar, static_cast<uint32>(Location))
```

<a id="sym-962620"></a>

## CrossCompiler::GetCrossCompilerLock

Source/Developer/ShaderCompilerCommon/Public/CrossCompiler.h, строка 12 · prototype

```
FCriticalSection * CrossCompiler::GetCrossCompilerLock()
```

[Разбор связанной реализации](symbols-0962.md#sym-961983)

<a id="sym-962621"></a>

## DumpDebugBlobDetail

Source/Developer/ShaderCompilerCommon/Public/DXCUtils.inl, строка 13 · function

```
void DumpDebugBlobDetail(IDxcBlob * Blob,const TCHAR * BlobName)
```

AST · строки 13–80

```
18 Вызывает check(BlobName != nullptr)
20 Если (!FPlatformMisc::IsDebuggerPresent())
22   Завершает вызов без значения
25 Если (Blob == nullptr)
27   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Blob %s is NULL\n"), BlobName)
28   Завершает вызов без значения
31 Ветка препроцессора — #if DXCUTILS_HAS_DXCCREATEINSTANCE
32   Объявляет — TRefCountPtr<IDxcContainerReflection> Reflection;
33   Вызывает DxcCreateInstance(CLSID_DxcContainerReflection, __uuidof(IDxcContainerReflection), (void**)Reflection.GetInitReference())
35 Если (!Reflection.IsValid())
37   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Can't show debug detail for Blob %s - Failed to create IDxcContainerReflection\n"), BlobName)
38   Завершает вызов без значения
41 Вызывает Reflection->Load(Blob)
43 Объявляет — UINT32 PartCount = 0;
44 Вызывает Reflection->GetPartCount(&PartCount)
46 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Blob %s : %d parts, %d total bytes\n"), BlobName, PartCount, Blob->GetBufferSize())
47 Цикл — for (UINT32 PartIndex = 0; PartIndex < PartCount; PartIndex++)
49   Объявляет — UINT32 PartKind;
50   Вызывает Reflection->GetPartKind(PartIndex, &PartKind)
52   Объявляет — const TCHAR* BlobDescription;
53   Выбор ветви — switch (PartKind)
55     Ветка DXC_FOURCC('D', 'X', 'B', 'C')
55       Записывает в BlobDescription значение TEXT("Container (back-compat)")
55       Выходит из ближайшего цикла или switch — break;
56     Ветка DXC_FOURCC('R', 'D', 'E', 'F')
56       Записывает в BlobDescription значение TEXT("ResourceDef")
56       Выходит из ближайшего цикла или switch — break;
57     Ветка DXC_FOURCC('I', 'S', 'G', '1')
57       Записывает в BlobDescription значение TEXT("InputSignature")
57       Выходит из ближайшего цикла или switch — break;
58     Ветка DXC_FOURCC('O', 'S', 'G', '1')
58       Записывает в BlobDescription значение TEXT("OutputSignature")
58       Выходит из ближайшего цикла или switch — break;
59     Ветка DXC_FOURCC('P', 'S', 'G', '1')
59       Записывает в BlobDescription значение TEXT("PatchConstantSignature")
59       Выходит из ближайшего цикла или switch — break;
60     Ветка DXC_FOURCC('S', 'T', 'A', 'T')
60       Записывает в BlobDescription значение TEXT("ShaderStatistics")
60       Выходит из ближайшего цикла или switch — break;
61     Ветка DXC_FOURCC('I', 'L', 'D', 'B')
61       Записывает в BlobDescription значение TEXT("ShaderDebugInfoDXIL")
61       Выходит из ближайшего цикла или switch — break;
62     Ветка DXC_FOURCC('I', 'L', 'D', 'N')
62       Записывает в BlobDescription значение TEXT("ShaderDebugName")
62       Выходит из ближайшего цикла или switch — break;
63     Ветка DXC_FOURCC('S', 'F', 'I', '0')
63       Записывает в BlobDescription значение TEXT("FeatureInfo")
63       Выходит из ближайшего цикла или switch — break;
64     Ветка DXC_FOURCC('U', 'S', 'E', 'R')
64       Записывает в BlobDescription значение TEXT("UserInfo")
64       Выходит из ближайшего цикла или switch — break;
65     Ветка DXC_FOURCC('P', 'R', 'I', 'V')
65       Записывает в BlobDescription значение TEXT("PrivateData")
65       Выходит из ближайшего цикла или switch — break;
66     Ветка DXC_FOURCC('R', 'T', 'S', '0')
66       Записывает в BlobDescription значение TEXT("RootSignature")
66       Выходит из ближайшего цикла или switch — break;
67     Ветка DXC_FOURCC('D', 'X', 'I', 'L')
67       Записывает в BlobDescription значение TEXT("DXIL")
67       Выходит из ближайшего цикла или switch — break;
68     Ветка DXC_FOURCC('P', 'S', 'V', '0')
68       Записывает в BlobDescription значение TEXT("PipelineStateValidation")
68       Выходит из ближайшего цикла или switch — break;
69     Ветка DXC_FOURCC('R', 'D', 'A', 'T')
69       Записывает в BlobDescription значение TEXT("RuntimeData")
69       Выходит из ближайшего цикла или switch — break;
70     Ветка DXC_FOURCC('H', 'A', 'S', 'H')
70       Записывает в BlobDescription значение TEXT("ShaderHash")
70       Выходит из ближайшего цикла или switch — break;
71     Ветка default
71       Записывает в BlobDescription значение TEXT("(unknown)")
71       Выходит из ближайшего цикла или switch — break;
74   Объявляет — TRefCountPtr<IDxcBlob> PartBlob;
75   Вызывает Reflection->GetPartContent(PartIndex, PartBlob.GetInitReference())
77   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("\t[%4d] %c%c%c%c (%s) %d bytes\n"), PartIndex, (PartKind & 0xFF), (PartKind >> 8) & 0xFF, (PartKind >> 16) & 0xFF, (PartKind >> 24) & 0xFF, BlobDescription, PartBlob->GetBufferSize())
79 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("\n\n"))
```

<a id="sym-962622"></a>

## RetrieveDebugNameAndBlob

Source/Developer/ShaderCompilerCommon/Public/DXCUtils.inl, строка 82 · function

```
HRESULT RetrieveDebugNameAndBlob(TRefCountPtr<IDxcResult> & CompileResult,FString & OutDebugBlobName,IDxcBlob ** OutDebugBlob,DxcShaderHash & ShaderHash)
```

AST · строки 82–116

```
84 Вызывает check(CompileResult->HasOutput(DXC_OUT_SHADER_HASH))
86 Объявляет — TRefCountPtr<IDxcBlob> HashBlob;
87 Объявляет — TRefCountPtr<IDxcBlobUtf16> OutputNameUnused;
89 Объявляет — HRESULT HashResult = CompileResult->GetOutput(DXC_OUT_SHADER_HASH, __uuidof(IDxcBlob), (void**)HashBlob.GetInitReference(), OutputNameUnused.GetInitReference());
90 Вызывает check(SUCCEEDED(HashResult))
91 Вызывает check(HashBlob->GetBufferSize() == sizeof(DxcShaderHash))
92 Записывает в ShaderHash значение *reinterpret_cast<DxcShaderHash*>(HashBlob->GetBufferPointer())
95 Объявляет — HRESULT Result = S_OK;
96 Если (OutDebugBlob && CompileResult->HasOutput(DXC_OUT_PDB))
99   Объявляет — TRefCountPtr<IDxcBlobUtf16> DebugBlobName;
100   Записывает в Result значение CompileResult->GetOutput(DXC_OUT_PDB, __uuidof(IDxcBlob), (void**)OutDebugBlob, DebugBlobName.GetInitReference())
101   Если (SUCCEEDED(Result))
103     Записывает в OutDebugBlobName значение DebugBlobName->GetStringPointer()
106 Иначе
110   Объявляет — TStringBuilder<128> PdbNameBuilder;
111   Вызывает UE::String::BytesToHex(TConstArrayView<uint8>(ShaderHash.HashDigest, sizeof(ShaderHash.HashDigest)), PdbNameBuilder)
112   Операция — PdbNameBuilder << TEXT(".pdb")
113   Записывает в OutDebugBlobName значение PdbNameBuilder.ToString()
115 Возвращает Result
```

<a id="sym-962623"></a>

## FDllHandle::FDllHandle

Source/Developer/ShaderCompilerCommon/Public/DXCWrapper.h, строка 17 · prototype

```
FDllHandle::FDllHandle(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-0962.md#sym-961986)

<a id="sym-962624"></a>

## FDllHandle::~FDllHandle

Source/Developer/ShaderCompilerCommon/Public/DXCWrapper.h, строка 18 · prototype

```
FDllHandle::~FDllHandle()
```

[Разбор связанной реализации](symbols-0962.md#sym-961987)

<a id="sym-962625"></a>

## FDxcModuleWrapper::GetModuleVersionHash

Source/Developer/ShaderCompilerCommon/Public/DXCWrapper.h, строка 26 · function

```
uint32 FDxcModuleWrapper::GetModuleVersionHash() const
```

AST · строки 26–29

```
28 Возвращает ModuleVersionHash
```

<a id="sym-962626"></a>

## FDxcModuleWrapper::FDxcModuleWrapper

Source/Developer/ShaderCompilerCommon/Public/DXCWrapper.h, строка 31 · prototype

```
UE_API FDxcModuleWrapper::FDxcModuleWrapper()
```

[Разбор связанной реализации](symbols-0962.md#sym-961988)

<a id="sym-962627"></a>

## FDxcModuleWrapper::~FDxcModuleWrapper

Source/Developer/ShaderCompilerCommon/Public/DXCWrapper.h, строка 32 · prototype

```
UE_API FDxcModuleWrapper::~FDxcModuleWrapper()
```

[Разбор связанной реализации](symbols-0962.md#sym-961989)

<a id="sym-962628"></a>

## FShaderConductorModuleWrapper::GetModuleVersionHash

Source/Developer/ShaderCompilerCommon/Public/DXCWrapper.h, строка 40 · function

```
uint32 FShaderConductorModuleWrapper::GetModuleVersionHash() const
```

AST · строки 40–43

```
42 Возвращает ModuleVersionHash
```

<a id="sym-962629"></a>

## FShaderConductorModuleWrapper::FShaderConductorModuleWrapper

Source/Developer/ShaderCompilerCommon/Public/DXCWrapper.h, строка 45 · prototype

```
UE_API FShaderConductorModuleWrapper::FShaderConductorModuleWrapper()
```

[Разбор связанной реализации](symbols-0962.md#sym-961990)

<a id="sym-962630"></a>

## FShaderConductorModuleWrapper::~FShaderConductorModuleWrapper

Source/Developer/ShaderCompilerCommon/Public/DXCWrapper.h, строка 46 · prototype

```
UE_API FShaderConductorModuleWrapper::~FShaderConductorModuleWrapper()
```

[Разбор связанной реализации](symbols-0962.md#sym-961991)

<a id="sym-962631"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSourceInfo

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 27 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteSourceInfo(const TCHAR * VirtualSourceFilePath,const TCHAR * EntryPointName)
```

[Разбор связанной реализации](symbols-0962.md#sym-961993)

<a id="sym-962632"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteCompilerInfo

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 28 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteCompilerInfo(const TCHAR * CompilerName=TEXT ("ShaderConductor"))
```

[Разбор связанной реализации](symbols-0962.md#sym-961994)

<a id="sym-962633"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteInputAttribute

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 30 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteInputAttribute(const SpvReflectInterfaceVariable & Attribute)
```

[Разбор связанной реализации](symbols-0962.md#sym-961995)

<a id="sym-962634"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteInputAttribute

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 31 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteInputAttribute(const TCHAR * AttributeName,const TCHAR * TypeSpecifier,int32 Location,bool bLocationPrefix,bool bLocationSuffix)
```

[Разбор связанной реализации](symbols-0962.md#sym-961996)

<a id="sym-962635"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteOutputAttribute

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 32 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteOutputAttribute(const SpvReflectInterfaceVariable & Attribute)
```

[Разбор связанной реализации](symbols-0962.md#sym-961997)

<a id="sym-962636"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteOutputAttribute

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 33 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteOutputAttribute(const TCHAR * AttributeName,const TCHAR * TypeSpecifier,int32 Location,bool bLocationPrefix,bool bLocationSuffix)
```

[Разбор связанной реализации](symbols-0962.md#sym-961998)

<a id="sym-962637"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteUniformBlock

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 34 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteUniformBlock(const TCHAR * ResourceName,uint32 BindingIndex)
```

[Разбор связанной реализации](symbols-0963.md#sym-962006)

<a id="sym-962638"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedGlobal

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 35 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WritePackedGlobal(const TCHAR * ResourceName,EPackedTypeName PackedType,uint32 ByteOffset,uint32 ByteSize)
```

[Разбор связанной реализации](symbols-0963.md#sym-962008)

<a id="sym-962639"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedGlobal

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 36 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WritePackedGlobal(const SpvReflectBlockVariable & Variable)
```

[Разбор связанной реализации](symbols-0963.md#sym-962009)

<a id="sym-962640"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUB

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 37 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WritePackedUB(uint32 BindingIndex)
```

[Разбор связанной реализации](symbols-0963.md#sym-962010)

<a id="sym-962641"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUBField

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 38 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WritePackedUBField(const TCHAR * ResourceName,uint32 ByteOffset,uint32 ByteSize)
```

[Разбор связанной реализации](symbols-0963.md#sym-962011)

<a id="sym-962642"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUB

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 39 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WritePackedUB(const FString & UBName,uint32 BindingIndex)
```

[Разбор связанной реализации](symbols-0963.md#sym-962012)

<a id="sym-962643"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUBField

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 40 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WritePackedUBField(const FString & UBName,const TCHAR * ResourceName,uint32 ByteOffset,uint32 ByteSize)
```

[Разбор связанной реализации](symbols-0963.md#sym-962013)

<a id="sym-962644"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUBCopy

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 41 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WritePackedUBCopy(uint32 SourceCB,uint32 SourceOffset,uint32 DestCBIndex,uint32 DestCBPrecision,uint32 DestOffset,uint32 Size,bool bGroupFlattenedUBs=false)
```

[Разбор связанной реализации](symbols-0963.md#sym-962014)

<a id="sym-962645"></a>

## CrossCompiler::FHlslccHeaderWriter::WritePackedUBGlobalCopy

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 42 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WritePackedUBGlobalCopy(uint32 SourceCB,uint32 SourceOffset,uint32 DestCBIndex,uint32 DestCBPrecision,uint32 DestOffset,uint32 Size,bool bGroupFlattenedUBs=false)
```

[Разбор связанной реализации](symbols-0963.md#sym-962015)

<a id="sym-962646"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSRV

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 43 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteSRV(const TCHAR * ResourceName,uint32 BindingIndex,uint32 Count=1)
```

[Разбор связанной реализации](symbols-0963.md#sym-962016)

<a id="sym-962647"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSRV

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 44 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteSRV(const TCHAR * ResourceName,uint32 BindingIndex,uint32 Count,const TArray<FString> & AssociatedResourceNames)
```

[Разбор связанной реализации](symbols-0963.md#sym-962017)

<a id="sym-962648"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteUAV

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 45 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteUAV(const TCHAR * ResourceName,uint32 BindingIndex,uint32 Count=1)
```

[Разбор связанной реализации](symbols-0963.md#sym-962018)

<a id="sym-962649"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSamplerState

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 46 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteSamplerState(const TCHAR * ResourceName,uint32 BindingIndex)
```

[Разбор связанной реализации](symbols-0963.md#sym-962019)

<a id="sym-962650"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteNumThreads

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 47 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteNumThreads(uint32 NumThreadsX,uint32 NumThreadsY,uint32 NumThreadsZ)
```

[Разбор связанной реализации](symbols-0963.md#sym-962020)

<a id="sym-962651"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteAccelerationStructures

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 48 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteAccelerationStructures(const TCHAR * ResourceName,uint32 BindingIndex)
```

[Разбор связанной реализации](symbols-0963.md#sym-962021)

<a id="sym-962652"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSideTable

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 50 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteSideTable(const TCHAR * ResourceName,uint32 SideTableIndex)
```

[Разбор связанной реализации](symbols-0963.md#sym-962022)

<a id="sym-962653"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteArgumentBuffers

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 51 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteArgumentBuffers(uint32 BindingIndex,const TArray<uint32> & ResourceIndices)
```

[Разбор связанной реализации](symbols-0963.md#sym-962023)

<a id="sym-962654"></a>

## CrossCompiler::FHlslccHeaderWriter::ToString

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 54 · prototype

```
UE_API FString CrossCompiler::FHlslccHeaderWriter::ToString() const
```

[Разбор связанной реализации](symbols-0963.md#sym-962024)

Комментарий исходника

```
Returns the finalized meta data.
```

<a id="sym-962655"></a>

## CrossCompiler::FHlslccHeaderWriter::EncodePackedGlobalType

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 55 · prototype

```
UE_API EPackedTypeName CrossCompiler::FHlslccHeaderWriter::EncodePackedGlobalType(const SpvReflectTypeDescription & TypeDescription,bool bHalfPrecision=false)
```

[Разбор связанной реализации](symbols-0963.md#sym-962007)

<a id="sym-962656"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteIOAttribute

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 57 · prototype

```
UE_API void CrossCompiler::FHlslccHeaderWriter::WriteIOAttribute(FString & OutMetaData,const SpvReflectInterfaceVariable & Attribute,bool bIsInput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962005)

<a id="sym-962657"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteIOAttribute

Source/Developer/ShaderCompilerCommon/Public/HlslccHeaderWriter.h, строка 60 · prototype

```
void CrossCompiler::FHlslccHeaderWriter::WriteIOAttribute(FString & OutMetaData,const TCHAR * AttributeName,const TCHAR * TypeSpecifier,int32 Location,bool bLocationPrefix,bool bLocationSuffix)
```

[Разбор связанной реализации](symbols-0963.md#sym-962004)

<a id="sym-962658"></a>

## ISAParser::HasDerivativeOps

Source/Developer/ShaderCompilerCommon/Public/ISAParser/ISAParser.h, строка 15 · prototype

```
bool ISAParser::HasDerivativeOps(bool & bHasDerivativeOps,const char * Code,uint32 CodeLength,EInstructionSet InstructionSet)
```

[Разбор связанной реализации](symbols-0963.md#sym-962119)

<a id="sym-962659"></a>

## BuildResourceTableMapping

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 30 · prototype

```
bool BuildResourceTableMapping(const FShaderResourceTableMap & ResourceTableMap,const TMap<FString,FUniformBufferEntry> & UniformBufferMap,TBitArray<> & UsedUniformBufferSlots,FShaderParameterMap & ParameterMap,FShaderCompilerResourceTable & OutSRT)
```

[Разбор связанной реализации](symbols-0963.md#sym-962374)

Комментарий исходника

```
This function looks for resources specified in ResourceTableMap in the 
parameter map, adds them to the resource table, and removes them from the
parameter map. If a resource is used from a currently unmapped uniform 
buffer we allocate a slot for it from UsedUniformBufferSlots.
Returns false if there's any internal error.
```

<a id="sym-962660"></a>

## CullGlobalUniformBuffers

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 39 · prototype

```
void CullGlobalUniformBuffers(const TMap<FString,FUniformBufferEntry> & UniformBufferMap,FShaderParameterMap & ParameterMap)
```

[Разбор связанной реализации](symbols-0963.md#sym-962375)

Комментарий исходника

```
Culls global uniform buffer entries from the parameter map.
```

<a id="sym-962661"></a>

## BuildResourceTableTokenStream

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 47 · prototype

```
void BuildResourceTableTokenStream(const TArray<uint32> & InResourceMap,int32 MaxBoundResourceTable,TArray<uint32> & OutTokenStream,bool bGenerateEmptyTokenStreamIfNoResources=false)
```

[Разбор связанной реализации](symbols-0963.md#sym-962371)

Комментарий исходника

```
Builds a token stream out of the resource map. The resource map is one
of the arrays generated by BuildResourceTableMapping. The token stream
is used at runtime to gather resources from tables and bind them to the
appropriate slots.
```

<a id="sym-962662"></a>

## GetNumUniformBuffersUsed

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 55 · prototype

```
int16 GetNumUniformBuffersUsed(const FShaderCompilerResourceTable & InSRT)
```

[Разбор связанной реализации](symbols-0963.md#sym-962369)

Комментарий исходника

```
Finds the number of used uniform buffers in a resource map
```

<a id="sym-962663"></a>

## UE::ShaderCompilerCommon::BuildShaderResourceTable

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 59 · prototype

```
void UE::ShaderCompilerCommon::BuildShaderResourceTable(const FShaderCompilerResourceTable & GenericSRT,FShaderResourceTable & OutSRT,bool bGenerateEmptyTokenStreamIfNoResources=false)
```

[Разбор связанной реализации](symbols-0963.md#sym-962372)

<a id="sym-962664"></a>

## UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 61 · prototype

```
bool UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps(FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & Environment,const FShaderCompilerDefinitions & AdditionalDefines)
```

[Разбор связанной реализации](symbols-0963.md#sym-962433)

<a id="sym-962665"></a>

## UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 68 · prototype

```
bool UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps(FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0963.md#sym-962434)

<a id="sym-962666"></a>

## UE::ShaderCompilerCommon::RemoveConstantBufferPrefix

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 74 · prototype

```
FStringView UE::ShaderCompilerCommon::RemoveConstantBufferPrefix(FStringView InName)
```

[Разбор связанной реализации](symbols-0963.md#sym-962387)

<a id="sym-962667"></a>

## UE::ShaderCompilerCommon::RemoveConstantBufferPrefix

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 75 · prototype

```
FString UE::ShaderCompilerCommon::RemoveConstantBufferPrefix(const FString & InName)
```

[Разбор связанной реализации](symbols-0963.md#sym-962388)

<a id="sym-962668"></a>

## UE::ShaderCompilerCommon::ValidatePackedResourceCounts

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 77 · prototype

```
bool UE::ShaderCompilerCommon::ValidatePackedResourceCounts(FShaderCompilerOutput & Output,const FShaderCodePackedResourceCounts & PackedResourceCounts)
```

[Разбор связанной реализации](symbols-0963.md#sym-962389)

<a id="sym-962669"></a>

## UE::ShaderCompilerCommon::ParseRayTracingEntryPoint

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 79 · prototype

```
void UE::ShaderCompilerCommon::ParseRayTracingEntryPoint(const FString & Input,FString & OutMain,FString & OutAnyHit,FString & OutIntersection)
```

[Разбор связанной реализации](symbols-0963.md#sym-962393)

<a id="sym-962670"></a>

## UE::ShaderCompilerCommon::ParseRayTracingEntryPoint

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 91 · prototype

```
void UE::ShaderCompilerCommon::ParseRayTracingEntryPoint(const FStringView & Input,FStringView & OutMain,FStringView & OutAnyHit,FStringView & OutIntersection)
```

[Разбор связанной реализации](symbols-0963.md#sym-962391)

Комментарий исходника

```
Parses ray tracing shader entry point specification string in one of the following formats:
1) Verbatim single entry point name, e.g. "MainRGS"
2) Complex entry point for ray tracing hit group shaders:
     a) "closesthit=MainCHS"
     b) "closesthit=MainCHS anyhit=MainAHS"
     c) "closesthit=MainCHS anyhit=MainAHS intersection=MainIS"
     d) "closesthit=MainCHS intersection=MainIS"
   NOTE: closesthit attribute must always be provided for complex hit group entry points
```

<a id="sym-962671"></a>

## UE::ShaderCompilerCommon::RemoveDeadCode

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 99 · prototype

```
bool UE::ShaderCompilerCommon::RemoveDeadCode(FShaderSource & InOutPreprocessedShaderSource,const FString & EntryPoint,TArray<FShaderCompilerError> & OutErrors)
```

[Разбор связанной реализации](symbols-0963.md#sym-962395)

Комментарий исходника

```
Rewrites a fully preprocessed shader source code, removing any functions or structs that are not reachable from a given entry point or list of symbols.
This is a high-level wrapper for UE::ShaderMinifier that should be used in all shader compiler back-ends for consistency.
Any errors encountered during parsing or minification are added to OutErrors.
InOutPreprocessedShaderSource is replaced with the rewritten code on success and is kept intact on failure.
```

<a id="sym-962672"></a>

## UE::ShaderCompilerCommon::RemoveDeadCode

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 100 · prototype

```
bool UE::ShaderCompilerCommon::RemoveDeadCode(FShaderSource & InOutPreprocessedShaderSource,const FString & EntryPoint,TConstArrayView<FStringView> RequiredSymbols,TArray<FShaderCompilerError> & OutErrors)
```

[Разбор связанной реализации](symbols-0963.md#sym-962396)

<a id="sym-962673"></a>

## UE::ShaderCompilerCommon::RemoveDeadCode

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 101 · prototype

```
bool UE::ShaderCompilerCommon::RemoveDeadCode(FShaderSource & InOutPreprocessedShaderSource,TConstArrayView<FStringView> RequiredSymbols,TArray<FShaderCompilerError> & OutErrors)
```

[Разбор связанной реализации](symbols-0963.md#sym-962394)

<a id="sym-962674"></a>

## UE::ShaderCompilerCommon::FDebugShaderDataOptions::GetDebugShaderPath

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 119 · prototype

```
FString UE::ShaderCompilerCommon::FDebugShaderDataOptions::GetDebugShaderPath(const FShaderCompilerInput & Input,const TCHAR * Suffix=nullptr) const
```

[Разбор связанной реализации](symbols-0963.md#sym-962435)

<a id="sym-962675"></a>

## UE::ShaderCompilerCommon::DumpExtendedDebugShaderData

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 123 · prototype

```
void UE::ShaderCompilerCommon::DumpExtendedDebugShaderData(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerOutput & Output,const UE::ShaderCompilerCommon::FDebugShaderDataOptions & Options=FDebugShaderDataOptions ())
```

Реализация для этой записи пока не установлена.

<a id="sym-962676"></a>

## UE::ShaderCompilerCommon::DumpExtendedDebugShaderData

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 139 · prototype

```
void UE::ShaderCompilerCommon::DumpExtendedDebugShaderData(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerOutput & Output,FShaderDebugDataContext & Ctx,const UE::ShaderCompilerCommon::FDebugShaderDataOptions & Options=FDebugShaderDataOptions ())
```

Комментарий исходника

```
Dumps extended debug information; including all outputs from DumpDebugShaderData as well as the following:
	- OutputHash.txt file containing the SHA hash of the shader job output
	- Diagnostics.txt file containing all errors/warnings encountered for the job
	  (if EShaderDebugInfoFlags::Diagnostics is set on Input.DebugInfoFlags)
	- InputHash.txt file containing the hash used as the key to the shader job cache
	  (if EShaderDebugInfoFlags::InputHash is set on Input.DebugInfoFlags and specified InputHash is non-empty)
	- any outputs specified on the AdditionalOutputs array in the Options struct
This is intended to be used by shader formats implementing the independent preprocessing API.
```

<a id="sym-962677"></a>

## UE::ShaderCompilerCommon::SerializeEnvironmentFromBase64

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 147 · prototype

```
void UE::ShaderCompilerCommon::SerializeEnvironmentFromBase64(FShaderCompilerEnvironment & Env,const FString & DebugUSF)
```

[Разбор связанной реализации](symbols-0963.md#sym-962445)

<a id="sym-962678"></a>

## UE::ShaderCompilerCommon::SerializeEnvironmentToBase64

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 149 · prototype

```
FString UE::ShaderCompilerCommon::SerializeEnvironmentToBase64(const FShaderCompilerEnvironment & Env)
```

[Разбор связанной реализации](symbols-0963.md#sym-962444)

<a id="sym-962679"></a>

## UE::ShaderCompilerCommon::GetDebugShaderContents

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 160 · prototype

```
FString UE::ShaderCompilerCommon::GetDebugShaderContents(const FShaderCompilerInput & Input,FStringView PreprocessedSource,const FDebugShaderDataOptions & Options=FDebugShaderDataOptions (),const TCHAR * Suffix=nullptr)
```

[Разбор связанной реализации](symbols-0963.md#sym-962446)

Комментарий исходника

```
Constructs the modified preprocessed source that would be dumped to a .usf file via DumpDebugShaderData, including the following additions:
- comments containing the names and values of all defines when preprocessing this shader
- a comment containing the FShaderCompilerInput DebugDescription
- any additions performed by the AppendPreSource/AppendPostSource TFunctions
@param	Input The input of the compilation job
@param	PreprocessedSource The unmodified preprocessed source (used as input to the compilation)
@param	Options Options which can change behaviour of the debug dump; see above.
```

<a id="sym-962680"></a>

## UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 165 · prototype

```
bool UE::ShaderCompilerCommon::ValidateShaderAgainstKnownIssues(const FString & InSourceCode,TArray<FString> & OutErrors,const TCHAR * InSourceCodeFilename=nullptr)
```

Комментарий исходника

```
Runs a few validation steps and reports any known issues such as parameter names that might cause problems on certain backend compilers, especially the old FXC compiler.
```

<a id="sym-962681"></a>

## UE::ShaderCompilerCommon::FBaseShaderFormat::PreprocessShader

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 170 · prototype

```
bool UE::ShaderCompilerCommon::FBaseShaderFormat::PreprocessShader(const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & Environment,FShaderPreprocessOutput & PreprocessOutput) const
```

[Разбор связанной реализации](symbols-0963.md#sym-962436)

<a id="sym-962682"></a>

## UE::ShaderCompilerCommon::FBaseShaderFormat::OutputDebugData

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 175 · prototype

```
void UE::ShaderCompilerCommon::FBaseShaderFormat::OutputDebugData(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerOutput & Output,FShaderDebugDataContext & Ctx) const
```

[Разбор связанной реализации](symbols-0963.md#sym-962437)

<a id="sym-962683"></a>

## UE::ShaderCompilerCommon::FBaseShaderFormat::OutputDebugDataMinimal

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 181 · prototype

```
void UE::ShaderCompilerCommon::FBaseShaderFormat::OutputDebugDataMinimal(const FShaderCompilerInput & Input,FShaderDebugDataContext & Ctx) const
```

[Разбор связанной реализации](symbols-0963.md#sym-962439)

<a id="sym-962684"></a>

## ENUM_CLASS_FLAGS

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 192 · prototype

```
ENUM_CLASS_FLAGS(EUniformBufferMemberReflectionReason)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-962685"></a>

## ShouldReflectUniformBufferMembers

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 194 · prototype

```
EUniformBufferMemberReflectionReason ShouldReflectUniformBufferMembers(const FShaderCompilerInput & Input,FStringView UniformBufferName)
```

[Разбор связанной реализации](symbols-0963.md#sym-962405)

<a id="sym-962686"></a>

## HandleReflectedGlobalConstantBufferMember

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 199 · prototype

```
void HandleReflectedGlobalConstantBufferMember(const FShaderCompilerInput & Input,const FShaderParameterParser & ShaderParameterParser,FStringView MemberName,uint32 ConstantBufferIndex,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962398)

<a id="sym-962687"></a>

## HandleReflectedGlobalConstantBufferMember

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 210 · prototype

```
void HandleReflectedGlobalConstantBufferMember(FStringView MemberName,uint32 ConstantBufferIndex,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962399)

<a id="sym-962688"></a>

## HandleReflectedUniformBufferConstantBufferMember

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 218 · prototype

```
void HandleReflectedUniformBufferConstantBufferMember(const FShaderCompilerInput & Input,EUniformBufferMemberReflectionReason Reason,FStringView UniformBufferName,int32 UniformBufferSlot,FStringView MemberName,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962400)

<a id="sym-962689"></a>

## HandleReflectedRootConstantBufferMember

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 229 · prototype

```
void HandleReflectedRootConstantBufferMember(const FShaderCompilerInput & Input,const FShaderParameterParser & ShaderParameterParser,FStringView MemberName,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962401)

<a id="sym-962690"></a>

## HandleReflectedRootConstantBuffer

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 238 · prototype

```
void HandleReflectedRootConstantBuffer(int32 ConstantBufferSize,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962402)

<a id="sym-962691"></a>

## HandleReflectedUniformBuffer

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 243 · prototype

```
void HandleReflectedUniformBuffer(const FShaderCompilerInput & Input,FStringView UniformBufferName,int32 ReflectionSlot,int32 BaseIndex,int32 BufferSize,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962404)

<a id="sym-962692"></a>

## HandleReflectedUniformBuffer

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 252 · function

```
void HandleReflectedUniformBuffer(const FShaderCompilerInput & Input,FStringView UniformBufferName,int32 ReflectionSlot,int32 BufferSize,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление HandleReflectedUniformBuffer с аргументами Input, UniformBufferName, ReflectionSlot, 0, BufferSize, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает HandleReflectedUniformBuffer(Input, UniformBufferName, ReflectionSlot, 0, BufferSize, CompilerOutput)
```

<a id="sym-962693"></a>

## HandleReflectedUniformBuffer

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 257 · function

```
void HandleReflectedUniformBuffer(const FShaderCompilerInput & Input,FStringView UniformBufferName,int32 ReflectionSlot,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление HandleReflectedUniformBuffer с аргументами Input, UniformBufferName, ReflectionSlot, 0, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает HandleReflectedUniformBuffer(Input, UniformBufferName, ReflectionSlot, 0, CompilerOutput)
```

<a id="sym-962694"></a>

## HandleReflectedShaderResource

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 262 · prototype

```
void HandleReflectedShaderResource(FStringView ResourceName,int32 BindOffset,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962406)

<a id="sym-962695"></a>

## UpdateStructuredBufferStride

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 270 · prototype

```
void UpdateStructuredBufferStride(const FShaderCompilerInput & Input,FStringView ResourceName,uint16 BindPoint,uint16 Stride,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962407)

<a id="sym-962696"></a>

## AddShaderValidationSRVType

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 278 · prototype

```
void AddShaderValidationSRVType(uint16 BindPoint,EShaderCodeResourceBindingType TypeDecl,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962408)

<a id="sym-962697"></a>

## AddShaderValidationUAVType

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 283 · prototype

```
void AddShaderValidationUAVType(uint16 BindPoint,EShaderCodeResourceBindingType TypeDecl,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962409)

<a id="sym-962698"></a>

## AddShaderValidationUBSize

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 288 · prototype

```
void AddShaderValidationUBSize(uint16 BindPoint,uint32_t Size,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962410)

<a id="sym-962699"></a>

## HandleReflectedShaderResource

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 293 · function

```
void HandleReflectedShaderResource(FStringView ResourceName,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление HandleReflectedShaderResource с аргументами ResourceName, 0, ReflectionSlot, BindCount, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает HandleReflectedShaderResource(ResourceName, 0, ReflectionSlot, BindCount, CompilerOutput)
```

<a id="sym-962700"></a>

## HandleReflectedShaderResource

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 298 · function

```
void HandleReflectedShaderResource(FStringView ResourceName,int32 ReflectionSlot,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление HandleReflectedShaderResource с аргументами ResourceName, ReflectionSlot, 1, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает HandleReflectedShaderResource(ResourceName, ReflectionSlot, 1, CompilerOutput)
```

<a id="sym-962701"></a>

## HandleReflectedShaderUAV

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 303 · prototype

```
void HandleReflectedShaderUAV(FStringView UAVName,int32 BindOffset,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962411)

<a id="sym-962702"></a>

## HandleReflectedShaderUAV

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 311 · function

```
void HandleReflectedShaderUAV(FStringView UAVName,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление HandleReflectedShaderUAV с аргументами UAVName, 0, ReflectionSlot, BindCount, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает HandleReflectedShaderUAV(UAVName, 0, ReflectionSlot, BindCount, CompilerOutput)
```

<a id="sym-962703"></a>

## HandleReflectedShaderUAV

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 316 · function

```
void HandleReflectedShaderUAV(FStringView UAVName,int32 ReflectionSlot,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление HandleReflectedShaderUAV с аргументами UAVName, ReflectionSlot, 1, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает HandleReflectedShaderUAV(UAVName, ReflectionSlot, 1, CompilerOutput)
```

<a id="sym-962704"></a>

## HandleReflectedShaderSampler

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 321 · prototype

```
void HandleReflectedShaderSampler(FStringView SamplerName,int32 BindOffset,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962412)

<a id="sym-962705"></a>

## HandleReflectedShaderSampler

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 329 · function

```
void HandleReflectedShaderSampler(FStringView SamplerName,int32 ReflectionSlot,int32 BindCount,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление HandleReflectedShaderSampler с аргументами SamplerName, 0, ReflectionSlot, BindCount, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает HandleReflectedShaderSampler(SamplerName, 0, ReflectionSlot, BindCount, CompilerOutput)
```

<a id="sym-962706"></a>

## HandleReflectedShaderSampler

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 334 · function

```
void HandleReflectedShaderSampler(FStringView SamplerName,int32 ReflectionSlot,FShaderCompilerOutput & CompilerOutput)
```

Передаёт управление HandleReflectedShaderSampler с аргументами SamplerName, ReflectionSlot, 1, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает HandleReflectedShaderSampler(SamplerName, ReflectionSlot, 1, CompilerOutput)
```

<a id="sym-962707"></a>

## AddNoteToDisplayShaderParameterStructureOnCppSide

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 340 · prototype

```
void AddNoteToDisplayShaderParameterStructureOnCppSide(const FShaderParametersMetadata * ParametersStructure,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962413)

Комментарий исходника

```
Adds a note to CompilerOutput.Error about where the shader parameter structure is on C++ side.
```

<a id="sym-962708"></a>

## AddUnboundShaderParameterError

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 345 · prototype

```
void AddUnboundShaderParameterError(const FShaderCompilerInput & CompilerInput,const FShaderParameterParser & ShaderParameterParser,FStringView ParameterBindingName,FShaderCompilerOutput & CompilerOutput)
```

[Разбор связанной реализации](symbols-0963.md#sym-962414)

Комментарий исходника

```
Adds an error to CompilerOutput.Error about a shader parameters that could not be bound.
```

<a id="sym-962709"></a>

## CleanupUniformBufferCode

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 352 · prototype

```
void CleanupUniformBufferCode(const FShaderCompilerEnvironment & Environment,FShaderSource & PreprocessedShaderSource)
```

[Разбор связанной реализации](symbols-0963.md#sym-962421)

Комментарий исходника

```
Convert generated UniformBuffer code and references into something the shader compilers can use.
```

<a id="sym-962710"></a>

## FindMatchingBlock

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 355 · function

```
const CharType * FindMatchingBlock(const CharType * OpeningCharPtr,char OpenChar,char CloseChar)
```

AST · строки 355–379

```
357 Объявляет — const CharType* SearchPtr = OpeningCharPtr;
358 Объявляет — int32 Depth = 0;
360 Цикл с условием — while (*SearchPtr)
362   Если (*SearchPtr == OpenChar)
364     Операция — Depth++
366   Иначе
366     Если (*SearchPtr == CloseChar)
368       Если (Depth == 0)
370         Возвращает SearchPtr
373       Операция — Depth--
375   Операция — SearchPtr++
378 Возвращает nullptr
```

<a id="sym-962711"></a>

## FindMatchingClosingBrace

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 382 · function

```
const CharType * FindMatchingClosingBrace(const CharType * OpeningCharPtr)
```

AST · строки 382–382

```
382 Возвращает FindMatchingBlock<CharType>(OpeningCharPtr, '{', '}')
```

<a id="sym-962712"></a>

## ParseHLSLSymbolName

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 384 · prototype

```
const TCHAR * ParseHLSLSymbolName(const TCHAR * SearchString,FString & SymboName)
```

[Разбор связанной реализации](symbols-0963.md#sym-962385)

<a id="sym-962713"></a>

## ParseHLSLTypeName

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 385 · prototype

```
void ParseHLSLTypeName(const TCHAR * SearchString,const TCHAR * & TypeNameStartPtr,const TCHAR * & TypeNameEndPtr)
```

[Разбор связанной реализации](symbols-0963.md#sym-962383)

<a id="sym-962714"></a>

## FindNextHLSLDefinitionOfType

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 386 · prototype

```
FStringView FindNextHLSLDefinitionOfType(FStringView Typename,FStringView StartPos)
```

[Разбор связанной реализации](symbols-0963.md#sym-962386)

<a id="sym-962715"></a>

## FScopedDeclarations::FScopedDeclarations

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 391 · function

```
FScopedDeclarations::FScopedDeclarations(TConstArrayView<FStringView> InScope,TConstArrayView<FStringView> InSymbols)
```

AST · строки 391–395

```
392 Инициализирует — : Scope(InScope) , Symbols(InSymbols)
394 Пустое тело функции.
```

<a id="sym-962716"></a>

## RemoveUnusedOutputs

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 401 · function

```
bool RemoveUnusedOutputs(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–404

```
403 Возвращает false
```

<a id="sym-962717"></a>

## RemoveUnusedInputs

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 407 · function

```
bool RemoveUnusedInputs(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 407–410

```
409 Возвращает false
```

<a id="sym-962718"></a>

## FindEntryPointParameters

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 421 · function

```
bool FindEntryPointParameters(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 421–424

```
423 Возвращает false
```

<a id="sym-962719"></a>

## ConvertFromFP32ToFP16

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 426 · prototype

```
bool ConvertFromFP32ToFP16(FString & InOutSourceCode,TArray<FString> & OutErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-962720"></a>

## InlineFunction

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 433 · prototype

```
bool InlineFunction(FString & InOutSourceCode,FString & InOutEntryPoint,const FStringView FunctionToInline,TArray<FString> & OutErrors)
```

Комментарий исходника

```
EXPERIMENTAL: Adds a new function to the shader where calls to `FunctionToInline` from `EntryPoint` are inlined using AST manipulation
Current limitations:
- Inlining from nested compound statement scopes is not supported (currently only trivial call statements in the body are processed)
- Functions with return statements cannot be inlined
- Multiple levels of inlining are not supported
```

<a id="sym-962721"></a>

## WriteShaderConductorCommandLine

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 440 · prototype

```
void WriteShaderConductorCommandLine(const FShaderCompilerInput & Input,const FString & SourceFilename,EShaderConductorTarget Target)
```

[Разбор связанной реализации](symbols-0963.md#sym-962423)

<a id="sym-962722"></a>

## DumpDebugShaderText

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 442 · prototype

```
void DumpDebugShaderText(const FShaderCompilerInput & Input,const FString & InSource,const FString & FileExtension)
```

[Разбор связанной реализации](symbols-0963.md#sym-962447)

<a id="sym-962723"></a>

## DumpDebugShaderText

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 443 · prototype

```
void DumpDebugShaderText(const FShaderCompilerInput & Input,ANSICHAR * InSource,int32 InSourceLength,const FString & FileExtension)
```

[Разбор связанной реализации](symbols-0963.md#sym-962448)

<a id="sym-962724"></a>

## DumpDebugShaderText

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 444 · prototype

```
void DumpDebugShaderText(const FShaderCompilerInput & Input,ANSICHAR * InSource,int32 InSourceLength,const FString & FileName,const FString & FileExtension)
```

[Разбор связанной реализации](symbols-0963.md#sym-962449)

<a id="sym-962725"></a>

## DumpDebugShaderBinary

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 445 · prototype

```
void DumpDebugShaderBinary(const FShaderCompilerInput & Input,void * InData,int32 InDataByteSize,const FString & FileExtension)
```

[Разбор связанной реализации](symbols-0963.md#sym-962450)

<a id="sym-962726"></a>

## DumpDebugShaderBinary

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 446 · prototype

```
void DumpDebugShaderBinary(const FShaderCompilerInput & Input,void * InData,int32 InDataByteSize,const FString & FileName,const FString & FileExtension)
```

[Разбор связанной реализации](symbols-0963.md#sym-962451)

<a id="sym-962727"></a>

## DumpDebugShaderDisassembledSpirv

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 447 · prototype

```
void DumpDebugShaderDisassembledSpirv(const FShaderCompilerInput & Input,void * InData,int32 InDataByteSize,const FString & FileExtension)
```

[Разбор связанной реализации](symbols-0963.md#sym-962453)

<a id="sym-962728"></a>

## DumpDebugShaderDisassembledDxil

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 448 · prototype

```
void DumpDebugShaderDisassembledDxil(const FShaderCompilerInput & Input,void * InData,int32 InDataByteSize,const FString & FileExtension)
```

[Разбор связанной реализации](symbols-0963.md#sym-962454)

<a id="sym-962729"></a>

## CompileShaderOffline

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 451 · prototype

```
void CompileShaderOffline(const FShaderCompilerInput & Input,FShaderCompilerOutput & ShaderOutput,const ANSICHAR * ShaderSource,const int32 SourceSize,bool bVulkanSpirV,const ANSICHAR * VulkanSpirVEntryPoint=nullptr)
```

[Разбор связанной реализации](symbols-0963.md#sym-962431)

Комментарий исходника

```
calls 'Offline Compiler' to compile the source code and extract the stats
```

<a id="sym-962730"></a>

## CrossCompiler::ParseHlslccError

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 461 · prototype

```
void CrossCompiler::ParseHlslccError(TArray<FShaderCompilerError> & OutErrors,const FString & InLine,bool bUseAbsolutePaths=false)
```

[Разбор связанной реализации](symbols-0963.md#sym-962455)

<a id="sym-962731"></a>

## CrossCompiler::FHlslccHeader::FHlslccHeader

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 465 · prototype

```
UE_API CrossCompiler::FHlslccHeader::FHlslccHeader()
```

[Разбор связанной реализации](symbols-0963.md#sym-962457)

<a id="sym-962732"></a>

## CrossCompiler::FHlslccHeader::~FHlslccHeader

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 466 · prototype

```
CrossCompiler::FHlslccHeader::~FHlslccHeader()
```

Явное объявление · строки 466–466

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962733"></a>

## CrossCompiler::FHlslccHeader::Read

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 468 · prototype

```
UE_API bool CrossCompiler::FHlslccHeader::Read(const ANSICHAR * & ShaderSource,int32 SourceLen)
```

[Разбор связанной реализации](symbols-0963.md#sym-962458)

<a id="sym-962734"></a>

## CrossCompiler::FHlslccHeader::ParseCustomHeaderEntries

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 471 · function

```
bool CrossCompiler::FHlslccHeader::ParseCustomHeaderEntries(const ANSICHAR * & ShaderSource)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 471–474

```
473 Возвращает true
```

<a id="sym-962735"></a>

## CrossCompiler::FHlslccHeader::ReadInOut

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 560 · prototype

```
UE_API bool CrossCompiler::FHlslccHeader::ReadInOut(const ANSICHAR * & ShaderSource,TArray<FInOut> & OutAttributes)
```

[Разбор связанной реализации](symbols-0963.md#sym-962460)

<a id="sym-962736"></a>

## CrossCompiler::FHlslccHeader::ReadCopies

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 561 · prototype

```
UE_API bool CrossCompiler::FHlslccHeader::ReadCopies(const ANSICHAR * & ShaderSource,bool bGlobals,TArray<FPackedUBCopy> & OutCopies)
```

[Разбор связанной реализации](symbols-0963.md#sym-962459)

<a id="sym-962737"></a>

## CrossCompiler::GetFrequencyName

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 564 · prototype

```
const TCHAR * CrossCompiler::GetFrequencyName(EShaderFrequency Frequency)
```

[Разбор связанной реализации](symbols-0963.md#sym-962456)

<a id="sym-962738"></a>

## CrossCompiler::ParseIdentifier

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 566 · function

```
bool CrossCompiler::ParseIdentifier(const ANSICHAR * & Str,FString & OutStr)
```

AST · строки 566–580

```
568 Записывает в OutStr значение TEXT("")
569 Объявляет — FString Result;
570 Цикл с условием — while ((*Str >= 'A' && *Str <= 'Z') || (*Str >= 'a' && *Str <= 'z') || (*Str >= '0' && *Str <= '9') || *Str == '_')
575   Обновляет OutStr операцией += с (TCHAR)*Str
576   Операция — ++Str
579 Возвращает OutStr.Len() > 0
```

<a id="sym-962739"></a>

## CrossCompiler::ParseIdentifier

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 582 · function

```
bool CrossCompiler::ParseIdentifier(const TCHAR * & Str,FString & OutStr)
```

AST · строки 582–596

```
584 Записывает в OutStr значение TEXT("")
585 Объявляет — FString Result;
586 Цикл с условием — while ((*Str >= 'A' && *Str <= 'Z') || (*Str >= 'a' && *Str <= 'z') || (*Str >= '0' && *Str <= '9') || *Str == '_')
591   Обновляет OutStr операцией += с (TCHAR)*Str
592   Операция — ++Str
595 Возвращает OutStr.Len() > 0
```

<a id="sym-962740"></a>

## CrossCompiler::ParseString

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 598 · function

```
bool CrossCompiler::ParseString(const ANSICHAR * & Str,FString & OutStr)
```

AST · строки 598–609

```
600 Записывает в OutStr значение TEXT("")
601 Объявляет — FString Result;
602 Цикл с условием — while (*Str != ' ' && *Str != '\n')
604   Обновляет OutStr операцией += с (TCHAR)*Str
605   Операция — ++Str
608 Возвращает OutStr.Len() > 0
```

<a id="sym-962741"></a>

## CrossCompiler::ParseString

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 611 · function

```
bool CrossCompiler::ParseString(const TCHAR * & Str,FString & OutStr)
```

AST · строки 611–622

```
613 Записывает в OutStr значение TEXT("")
614 Объявляет — FString Result;
615 Цикл с условием — while (*Str != ' ' && *Str != '\n')
617   Обновляет OutStr операцией += с (TCHAR)*Str
618   Операция — ++Str
621 Возвращает OutStr.Len() > 0
```

<a id="sym-962742"></a>

## CrossCompiler::Match

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 624 · function

```
bool CrossCompiler::Match(const ANSICHAR * & Str,ANSICHAR Char)
```

AST · строки 624–633

```
626 Если (*Str == Char)
628   Операция — ++Str
629   Возвращает true
632 Возвращает false
```

<a id="sym-962743"></a>

## CrossCompiler::Match

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 635 · function

```
bool CrossCompiler::Match(const TCHAR * & Str,ANSICHAR Char)
```

AST · строки 635–644

```
637 Если (*Str == Char)
639   Операция — ++Str
640   Возвращает true
643 Возвращает false
```

<a id="sym-962744"></a>

## CrossCompiler::Match

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 646 · function

```
bool CrossCompiler::Match(const ANSICHAR * & Str,const ANSICHAR * Sub)
```

AST · строки 646–656

```
648 Объявляет — int32 SubLen = FCStringAnsi::Strlen(Sub);
649 Если (FCStringAnsi::Strncmp(Str, Sub, SubLen) == 0)
651   Обновляет Str операцией += с SubLen
652   Возвращает true
655 Возвращает false
```

<a id="sym-962745"></a>

## CrossCompiler::Match

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 658 · function

```
bool CrossCompiler::Match(const TCHAR * & Str,const TCHAR * Sub)
```

AST · строки 658–668

```
660 Объявляет — int32 SubLen = FCString::Strlen(Sub);
661 Если (FCString::Strncmp(Str, Sub, SubLen) == 0)
663   Обновляет Str операцией += с SubLen
664   Возвращает true
667 Возвращает false
```

<a id="sym-962746"></a>

## CrossCompiler::ParseIntegerNumber

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 671 · function

```
bool CrossCompiler::ParseIntegerNumber(const ANSICHAR * & Str,T & OutNum)
```

AST · строки 671–681

```
673 Объявляет — auto* OriginalStr = Str;
674 Записывает в OutNum значение 0
675 Цикл с условием — while (*Str >= '0' && *Str <= '9')
677   Записывает в OutNum значение OutNum * 10 + *Str++ - '0'
680 Возвращает Str != OriginalStr
```

<a id="sym-962747"></a>

## CrossCompiler::ParseIntegerNumber

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 684 · function

```
bool CrossCompiler::ParseIntegerNumber(const TCHAR * & Str,T & OutNum)
```

AST · строки 684–694

```
686 Объявляет — auto* OriginalStr = Str;
687 Записывает в OutNum значение 0
688 Цикл с условием — while (*Str >= '0' && *Str <= '9')
690   Записывает в OutNum значение OutNum * 10 + *Str++ - '0'
693 Возвращает Str != OriginalStr
```

<a id="sym-962748"></a>

## CrossCompiler::ParseSignedNumber

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 696 · function

```
bool CrossCompiler::ParseSignedNumber(const ANSICHAR * & Str,int32 & OutNum)
```

AST · строки 696–707

```
698 Объявляет — int32 Sign = Match(Str, '-') ? -1 : 1;
699 Объявляет — uint32 Num = 0;
700 Если (ParseIntegerNumber(Str, Num))
702   Записывает в OutNum значение Sign * (int32)Num
703   Возвращает true
706 Возвращает false
```

<a id="sym-962749"></a>

## CrossCompiler::ParseSignedNumber

Source/Developer/ShaderCompilerCommon/Public/ShaderCompilerCommon.h, строка 709 · function

```
bool CrossCompiler::ParseSignedNumber(const TCHAR * & Str,int32 & OutNum)
```

AST · строки 709–720

```
711 Объявляет — int32 Sign = Match(Str, '-') ? -1 : 1;
712 Объявляет — uint32 Num = 0;
713 Если (ParseIntegerNumber(Str, Num))
715   Записывает в OutNum значение Sign * (int32)Num
716   Возвращает true
719 Возвращает false
```

<a id="sym-962750"></a>

## CrossCompiler::FHlslShaderModel::operator ==

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 32 · function

```
bool CrossCompiler::FHlslShaderModel::operator ==(const FHlslShaderModel & Rhs) const
```

AST · строки 32–35

```
34 Возвращает Major == Rhs.Major && Minor == Rhs.Minor
```

<a id="sym-962751"></a>

## CrossCompiler::FHlslShaderModel::operator !=

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 37 · function

```
bool CrossCompiler::FHlslShaderModel::operator !=(const FHlslShaderModel & Rhs) const
```

AST · строки 37–40

```
39 Возвращает !(*this == Rhs)
```

<a id="sym-962752"></a>

## CrossCompiler::FHlslShaderModel::operator <

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 42 · function

```
bool CrossCompiler::FHlslShaderModel::operator <(const FHlslShaderModel & Rhs) const
```

AST · строки 42–45

```
44 Возвращает Major < Rhs.Major || (Major == Rhs.Major && Minor < Rhs.Minor)
```

<a id="sym-962753"></a>

## CrossCompiler::FHlslShaderModel::operator <=

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 47 · function

```
bool CrossCompiler::FHlslShaderModel::operator <=(const FHlslShaderModel & Rhs) const
```

AST · строки 47–50

```
49 Возвращает *this < Rhs || *this == Rhs
```

<a id="sym-962754"></a>

## CrossCompiler::FHlslShaderModel::operator >

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 52 · function

```
bool CrossCompiler::FHlslShaderModel::operator >(const FHlslShaderModel & Rhs) const
```

AST · строки 52–55

```
54 Возвращает Rhs < *this
```

<a id="sym-962755"></a>

## CrossCompiler::FHlslShaderModel::operator >=

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 57 · function

```
bool CrossCompiler::FHlslShaderModel::operator >=(const FHlslShaderModel & Rhs) const
```

AST · строки 57–60

```
59 Возвращает *this > Rhs || *this == Rhs
```

<a id="sym-962756"></a>

## CrossCompiler::FShaderConductorOptions::FShaderConductorOptions

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 66 · prototype

```
CrossCompiler::FShaderConductorOptions::FShaderConductorOptions()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962757"></a>

## CrossCompiler::FShaderConductorOptions::FShaderConductorOptions

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 69 · function

```
CrossCompiler::FShaderConductorOptions::FShaderConductorOptions(const FShaderCompilerFlags & InCompilerFlags)
```

Передаёт управление ApplyCommonCompilerFlags с аргументами InCompilerFlags. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ApplyCommonCompilerFlags(InCompilerFlags)
```

<a id="sym-962758"></a>

## CrossCompiler::FShaderConductorOptions::ApplyCommonCompilerFlags

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 136 · prototype

```
UE_API void CrossCompiler::FShaderConductorOptions::ApplyCommonCompilerFlags(const FShaderCompilerFlags & InCompilerFlags)
```

[Разбор связанной реализации](symbols-0963.md#sym-962461)

Комментарий исходника

```
Applies common compiler flags to this options struct: WarningsAsErrors, ForceSpirvDebugInfo, and HLSL2021.
Other flags must be individually applied depending on the shader backend.
```

<a id="sym-962759"></a>

## CrossCompiler::FShaderConductorTarget::FShaderConductorTarget

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 159 · prototype

```
UE_API CrossCompiler::FShaderConductorTarget::FShaderConductorTarget()
```

[Разбор связанной реализации](symbols-0963.md#sym-962487)

<a id="sym-962760"></a>

## CrossCompiler::FShaderConductorContext::FShaderConductorContext

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 200 · prototype

```
UE_API CrossCompiler::FShaderConductorContext::FShaderConductorContext()
```

[Разбор связанной реализации](symbols-0963.md#sym-962488)

Комментарий исходника

```
Initializes the context with internal buffers used for the conversion of input and option descriptors between UE and ShaderConductor.
```

<a id="sym-962761"></a>

## CrossCompiler::FShaderConductorContext::~FShaderConductorContext

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 203 · prototype

```
UE_API CrossCompiler::FShaderConductorContext::~FShaderConductorContext()
```

[Разбор связанной реализации](symbols-0963.md#sym-962489)

Комментарий исходника

```
Release the internal buffers.
```

<a id="sym-962762"></a>

## CrossCompiler::FShaderConductorContext::FShaderConductorContext

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 206 · prototype

```
UE_API CrossCompiler::FShaderConductorContext::FShaderConductorContext(FShaderConductorContext && Rhs)
```

[Разбор связанной реализации](symbols-0963.md#sym-962490)

Комментарий исходника

```
Move constructor to take ownership of internal buffers from 'Rhs'.
```

<a id="sym-962763"></a>

## CrossCompiler::FShaderConductorContext::operator =

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 209 · prototype

```
UE_API FShaderConductorContext & CrossCompiler::FShaderConductorContext::operator =(FShaderConductorContext && Rhs)
```

[Разбор связанной реализации](symbols-0963.md#sym-962491)

Комментарий исходника

```
Move operator to take ownership of internal buffers from 'Rhs'.
```

<a id="sym-962764"></a>

## CrossCompiler::FShaderConductorContext::FShaderConductorContext

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 211 · prototype

```
CrossCompiler::FShaderConductorContext::FShaderConductorContext(const FShaderConductorContext &)
```

Явное объявление · строки 211–211

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-962765"></a>

## CrossCompiler::FShaderConductorContext::operator =

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 212 · prototype

```
FShaderConductorContext & CrossCompiler::FShaderConductorContext::operator =(const FShaderConductorContext &)
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-962766"></a>

## CrossCompiler::FShaderConductorContext::LoadSource

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 215 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::LoadSource(FStringView ShaderSource,const FString & Filename,const FString & EntryPoint,EShaderFrequency ShaderStage,const FShaderCompilerDefinitions * Definitions=nullptr,const TArray<FString> * ExtraDxcArgs=nullptr)
```

[Разбор связанной реализации](symbols-0963.md#sym-962492)

Комментарий исходника

```
Loads the shader source and converts the input descriptor to a format suitable for ShaderConductor. If 'Definitions' is null, the previously loaded definitions are not modified.
```

<a id="sym-962767"></a>

## CrossCompiler::FShaderConductorContext::LoadSource

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 216 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::LoadSource(FAnsiStringView ShaderSource,const FString & Filename,const FString & EntryPoint,EShaderFrequency ShaderStage,const FShaderCompilerDefinitions * Definitions=nullptr,const TArray<FString> * ExtraDxcArgs=nullptr)
```

[Разбор связанной реализации](symbols-0963.md#sym-962493)

<a id="sym-962768"></a>

## CrossCompiler::FShaderConductorContext::LoadSource

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 217 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::LoadSource(const ANSICHAR * ShaderSource,const ANSICHAR * Filename,const ANSICHAR * EntryPoint,EShaderFrequency ShaderStage,const FShaderCompilerDefinitions * Definitions=nullptr,const TArray<FString> * ExtraDxcArgs=nullptr)
```

[Разбор связанной реализации](symbols-0963.md#sym-962494)

<a id="sym-962769"></a>

## CrossCompiler::FShaderConductorContext::CompileHlslToDxil

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 220 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::CompileHlslToDxil(const FShaderConductorOptions & Options,TArray<uint32> & OutDxil)
```

[Разбор связанной реализации](symbols-0963.md#sym-962495)

Комментарий исходника

```
Compiles the specified HLSL shader source code to DXIL.
```

<a id="sym-962770"></a>

## CrossCompiler::FShaderConductorContext::CompileHlslToSpirv

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 223 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::CompileHlslToSpirv(const FShaderConductorOptions & Options,TArray<uint32> & OutSpirv)
```

[Разбор связанной реализации](symbols-0963.md#sym-962496)

Комментарий исходника

```
Compiles the specified HLSL shader source code to SPIR-V.
```

<a id="sym-962771"></a>

## CrossCompiler::FShaderConductorContext::RemoveLineDirectives

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 226 · prototype

```
UE_API void CrossCompiler::FShaderConductorContext::RemoveLineDirectives()
```

[Разбор связанной реализации](symbols-0963.md#sym-962497)

Комментарий исходника

```
Replaces #line 123 directives with //ine 123. Required to work around platform-specific shader debug data handling issues.
```

<a id="sym-962772"></a>

## CrossCompiler::FShaderConductorContext::OptimizeSpirv

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 229 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::OptimizeSpirv(TArray<uint32> & Spirv,const ANSICHAR * const * OptConfigs,int32 OptConfigCount)
```

[Разбор связанной реализации](symbols-0963.md#sym-962498)

Комментарий исходника

```
Performs the specified optimization passes (e.g. "-O" or "--strip-reflect") on the SPIR-V module.
```

<a id="sym-962773"></a>

## CrossCompiler::FShaderConductorContext::CompileSpirvToSource

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 232 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::CompileSpirvToSource(const FShaderConductorOptions & Options,const FShaderConductorTarget & Target,const void * InSpirv,uint32 InSpirvByteSize,FString & OutSource)
```

[Разбор связанной реализации](symbols-0963.md#sym-962499)

Комментарий исходника

```
Compiles the specified SPIR-V shader binary code to high level source code (Metal or GLSL).
```

<a id="sym-962774"></a>

## CrossCompiler::FShaderConductorContext::CompileSpirvToSourceAnsi

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 235 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::CompileSpirvToSourceAnsi(const FShaderConductorOptions & Options,const FShaderConductorTarget & Target,const void * InSpirv,uint32 InSpirvByteSize,TArray<ANSICHAR> & OutSource)
```

[Разбор связанной реализации](symbols-0963.md#sym-962501)

Комментарий исходника

```
Compiles the specified SPIR-V shader binary code to high level source code (Metal or GLSL) stored as null terminated ANSI string.
```

<a id="sym-962775"></a>

## CrossCompiler::FShaderConductorContext::CompileSpirvToSourceBuffer

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 238 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::CompileSpirvToSourceBuffer(const FShaderConductorOptions & Options,const FShaderConductorTarget & Target,const void * InSpirv,uint32 InSpirvByteSize,const TFunction<void (const void * Data,uint32 Size)> & OutputCallback)
```

[Разбор связанной реализации](symbols-0963.md#sym-962503)

Комментарий исходника

```
Compiles the specified SPIR-V shader binary code to high level source code (Metal or GLSL) stored as byte buffer (without null terminator as it comes from ShaderConductor).
```

<a id="sym-962776"></a>

## CrossCompiler::FShaderConductorContext::FlushErrors

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 241 · prototype

```
UE_API void CrossCompiler::FShaderConductorContext::FlushErrors(TArray<FShaderCompilerError> & OutErrors)
```

[Разбор связанной реализации](symbols-0963.md#sym-962504)

Комментарий исходника

```
Flushes the list of current compile errors and moves the ownership to the caller.
```

<a id="sym-962777"></a>

## CrossCompiler::FShaderConductorContext::GetSourceString

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 244 · prototype

```
UE_API const ANSICHAR * CrossCompiler::FShaderConductorContext::GetSourceString() const
```

[Разбор связанной реализации](symbols-0963.md#sym-962505)

Комментарий исходника

```
Returns a pointer to a null terminated ANSI string of the internal loaded sources, or null if no source has been loaded yet. This is automatically updated when RewriteHlsl() is called.
```

<a id="sym-962778"></a>

## CrossCompiler::FShaderConductorContext::GetSourceLength

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 247 · prototype

```
UE_API int32 CrossCompiler::FShaderConductorContext::GetSourceLength() const
```

[Разбор связанной реализации](symbols-0963.md#sym-962506)

Комментарий исходника

```
Returns a length of the internal loaded sources (excluding the null terminator). This is automatically updated when RewriteHlsl() is called.
```

<a id="sym-962779"></a>

## CrossCompiler::FShaderConductorContext::GenerateDxcArguments

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 250 · prototype

```
UE_API FString CrossCompiler::FShaderConductorContext::GenerateDxcArguments(const FShaderConductorOptions & Options) const
```

[Разбор связанной реализации](symbols-0963.md#sym-962508)

Комментарий исходника

```
Returns the DXC command line arguments for the specified options. This does not include an output file, i.e. "-Fo" argument is not included.
```

<a id="sym-962780"></a>

## CrossCompiler::FShaderConductorContext::GetErrors

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 253 · function

```
const TArray<FShaderCompilerError> & CrossCompiler::FShaderConductorContext::GetErrors() const
```

Границы Ctags · строки 253–256

```
255 Возвращает Errors
```

<a id="sym-962781"></a>

## CrossCompiler::FShaderConductorContext::ConvertCompileErrors

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 260 · prototype

```
UE_API void CrossCompiler::FShaderConductorContext::ConvertCompileErrors(FAnsiStringView ErrorsString,TArray<FShaderCompilerError> & OutErrors)
```

[Разбор связанной реализации](symbols-0963.md#sym-962509)

Комментарий исходника

```
Convert raw ANSI string buffer containing DXC errors into array of <FShaderCompilerError>.
```

<a id="sym-962782"></a>

## CrossCompiler::FShaderConductorContext::IsIntermediateSpirvOutputVariable

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 264 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::IsIntermediateSpirvOutputVariable(const ANSICHAR * SpirvVariableName)
```

[Разбор связанной реализации](symbols-0963.md#sym-962512)

Комментарий исходника

```
Returns whether the specified variable name denotes an intermediate output variable.
This is only true for a special identifiers generated by DXC to communicate patch constant data in the Hull Shader.
```

<a id="sym-962783"></a>

## CrossCompiler::FShaderConductorContext::GetIdentifierTable

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 267 · prototype

```
UE_API const FShaderConductorIdentifierTable & CrossCompiler::FShaderConductorContext::GetIdentifierTable()
```

[Разбор связанной реализации](symbols-0963.md#sym-962513)

Комментарий исходника

```
Returns the table of special identifiers generated by ShaderConductor.
```

<a id="sym-962784"></a>

## CrossCompiler::FShaderConductorContext::Disassemble

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 270 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::Disassemble(EShaderConductorIR Language,const void * Binary,uint32 BinaryByteSize,TArray<ANSICHAR> & OutAssemblyText)
```

[Разбор связанной реализации](symbols-0963.md#sym-962511)

Комментарий исходника

```
Disassembles the specified SPIR-V or DXIL module and returns its assembly as text representation.
```

<a id="sym-962785"></a>

## CrossCompiler::FShaderConductorContext::Disassemble

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 273 · prototype

```
UE_API bool CrossCompiler::FShaderConductorContext::Disassemble(EShaderConductorIR Language,const void * Binary,uint32 BinaryByteSize,FGenericShaderStat & OutShaderStat)
```

[Разбор связанной реализации](symbols-0963.md#sym-962517)

Комментарий исходника

```
Helper function to disassemble the specified SPIR-V or DXIL module and add it to the output code reflection array.
```

<a id="sym-962786"></a>

## CrossCompiler::FShaderConductorContext::GetShaderFileExt

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 276 · prototype

```
UE_API const TCHAR * CrossCompiler::FShaderConductorContext::GetShaderFileExt(EShaderConductorLanguage Language,EShaderFrequency ShaderStage=SF_NumFrequencies)
```

[Разбор связанной реализации](symbols-0963.md#sym-962515)

Комментарий исходника

```
Returns a filename extension for the specified shading language and shader stage, e.g. "frag" for a GLSL pixel shader.
```

<a id="sym-962787"></a>

## CrossCompiler::FShaderConductorContext::Shutdown

Source/Developer/ShaderCompilerCommon/Public/ShaderConductorContext.h, строка 279 · prototype

```
UE_API void CrossCompiler::FShaderConductorContext::Shutdown()
```

[Разбор связанной реализации](symbols-0963.md#sym-962518)

Комментарий исходника

```
Explicitly shut down ShaderConductor and DXC shared libraries. Only used for Linux to prevent dangling mutex on exit.
```

<a id="sym-962788"></a>

## UE::ShaderMinifier::FMinifiedShader::Success

Source/Developer/ShaderCompilerCommon/Public/ShaderMinifier.h, строка 53 · function

```
bool UE::ShaderMinifier::FMinifiedShader::Success() const
```

AST · строки 53–56

```
55 Возвращает Diagnostics.Errors.IsEmpty() && !Code.IsEmpty()
```

<a id="sym-962789"></a>

## UE::ShaderMinifier::Minify

Source/Developer/ShaderCompilerCommon/Public/ShaderMinifier.h, строка 59 · prototype

```
FMinifiedShader UE::ShaderMinifier::Minify(const FShaderSource & PreprocessedShader,const FShaderSource::FViewType EntryPoint,EMinifyShaderFlags Flags=EMinifyShaderFlags::None)
```

[Разбор связанной реализации](symbols-0963.md#sym-962582)

<a id="sym-962790"></a>

## UE::ShaderMinifier::Minify

Source/Developer/ShaderCompilerCommon/Public/ShaderMinifier.h, строка 60 · prototype

```
FMinifiedShader UE::ShaderMinifier::Minify(const FShaderSource & PreprocessedShader,TConstArrayView<FShaderSource::FViewType> RequiredSymbols,EMinifyShaderFlags Flags=EMinifyShaderFlags::None)
```

[Разбор связанной реализации](symbols-0963.md#sym-962581)

<a id="sym-962791"></a>

## UE::ShaderMinifier::SDCE::MinifyInPlace

Source/Developer/ShaderCompilerCommon/Public/ShaderSDCE.h, строка 11 · prototype

```
void UE::ShaderMinifier::SDCE::MinifyInPlace(const TConstArrayView<FStringView> & DCESymbols,FString & Code)
```

[Разбор связанной реализации](symbols-0963.md#sym-962587)

Комментарий исходника

```
Minify shader sources
```

<a id="sym-962792"></a>

## UE::ShaderMinifier::SDCE::MinifyInPlace

Source/Developer/ShaderCompilerCommon/Public/ShaderSDCE.h, строка 16 · prototype

```
bool UE::ShaderMinifier::SDCE::MinifyInPlace(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FString & Code)
```

[Разбор связанной реализации](symbols-0963.md#sym-962588)

Комментарий исходника

```
Minify shader sources from preprocessor output
```

<a id="sym-962793"></a>

## FShaderSymbolExport::FShaderSymbolExport

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 29 · prototype

```
FShaderSymbolExport::FShaderSymbolExport()
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-962794"></a>

## FShaderSymbolExport::FShaderSymbolExport

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 30 · prototype

```
FShaderSymbolExport::FShaderSymbolExport(FName InShaderFormat)
```

[Разбор связанной реализации](symbols-0963.md#sym-962591)

<a id="sym-962795"></a>

## FShaderSymbolExport::~FShaderSymbolExport

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 31 · prototype

```
FShaderSymbolExport::~FShaderSymbolExport()
```

[Разбор связанной реализации](symbols-0963.md#sym-962592)

<a id="sym-962796"></a>

## FShaderSymbolExport::NotifyShaderCompiled

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 38 · function

```
void FShaderSymbolExport::NotifyShaderCompiled(const TConstArrayView<uint8> & PlatformSymbolData,const FString & DebugInfo=FString ())
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-962797"></a>

## FShaderSymbolExport::NotifyShaderCompiled

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 41 · prototype

```
void FShaderSymbolExport::NotifyShaderCompiled(const FCompressedBuffer & PlatformSymbolDataCompressed,const FString & DebugInfo=FString ())
```

[Разбор связанной реализации](symbols-0963.md#sym-962802)

<a id="sym-962798"></a>

## FShaderSymbolExport::NotifyShaderCompilersShutdown

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 44 · prototype

```
void FShaderSymbolExport::NotifyShaderCompilersShutdown()
```

[Разбор связанной реализации](symbols-0963.md#sym-962598)

Комментарий исходника

```
Called at the end of a cook to free resources and finalize artifacts created during the cook.
```

<a id="sym-962799"></a>

## FShaderSymbolExport::Initialize

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 47 · prototype

```
void FShaderSymbolExport::Initialize()
```

[Разбор связанной реализации](symbols-0963.md#sym-962595)

<a id="sym-962800"></a>

## FShaderSymbolExport::WriteSymbolData

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 48 · prototype

```
void FShaderSymbolExport::WriteSymbolData(const FString & Filename,const FString & DebugInfo,TConstArrayView<uint8> Contents)
```

[Разбор связанной реализации](symbols-0963.md#sym-962596)

<a id="sym-962801"></a>

## FShaderSymbolExport::WriteFile

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 49 · prototype

```
void FShaderSymbolExport::WriteFile(const FString & Filename,const TConstArrayView<uint8> & Contents,bool bAllowRetry)
```

[Разбор связанной реализации](symbols-0963.md#sym-962597)

<a id="sym-962802"></a>

## FShaderSymbolExport::NotifyShaderCompiled

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 91 · function

```
void FShaderSymbolExport::NotifyShaderCompiled(const FCompressedBuffer & PlatformSymbolDataCompressed,const FString & DebugInfo)
```

AST · строки 91–135

```
94 Если (!bInitialized.load(std::memory_order_acquire))
96   Объявляет — FScopeLock Lock(&InitCs);
97   Если (!bInitialized.load(std::memory_order_relaxed))
101     Вызывает Initialize()
102     Вызывает bInitialized.store(true, std::memory_order_release)
106 Если (!bExportShaderSymbols)
108   Завершает вызов без значения
114 Вызывает PendingTaskCount.fetch_add(1, std::memory_order_relaxed)
116 Вызывает UE::Tasks::Launch(TEXT("ShaderSymbolExport::WriteSymbolData"), [this, PlatformSymbolDataCompressed, DebugInfo]() { TPlatformShaderSymbolData FullSymbolData; FSharedBuffer PlatformSymbolData = PlatformSymbolDataCompressed.Decompress(); FMemoryReaderView Ar(PlatformSymbolData.GetView()); Ar << FullSymbolData; for (const auto& SymbolData : FullSymbolData.GetAllSymbolData()) { WriteSymbolData(SymbolData.GetFilename(), DebugInfo, SymbolData.GetContents()); } if (PendingTaskCount.fetch_sub(1, std::memory_order_acq_rel) == 1) { AllTasksDoneEvent->Trigger(); } }, UE::Tasks::ETaskPriority::BackgroundLow)
```

<a id="sym-962803"></a>

## FShaderSymbolExport::NotifyShaderCompiled::__anonca8165370102

Source/Developer/ShaderCompilerCommon/Public/ShaderSymbolExport.h, строка 118 · function

```
FShaderSymbolExport::NotifyShaderCompiled::__anonca8165370102()
```

Лямбда AST · строки 118–133

```
117 Захват лямбды — [this, PlatformSymbolDataCompressed, DebugInfo]
119 Объявляет — TPlatformShaderSymbolData FullSymbolData;
120 Объявляет — FSharedBuffer PlatformSymbolData = PlatformSymbolDataCompressed.Decompress();
121 Объявляет — FMemoryReaderView Ar(PlatformSymbolData.GetView());
122 Операция — Ar << FullSymbolData
124 Перебор — for (const auto& SymbolData : FullSymbolData.GetAllSymbolData())
126   Вызывает WriteSymbolData(SymbolData.GetFilename(), DebugInfo, SymbolData.GetContents())
129 Если (PendingTaskCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
131   Вызывает AllTasksDoneEvent->Trigger()
```

<a id="sym-962804"></a>

## TSpirvForwardIterator::TSpirvForwardIterator

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 21 · function

```
TSpirvForwardIterator::TSpirvForwardIterator()
```

AST · строки 21–24

```
21 Инициализирует — : Ptr(nullptr)
23 Пустое тело функции.
```

<a id="sym-962805"></a>

## TSpirvForwardIterator::TSpirvForwardIterator

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 26 · prototype

```
TSpirvForwardIterator::TSpirvForwardIterator(const TSpirvForwardIterator & Other)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962806"></a>

## TSpirvForwardIterator::operator =

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 27 · prototype

```
TSpirvForwardIterator & TSpirvForwardIterator::operator =(const TSpirvForwardIterator & Other)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-962807"></a>

## TSpirvForwardIterator::TSpirvForwardIterator

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 30 · function

```
TSpirvForwardIterator::TSpirvForwardIterator(T * InPtr,bool bPointsAtHeader=false)
```

AST · строки 30–49

```
30 Инициализирует — : Ptr(InPtr)
34 Если (bPointsAtHeader && Ptr != nullptr)
37   Объявляет — const uint32 MagicNumberValue = Ptr[0];
38   Вызывает check(MagicNumberValue == SpvMagicNumber)
43   Объявляет — const uint32 ZeroCheckValue = Ptr[4];
44   Вызывает checkf(ZeroCheckValue == 0, TEXT("redundancy check for SPIR-V module failed: WORD[4] is non-zero"))
47   Обновляет Ptr операцией += с 5
```

<a id="sym-962808"></a>

## TSpirvForwardIterator::Opcode

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 52 · function

```
SpvOp TSpirvForwardIterator::Opcode() const
```

AST · строки 52–55

```
54 Возвращает static_cast<SpvOp>(*Ptr & SpvOpCodeMask)
```

<a id="sym-962809"></a>

## TSpirvForwardIterator::WordCount

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 58 · function

```
uint32 TSpirvForwardIterator::WordCount() const
```

AST · строки 58–61

```
60 Возвращает (*Ptr >> SpvWordCountShift) & SpvOpCodeMask
```

<a id="sym-962810"></a>

## TSpirvForwardIterator::Operand

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 64 · function

```
uint32 TSpirvForwardIterator::Operand(int32 WordOffset) const
```

Возвращает результат индексирования Ptr значением WordOffset. Проверка допустимости индекса внутри оператора [] зависит от типа Ptr.

AST · строки 64–67

```
66 Возвращает Ptr[WordOffset]
```

<a id="sym-962811"></a>

## TSpirvForwardIterator::OperandAs

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 71 · function

```
TDst TSpirvForwardIterator::OperandAs(int32 WordOffset) const
```

AST · строки 71–74

```
73 Возвращает *reinterpret_cast<const TDst*>(&(Ptr[WordOffset]))
```

<a id="sym-962812"></a>

## TSpirvForwardIterator::OperandAsString

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 77 · function

```
const ANSICHAR * TSpirvForwardIterator::OperandAsString(int32 WordOffset) const
```

AST · строки 77–80

```
79 Возвращает reinterpret_cast<const ANSICHAR*>(&(Ptr[WordOffset]))
```

<a id="sym-962813"></a>

## TSpirvForwardIterator::operator *

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 83 · function

```
T * TSpirvForwardIterator::operator *() const
```

AST · строки 83–86

```
85 Возвращает Ptr
```

<a id="sym-962814"></a>

## TSpirvForwardIterator::operator ++

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 89 · function

```
TSpirvForwardIterator & TSpirvForwardIterator::operator ++()
```

Границы Ctags · строки 89–95

```
91 Объявляет — const uint32 Words = WordCount();
92 Вызывает checkf(Words > 0, TEXT("Invalid SPIR-V instruction with word count of zero"))
93 Обновляет Ptr операцией += с Words
94 Возвращает *this
```

<a id="sym-962815"></a>

## TSpirvForwardIterator::operator ++

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 98 · function

```
TSpirvForwardIterator TSpirvForwardIterator::operator ++(int)
```

AST с фрагментами · строки 98–103

```
100 Объявляет — TSpirvForwardIterator Current(*this);
101 Вызывает this->operator++()
102 Возвращает Current
```

<a id="sym-962816"></a>

## TSpirvForwardIterator::operator ==

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 106 · function

```
bool TSpirvForwardIterator::operator ==(const TSpirvForwardIterator & Other) const
```

Результат определяет оператор == для левого операнда Ptr и правого операнда Other.Ptr.

AST · строки 106–109

```
108 Возвращает Ptr == Other.Ptr
```

<a id="sym-962817"></a>

## TSpirvForwardIterator::operator !=

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 112 · function

```
bool TSpirvForwardIterator::operator !=(const TSpirvForwardIterator & Other) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда Other.Ptr.

AST · строки 112–115

```
114 Возвращает Ptr != Other.Ptr
```

<a id="sym-962818"></a>

## FSpirv::GetByteData

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 130 · function

```
int8 * FSpirv::GetByteData()
```

AST · строки 130–133

```
132 Возвращает reinterpret_cast<int8*>(Data.GetData())
```

<a id="sym-962819"></a>

## FSpirv::GetByteData

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 136 · function

```
const int8 * FSpirv::GetByteData() const
```

AST · строки 136–139

```
138 Возвращает reinterpret_cast<const int8*>(Data.GetData())
```

<a id="sym-962820"></a>

## FSpirv::GetByteSize

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 142 · function

```
int32 FSpirv::GetByteSize() const
```

AST · строки 142–145

```
144 Возвращает Data.Num() * sizeof(uint32)
```

<a id="sym-962821"></a>

## FSpirv::GetWordOffset

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 148 · function

```
uint32 FSpirv::GetWordOffset(const FSpirvConstIterator & Iter,uint32 OperandWordOffset=0) const
```

AST · строки 148–151

```
150 Возвращает static_cast<uint32>(*Iter + OperandWordOffset - Data.GetData())
```

<a id="sym-962822"></a>

## FSpirv::cbegin

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 155 · function

```
FSpirvConstIterator FSpirv::cbegin() const
```

AST · строки 155–158

```
157 Возвращает FSpirvConstIterator(Data.GetData(), /*bPointsAtHeader:*/ true)
```

<a id="sym-962823"></a>

## FSpirv::begin

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 161 · function

```
FSpirvConstIterator FSpirv::begin() const
```

AST · строки 161–164

```
163 Возвращает FSpirvConstIterator(Data.GetData(), /*bPointsAtHeader:*/ true)
```

<a id="sym-962824"></a>

## FSpirv::begin

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 167 · function

```
FSpirvIterator FSpirv::begin()
```

AST · строки 167–170

```
169 Возвращает FSpirvIterator(Data.GetData(), /*bPointsAtHeader:*/ true)
```

<a id="sym-962825"></a>

## FSpirv::cend

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 173 · function

```
FSpirvConstIterator FSpirv::cend() const
```

AST · строки 173–176

```
175 Возвращает FSpirvConstIterator(Data.GetData() + Data.Num())
```

<a id="sym-962826"></a>

## FSpirv::end

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 179 · function

```
FSpirvConstIterator FSpirv::end() const
```

AST · строки 179–182

```
181 Возвращает FSpirvConstIterator(Data.GetData() + Data.Num())
```

<a id="sym-962827"></a>

## FSpirv::end

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 185 · function

```
FSpirvIterator FSpirv::end()
```

AST · строки 185–188

```
187 Возвращает FSpirvIterator(Data.GetData() + Data.Num())
```

<a id="sym-962828"></a>

## SpirvBuiltinToString

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 192 · prototype

```
const TCHAR * SpirvBuiltinToString(const SpvBuiltIn BuiltIn)
```

[Разбор связанной реализации](symbols-0963.md#sym-962602)

Комментарий исходника

```
Returns the string representation of the specified SPIR-V built-in variable, e.g. SpvBuiltInPosition to TEXT("gl_Position"). Returns nullptr for invalid value.
```

<a id="sym-962829"></a>

## FindOffsetToSpirvEntryPoint

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 195 · prototype

```
void FindOffsetToSpirvEntryPoint(const FSpirv & Spirv,const ANSICHAR * EntryPointName,uint32 & OutWordOffsetToEntryPoint,uint32 & OutWordOffsetToMainName)
```

[Разбор связанной реализации](symbols-0963.md#sym-962604)

Комментарий исходника

```
Returns word offset to the entry point (OpEntryPoint) and name of the entry point (OpName). If the respective entry has not been found, the output offset is 0.
```

<a id="sym-962830"></a>

## FindSpirvEntryPoint

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 198 · prototype

```
const ANSICHAR * FindSpirvEntryPoint(const FSpirv & Spirv)
```

[Разбор связанной реализации](symbols-0963.md#sym-962606)

Комментарий исходника

```
Finds the entry point name name.
```

<a id="sym-962831"></a>

## PatchSpirvEntryPointWithCRC

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 201 · prototype

```
const ANSICHAR * PatchSpirvEntryPointWithCRC(FSpirv & Spirv,uint32 & OutCRC)
```

[Разбор связанной реализации](symbols-0963.md#sym-962607)

Комментарий исходника

```
Renames the fixed-size entry point name (which must be "main_00000000_00000000") to the formatted name including a CRC over the module. Returns the new entry point name.
```

<a id="sym-962832"></a>

## ParseSpirvGlobalVariables

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 204 · prototype

```
void ParseSpirvGlobalVariables(const FSpirv & Spirv,SpvStorageClass StorageClass,TArray<FString> & OutVariableNames)
```

[Разбор связанной реализации](symbols-0963.md#sym-962611)

Комментарий исходника

```
Parse global variables (anything but function local variables) of specified storage class from the specified SPIR-V module.
```

<a id="sym-962833"></a>

## ParseSpirvStructureMembers

Source/Developer/ShaderCompilerCommon/Public/SpirvCommon.h, строка 213 · prototype

```
TArray<FSpirvStructureMemberData> ParseSpirvStructureMembers(const FSpirv & Spirv,FAnsiStringView StructureName)
```

[Разбор связанной реализации](symbols-0963.md#sym-962612)

<a id="sym-962834"></a>

## FSpirvReflectBindings::AddDescriptorBinding

Source/Developer/ShaderCompilerCommon/Public/SpirvReflectCommon.h, строка 39 · prototype

```
void FSpirvReflectBindings::AddDescriptorBinding(SpvReflectDescriptorBinding * InBinding)
```

[Разбор связанной реализации](symbols-0963.md#sym-962613)

Комментарий исходника

```
Adds the specified descriptor binding to the corresponding container iff the descriptor is marked as being accessed.
```

<a id="sym-962835"></a>

## FSpirvReflectBindings::GatherDescriptorBindings

Source/Developer/ShaderCompilerCommon/Public/SpirvReflectCommon.h, строка 42 · prototype

```
void FSpirvReflectBindings::GatherDescriptorBindings(const spv_reflect::ShaderModule & SpirvReflection)
```

[Разбор связанной реализации](symbols-0963.md#sym-962614)

Комментарий исходника

```
Gathers all descriptor bindings from the specified SPIRV-Reflect module.
```

<a id="sym-962836"></a>

## FSpirvReflectBindings::GatherInputAttributes

Source/Developer/ShaderCompilerCommon/Public/SpirvReflectCommon.h, строка 45 · prototype

```
void FSpirvReflectBindings::GatherInputAttributes(const spv_reflect::ShaderModule & SpirvReflection)
```

[Разбор связанной реализации](symbols-0963.md#sym-962615)

Комментарий исходника

```
Gathers all input interface variables from the specified SPIRV-Reflect module.
```

<a id="sym-962837"></a>

## FSpirvReflectBindings::GatherOutputAttributes

Source/Developer/ShaderCompilerCommon/Public/SpirvReflectCommon.h, строка 48 · prototype

```
void FSpirvReflectBindings::GatherOutputAttributes(const spv_reflect::ShaderModule & SpirvReflection)
```

[Разбор связанной реализации](symbols-0963.md#sym-962616)

Комментарий исходника

```
Gathers all output interface variables from the specified SPIRV-Reflect module.
```

<a id="sym-962838"></a>

## FSpirvReflectBindings::GatherPushConstants

Source/Developer/ShaderCompilerCommon/Public/SpirvReflectCommon.h, строка 51 · prototype

```
void FSpirvReflectBindings::GatherPushConstants(const spv_reflect::ShaderModule & SpirvReflection)
```

[Разбор связанной реализации](symbols-0963.md#sym-962617)

Комментарий исходника

```
Gathers all push constant variables from the specified SPIRV-Reflect module.
```

<a id="sym-962839"></a>

## FSpirvReflectBindings::AssignInputAttributeLocationsBySemanticIndex

Source/Developer/ShaderCompilerCommon/Public/SpirvReflectCommon.h, строка 54 · prototype

```
void FSpirvReflectBindings::AssignInputAttributeLocationsBySemanticIndex(spv_reflect::ShaderModule & SpirvReflection,const ANSICHAR * SemanticName)
```

[Разбор связанной реализации](symbols-0963.md#sym-962619)

Комментарий исходника

```
Assigns the binding location for all input attributes by its semantic index if their name is equal to 'SemanticName'. Used for vertex shaders where all input attributes have the "ATTRIBUTE" semantic.
```

<a id="sym-962840"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 70 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogOpenGLShaderCompiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-962841"></a>

## ENUM_GL_ENTRYPOINTS

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 92 · prototype

```
ENUM_GL_ENTRYPOINTS(DEFINE_GL_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-509)

Употребления имени в той же области · [строка 251](symbols-0963.md#sym-962847) · [строка 346](symbols-0963.md#sym-962853)

<a id="sym-962842"></a>

## PlatformDummyGLWndproc

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 108 · function

```
LRESULT CALLBACK PlatformDummyGLWndproc(HWND hWnd,uint32 Message,WPARAM wParam,LPARAM lParam)
```

Возвращает результат DefWindowProc с аргументами hWnd, Message, wParam, lParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает DefWindowProc(hWnd, Message, wParam, lParam)
```

<a id="sym-962843"></a>

## PlatformInitPixelFormatForDevice

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 116 · function

```
void PlatformInitPixelFormatForDevice(HDC DeviceContext)
```

AST · строки 116–136

```
119 Объявляет — PIXELFORMATDESCRIPTOR PixelFormatDesc;
120 Вызывает FMemory::Memzero(PixelFormatDesc)
121 Записывает в PixelFormatDesc.nSize значение sizeof(PIXELFORMATDESCRIPTOR)
122 Записывает в PixelFormatDesc.nVersion значение 1
123 Записывает в PixelFormatDesc.dwFlags значение PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER
124 Записывает в PixelFormatDesc.iPixelType значение PFD_TYPE_RGBA
125 Записывает в PixelFormatDesc.cColorBits значение 32
126 Записывает в PixelFormatDesc.cDepthBits значение 0
127 Записывает в PixelFormatDesc.cStencilBits значение 0
128 Записывает в PixelFormatDesc.iLayerType значение PFD_MAIN_PLANE
131 Объявляет — int32 PixelFormat = ChoosePixelFormat(DeviceContext, &PixelFormatDesc);
132 Если (!PixelFormat || !SetPixelFormat(DeviceContext, PixelFormat, &PixelFormatDesc))
134   Вызывает UE_LOGF(LogOpenGLShaderCompiler, Fatal,"Failed to set pixel format for device context.")
```

<a id="sym-962844"></a>

## PlatformCreateDummyGLWindow

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 141 · function

```
void PlatformCreateDummyGLWindow(FPlatformOpenGLContext * OutContext)
```

AST · строки 141–181

```
143 Объявляет — const TCHAR* WindowClassName = TEXT("DummyGLToolsWindow");
146 Объявляет — static bool bInitializedWindowClass = false;
147 Если (!bInitializedWindowClass)
149   Объявляет — WNDCLASS wc;
151   Записывает в bInitializedWindowClass значение true
152   Вызывает FMemory::Memzero(wc)
153   Записывает в wc.style значение CS_OWNDC
154   Записывает в wc.lpfnWndProc значение PlatformDummyGLWndproc
155   Записывает в wc.cbClsExtra значение 0
156   Записывает в wc.cbWndExtra значение 0
157   Записывает в wc.hInstance значение NULL
158   Записывает в wc.hIcon значение NULL
159   Записывает в wc.hCursor значение NULL
160   Записывает в wc.hbrBackground значение (HBRUSH)(COLOR_MENUTEXT)
161   Записывает в wc.lpszMenuName значение NULL
162   Записывает в wc.lpszClassName значение WindowClassName
163   Объявляет — ATOM ClassAtom = ::RegisterClass(&wc);
164   Вызывает check(ClassAtom)
168 Записывает в OutContext->WindowHandle значение CreateWindowEx( WS_EX_WINDOWEDGE, WindowClassName, NULL, WS_POPUP, CW_USEDEFAULT, CW_USEDEFAULT, CW_USEDEFAULT, CW_USEDEFAULT, NULL, NULL, NULL, NULL)
175 Вызывает check(OutContext->WindowHandle)
178 Записывает в OutContext->DeviceContext значение GetDC(OutContext->WindowHandle)
179 Вызывает check(OutContext->DeviceContext)
180 Вызывает PlatformInitPixelFormatForDevice(OutContext->DeviceContext)
```

<a id="sym-962845"></a>

## PlatformCreateOpenGLContextCore

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 186 · function

```
void PlatformCreateOpenGLContextCore(FPlatformOpenGLContext * OutContext,int MajorVersion,int MinorVersion,HGLRC InParentContext)
```

AST · строки 186–203

```
188 Вызывает check(wglCreateContextAttribsARB)
189 Вызывает check(OutContext)
190 Вызывает check(OutContext->DeviceContext)
192 Объявляет — int AttribList[] = { WGL_CONTEXT_MAJOR_VERSION_ARB, MajorVersion, WGL_CONTEXT_MINOR_VERSION_ARB, MinorVersion, WGL_CONTEXT_FLAGS_ARB, WGL_CONTEXT_FORWARD_COMPATIBLE_BIT_ARB | WGL_CONTEXT_DEBUG_BIT_ARB, WGL_CONTEXT_PROFILE_MASK_ARB, WGL_CONTEXT_CORE_PROFILE_BIT_ARB, 0 };
201 Записывает в OutContext->OpenGLContext значение wglCreateContextAttribsARB(OutContext->DeviceContext, InParentContext, AttribList)
202 Вызывает check(OutContext->OpenGLContext)
```

<a id="sym-962846"></a>

## PlatformMakeGLContextCurrent

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 208 · function

```
void PlatformMakeGLContextCurrent(FPlatformOpenGLContext * Context)
```

AST · строки 208–212

```
210 Вызывает check(Context && Context->OpenGLContext && Context->DeviceContext)
211 Вызывает wglMakeCurrent(Context->DeviceContext, Context->OpenGLContext)
```

<a id="sym-962847"></a>

## PlatformInitOpenGL

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 217 · function

```
void PlatformInitOpenGL(void * & ContextPtr,void * & PrevContextPtr,int InMajorVersion,int InMinorVersion)
```

AST с фрагментами · строки 217–264

```
219 Объявляет — static FPlatformOpenGLContext ShaderCompileContext = {0};
221 Записывает в ContextPtr значение (void*)wglGetCurrentDC()
222 Записывает в PrevContextPtr значение (void*)wglGetCurrentContext()
224 Если (ShaderCompileContext.OpenGLContext == NULL && InMajorVersion && InMinorVersion)
226   Вызывает PlatformCreateDummyGLWindow(&ShaderCompileContext)
229   Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS if (wglCreateContextAttribsARB == NULL)
234   Записывает в ShaderCompileContext.OpenGLContext значение wglCreateContext(ShaderCompileContext.DeviceContext)
235   Вызывает check(ShaderCompileContext.OpenGLContext)
236   Вызывает PlatformMakeGLContextCurrent(&ShaderCompileContext)
237   Записывает в wglCreateContextAttribsARB значение (PFNWGLCREATECONTEXTATTRIBSARBPROC)wglGetProcAddress("wglCreateContextAttribsARB")
238   Вызывает check(wglCreateContextAttribsARB)
239   Вызывает wglDeleteContext(ShaderCompileContext.OpenGLContext)
243   Вызывает PlatformCreateOpenGLContextCore(&ShaderCompileContext, InMajorVersion, InMinorVersion, /*InParentContext=*/ NULL)
244   Вызывает check(ShaderCompileContext.OpenGLContext)
245   Вызывает PlatformMakeGLContextCurrent(&ShaderCompileContext)
247   Если (glCreateShader == NULL)
250     Операция — #define GET_GL_ENTRYPOINTS(Type,Func) Func = (Type)wglGetProcAddress(#Func);
251     Вызывает ENUM_GL_ENTRYPOINTS(GET_GL_ENTRYPOINTS)
254     Объявляет — bool bFoundAllEntryPoints = true;
255     Операция — #define CHECK_GL_ENTRYPOINTS(Type,Func) if (Func == NULL) { bFoundAllEntryPoints = false; UE_LOGF(LogOpenGLShaderCompiler, Warning, "Failed to find entry point for %ls", TEXT(#Func)); }
256     Вызывает ENUM_GL_ENTRYPOINTS(CHECK_GL_ENTRYPOINTS)
257     Вызывает checkf(bFoundAllEntryPoints, TEXT("Failed to find all OpenGL entry points."))
261   Операция — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS
263 Вызывает PlatformMakeGLContextCurrent(&ShaderCompileContext)
```

<a id="sym-962848"></a>

## PlatformReleaseOpenGL

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 265 · function

```
void PlatformReleaseOpenGL(void * ContextPtr,void * PrevContextPtr)
```

AST · строки 265–268

```
267 Вызывает wglMakeCurrent((HDC)ContextPtr, (HGLRC)PrevContextPtr)
```

<a id="sym-962849"></a>

## GLFuncPointers::ENUM_GL_ENTRYPOINTS

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 286 · prototype

```
GLFuncPointers::ENUM_GL_ENTRYPOINTS(DEFINE_GL_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-509)

<a id="sym-962850"></a>

## _PlatformCreateDummyGLWindow

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 291 · function

```
void _PlatformCreateDummyGLWindow(FPlatformOpenGLContext * OutContext)
```

AST · строки 291–299

```
293 Объявляет — static bool bInitializedWindowClass = false;
296 Записывает в OutContext->hWnd значение SDL_CreateWindow(NULL, 1, 1, SDL_WINDOW_OPENGL | SDL_WINDOW_BORDERLESS | SDL_WINDOW_HIDDEN | SDL_WINDOW_UTILITY )
```

<a id="sym-962851"></a>

## _PlatformCreateOpenGLContextCore

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 301 · function

```
void _PlatformCreateOpenGLContextCore(FPlatformOpenGLContext * OutContext)
```

AST · строки 301–309

```
303 Вызывает check(OutContext)
304 Объявляет — SDL_HWindow PrevWindow = SDL_GL_GetCurrentWindow();
305 Объявляет — SDL_HGLContext PrevContext = SDL_GL_GetCurrentContext();
307 Записывает в OutContext->hGLContext значение SDL_GL_CreateContext(OutContext->hWnd)
308 Вызывает SDL_GL_MakeCurrent(PrevWindow, PrevContext)
```

<a id="sym-962852"></a>

## _ContextMakeCurrent

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 311 · function

```
void _ContextMakeCurrent(SDL_HWindow hWnd,SDL_HGLContext hGLDC)
```

AST · строки 311–315

```
313 Объявляет — GLint Result = SDL_GL_MakeCurrent( hWnd, hGLDC );
314 Вызывает check(!Result)
```

<a id="sym-962853"></a>

## PlatformInitOpenGL

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 317 · function

```
void PlatformInitOpenGL(void * & ContextPtr,void * & PrevContextPtr,int InMajorVersion,int InMinorVersion)
```

AST · строки 317–399

```
319 Объявляет — static bool bInitialized = (SDL_GL_GetCurrentWindow() != NULL) && (SDL_GL_GetCurrentContext() != NULL);
321 Если (!bInitialized)
323   Вызывает check(InMajorVersion > 3 || (InMajorVersion == 3 && InMinorVersion >= 2))
324   Если (SDL_WasInit(0) == 0)
326     Вызывает SDL_Init(SDL_INIT_VIDEO)
328   Иначе
330     Объявляет — Uint32 InitializedSubsystemsMask = SDL_WasInit(SDL_INIT_VIDEO);
331     Если ((InitializedSubsystemsMask & SDL_INIT_VIDEO) == 0)
333       Вызывает SDL_InitSubSystem(SDL_INIT_VIDEO)
337   Если (SDL_GL_LoadLibrary(NULL))
339     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Fatal, "Unable to dynamically load libGL: %ls", ANSI_TO_TCHAR(SDL_GetError()))
342   Если (glCreateShader == nullptr)
345     Операция — #define GET_GL_ENTRYPOINTS(Type,Func) GLFuncPointers::Func = reinterpret_cast<Type>(SDL_GL_GetProcAddress(#Func));
346     Вызывает ENUM_GL_ENTRYPOINTS(GET_GL_ENTRYPOINTS)
349     Объявляет — bool bFoundAllEntryPoints = true;
350     Операция — #define CHECK_GL_ENTRYPOINTS(Type,Func) if (Func == nullptr) { bFoundAllEntryPoints = false; UE_LOGF(LogOpenGLShaderCompiler, Warning, "Failed to find entry point for %ls", TEXT(#Func)); }
351     Вызывает ENUM_GL_ENTRYPOINTS(CHECK_GL_ENTRYPOINTS)
352     Вызывает checkf(bFoundAllEntryPoints, TEXT("Failed to find all OpenGL entry points."))
355   Если (SDL_GL_SetAttribute( SDL_GL_CONTEXT_MAJOR_VERSION, InMajorVersion))
357     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Fatal, "Failed to set GL major version: %ls", ANSI_TO_TCHAR(SDL_GetError()))
360   Если (SDL_GL_SetAttribute( SDL_GL_CONTEXT_MINOR_VERSION, InMinorVersion))
362     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Fatal, "Failed to set GL minor version: %ls", ANSI_TO_TCHAR(SDL_GetError()))
365   Если (SDL_GL_SetAttribute( SDL_GL_CONTEXT_FLAGS, SDL_GL_CONTEXT_FORWARD_COMPATIBLE_FLAG))
367     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Fatal, "Failed to set GL flags: %ls", ANSI_TO_TCHAR(SDL_GetError()))
370   Если (SDL_GL_SetAttribute( SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_CORE))
372     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Fatal, "Failed to set GL mask/profile: %ls", ANSI_TO_TCHAR(SDL_GetError()))
376   Объявляет — FPlatformOpenGLContext DummyContext;
377   Вызывает _PlatformCreateDummyGLWindow(&DummyContext)
378   Вызывает _PlatformCreateOpenGLContextCore(&DummyContext)
380   Если (DummyContext.hGLContext)
382     Вызывает _ContextMakeCurrent(DummyContext.hWnd, DummyContext.hGLContext)
384   Иначе
386     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Fatal, "OpenGL %d.%d not supported by driver", InMajorVersion, InMinorVersion)
387     Завершает вызов без значения
390   Записывает в PrevContextPtr значение NULL
391   Записывает в ContextPtr значение DummyContext.hGLContext
392   Записывает в bInitialized значение true
395 Записывает в PrevContextPtr значение reinterpret_cast<void*>(SDL_GL_GetCurrentContext())
396 Объявляет — SDL_HGLContext NewContext = SDL_GL_CreateContext(SDL_GL_GetCurrentWindow());
397 Вызывает SDL_GL_MakeCurrent(SDL_GL_GetCurrentWindow(), NewContext)
398 Записывает в ContextPtr значение reinterpret_cast<void*>(NewContext)
```

<a id="sym-962854"></a>

## PlatformReleaseOpenGL

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 401 · function

```
void PlatformReleaseOpenGL(void * ContextPtr,void * PrevContextPtr)
```

AST · строки 401–405

```
403 Вызывает SDL_GL_MakeCurrent(SDL_GL_GetCurrentWindow(), reinterpret_cast<SDL_HGLContext>(PrevContextPtr))
404 Вызывает SDL_GL_DestroyContext(reinterpret_cast<SDL_HGLContext>(ContextPtr))
```

<a id="sym-962855"></a>

## PlatformInitOpenGL

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 407 · function

```
void PlatformInitOpenGL(void * & ContextPtr,void * & PrevContextPtr,int InMajorVersion,int InMinorVersion)
```

AST · строки 407–438

```
409 Вызывает check(InMajorVersion > 3 || (InMajorVersion == 3 && InMinorVersion >= 2))
411 Объявляет — CGLPixelFormatAttribute AttribList[] = { kCGLPFANoRecovery, kCGLPFAAccelerated, kCGLPFAOpenGLProfile, (CGLPixelFormatAttribute)kCGLOGLPVersion_3_2_Core, (CGLPixelFormatAttribute)0 };
420 Объявляет — CGLPixelFormatObj PixelFormat;
421 Объявляет — GLint NumFormats = 0;
422 Объявляет — CGLError Error = CGLChoosePixelFormat(AttribList, &PixelFormat, &NumFormats);
423 Вызывает check(Error == kCGLNoError)
425 Объявляет — CGLContextObj ShaderCompileContext;
426 Записывает в Error значение CGLCreateContext(PixelFormat, NULL, &ShaderCompileContext)
427 Вызывает check(Error == kCGLNoError)
429 Записывает в Error значение CGLDestroyPixelFormat(PixelFormat)
430 Вызывает check(Error == kCGLNoError)
432 Записывает в PrevContextPtr значение (void*)CGLGetCurrentContext()
434 Записывает в Error значение CGLSetCurrentContext(ShaderCompileContext)
435 Вызывает check(Error == kCGLNoError)
437 Записывает в ContextPtr значение (void*)ShaderCompileContext
```

<a id="sym-962856"></a>

## PlatformReleaseOpenGL

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 439 · function

```
void PlatformReleaseOpenGL(void * ContextPtr,void * PrevContextPtr)
```

AST · строки 439–450

```
441 Объявляет — CGLContextObj ShaderCompileContext = (CGLContextObj)ContextPtr;
442 Объявляет — CGLContextObj PreviousShaderCompileContext = (CGLContextObj)PrevContextPtr;
443 Объявляет — CGLError Error;
445 Записывает в Error значение CGLSetCurrentContext(PreviousShaderCompileContext)
446 Вызывает check(Error == kCGLNoError)
448 Записывает в Error значение CGLDestroyContext(ShaderCompileContext)
449 Вызывает check(Error == kCGLNoError)
```

<a id="sym-962857"></a>

## UE_ARRAY_COUNT

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 472 · prototype

```
static_assert (==SF_NumFrequencies,"Frequency table size mismatch.") UE_ARRAY_COUNT(GLFrequencyTable)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-962858"></a>

## IsDigit

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 474 · function

```
bool IsDigit(TCHAR Char)
```

AST · строки 474–477

```
476 Возвращает Char >= '0' && Char <= '9'
```

<a id="sym-962859"></a>

## ParseGlslError

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 484 · function

```
void ParseGlslError(TArray<FShaderCompilerError> & OutErrors,const FString & InLine)
```

AST · строки 484–518

```
486 Объявляет — const TCHAR* ErrorPrefix = TEXT("error: 0:");
487 Объявляет — const TCHAR* p = *InLine;
488 Если (FCString::Strnicmp(p, ErrorPrefix, 9) == 0)
490   Объявляет — FString ErrorMsg;
491   Объявляет — int32 LineNumber = 0;
492   Обновляет p операцией += с FCString::Strlen(ErrorPrefix)
495   Цикл с условием — while (*p && !IsDigit(*p))
495     Операция — p++
496   Цикл с условием — while (*p && IsDigit(*p))
498     Записывает в LineNumber значение 10 * LineNumber + (*p++ - TEXT('0'))
502   Цикл с условием — while (*p && !FChar::IsAlnum(*p))
502     Операция — p++
503   Записывает в ErrorMsg значение p
506   Если (ErrorMsg.Len() > 0)
510     Объявляет — FShaderCompilerError& CompilerError = OutErrors.AddDefaulted_GetRef();
511     Записывает в CompilerError.StrippedErrorMessage значение FString::Printf( TEXT("driver compile error(%d): %s"), LineNumber, *ErrorMsg )
```

<a id="sym-962860"></a>

## ParseIdentifierANSI

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 520 · function

```
TArray<ANSICHAR> ParseIdentifierANSI(const FString & Str)
```

AST · строки 520–531

```
522 Объявляет — TArray<ANSICHAR> Result;
523 Вызывает Result.Reserve(Str.Len())
524 Цикл — for (int32 Index = 0; Index < Str.Len(); ++Index)
526   Вызывает Result.Add(FChar::ToLower((ANSICHAR)Str[Index]))
528 Вызывает Result.Add('\0')
530 Возвращает Result
```

<a id="sym-962861"></a>

## ParseNumber

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 533 · function

```
uint32 ParseNumber(const TCHAR * Str)
```

AST · строки 533–541

```
535 Объявляет — uint32 Num = 0;
536 Цикл с условием — while (*Str && IsDigit(*Str))
538   Записывает в Num значение Num * 10 + *Str++ - '0'
540 Возвращает Num
```

<a id="sym-962862"></a>

## PlatformSupportsOfflineCompilationInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 556 · prototype

```
bool PlatformSupportsOfflineCompilationInternal(const GLSLVersion ShaderVersion)
```

[Разбор связанной реализации](symbols-0963.md#sym-962894)

<a id="sym-962863"></a>

## FillDeviceCapsOfflineCompilationInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 557 · prototype

```
void FillDeviceCapsOfflineCompilationInternal(struct FDeviceCapabilities & Capabilities,const GLSLVersion ShaderVersion)
```

[Разбор связанной реализации](symbols-0963.md#sym-962891)

<a id="sym-962864"></a>

## MoveHashLines

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 558 · prototype

```
bool MoveHashLines(FAnsiString & Destination,FAnsiString & Source)
```

[Разбор связанной реализации](symbols-0963.md#sym-962892)

<a id="sym-962865"></a>

## PrepareCodeForOfflineCompilationInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 559 · prototype

```
FAnsiString PrepareCodeForOfflineCompilationInternal(const GLSLVersion ShaderVersion,EShaderFrequency Frequency,const ANSICHAR * InShaderSource)
```

[Разбор связанной реализации](symbols-0963.md#sym-962893)

<a id="sym-962866"></a>

## PlatformCompileOfflineInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 560 · prototype

```
void PlatformCompileOfflineInternal(const FShaderCompilerInput & Input,FShaderCompilerOutput & ShaderOutput,const ANSICHAR * ShaderSource,const GLSLVersion ShaderVersion)
```

[Разбор связанной реализации](symbols-0963.md#sym-962896)

<a id="sym-962867"></a>

## CompileOfflineInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 561 · prototype

```
void CompileOfflineInternal(const FShaderCompilerInput & Input,FShaderCompilerOutput & Output,const GLSLVersion ShaderVersion,const ANSICHAR * InShaderSource)
```

[Разбор связанной реализации](symbols-0963.md#sym-962895)

<a id="sym-962868"></a>

## BuildShaderOutputInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 571 · function

```
void BuildShaderOutputInternal(FShaderCompilerOutput & ShaderOutput,const FShaderCompilerInput & ShaderInput,const FShaderParameterParser & ShaderParameterParser,const ANSICHAR * InShaderSource,int32 SourceLen,GLSLVersion Version)
```

AST · строки 571–905

```
579 Объявляет — const ANSICHAR* USFSource = InShaderSource;
580 Объявляет — CrossCompiler::FHlslccHeader CCHeader;
581 Если (!CCHeader.Read(USFSource, SourceLen))
583   Вызывает UE_LOGF(LogOpenGLShaderCompiler, Error, "Bad hlslcc header found")
586 Если (*USFSource != '#')
588   Вызывает UE_LOGF(LogOpenGLShaderCompiler, Error, "Bad hlslcc header found! Missing '#'!")
591 Объявляет — FOpenGLCodeHeader Header = {0};
592 Объявляет — FShaderResourceTable SRT {};
593 Объявляет — EShaderFrequency Frequency = (EShaderFrequency)ShaderOutput.Target.Frequency;
595 Объявляет — TBitArray<> UsedUniformBufferSlots;
596 Вызывает UsedUniformBufferSlots.Init(false, 32)
599 Записывает в Header.GlslMarker значение 0x474c534c
600 Выбор ветви — switch (Frequency)
602   Ветка SF_Vertex
603     Записывает в Header.FrequencyMarker значение 0x5653
604     Выходит из ближайшего цикла или switch — break;
605   Ветка SF_Pixel
606     Записывает в Header.FrequencyMarker значение 0x5053
607     Выходит из ближайшего цикла или switch — break;
608   Ветка SF_Geometry
609     Записывает в Header.FrequencyMarker значение 0x4753
610     Выходит из ближайшего цикла или switch — break;
611   Ветка SF_Compute
612     Записывает в Header.FrequencyMarker значение 0x4353
613     Выходит из ближайшего цикла или switch — break;
614   Ветка default
615     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Fatal, "Invalid shader frequency: %d", (int32)Frequency)
618 Объявляет — static const FString AttributePrefix = TEXT("in_ATTRIBUTE");
619 Объявляет — static const FString AttributeVarPrefix = TEXT("in_var_ATTRIBUTE");
620 Объявляет — static const FString GL_Prefix = TEXT("gl_");
621 Перебор — for (auto& Input : CCHeader.Inputs)
624   Если (Frequency == SF_Vertex && Input.Name.StartsWith(AttributePrefix))
626     Объявляет — int32 AttributeIndex = ParseNumber(*Input.Name + AttributePrefix.Len());
627     Вызывает Header.Bindings.InOutMask.EnableField(AttributeIndex)
629   Иначе
629     Если (Frequency == SF_Vertex && Input.Name.StartsWith(AttributeVarPrefix))
631       Объявляет — int32 AttributeIndex = ParseNumber(*Input.Name + AttributeVarPrefix.Len());
632       Вызывает Header.Bindings.InOutMask.EnableField(AttributeIndex)
635     Иначе
635       Если (!Input.Name.StartsWith(GL_Prefix))
637         Объявляет — FOpenGLShaderVarying Var;
638         Записывает в Var.Location значение Input.Index
639         Записывает в Var.Varying значение ParseIdentifierANSI(Input.Name)
640         Вызывает Header.Bindings.InputVaryings.Add(Var)
644 Объявляет — static const FString TargetPrefix = "out_Target";
645 Объявляет — static const FString GL_FragDepth = "gl_FragDepth";
646 Перебор — for (auto& Output : CCHeader.Outputs)
649   Если (Frequency == SF_Pixel && Output.Name.StartsWith(TargetPrefix))
651     Объявляет — uint8 TargetIndex = ParseNumber(*Output.Name + TargetPrefix.Len());
652     Вызывает Header.Bindings.InOutMask.EnableField(TargetIndex)
655   Иначе
655     Если (Frequency == SF_Pixel && Output.Name.Equals(GL_FragDepth))
657       Вызывает Header.Bindings.InOutMask.EnableField(CrossCompiler::FShaderBindingInOutMask::DepthStencilMaskIndex)
660     Иначе
660       Если (!Output.Name.StartsWith(GL_Prefix))
662         Объявляет — FOpenGLShaderVarying Var;
663         Записывает в Var.Location значение Output.Index
664         Записывает в Var.Varying значение ParseIdentifierANSI(Output.Name)
665         Вызывает Header.Bindings.OutputVaryings.Add(Var)
669 Объявляет — TMap<FString, FString> BindingNameMap;
672 Перебор — for (auto& UniformBlock : CCHeader.UniformBlocks)
674   Объявляет — uint16 UBIndex = UniformBlock.Index;
676   Записывает в UsedUniformBufferSlots[UBIndex] значение true
677   Вызывает HandleReflectedUniformBuffer(ShaderInput, UniformBlock.Name, UBIndex, ShaderOutput)
678   Операция — Header.Bindings.NumUniformBuffers++
681 Объявляет — const uint16 BytesPerComponent = 4;
684 Объявляет — FString GlobalIgnoreStrings[] = { TEXT("gl_LastFragDepthARM"), TEXT("ARM_shader_framebuffer_fetch_depth_stencil"), };
691 Объявляет — TMap<ANSICHAR, uint16> PackedGlobalArraySize;
692 Перебор — for (auto& PackedGlobal : CCHeader.PackedGlobals)
694   Объявляет — bool bIgnore = false;
695   Цикл — for (uint32_t i = 0; i < UE_ARRAY_COUNT(GlobalIgnoreStrings); ++i)
697     Если (PackedGlobal.Name.StartsWith(GlobalIgnoreStrings[i]))
699       Записывает в bIgnore значение true
700       Выходит из ближайшего цикла или switch — break;
704   Если (bIgnore)
705     Переходит к следующей итерации — continue;
707   Вызывает HandleReflectedGlobalConstantBufferMember( ShaderInput, ShaderParameterParser, PackedGlobal.Name, PackedGlobal.PackedType, PackedGlobal.Offset* BytesPerComponent, PackedGlobal.Count* BytesPerComponent, ShaderOutput )
717   Объявляет — uint16& Size = PackedGlobalArraySize.FindOrAdd(PackedGlobal.PackedType);
718   Записывает в Size значение FMath::Max<uint16>(BytesPerComponent * (PackedGlobal.Offset + PackedGlobal.Count), Size)
722 Объявляет — TMap<int, TMap<ANSICHAR, uint16> > PackedUniformBuffersSize;
723 Перебор — for (auto& PackedUB : CCHeader.PackedUBs)
725   Записывает в UsedUniformBufferSlots[PackedUB.Attribute.Index] значение true
726   Вызывает HandleReflectedUniformBuffer(ShaderInput, PackedUB.Attribute.Name, PackedUB.Attribute.Index, ShaderOutput)
727   Операция — Header.Bindings.NumUniformBuffers++
736 Операция — enum EFlattenUBState { Unknown, GroupedUBs, FlattenedUBs, }
742 Объявляет — EFlattenUBState UBState = Unknown;
743 Перебор — for (auto& PackedUBCopy : CCHeader.PackedUBCopies)
745   Объявляет — CrossCompiler::FUniformBufferCopyInfo CopyInfo;
746   Записывает в CopyInfo.SourceUBIndex значение PackedUBCopy.SourceUB
747   Записывает в CopyInfo.SourceOffsetInFloats значение PackedUBCopy.SourceOffset
748   Записывает в CopyInfo.DestUBIndex значение PackedUBCopy.DestUB
749   Записывает в CopyInfo.DestUBTypeName значение PackedUBCopy.DestPackedType
750   Записывает в CopyInfo.DestUBTypeIndex значение CrossCompiler::PackedTypeNameToTypeIndex(CopyInfo.DestUBTypeName)
751   Записывает в CopyInfo.DestOffsetInFloats значение PackedUBCopy.DestOffset
752   Записывает в CopyInfo.SizeInFloats значение PackedUBCopy.Count
754   Вызывает Header.UniformBuffersCopyInfo.Add(CopyInfo)
756   Объявляет — auto& UniformBufferSize = PackedUniformBuffersSize.FindOrAdd(CopyInfo.DestUBIndex);
757   Объявляет — uint16& Size = UniformBufferSize.FindOrAdd(CopyInfo.DestUBTypeName);
758   Записывает в Size значение FMath::Max<uint16>(BytesPerComponent * (CopyInfo.DestOffsetInFloats + CopyInfo.SizeInFloats), Size)
760   Вызывает check(UBState == Unknown || UBState == GroupedUBs)
761   Записывает в UBState значение GroupedUBs
764 Перебор — for (auto& PackedUBCopy : CCHeader.PackedUBGlobalCopies)
766   Объявляет — CrossCompiler::FUniformBufferCopyInfo CopyInfo;
767   Записывает в CopyInfo.SourceUBIndex значение PackedUBCopy.SourceUB
768   Записывает в CopyInfo.SourceOffsetInFloats значение PackedUBCopy.SourceOffset
769   Записывает в CopyInfo.DestUBIndex значение PackedUBCopy.DestUB
770   Записывает в CopyInfo.DestUBTypeName значение PackedUBCopy.DestPackedType
771   Записывает в CopyInfo.DestUBTypeIndex значение CrossCompiler::PackedTypeNameToTypeIndex(CopyInfo.DestUBTypeName)
772   Записывает в CopyInfo.DestOffsetInFloats значение PackedUBCopy.DestOffset
773   Записывает в CopyInfo.SizeInFloats значение PackedUBCopy.Count
775   Вызывает Header.UniformBuffersCopyInfo.Add(CopyInfo)
777   Объявляет — uint16& Size = PackedGlobalArraySize.FindOrAdd(CopyInfo.DestUBTypeName);
778   Записывает в Size значение FMath::Max<uint16>(BytesPerComponent * (CopyInfo.DestOffsetInFloats + CopyInfo.SizeInFloats), Size)
780   Вызывает check(UBState == Unknown || UBState == FlattenedUBs)
781   Записывает в UBState значение FlattenedUBs
784 Записывает в Header.Bindings.bFlattenUB значение (UBState == FlattenedUBs)
787 Вызывает Header.Bindings.PackedGlobalArrays.Reserve(PackedGlobalArraySize.Num())
788 Цикл — for (auto Iterator = PackedGlobalArraySize.CreateIterator(); Iterator; ++Iterator)
790   Объявляет — ANSICHAR TypeName = Iterator.Key();
791   Объявляет — uint16 Size = Iterator.Value();
792   Записывает в Size значение (Size + 0xf) & (~0xf)
793   Объявляет — CrossCompiler::FPackedArrayInfo Info;
794   Записывает в Info.Size значение Size
795   Записывает в Info.TypeName значение TypeName
796   Записывает в Info.TypeIndex значение CrossCompiler::PackedTypeNameToTypeIndex(TypeName)
797   Вызывает Header.Bindings.PackedGlobalArrays.Add(Info)
801 Вызывает Header.Bindings.PackedUniformBuffers.Reserve(PackedUniformBuffersSize.Num())
802 Цикл — for (auto Iterator = PackedUniformBuffersSize.CreateIterator(); Iterator; ++Iterator)
804   Объявляет — auto& ArraySizes = Iterator.Value();
805   Объявляет — TArray<CrossCompiler::FPackedArrayInfo> InfoArray;
806   Вызывает InfoArray.Reserve(ArraySizes.Num())
807   Цикл — for (auto IterSizes = ArraySizes.CreateIterator(); IterSizes; ++IterSizes)
809     Объявляет — ANSICHAR TypeName = IterSizes.Key();
810     Объявляет — uint16 Size = IterSizes.Value();
811     Записывает в Size значение (Size + 0xf) & (~0xf)
812     Объявляет — CrossCompiler::FPackedArrayInfo Info;
813     Записывает в Info.Size значение Size
814     Записывает в Info.TypeName значение TypeName
815     Записывает в Info.TypeIndex значение CrossCompiler::PackedTypeNameToTypeIndex(TypeName)
816     Вызывает InfoArray.Add(Info)
820   Вызывает InfoArray.Sort([](const CrossCompiler::FPackedArrayInfo& A, const CrossCompiler::FPackedArrayInfo& B) { return A.TypeIndex < B.TypeIndex; })
825   Вызывает Header.Bindings.PackedUniformBuffers.Add(InfoArray)
829 Перебор — for (auto& Sampler : CCHeader.Samplers)
831   Вызывает HandleReflectedShaderResource(Sampler.Name, Sampler.Offset, Sampler.Count, ShaderOutput)
833   Записывает в Header.Bindings.NumSamplers значение FMath::Max<uint8>( Header.Bindings.NumSamplers, Sampler.Offset + Sampler.Count )
838   Перебор — for (auto& SamplerState : Sampler.SamplerStates)
840     Вызывает HandleReflectedShaderSampler(SamplerState, Sampler.Offset, Sampler.Count, ShaderOutput)
845 Перебор — for (auto& UAV : CCHeader.UAVs)
847   Вызывает HandleReflectedShaderUAV(UAV.Name, UAV.Offset, UAV.Count, ShaderOutput)
849   Записывает в Header.Bindings.NumUAVs значение FMath::Max<uint8>( Header.Bindings.NumSamplers, UAV.Offset + UAV.Count )
855 Записывает в Header.ShaderName значение CCHeader.Name
856 Записывает в ShaderOutput.bSucceeded значение true
861 Объявляет — FShaderCompilerResourceTable GenericSRT;
862 Вызывает BuildResourceTableMapping(ShaderInput.Environment.ResourceTableMap, ShaderInput.Environment.UniformBufferMap, UsedUniformBufferSlots, ShaderOutput.ParameterMap, GenericSRT)
863 Вызывает CullGlobalUniformBuffers(ShaderInput.Environment.UniformBufferMap, ShaderOutput.ParameterMap)
865 Вызывает UE::ShaderCompilerCommon::BuildShaderResourceTable(GenericSRT, SRT)
868 Объявляет — constexpr int32 MaxSamplers = 16;
870 Если (Header.Bindings.NumSamplers > MaxSamplers)
872   Записывает в ShaderOutput.bSucceeded значение false
873   Объявляет — FShaderCompilerError& NewError = ShaderOutput.Errors.AddDefaulted_GetRef();
874   Записывает в NewError.StrippedErrorMessage значение FString::Printf(TEXT("shader uses %d samplers exceeding the limit of %d"), Header.Bindings.NumSamplers, MaxSamplers)
878 Иначе
878   Если (ShaderOutput.bSucceeded)
881     Объявляет — FMemoryWriter Ar(ShaderOutput.ShaderCode.GetWriteAccess(), true);
882     Вызывает Header.Serialize(Ar, SRT)
884     Вызывает Ar.Serialize((void*)USFSource, SourceLen + 1 - (USFSource - InShaderSource))
886     Записывает в ShaderOutput.ModifiedShaderSource значение USFSource
888     Если (ShaderInput.Environment.CompilerFlags.Contains(CFLAG_ExtraShaderData))
890       Вызывает ShaderOutput.ShaderCode.AddOptionalData(FShaderCodeName::Key, TCHAR_TO_UTF8(*ShaderInput.GenerateShaderName()))
894     Если (ShaderInput.ExtraSettings.OfflineCompilerPath.Len() > 0)
896       Вызывает CompileOfflineInternal(ShaderInput, ShaderOutput, Version, USFSource)
898     Иначе
900       Записывает в ShaderOutput.NumInstructions значение 0
903     Записывает в ShaderOutput.NumTextureSamplers значение Header.Bindings.NumSamplers
```

<a id="sym-962869"></a>

## BuildShaderOutputInternal::__anon21a129000102

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 821 · function

```
BuildShaderOutputInternal::__anon21a129000102(const CrossCompiler::FPackedArrayInfo& A, const CrossCompiler::FPackedArrayInfo& B)
```

Лямбда AST · строки 821–823

```
820 Захват лямбды — []
822 Возвращает A.TypeIndex < B.TypeIndex
```

<a id="sym-962870"></a>

## ConvertOpenGLVersionFromGLSLVersionInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 907 · function

```
void ConvertOpenGLVersionFromGLSLVersionInternal(GLSLVersion InVersion,int & OutMajorVersion,int & OutMinorVersion)
```

AST · строки 907–926

```
909 Выбор ветви — switch(InVersion)
911   Ветка GLSL_150_ES3_1
912     Записывает в OutMajorVersion значение 3
913     Записывает в OutMinorVersion значение 2
914     Выходит из ближайшего цикла или switch — break;
915   Ветка GLSL_ES3_1_ANDROID
916     Записывает в OutMajorVersion значение 0
917     Записывает в OutMinorVersion значение 0
918     Выходит из ближайшего цикла или switch — break;
919   Ветка default
921     Вызывает check(0)
922     Записывает в OutMajorVersion значение 0
923     Записывает в OutMinorVersion значение 0
924     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962871"></a>

## PrecompileShaderInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 936 · function

```
void PrecompileShaderInternal(FShaderCompilerOutput & ShaderOutput,const FShaderCompilerInput & ShaderInput,const FShaderParameterParser & ShaderParameterParser,const ANSICHAR * ShaderSource,GLSLVersion Version)
```

AST · строки 936–1025

```
938 Вызывает check(ShaderInput.Target.Frequency < SF_NumFrequencies)
941 Объявляет — GLenum GLFrequency = GLFrequencyTable[ShaderInput.Target.Frequency];
942 Если (GLFrequency == GL_NONE)
944   Записывает в ShaderOutput.bSucceeded значение false
945   Объявляет — FShaderCompilerError& NewError = ShaderOutput.Errors.AddDefaulted_GetRef();
946   Записывает в NewError.StrippedErrorMessage значение FString::Printf(TEXT("%s shaders not supported for use in OpenGL."), CrossCompiler::GetFrequencyName((EShaderFrequency)ShaderInput.Target.Frequency))
947   Завершает вызов без значения
952 Объявляет — void* ContextPtr;
953 Объявляет — void* PrevContextPtr;
954 Объявляет — int MajorVersion = 0;
955 Объявляет — int MinorVersion = 0;
956 Вызывает ConvertOpenGLVersionFromGLSLVersionInternal(Version, MajorVersion, MinorVersion)
957 Вызывает PlatformInitOpenGL(ContextPtr, PrevContextPtr, MajorVersion, MinorVersion)
959 Объявляет — GLint SourceLen = FCStringAnsi::Strlen(ShaderSource);
960 Объявляет — GLuint Shader = glCreateShader(GLFrequency);
962 Объявляет — const GLchar* SourcePtr = ShaderSource;
963 Вызывает glShaderSource(Shader, 1, &SourcePtr, &SourceLen)
967 Вызывает glCompileShader(Shader)
969 Объявляет — GLint CompileStatus;
970 Вызывает glGetShaderiv(Shader, GL_COMPILE_STATUS, &CompileStatus)
971 Если (CompileStatus == GL_TRUE)
973   Записывает в ShaderOutput.Target значение ShaderInput.Target
974   Вызывает BuildShaderOutputInternal( ShaderOutput, ShaderInput, ShaderParameterParser, ShaderSource, (int32)SourceLen, Version )
983 Иначе
985   Объявляет — GLint LogLength;
986   Вызывает glGetShaderiv(Shader, GL_INFO_LOG_LENGTH, &LogLength)
987   Если (LogLength > 1)
989     Объявляет — TArray<ANSICHAR> RawCompileLog;
990     Объявляет — FString CompileLog;
991     Объявляет — TArray<FString> LogLines;
993     Вызывает RawCompileLog.Empty(LogLength)
994     Вызывает RawCompileLog.AddZeroed(LogLength)
995     Вызывает glGetShaderInfoLog(Shader, LogLength, /*OutLength=*/ NULL, RawCompileLog.GetData())
996     Записывает в CompileLog значение ANSI_TO_TCHAR(RawCompileLog.GetData())
997     Вызывает CompileLog.ParseIntoArray(LogLines, TEXT("\n"), true)
999     Цикл — for (int32 Line = 0; Line < LogLines.Num(); ++Line)
1001       Вызывает ParseGlslError(ShaderOutput.Errors, LogLines[Line])
1004     Если (ShaderOutput.Errors.Num() == 0)
1006       Объявляет — FShaderCompilerError& NewError = ShaderOutput.Errors.AddDefaulted_GetRef();
1007       Записывает в NewError.StrippedErrorMessage значение FString::Printf( TEXT("GLSL source:\n%sGL compile log: %s\n"), ANSI_TO_TCHAR(ShaderSource), ANSI_TO_TCHAR(RawCompileLog.GetData()) )
1014   Иначе
1016     Объявляет — FShaderCompilerError& NewError = ShaderOutput.Errors.AddDefaulted_GetRef();
1017     Записывает в NewError.StrippedErrorMessage значение TEXT("Shader compile failed without errors.")
1020   Записывает в ShaderOutput.bSucceeded значение false
1023 Вызывает glDeleteShader(Shader)
1024 Вызывает PlatformReleaseOpenGL(ContextPtr, PrevContextPtr)
```

<a id="sym-962872"></a>

## GetFrequencyPrefix

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1027 · function

```
const ANSICHAR * GetFrequencyPrefix(EShaderFrequency Frequency)
```

AST · строки 1027–1037

```
1029 Выбор ветви — switch (Frequency)
1031   Ветка SF_Vertex
1031     Возвращает "v"
1032   Ветка SF_Pixel
1032     Возвращает "p"
1033   Ветка SF_Geometry
1033     Возвращает "g"
1034   Ветка SF_Compute
1034     Возвращает "c"
1035   Ветка default
1035     Возвращает ""
```

<a id="sym-962873"></a>

## WritePackedUBHeader

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1050 · function

```
void WritePackedUBHeader(CrossCompiler::FHlslccHeaderWriter & CCHeaderWriter,const TMap<uint32_t,TArray<PackedUBMemberInfo>> & UBMemberInfo,const TMap<uint32,std::string> & UBNames)
```

AST · строки 1050–1106

```
1052 Перебор — for (const auto & Pair : UBNames)
1054   Объявляет — FString Name(Pair.Value.c_str());
1055   Вызывает CCHeaderWriter.WritePackedUB(Name, Pair.Key)
1058 Перебор — for (const auto & Pair : UBMemberInfo)
1060   Объявляет — FString UBName(UBNames[Pair.Key].c_str());
1062   Объявляет — std::string CurTypeQualifier = "\0";
1063   Объявляет — uint32_t CurSrcOffset = 0;
1064   Объявляет — uint32_t NextSrcOffset = 0;
1065   Объявляет — uint32_t CurDestOffset = 0;
1066   Объявляет — uint32_t NextDestOffset = 0;
1067   Объявляет — uint32_t TotalSize = 0;
1071   Цикл — for (int32_t MemberIdx = 0; MemberIdx < UBMemberInfo[Pair.Key].Num(); MemberIdx++)
1073     Объявляет — const PackedUBMemberInfo& MemberInfo = UBMemberInfo[Pair.Key][MemberIdx];
1074     Вызывает CCHeaderWriter.WritePackedUBField(UBName, UTF8_TO_TCHAR(MemberInfo.SanitizedName.c_str()), MemberInfo.SrcOffset, MemberInfo.DestSizeInFloats * sizeof(float))
1076     Если (TotalSize == 0)
1078       Записывает в CurTypeQualifier значение MemberInfo.TypeQualifier
1079       Записывает в CurSrcOffset значение MemberInfo.SrcOffset / sizeof(float)
1080       Записывает в CurDestOffset значение MemberInfo.DestOffset / sizeof(float)
1082     Иначе
1082       Если (CurTypeQualifier[0] != MemberInfo.TypeQualifier[0] || NextSrcOffset != MemberInfo.SrcOffset / sizeof(float) || NextDestOffset != MemberInfo.DestOffset / sizeof(float))
1087         Вызывает CCHeaderWriter.WritePackedUBCopy(Pair.Key, CurSrcOffset, Pair.Key, CurTypeQualifier[0], CurDestOffset, TotalSize, true)
1089         Записывает в CurTypeQualifier значение MemberInfo.TypeQualifier
1090         Записывает в TotalSize значение 0
1091         Записывает в CurSrcOffset значение MemberInfo.SrcOffset / sizeof(float)
1092         Записывает в CurDestOffset значение MemberInfo.DestOffset / sizeof(float)
1095     Обновляет TotalSize операцией += с MemberInfo.DestSizeInFloats
1096     Записывает в NextSrcOffset значение MemberInfo.SrcOffset / sizeof(float) + MemberInfo.DestSizeInFloats
1097     Записывает в NextDestOffset значение MemberInfo.DestOffset / sizeof(float) + MemberInfo.DestSizeInFloats
1101   Если (TotalSize > 0)
1103     Вызывает CCHeaderWriter.WritePackedUBCopy(Pair.Key, CurSrcOffset, Pair.Key, CurTypeQualifier[0], CurDestOffset, TotalSize, true)
```

<a id="sym-962874"></a>

## GetSpvVarQualifier

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1108 · function

```
void GetSpvVarQualifier(const SpvReflectBlockVariable & Member,FString & Out)
```

AST · строки 1108–1134

```
1110 Объявляет — auto const type = *Member.type_description;
1112 Объявляет — FString TypeQualifier;
1114 Объявляет — uint32_t masked_type = type.type_flags & 0xF;
1116 Выбор ветви — switch (masked_type)
1118   Ветка default
1118     Вызывает checkf(false, TEXT("unsupported component type %d"), masked_type)
1118     Выходит из ближайшего цикла или switch — break;
1119   Ветка SPV_REFLECT_TYPE_FLAG_BOOL
1120   Ветка SPV_REFLECT_TYPE_FLAG_INT
1121     Записывает в Out значение (type.traits.numeric.scalar.signedness ? TEXT("i") : TEXT("u"))
1122     Выходит из ближайшего цикла или switch — break;
1123   Ветка SPV_REFLECT_TYPE_FLAG_FLOAT
1124     Если (Member.decoration_flags & SPV_REFLECT_DECORATION_RELAXED_PRECISION)
1126       Записывает в Out значение TEXT("m")
1128     Иначе
1130       Записывает в Out значение TEXT("h")
1132     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962875"></a>

## AddMemberToPackedUB

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1137 · function

```
void AddMemberToPackedUB(const std::string & FrequencyPrefix,const SpvReflectBlockVariable & Member,const std::string & UBName,int32_t Index,TMap<FString,uint32> & Offsets,TArray<PackedUBMemberInfo> & MemberInfos,TArray<std::string> & Remap,TArray<std::string> & Arrays)
```

AST · строки 1137–1298

```
1146 Объявляет — std::string ArrayName;
1147 Объявляет — const uint32 MbrSize = Member.size / sizeof(float);
1149 Объявляет — FString TypeQualifier;
1151 Вызывает GetSpvVarQualifier(Member, TypeQualifier)
1153 Объявляет — std::string SanitizedName = Member.name;
1154 Вызывает std::replace(SanitizedName.begin(), SanitizedName.end(), '.', '_')
1156 Объявляет — uint32& Offset = Offsets.FindOrAdd(TypeQualifier);
1158 Объявляет — auto const type = *Member.type_description;
1160 Объявляет — bool const bArray = type.traits.array.dims_count > 0;
1161 Объявляет — bool const bGlobals = Index == -1;
1163 Объявляет — std::string Name = "#define ";
1165 Если (bGlobals)
1167   Обновляет Name операцией += с "_Globals_"
1170 Объявляет — std::string OffsetString = std::to_string(Offset);
1171 Обновляет Name операцией += с SanitizedName
1173 Объявляет — PackedUBMemberInfo& MemberInfo = MemberInfos.AddDefaulted_GetRef();
1174 Записывает в MemberInfo.Name значение Member.name
1175 Записывает в MemberInfo.SanitizedName значение SanitizedName
1176 Записывает в MemberInfo.TypeQualifier значение TCHAR_TO_UTF8(*TypeQualifier)
1177 Записывает в MemberInfo.SrcOffset значение Member.offset
1178 Записывает в MemberInfo.DestOffset значение Offset * 4 * sizeof(float)
1179 Записывает в MemberInfo.SrcSizeInFloats значение Member.size / sizeof(float)
1180 Записывает в MemberInfo.DestSizeInFloats значение Member.size / sizeof(float)
1182 Если (bArray)
1184   Если (bGlobals)
1186     Записывает в ArrayName значение UBName + SanitizedName
1188   Иначе
1190     Записывает в ArrayName значение SanitizedName
1193   Обновляет Name операцией += с "(Offset)"
1194   Если (type.op == SpvOpTypeMatrix || (type.traits.numeric.matrix.column_count == 4 && type.traits.numeric.matrix.row_count == 4))
1196     Обновляет OffsetString операцией += с " + (int(Offset) * 4)"
1198   Иначе
1200     Обновляет OffsetString операцией += с " + int(Offset)"
1204 Обновляет Name операцией += с " ("
1206 Объявляет — std::string UniformPrefix = FrequencyPrefix;
1207 Если (!bGlobals)
1209   Обновляет UniformPrefix операцией += с std::string("c") + std::to_string(Index)
1211 Иначе
1213   Обновляет UniformPrefix операцией += с "u"
1216 Если (type.op == SpvOpTypeMatrix || (type.traits.numeric.matrix.column_count == 4 && type.traits.numeric.matrix.row_count == 4))
1218   Если ((type.traits.numeric.matrix.column_count == 4 && type.traits.numeric.matrix.row_count == 4))
1220     Обновляет Name операцией += с "mat4("
1222   Иначе
1224     Объявляет — std::string Buff = "mat" + std::to_string(type.traits.numeric.matrix.column_count) + "x" + std::to_string(type.traits.numeric.matrix.row_count) + "(";
1225     Обновляет Name операцией += с Buff
1228   Цикл — for (uint32_t i = 0; i < type.traits.numeric.matrix.column_count; ++i)
1230     Если (i > 0)
1232       Обновляет Name операцией += с ","
1235     Обновляет Name операцией += с UniformPrefix
1236     Обновляет Name операцией += с "_"
1237     Обновляет Name операцией += с TCHAR_TO_UTF8(*TypeQualifier)
1239     Объявляет — std::string Buff = "[" + OffsetString + " + " + std::to_string(i) + "]";
1240     Обновляет Name операцией += с Buff
1242     Выбор ветви — switch (type.traits.numeric.matrix.row_count)
1244       Ветка 0
1245       Ветка 1
1246         Обновляет Name операцией += с ".x"
1247         Выходит из ближайшего цикла или switch — break;
1248       Ветка 2
1249         Обновляет Name операцией += с ".xy"
1250         Выходит из ближайшего цикла или switch — break;
1251       Ветка 3
1252         Обновляет Name операцией += с ".xyz"
1253         Выходит из ближайшего цикла или switch — break;
1254       Ветка 4
1255       Ветка default
1256         Обновляет Name операцией += с ".xyzw"
1257         Выходит из ближайшего цикла или switch — break;
1261   Обновляет Name операцией += с ")"
1263 Иначе
1265   Обновляет Name операцией += с UniformPrefix
1266   Обновляет Name операцией += с "_"
1267   Обновляет Name операцией += с TCHAR_TO_UTF8(*TypeQualifier)
1268   Обновляет Name операцией += с "["
1269   Обновляет Name операцией += с OffsetString
1270   Обновляет Name операцией += с "]"
1271   Выбор ветви — switch (type.traits.numeric.vector.component_count)
1273     Ветка 0
1274     Ветка 1
1275       Обновляет Name операцией += с ".x"
1276       Выходит из ближайшего цикла или switch — break;
1277     Ветка 2
1278       Обновляет Name операцией += с ".xy"
1279       Выходит из ближайшего цикла или switch — break;
1280     Ветка 3
1281       Обновляет Name операцией += с ".xyz"
1282       Выходит из ближайшего цикла или switch — break;
1283     Ветка 4
1284     Ветка default
1285       Выходит из ближайшего цикла или switch — break;
1288 Обновляет Name операцией += с ")\n"
1290 Если (bArray)
1292   Вызывает Arrays.Add(ArrayName)
1295 Вызывает Remap.Add(Name)
1297 Обновляет Offset операцией += с Align(MbrSize, 4) / 4
```

<a id="sym-962876"></a>

## GetPackedUniformString

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1300 · function

```
void GetPackedUniformString(std::string & OutputString,const std::string & UniformPrefix,const FString & Key,uint32_t Index)
```

AST · строки 1300–1334

```
1302 Если (Key == TEXT("u"))
1304   Записывает в OutputString значение "uniform uvec4 "
1305   Обновляет OutputString операцией += с UniformPrefix
1306   Обновляет OutputString операцией += с "_u["
1307   Обновляет OutputString операцией += с std::to_string(Index)
1308   Обновляет OutputString операцией += с "];\n"
1310 Иначе
1310   Если (Key == TEXT("i"))
1312     Записывает в OutputString значение "uniform ivec4 "
1313     Обновляет OutputString операцией += с UniformPrefix
1314     Обновляет OutputString операцией += с "_i["
1315     Обновляет OutputString операцией += с std::to_string(Index)
1316     Обновляет OutputString операцией += с "];\n"
1318   Иначе
1318     Если (Key == TEXT("h"))
1320       Записывает в OutputString значение "uniform highp vec4 "
1321       Обновляет OutputString операцией += с UniformPrefix
1322       Обновляет OutputString операцией += с "_h["
1323       Обновляет OutputString операцией += с std::to_string(Index)
1324       Обновляет OutputString операцией += с "];\n"
1326     Иначе
1326       Если (Key == TEXT("m"))
1328         Записывает в OutputString значение "uniform mediump vec4 "
1329         Обновляет OutputString операцией += с UniformPrefix
1330         Обновляет OutputString операцией += с "_m["
1331         Обновляет OutputString операцией += с std::to_string(Index)
1332         Обновляет OutputString операцией += с "];\n"
```

<a id="sym-962877"></a>

## ParseReflectionData

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1361 · function

```
void ParseReflectionData(const FShaderCompilerInput & ShaderInput,CrossCompiler::FHlslccHeaderWriter & CCHeaderWriter,ReflectionData & ReflectionOut,TArray<uint32> & SpirvData,spv_reflect::ShaderModule & Reflection,const ANSICHAR * SPIRV_DummySamplerName,const EShaderFrequency Frequency,bool bEmulatedUBs)
```

AST · строки 1361–1795

```
1364 Объявляет — const ANSICHAR* FrequencyPrefix = GetFrequencyPrefix(Frequency);
1366 Вызывает check(Reflection.GetResult() == SPV_REFLECT_RESULT_SUCCESS)
1368 Объявляет — SpvReflectResult SPVRResult = SPV_REFLECT_RESULT_NOT_READY;
1369 Объявляет — TArray<SpvReflectBlockVariable*> ConstantBindings;
1370 Объявляет — const uint32 GlobalSetId = 32;
1372 Объявляет — FSpirvReflectBindings ReflectionBindings;
1373 Вызывает ReflectionBindings.GatherDescriptorBindings(Reflection)
1375 Объявляет — uint32 BufferIndices = 0xffffffff;
1376 Объявляет — uint32 UAVIndices = 0xffffffff;
1379 Объявляет — uint64 TextureIndices = 0xffffffffffffffffllu;
1380 Объявляет — uint32 UBOIndices = 0xffffffff;
1381 Объявляет — uint32 SamplerIndices = 0xffffffff;
1383 Перебор — for (auto const& Binding : ReflectionBindings.TBufferUAVs)
1385   Вызывает check(UAVIndices)
1386   Объявляет — uint32 Index = FPlatformMath::CountTrailingZeros(UAVIndices);
1389   Обновляет BufferIndices операцией &= с ~(1u << Index)
1390   Обновляет TextureIndices операцией &= с ~(1llu << uint64(Index))
1391   Обновляет UAVIndices операцией &= с ~(1u << Index)
1393   Вызывает CCHeaderWriter.WriteUAV(UTF8_TO_TCHAR(Binding->name), Index)
1395   Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1396   Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1398   Вызывает ReflectionOut.UAVs.Add(Binding->name)
1401 Перебор — for (auto const& Binding : ReflectionBindings.SBufferUAVs)
1403   Вызывает check(UAVIndices)
1404   Объявляет — uint32 Index = FPlatformMath::CountTrailingZeros(UAVIndices);
1407   Обновляет BufferIndices операцией &= с ~(1u << Index)
1408   Обновляет TextureIndices операцией &= с ~(1llu << uint64(Index))
1409   Обновляет UAVIndices операцией &= с ~(1u << Index)
1411   Вызывает CCHeaderWriter.WriteUAV(UTF8_TO_TCHAR(Binding->name), Index)
1412   Вызывает ReflectionOut.StructuredBuffers.Add(Binding->name)
1414   Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1415   Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1418 Перебор — for (auto const& Binding : ReflectionBindings.TextureUAVs)
1420   Вызывает check(UAVIndices)
1421   Объявляет — uint32 Index = FPlatformMath::CountTrailingZeros(UAVIndices);
1425   Обновляет BufferIndices операцией &= с ~(1u << Index)
1426   Обновляет TextureIndices операцией &= с ~(1llu << uint64(Index))
1427   Обновляет UAVIndices операцией &= с ~(1u << Index)
1429   Вызывает CCHeaderWriter.WriteUAV(UTF8_TO_TCHAR(Binding->name), Index)
1431   Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1432   Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1434   Вызывает ReflectionOut.UAVs.Add(Binding->name)
1437 Перебор — for (auto const& Binding : ReflectionBindings.TBufferSRVs)
1439   Вызывает check(TextureIndices)
1440   Объявляет — uint32 Index = static_cast<uint32>(FPlatformMath::CountTrailingZeros64(TextureIndices));
1443   Обновляет TextureIndices операцией &= с ~(1llu << uint64(Index))
1445   Вызывает ReflectionOut.Textures.Add(UTF8_TO_TCHAR(Binding->name))
1447   Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1448   Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1451 Цикл — for (int32_t SBufferIndex = ReflectionBindings.SBufferSRVs.Num() - 1; SBufferIndex >= 0; SBufferIndex--)
1453   Объявляет — auto Binding = ReflectionBindings.SBufferSRVs[SBufferIndex];
1454   Вызывает check(BufferIndices)
1455   Объявляет — uint32 Index = FPlatformMath::CountTrailingZeros(BufferIndices);
1457   Обновляет BufferIndices операцией &= с ~(1u << Index)
1459   Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1460   Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1462   Вызывает CCHeaderWriter.WriteUAV(UTF8_TO_TCHAR(Binding->name), Index)
1463   Вызывает ReflectionOut.StructuredBuffers.Add(Binding->name)
1466 Объявляет — TArray<const SpvReflectDescriptorBinding*> RealUniformBuffers;
1467 Перебор — for (auto const& Binding : ReflectionBindings.UniformBuffers)
1470   Если (strstr(Binding->name, "$Globals"))
1472     Объявляет — TMap<FString, uint32_t> GlobalOffsetSizes;
1473     Цикл — for (uint32 i = 0; i < Binding->block.member_count; i++)
1475       Объявляет — SpvReflectBlockVariable& member = Binding->block.members[i];
1477       Объявляет — FString TypeQualifier;
1478       Вызывает GetSpvVarQualifier(member, TypeQualifier)
1480       Объявляет — uint32_t& GlobalOffsetSize = GlobalOffsetSizes.FindOrAdd(TypeQualifier);
1482       Если (strstr(member.name, "gl_") || !strcmp(member.name, "ARM_shader_framebuffer_fetch") || !strcmp(member.name, "ARM_shader_framebuffer_fetch_depth_stencil"))
1484         Переходит к следующей итерации — continue;
1487       Объявляет — bool bHalfPrecision = member.decoration_flags & SPV_REFLECT_DECORATION_RELAXED_PRECISION;
1488       Вызывает CCHeaderWriter.WritePackedGlobal(ANSI_TO_TCHAR(member.name), CrossCompiler::FHlslccHeaderWriter::EncodePackedGlobalType(*(member.type_description), bHalfPrecision), GlobalOffsetSize, member.size)
1489       Обновляет GlobalOffsetSize операцией += с Align(member.size, 16)
1491       Вызывает AddMemberToPackedUB(FrequencyPrefix, member, "_Globals_", -1, ReflectionOut.GlobalOffsets, ReflectionOut.GlobalMemberInfos, ReflectionOut.GlobalRemap, ReflectionOut.GlobalArrays)
1501   Иначе
1503     Объявляет — const FUniformBufferEntry* UniformBufferEntry = ShaderInput.Environment.UniformBufferMap.Find(Binding->name);
1505     Если (bEmulatedUBs && (UniformBufferEntry == nullptr || !EnumHasAnyFlags(UniformBufferEntry->Flags, ERHIUniformBufferFlags::NoEmulatedUniformBuffer)))
1507       Вызывает check(UBOIndices)
1508       Объявляет — uint32 Index = FPlatformMath::CountTrailingZeros(UBOIndices);
1509       Обновляет UBOIndices операцией &= с ~(1u << Index)
1511       Вызывает ReflectionOut.PackedUBOffsets.Add(Index)
1512       Вызывает ReflectionOut.PackedUBRemap.Add(Index)
1513       Вызывает ReflectionOut.PackedUBArrays.Add(Index)
1514       Вызывает ReflectionOut.PackedUBMemberInfos.Add(Index)
1515       Вызывает ReflectionOut.PackedUBNames.Add(Index, std::string(Binding->name))
1517       Цикл — for (uint32 i = 0; i < Binding->block.member_count; i++)
1519         Объявляет — SpvReflectBlockVariable& member = Binding->block.members[i];
1521         Объявляет — std::string UBName = "_" + std::string(Binding->name) + "_";
1523         Если (member.type_description->type_flags & SPV_REFLECT_TYPE_FLAG_STRUCT)
1525           Цикл — for (uint32 n = 0; n < member.member_count; n++)
1528             Объявляет — SpvReflectBlockVariable StructMember = member.members[n];
1530             Объявляет — std::string StructMemberName = std::string(member.name) + "." + std::string(StructMember.name);
1531             Записывает в StructMember.name значение StructMemberName.c_str()
1533             Вызывает AddMemberToPackedUB(FrequencyPrefix, StructMember, UBName, Index, ReflectionOut.PackedUBOffsets[Index], ReflectionOut.PackedUBMemberInfos[Index], ReflectionOut.PackedUBRemap[Index], ReflectionOut.PackedUBArrays[Index])
1543         Иначе
1545           Вызывает AddMemberToPackedUB(FrequencyPrefix, member, UBName, Index, ReflectionOut.PackedUBOffsets[Index], ReflectionOut.PackedUBMemberInfos[Index], ReflectionOut.PackedUBRemap[Index], ReflectionOut.PackedUBArrays[Index])
1556       Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1557       Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1559     Иначе
1561       Вызывает RealUniformBuffers.Add(Binding)
1567 Перебор — for (auto const& Binding : RealUniformBuffers)
1569   Объявляет — uint32 Index = FPlatformMath::CountTrailingZeros(UBOIndices);
1570   Обновляет UBOIndices операцией &= с ~(1u << Index)
1572   Объявляет — std::string OldName = Binding->name;
1573   Объявляет — std::string NewName = FrequencyPrefix;
1574   Обновляет NewName операцией += с "b"
1575   Обновляет NewName операцией += с std::to_string(Index)
1576   Записывает в ReflectionOut.UniformVarNames[OldName] значение NewName
1578   Вызывает CCHeaderWriter.WriteUniformBlock(UTF8_TO_TCHAR(Binding->name), Index)
1580   Вызывает ReflectionOut.UniformVarMemberNames.insert({ OldName, {} })
1581   Цикл — for (uint32 i = 0; i < Binding->block.member_count; i++)
1583     Объявляет — SpvReflectBlockVariable& member = Binding->block.members[i];
1584     Вызывает ReflectionOut.UniformVarMemberNames[OldName].push_back(member.name)
1587   Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1588   Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1591 Вызывает WritePackedUBHeader(CCHeaderWriter, ReflectionOut.PackedUBMemberInfos, ReflectionOut.PackedUBNames)
1593 Перебор — for (auto const& Binding : ReflectionBindings.TextureSRVs)
1595   Вызывает check(TextureIndices)
1596   Объявляет — uint32 Index = static_cast<uint32>(FPlatformMath::CountTrailingZeros64(TextureIndices));
1597   Обновляет TextureIndices операцией &= с ~(1llu << uint64(Index))
1599   Вызывает ReflectionOut.Textures.Add(UTF8_TO_TCHAR(Binding->name))
1601   Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1602   Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1605 Перебор — for (auto const& Binding : ReflectionBindings.Samplers)
1607   Вызывает check(SamplerIndices)
1608   Объявляет — uint32 Index = FPlatformMath::CountTrailingZeros(SamplerIndices);
1609   Обновляет SamplerIndices операцией &= с ~(1u << Index)
1611   Вызывает ReflectionOut.Samplers.Add(UTF8_TO_TCHAR(Binding->name))
1613   Записывает в SPVRResult значение Reflection.ChangeDescriptorBindingNumbers(Binding, Index, GlobalSetId)
1614   Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1618 Вызывает ReflectionOut.Samplers.Add(SPIRV_DummySamplerName)
1621 Объявляет — uint32 Count = 0;
1622 Записывает в SPVRResult значение Reflection.EnumeratePushConstantBlocks(&Count, nullptr)
1623 Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1624 Вызывает ConstantBindings.SetNum(Count)
1625 Записывает в SPVRResult значение Reflection.EnumeratePushConstantBlocks(&Count, ConstantBindings.GetData())
1626 Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1627 Если (Count > 0)
1629   Перебор — for (auto const& Var : ConstantBindings)
1632     Если (strstr(Var->name, "$Globals"))
1634       Объявляет — TMap<FString, uint32_t> GlobalOffsetSizes;
1636       Цикл — for (uint32 i = 0; i < Var->member_count; i++)
1638         Объявляет — SpvReflectBlockVariable& member = Var->members[i];
1640         Объявляет — FString TypeQualifier;
1641         Вызывает GetSpvVarQualifier(member, TypeQualifier)
1643         Объявляет — uint32_t& GlobalOffsetSize = GlobalOffsetSizes.FindOrAdd(TypeQualifier);
1645         Если (!strcmp(member.name, "gl_FragColor") || !strcmp(member.name, "gl_LastFragColorARM") || !strcmp(member.name, "gl_LastFragDepthARM") || !strcmp(member.name, "ARM_shader_framebuffer_fetch") || !strcmp(member.name, "ARM_shader_framebuffer_fetch_depth_stencil"))
1647           Переходит к следующей итерации — continue;
1650         Объявляет — bool bHalfPrecision = member.decoration_flags & SPV_REFLECT_DECORATION_RELAXED_PRECISION;
1651         Вызывает CCHeaderWriter.WritePackedGlobal(ANSI_TO_TCHAR(member.name), CrossCompiler::FHlslccHeaderWriter::EncodePackedGlobalType(*(member.type_description), bHalfPrecision), GlobalOffsetSize, member.size)
1652         Обновляет GlobalOffsetSize операцией += с Align(member.size, 16)
1654         Вызывает AddMemberToPackedUB(FrequencyPrefix, member, "_Globals_", -1, ReflectionOut.GlobalOffsets, ReflectionOut.GlobalMemberInfos, ReflectionOut.GlobalRemap, ReflectionOut.GlobalArrays)
1669 Вызывает ReflectionBindings.GatherOutputAttributes(Reflection)
1670 Перебор — for (SpvReflectInterfaceVariable* Var : ReflectionBindings.OutputAttributes)
1672   Если (Var->storage_class == SpvStorageClassOutput && Var->built_in == -1 && !CrossCompiler::FShaderConductorContext::IsIntermediateSpirvOutputVariable(Var->name))
1674     Объявляет — FString TypeQualifier;
1676     Объявляет — auto const type = *Var->type_description;
1677     Объявляет — uint32_t masked_type = type.type_flags & 0xF;
1679     Выбор ветви — switch (masked_type)
1680       Ветка default
1680         Вызывает checkf(false, TEXT("unsupported component type %d"), masked_type)
1680         Выходит из ближайшего цикла или switch — break;
1681       Ветка SPV_REFLECT_TYPE_FLAG_BOOL
1681         Записывает в TypeQualifier значение TEXT("b")
1681         Выходит из ближайшего цикла или switch — break;
1682       Ветка SPV_REFLECT_TYPE_FLAG_INT
1682         Записывает в TypeQualifier значение (type.traits.numeric.scalar.signedness ? TEXT("i") : TEXT("u"))
1682         Выходит из ближайшего цикла или switch — break;
1683       Ветка SPV_REFLECT_TYPE_FLAG_FLOAT
1683         Записывает в TypeQualifier значение (type.traits.numeric.scalar.width == 32 ? TEXT("f") : TEXT("h"))
1683         Выходит из ближайшего цикла или switch — break;
1686     Если (type.type_flags & SPV_REFLECT_TYPE_FLAG_MATRIX)
1688       Обновляет TypeQualifier операцией += с FString::Printf(TEXT("%d%d"), type.traits.numeric.matrix.row_count, type.traits.numeric.matrix.column_count)
1690     Иначе
1690       Если (type.type_flags & SPV_REFLECT_TYPE_FLAG_VECTOR)
1692         Обновляет TypeQualifier операцией += с FString::Printf(TEXT("%d"), type.traits.numeric.vector.component_count)
1694       Иначе
1696         Обновляет TypeQualifier операцией += с TEXT("1")
1699     Объявляет — FString Name = ANSI_TO_TCHAR(Var->name);
1700     Вызывает Name.ReplaceInline(TEXT("."), TEXT("_"))
1702     Если (Frequency == SF_Pixel && strstr(Var->name, "SV_Target"))
1704       Вызывает ReflectionOut.OutputVarNames.Add(Name)
1705       Вызывает CCHeaderWriter.WriteOutputAttribute(TEXT("out_Target"), *TypeQualifier, Var->location, /*bLocationPrefix:*/ true, /*bLocationSuffix:*/ true)
1707     Иначе
1709       Вызывает CCHeaderWriter.WriteOutputAttribute(*Name, *TypeQualifier, Var->location, /*bLocationPrefix:*/ true, /*bLocationSuffix:*/ false)
1716 Объявляет — uint32 AssignedInputs = 0;
1718 Вызывает ReflectionBindings.GatherInputAttributes(Reflection)
1719 Перебор — for (SpvReflectInterfaceVariable* Var : ReflectionBindings.InputAttributes)
1721   Если (Var->storage_class == SpvStorageClassInput && Var->built_in == -1 && Frequency == SF_Vertex)
1723     Объявляет — unsigned Location = Var->location;
1724     Объявляет — unsigned SemanticIndex = Location;
1725     Вызывает check(Var->semantic)
1726     Объявляет — unsigned i = (unsigned)strlen(Var->semantic);
1727     Вызывает check(i)
1728     Цикл с условием — while (isdigit((unsigned char)(Var->semantic[i - 1])))
1730       Операция — i--
1732     Если (i < strlen(Var->semantic))
1734       Записывает в SemanticIndex значение (unsigned)atoi(Var->semantic + i)
1735       Если (Location != SemanticIndex)
1737         Записывает в Location значение SemanticIndex
1741     Цикл с условием — while ((1 << Location) & AssignedInputs)
1743       Операция — Location++
1746     Если (Location != Var->location)
1748       Записывает в SPVRResult значение Reflection.ChangeInputVariableLocation(Var, Location)
1749       Вызывает check(SPVRResult == SPV_REFLECT_RESULT_SUCCESS)
1752     Объявляет — uint32 ArrayCount = 1;
1753     Цикл — for (uint32 Dim = 0; Dim < Var->array.dims_count; Dim++)
1755       Обновляет ArrayCount операцией *= с Var->array.dims[Dim]
1758     Объявляет — FString TypeQualifier;
1760     Объявляет — auto const type = *Var->type_description;
1761     Объявляет — uint32_t masked_type = type.type_flags & 0xF;
1763     Выбор ветви — switch (masked_type)
1764       Ветка default
1764         Вызывает checkf(false, TEXT("unsupported component type %d"), masked_type)
1764         Выходит из ближайшего цикла или switch — break;
1765       Ветка SPV_REFLECT_TYPE_FLAG_BOOL
1765         Записывает в TypeQualifier значение TEXT("b")
1765         Выходит из ближайшего цикла или switch — break;
1766       Ветка SPV_REFLECT_TYPE_FLAG_INT
1766         Записывает в TypeQualifier значение (type.traits.numeric.scalar.signedness ? TEXT("i") : TEXT("u"))
1766         Выходит из ближайшего цикла или switch — break;
1767       Ветка SPV_REFLECT_TYPE_FLAG_FLOAT
1767         Записывает в TypeQualifier значение (type.traits.numeric.scalar.width == 32 ? TEXT("f") : TEXT("h"))
1767         Выходит из ближайшего цикла или switch — break;
1770     Если (type.type_flags & SPV_REFLECT_TYPE_FLAG_MATRIX)
1772       Обновляет TypeQualifier операцией += с FString::Printf(TEXT("%d%d"), type.traits.numeric.matrix.row_count, type.traits.numeric.matrix.column_count)
1774     Иначе
1774       Если (type.type_flags & SPV_REFLECT_TYPE_FLAG_VECTOR)
1776         Обновляет TypeQualifier операцией += с FString::Printf(TEXT("%d"), type.traits.numeric.vector.component_count)
1778       Иначе
1780         Обновляет TypeQualifier операцией += с TEXT("1")
1783     Цикл — for (uint32 j = 0; j < ArrayCount; j++)
1785       Обновляет AssignedInputs операцией |= с (1 << (Location + j))
1788     Объявляет — FString Name = ANSI_TO_TCHAR(Var->name);
1789     Вызывает Name.ReplaceInline(TEXT("."), TEXT("_"))
1790     Вызывает ReflectionOut.InputVarNames.Add(Name)
1791     Вызывает CCHeaderWriter.WriteInputAttribute(*Name, *TypeQualifier, Location, /*bLocationPrefix:*/ true, /*bLocationSuffix:*/ false)
```

<a id="sym-962878"></a>

## ConvertToEmulatedUBs

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1797 · function

```
void ConvertToEmulatedUBs(std::string & GlslSource,const ReflectionData & ReflectData,const EShaderFrequency Frequency)
```

AST · строки 1797–1887

```
1799 Объявляет — const ANSICHAR* FrequencyPrefix = GetFrequencyPrefix(Frequency);
1801 Перебор — for (const auto& PackedUBNamePair : ReflectData.PackedUBNames)
1803   Объявляет — bool bIsLayout = true;
1804   Объявляет — std::string UBSearchString = "layout\\(.*\\) uniform type_" + PackedUBNamePair.Value + "$";
1806   Объявляет — std::smatch RegexMatch;
1807   Если (std::regex_search(GlslSource, RegexMatch, std::regex(UBSearchString)) && !RegexMatch.empty())
1809     Записывает в UBSearchString значение RegexMatch[0]
1812   Объявляет — size_t UBPos = GlslSource.find(UBSearchString);
1814   Если (UBPos == std::string::npos)
1816     Записывает в UBSearchString значение "struct type_" + PackedUBNamePair.Value
1817     Записывает в UBPos значение GlslSource.find(UBSearchString)
1818     Записывает в bIsLayout значение false
1821   Если (UBPos != std::string::npos)
1823     Объявляет — std::string UBEndSearchString;
1824     Если (bIsLayout)
1826       Записывает в UBEndSearchString значение "} " + PackedUBNamePair.Value + ";"
1828     Иначе
1830       Записывает в UBEndSearchString значение "uniform type_" + PackedUBNamePair.Value + " " + PackedUBNamePair.Value + ";"
1833     Объявляет — size_t UBEndPos = GlslSource.find(UBEndSearchString);
1835     Если (UBEndPos != std::string::npos)
1837       Вызывает GlslSource.erase(UBPos, UBEndPos - UBPos + UBEndSearchString.length())
1839       Объявляет — size_t UBVarPos = 0;
1841       Перебор — for (const PackedUBMemberInfo& MemberInfo : ReflectData.PackedUBMemberInfos[PackedUBNamePair.Key])
1843         Объявляет — std::string UBVarString = PackedUBNamePair.Value + "." + MemberInfo.Name;
1845         Записывает в UBVarPos значение GlslSource.find(UBVarString)
1846         Цикл с условием — while (UBVarPos != std::string::npos)
1848           Вызывает GlslSource.erase(UBVarPos, PackedUBNamePair.Value.length() + 1)
1849           Вызывает GlslSource.replace(UBVarPos, MemberInfo.Name.size(), MemberInfo.SanitizedName)
1851           Перебор — for (std::string const& SearchString : ReflectData.PackedUBArrays[PackedUBNamePair.Key])
1854             Объявляет — std::string SearchStringWithBraces = SearchString + "[";
1855             Если (!GlslSource.compare(UBVarPos, SearchStringWithBraces.length(), SearchStringWithBraces))
1857               Вызывает GlslSource.replace(UBVarPos + SearchString.length(), 1, "(")
1859               Объявляет — size_t ClosingBrace = GlslSource.find("]", UBVarPos + SearchString.length());
1860               Если (ClosingBrace != std::string::npos)
1861                 Вызывает GlslSource.replace(ClosingBrace, 1, ")")
1865           Записывает в UBVarPos значение GlslSource.find(UBVarString)
1869       Перебор — for (auto const& Pair : ReflectData.PackedUBOffsets[PackedUBNamePair.Key])
1871         Если (Pair.Value > 0)
1873           Объявляет — std::string NewUniforms;
1874           Объявляет — std::string UniformPrefix = FrequencyPrefix + std::string("c") + std::to_string(PackedUBNamePair.Key);
1875           Вызывает GetPackedUniformString(NewUniforms, UniformPrefix, Pair.Key, Pair.Value)
1876           Вызывает GlslSource.insert(UBPos, NewUniforms)
1880       Перебор — for (std::string const& Define : ReflectData.PackedUBRemap[PackedUBNamePair.Key])
1882         Вызывает GlslSource.insert(UBPos, Define)
```

<a id="sym-962879"></a>

## GenerateGlslShader

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1939 · function

```
bool GenerateGlslShader(std::string & OutString,GLSLCompileParameters & GLSLCompileParams,ReflectionData & ReflectData,bool bWriteToCCHeader,bool bIsDeferred,bool bEmulatedUBs)
```

AST · строки 1939–2449

```
1941 Объявляет — const bool bGlslSourceCompileSucceeded = GLSLCompileParams.CompilerContext->CompileSpirvToSourceBuffer( *GLSLCompileParams.Options, *GLSLCompileParams.TargetDesc, GLSLCompileParams.SpirvData.GetData(), GLSLCompileParams.SpirvData.Num() * sizeof(uint32), [&OutString](const void* Data, uint32 Size) { OutString = std::string(reinterpret_cast<const ANSICHAR*>(Data), Size); } );
1949 Если (!bGlslSourceCompileSucceeded)
1951   Вызывает GLSLCompileParams.CompilerContext->FlushErrors(GLSLCompileParams.Output->Errors)
1952   Возвращает false
1955 Объявляет — const ANSICHAR* FrequencyPrefix = GetFrequencyPrefix(GLSLCompileParams.Frequency);
1957 Объявляет — std::string LayoutString = "#extension ";
1958 Объявляет — size_t LayoutPos = OutString.find(LayoutString);
1959 Если (LayoutPos != std::string::npos)
1961   Перебор — for (FString Name : ReflectData.InputVarNames)
1963     Объявляет — std::string DefineString = "#define ";
1964     Обновляет DefineString операцией += с TCHAR_TO_ANSI(*Name)
1965     Обновляет DefineString операцией += с " "
1966     Обновляет DefineString операцией += с TCHAR_TO_ANSI(*Name.Replace(TEXT("in_var_"), TEXT("in_")))
1967     Обновляет DefineString операцией += с "\n"
1969     Вызывает OutString.insert(LayoutPos, DefineString)
1971   Перебор — for (FString Name : ReflectData.OutputVarNames)
1973     Объявляет — std::string DefineString = "#define ";
1974     Обновляет DefineString операцией += с TCHAR_TO_ANSI(*Name)
1975     Обновляет DefineString операцией += с " "
1976     Обновляет DefineString операцией += с TCHAR_TO_ANSI(*Name.Replace(TEXT("out_var_SV_"), TEXT("out_")))
1977     Обновляет DefineString операцией += с "\n"
1979     Вызывает OutString.insert(LayoutPos, DefineString)
1984 Если (GLSLCompileParams.Frequency == SF_Pixel)
1986   Объявляет — size_t MainPos = OutString.find("#version 320 es");
1989   Если (MainPos == std::string::npos)
1991     Записывает в MainPos значение OutString.find("#version 310 es")
1994   Если (MainPos != std::string::npos)
1996     Обновляет MainPos операцией += с strlen("#version 320 es")
2001   Объявляет — std::string FBFString = "_Globals.ARM_shader_framebuffer_fetch";
2002   Объявляет — std::string FBFReplaceString = "_Globals_ARM_shader_framebuffer_fetch";
2004   Объявляет — bool UsesFramebufferFetch = OutString.find(FBFString) != std::string::npos;
2006   Если (UsesFramebufferFetch)
2008     Вызывает OutString.insert(MainPos, GlslFrameBufferDefines)
2009     Вызывает OutString.insert(MainPos, GlslFrameBufferExtensions)
2011     Объявляет — std::string FBDFString = "_Globals.ARM_shader_framebuffer_fetch_depth_stencil";
2012     Объявляет — std::string FBDFReplaceString = "1u";
2014     Объявляет — bool UsesFramebufferDepthFetch = OutString.find(FBDFString) != std::string::npos;
2015     Если (UsesFramebufferDepthFetch)
2017       Объявляет — size_t FramebufferDepthFetchPos = OutString.find(FBDFString);
2019       Вызывает OutString.erase(FramebufferDepthFetchPos, FBDFString.length())
2020       Вызывает OutString.insert(FramebufferDepthFetchPos, FBDFReplaceString)
2022       Объявляет — std::string LastFragDepthARMString = "_Globals._RESERVED_IDENTIFIER_FIXUP_gl_LastFragDepthARM";
2023       Объявляет — std::string LastFragDepthARMReplaceString = "GLFetchDepthBuffer()";
2025       Объявляет — size_t LastFragDepthARMStringPos = OutString.find(LastFragDepthARMString);
2027       Цикл с условием — while (LastFragDepthARMStringPos != std::string::npos)
2029         Вызывает OutString.erase(LastFragDepthARMStringPos, LastFragDepthARMString.length())
2030         Вызывает OutString.insert(LastFragDepthARMStringPos, LastFragDepthARMReplaceString)
2032         Записывает в LastFragDepthARMStringPos значение OutString.find(LastFragDepthARMString)
2035       Записывает в MainPos значение OutString.find("void main()")
2038       Если (MainPos != std::string::npos)
2040         Объявляет — std::string DepthBufferIndex = bIsDeferred ? "4" : "1";
2041         Объявляет — std::string DepthBufferOutVarString = "out_var_SV_Target" + DepthBufferIndex;
2044         Вызывает OutString.insert(MainPos, "float GLFetchDepthBuffer()\n" "{\n" "\t#if defined(GL_ARM_shader_framebuffer_fetch_depth_stencil)\n" "\treturn gl_LastFragDepthARM;\n" "\t#elif defined(GL_EXT_shader_framebuffer_fetch)\n" "\treturn " + DepthBufferOutVarString + ".x;\n" "\t#else\n" "\treturn 0.0f;\n" "\t#endif\n" "}\n")
2058         Объявляет — size_t DepthBufferOutVarPos = OutString.find(DepthBufferOutVarString + ";");
2060         Объявляет — std::string DepthBufferDeclString = "layout(location = " + DepthBufferIndex + ") inout highp vec4 " + DepthBufferOutVarString + ";\n";
2061         Объявляет — std::string DepthBufferOutString = "\n#if !defined(GL_ARM_shader_framebuffer_fetch_depth_stencil) && defined(GL_EXT_shader_framebuffer_fetch)\n" + DepthBufferDeclString + "#endif\n";
2066         Если (DepthBufferOutVarPos == std::string::npos)
2068           Вызывает OutString.insert(MainPos, DepthBufferOutString)
2070         Иначе
2073           Объявляет — size_t StringStartPos = OutString.rfind("layout", DepthBufferOutVarPos - 1);
2074           Объявляет — size_t StringEndPos = OutString.find(";", StringStartPos);
2076           Вызывает OutString.erase(StringStartPos, (StringEndPos + 1) - StringStartPos)
2077           Вызывает OutString.insert(StringStartPos, DepthBufferOutString)
2082         Объявляет — std::string DepthBufferAssignment = DepthBufferOutVarString + " =";
2083         Объявляет — size_t DepthBufferAssignmentPos = OutString.find(DepthBufferAssignment);
2085         Если (DepthBufferAssignmentPos != std::string::npos)
2087           Объявляет — size_t LineEnd = OutString.find_first_of(";", DepthBufferAssignmentPos);
2088           Объявляет — uint32_t AssignmentValueStart = DepthBufferAssignmentPos + DepthBufferAssignment.size();
2089           Объявляет — std::string AssignmentValue = OutString.substr(AssignmentValueStart + 1, LineEnd - AssignmentValueStart);
2091           Если (LineEnd != std::string::npos)
2093             Вызывает OutString.erase(DepthBufferAssignmentPos, LineEnd + 1 - DepthBufferAssignmentPos)
2094             Вызывает OutString.insert(DepthBufferAssignmentPos, std::string("#if !defined(GL_ARM_shader_framebuffer_fetch_depth_stencil) && defined(GL_EXT_shader_framebuffer_fetch)\n") + DepthBufferAssignment + AssignmentValue + std::string("\n#endif\n"))
2102   Записывает в UsesFramebufferFetch значение GLSLCompileParams.Frequency == SF_Pixel && OutString.find(FBFString) != std::string::npos
2103   Если (UsesFramebufferFetch)
2105     Объявляет — std::string ReservedIdentifierFixupString = "_RESERVED_IDENTIFIER_FIXUP_";
2106     Объявляет — size_t ReservedIdentifierFixupStringPos = OutString.find(ReservedIdentifierFixupString);
2108     Цикл с условием — while (ReservedIdentifierFixupStringPos != std::string::npos)
2110       Вызывает OutString.erase(ReservedIdentifierFixupStringPos, ReservedIdentifierFixupString.length())
2111       Записывает в ReservedIdentifierFixupStringPos значение OutString.find(ReservedIdentifierFixupString)
2114     Объявляет — std::string Target0String = "layout(location = 0) out ";
2115     Объявляет — std::string Target0ReplaceString = "layout(location = 0) FRAME_BUFFERFETCH_STORAGE_QUALIFIER ";
2116     Объявляет — size_t Target0StringPos = OutString.find(Target0String);
2117     Если (Target0StringPos != std::string::npos)
2119       Вызывает OutString.erase(Target0StringPos, Target0String.length())
2120       Вызывает OutString.insert(Target0StringPos, Target0ReplaceString)
2128 Если (bIsDeferred)
2130   Объявляет — std::string SceneDepthAux = "layout(location = 4) out highp float out_var_SV_Target4;";
2131   Объявляет — size_t SceneDepthAuxPos = OutString.find(SceneDepthAux);
2132   Если (SceneDepthAuxPos != std::string::npos)
2134     Вызывает OutString.insert(SceneDepthAuxPos + SceneDepthAux.size(), "\n#endif\n")
2135     Вызывает OutString.insert(SceneDepthAuxPos, "\n#ifndef GL_ARM_shader_framebuffer_fetch_depth_stencil\n")
2137     Объявляет — std::string SceneDepthAuxAssignment = "out_var_SV_Target4 =";
2138     Объявляет — size_t SceneDepthAuxAssignmentPos = OutString.find(SceneDepthAuxAssignment);
2140     Если (SceneDepthAuxAssignmentPos != std::string::npos)
2142       Объявляет — size_t LineEnd = OutString.find_first_of(";", SceneDepthAuxAssignmentPos);
2143       Объявляет — uint32_t AssignmentValueStart = SceneDepthAuxAssignmentPos + SceneDepthAuxAssignment.size();
2144       Объявляет — std::string AssignmentValue = OutString.substr(AssignmentValueStart + 1, LineEnd - AssignmentValueStart);
2146       Если (LineEnd != std::string::npos)
2148         Вызывает OutString.erase(SceneDepthAuxAssignmentPos, LineEnd + 1 - SceneDepthAuxAssignmentPos)
2149         Вызывает OutString.insert(SceneDepthAuxAssignmentPos, std::string("#ifndef GL_ARM_shader_framebuffer_fetch_depth_stencil\n") + SceneDepthAuxAssignment + AssignmentValue + std::string("\n#endif\n"))
2157 Объявляет — bool bIsLayout = true;
2159 Объявляет — std::string GlobalsSearchString = "layout\\(.*\\) uniform type_Globals$";
2161 Объявляет — std::smatch RegexMatch;
2162 Если (std::regex_search(OutString, RegexMatch, std::regex(GlobalsSearchString)) && !RegexMatch.empty())
2164   Записывает в GlobalsSearchString значение RegexMatch[0]
2167 Объявляет — size_t GlobalPos = OutString.find(GlobalsSearchString);
2169 Если (GlobalPos == std::string::npos)
2171   Записывает в GlobalsSearchString значение "struct type_Globals"
2172   Записывает в GlobalPos значение OutString.find(GlobalsSearchString)
2173   Записывает в bIsLayout значение false
2176 Если (GlobalPos != std::string::npos)
2178   Объявляет — std::string GlobalsEndSearchString;
2179   Если (bIsLayout)
2181     Записывает в GlobalsEndSearchString значение "} _Globals;"
2183   Иначе
2185     Записывает в GlobalsEndSearchString значение "uniform type_Globals _Globals;"
2188   Объявляет — size_t GlobalEndPos = OutString.find(GlobalsEndSearchString);
2190   Если (GlobalEndPos != std::string::npos)
2192     Вызывает OutString.erase(GlobalPos, GlobalEndPos - GlobalPos + GlobalsEndSearchString.length())
2194     Объявляет — std::string GlobalVarString = "_Globals.";
2195     Объявляет — size_t GlobalVarPos = 0;
2196     Тело цикла — do
2198       Записывает в GlobalVarPos значение OutString.find(GlobalVarString, GlobalVarPos)
2199       Если (GlobalVarPos != std::string::npos)
2201         Вызывает OutString.replace(GlobalVarPos, GlobalVarString.length(), "_Globals_")
2202         Перебор — for (std::string const& SearchString : ReflectData.GlobalArrays)
2205           Объявляет — std::string SearchStringWithBraces = SearchString + "[";
2206           Если (!OutString.compare(GlobalVarPos, SearchStringWithBraces.length(), SearchStringWithBraces))
2208             Вызывает OutString.replace(GlobalVarPos + SearchString.length(), 1, "(")
2210             Объявляет — size_t ClosingBrace = OutString.find("]", GlobalVarPos + SearchString.length());
2211             Если (ClosingBrace != std::string::npos)
2212               Вызывает OutString.replace(ClosingBrace, 1, ")")
2196     Условие продолжения — (GlobalVarPos != std::string::npos)
2218     Перебор — for (auto const& Pair : ReflectData.GlobalOffsets)
2220       Если (Pair.Value > 0)
2222         Объявляет — std::string NewUniforms;
2223         Вызывает GetPackedUniformString(NewUniforms, FrequencyPrefix + std::string("u"), Pair.Key, Pair.Value)
2224         Вызывает OutString.insert(GlobalPos, NewUniforms)
2228     Перебор — for (std::string const& Define : ReflectData.GlobalRemap)
2230       Вызывает OutString.insert(GlobalPos, Define)
2233     Объявляет — bool UsesFramebufferFetch = GLSLCompileParams.Frequency == SF_Pixel && OutString.find("_Globals.ARM_shader_framebuffer_fetch") != std::string::npos;
2235     Если (UsesFramebufferFetch)
2237       Объявляет — size_t OutColor = OutString.find("0) out ");
2238       Если (OutColor != std::string::npos)
2239         Вызывает OutString.replace(OutColor, 7, "0) FRAME_BUFFERFETCH_STORAGE_QUALIFIER ")
2245 Если (bEmulatedUBs)
2247   Вызывает ConvertToEmulatedUBs(OutString, ReflectData, GLSLCompileParams.Frequency)
2250 Объявляет — const size_t GlslSourceLen = OutString.length();
2251 Если (GlslSourceLen > 0)
2253   Объявляет — uint32 TextureIndex = 0;
2254   Перебор — for (const FString& Texture : ReflectData.Textures)
2256     Объявляет — const size_t SamplerPos = OutString.find("\nuniform ");
2258     Объявляет — TArray<FString> UsedSamplers;
2259     Объявляет — FString SamplerString;
2260     Перебор — for (const FString& Sampler : ReflectData.Samplers)
2262       Объявляет — std::string SamplerName = "SPIRV_Cross_Combined";
2263       Обновляет SamplerName операцией += с TCHAR_TO_ANSI(*(Texture + Sampler))
2264       Объявляет — std::string SamplerNameDecl = SamplerName + ";";
2265       Объявляет — size_t FindCombinedSampler = OutString.find(SamplerNameDecl.c_str());
2267       Если (FindCombinedSampler != std::string::npos)
2269         Вызывает checkf(SamplerPos != std::string::npos, TEXT("Generated GLSL shader is expected to have combined sampler '%s:%s' but no appropriate 'uniform' declaration could be found"), *Texture, *Sampler)
2271         Объявляет — uint32 NewIndex = TextureIndex + UsedSamplers.Num();
2272         Объявляет — std::string NewDefine = "#define ";
2273         Обновляет NewDefine операцией += с SamplerName
2274         Обновляет NewDefine операцией += с " "
2275         Обновляет NewDefine операцией += с FrequencyPrefix
2276         Обновляет NewDefine операцией += с "s"
2277         Обновляет NewDefine операцией += с std::to_string(NewIndex)
2278         Обновляет NewDefine операцией += с "\n"
2279         Вызывает OutString.insert(SamplerPos + 1, NewDefine)
2282         Если (Sampler != GLSLCompileParams.SPIRV_DummySamplerName)
2284           Вызывает UsedSamplers.Add(Sampler)
2287         Обновляет SamplerString операцией += с FString::Printf(TEXT("%s%s"), SamplerString.Len() ? TEXT(",") : TEXT(""), *Sampler)
2292     Объявляет — std::string SamplerBufferName = std::string("samplerBuffer ") + TCHAR_TO_ANSI(*Texture);
2293     Объявляет — size_t SamplerBufferPos = OutString.find(SamplerBufferName);
2295     Если (SamplerBufferPos != std::string::npos)
2297       Объявляет — std::string NewSamplerBufferName = std::string(FrequencyPrefix) + "s" + std::to_string(TextureIndex);
2299       Вызывает OutString.erase(SamplerBufferPos + SamplerBufferName.size() - Texture.Len(), Texture.Len())
2300       Вызывает OutString.insert(SamplerBufferPos + SamplerBufferName.size() - Texture.Len(), NewSamplerBufferName)
2302       Объявляет — std::string SamplerTexFetchExpression = std::string("texelFetch\\(\\s?") + TCHAR_TO_ANSI(*Texture) + "\\s?,";
2303       Объявляет — std::regex SamplerTexFetchPattern(SamplerTexFetchExpression);
2304       Записывает в OutString значение std::regex_replace(OutString, SamplerTexFetchPattern, std::string("texelFetch(") + NewSamplerBufferName + ",")
2307     Объявляет — const uint32 SamplerCount = FMath::Max(1, UsedSamplers.Num());
2308     Если (bWriteToCCHeader)
2310       Вызывает GLSLCompileParams.CCHeaderWriter->WriteSRV(*Texture, TextureIndex, SamplerCount, UsedSamplers)
2312     Обновляет TextureIndex операцией += с SamplerCount
2316   Объявляет — uint32_t UAVIndex = 0;
2317   Перебор — for (const std::string& UAV : ReflectData.UAVs)
2319     Объявляет — std::string NewUAVName = FrequencyPrefix + std::string("i") + std::to_string(UAVIndex);
2322     Объявляет — std::string RegexExpression = "\\b" + UAV + "\\b";
2323     Объявляет — std::regex RegexExpressionPattern(RegexExpression);
2325     Записывает в OutString значение std::regex_replace(OutString, RegexExpressionPattern, NewUAVName)
2327     Операция — UAVIndex++
2332   Операция — using FIndexNamePair = TPair<int32, const std::string&>;
2333   Объявляет — TArray<FIndexNamePair> SortedBuffers;
2334   Вызывает SortedBuffers.Reserve(ReflectData.StructuredBuffers.Num())
2335   Перебор — for (const std::string& SBuffer : ReflectData.StructuredBuffers)
2337     Вызывает SortedBuffers.Add(FIndexNamePair(UAVIndex++, SBuffer))
2339   Вызывает Algo::Sort(SortedBuffers, [](const FIndexNamePair& A, const FIndexNamePair& B){ return A.Value > B.Value; })
2341   Перебор — for (const FIndexNamePair& SortedEntry : SortedBuffers)
2343     Объявляет — const std::string& SBuffer = SortedEntry.Value;
2344     Объявляет — std::string NewSBufferName = FrequencyPrefix + std::string("i") + std::to_string(SortedEntry.Key);
2345     Объявляет — std::string NewSBufferVarName = NewSBufferName + std::string("_VAR");
2347     Объявляет — std::string SearchString = "} " + SBuffer;
2348     Объявляет — size_t SBufferPos = OutString.find(SearchString);
2350     Объявляет — size_t SBufferEndPos = OutString.find(";", SBufferPos);
2352     Объявляет — std::string ReplacementSubStr = OutString.substr(SBufferPos + 2, SBufferEndPos - SBufferPos - 2);
2353     Вызывает OutString.erase(SBufferPos + 1, SBufferEndPos - SBufferPos - 1)
2355     Объявляет — const std::string SBufferData = "_m0";
2356     Объявляет — size_t SBufferDataPos = OutString.rfind(SBufferData, SBufferPos);
2357     Вызывает OutString.replace(SBufferDataPos, SBufferData.size(), NewSBufferName)
2359     Объявляет — const std::string BufferString = " buffer ";
2360     Объявляет — size_t BufferNamePos = OutString.rfind(BufferString, SBufferPos);
2361     Объявляет — size_t BufferLineEndPos = OutString.find("\n", BufferNamePos);
2362     Объявляет — size_t ReplacePos = BufferNamePos + BufferString.size();
2364     Вызывает OutString.replace(ReplacePos, BufferLineEndPos - ReplacePos, NewSBufferVarName)
2367     Объявляет — size_t CurPos = OutString.find(ReplacementSubStr + ".");
2368     Цикл с условием — while (CurPos != std::string::npos)
2371       Вызывает OutString.replace(CurPos, ReplacementSubStr.size() + 4, NewSBufferName)
2372       Записывает в CurPos значение OutString.find(ReplacementSubStr + ".")
2376   Перебор — for (const auto& pair : ReflectData.UniformVarNames)
2378     Объявляет — std::string OldUniformTypeName = "uniform type_" + pair.first + " " + pair.first + ";";
2380     Объявляет — size_t UniformTypePos = OutString.find(OldUniformTypeName);
2382     Если (UniformTypePos != std::string::npos)
2384       Вызывает OutString.erase(UniformTypePos, OldUniformTypeName.length())
2388     Объявляет — std::string OldStructTypeName = "struct type_" + pair.first + "\n";
2389     Объявляет — std::string NewStructTypeName = "layout(std140) uniform " + pair.second + "\n";
2391     Объявляет — size_t StructTypePos = OutString.find(OldStructTypeName);
2393     Если (StructTypePos != std::string::npos)
2395       Вызывает OutString.erase(StructTypePos, OldStructTypeName.length())
2396       Вызывает OutString.insert(StructTypePos, NewStructTypeName)
2400     Объявляет — std::vector<std::string>& MemberNames = ReflectData.UniformVarMemberNames[pair.first];
2401     Перебор — for (const std::string& uniform_member_name : MemberNames)
2403       Объявляет — std::string OldVarName = uniform_member_name;
2404       Объявляет — std::string NewVarName = uniform_member_name + pair.second;
2406       Объявляет — size_t OldVarNamePos = OutString.find(OldVarName);
2408       Вызывает OutString.erase(OldVarNamePos, OldVarName.length())
2409       Вызывает OutString.insert(OldVarNamePos, NewVarName)
2413     Вызывает std::sort(MemberNames.begin(), MemberNames.end(), [](const std::string& a, const std::string& b) { return a.length() > b.length(); })
2418     Перебор — for (const std::string& uniform_member_name : MemberNames)
2420       Объявляет — std::string OldUniformBufferAccessor = pair.first + "." + uniform_member_name;
2421       Объявляет — std::string NewUniformBufferAccessor = uniform_member_name + pair.second;
2423       Объявляет — size_t OldAccessorPos = OutString.find(OldUniformBufferAccessor);
2424       Цикл с условием — while (OldAccessorPos != std::string::npos)
2426         Вызывает OutString.erase(OldAccessorPos, OldUniformBufferAccessor.length())
2427         Вызывает OutString.insert(OldAccessorPos, NewUniformBufferAccessor)
2429         Записывает в OldAccessorPos значение OutString.find(OldUniformBufferAccessor)
2434     Объявляет — std::string OldPaddingName = "type_" + pair.first + "_pad";
2435     Объявляет — std::string NewPaddingName = pair.second + "_pad";
2437     Объявляет — size_t OldPaddingPos = OutString.find(OldPaddingName);
2438     Цикл с условием — while (OldPaddingPos != std::string::npos)
2440       Вызывает OutString.erase(OldPaddingPos, OldPaddingName.length())
2441       Вызывает OutString.insert(OldPaddingPos, NewPaddingName)
2443       Записывает в OldPaddingPos значение OutString.find(OldPaddingName)
2448 Возвращает true
```

<a id="sym-962880"></a>

## GenerateGlslShader::__anon21a129000202

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 1944 · function

```
GenerateGlslShader::__anon21a129000202(const void* Data, uint32 Size)
```

Лямбда AST · строки 1944–1946

```
1943 Захват лямбды — [&OutString]
1945 Записывает в OutString значение std::string(reinterpret_cast<const ANSICHAR*>(Data), Size)
```

<a id="sym-962881"></a>

## GenerateGlslShader::__anon21a129000302

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2339 · function

```
GenerateGlslShader::__anon21a129000302(const FIndexNamePair& A, const FIndexNamePair& B)
```

Лямбда AST · строки 2339–2339

```
2339 Захват лямбды — []
2339 Возвращает A.Value > B.Value
```

<a id="sym-962882"></a>

## GenerateGlslShader::__anon21a129000402

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2413 · function

```
GenerateGlslShader::__anon21a129000402(const std::string& a, const std::string& b)
```

Лямбда AST · строки 2413–2415

```
2413 Захват лямбды — []
2414 Возвращает a.length() > b.length()
```

<a id="sym-962883"></a>

## GetDecalBlendFlags

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2462 · function

```
uint32_t GetDecalBlendFlags(const FShaderCompilerInput & Input)
```

AST · строки 2462–2502

```
2464 Объявляет — uint32_t Flags = 0;
2466 Если (Input.Environment.GetCompileArgument(TEXT("DECAL_OUT_MRT0"), false))
2468   Обновляет Flags операцией |= с EDecalBlendFlags::DecalOut_MRT0
2470 Если (Input.Environment.GetCompileArgument(TEXT("DECAL_OUT_MRT1"), false))
2472   Обновляет Flags операцией |= с EDecalBlendFlags::DecalOut_MRT1
2474 Если (Input.Environment.GetCompileArgument(TEXT("DECAL_OUT_MRT2"), false))
2476   Обновляет Flags операцией |= с EDecalBlendFlags::DecalOut_MRT2
2478 Если (Input.Environment.GetCompileArgument(TEXT("DECAL_OUT_MRT3"), false))
2480   Обновляет Flags операцией |= с EDecalBlendFlags::DecalOut_MRT3
2483 Если (!Flags)
2485   Возвращает 0
2488 Если (Input.Environment.GetCompileArgument(TEXT("MATERIALBLENDING_ALPHACOMPOSITE"), false))
2490   Обновляет Flags операцией |= с EDecalBlendFlags::AlphaComposite
2492 Иначе
2492   Если (Input.Environment.GetCompileArgument(TEXT("MATERIALBLENDING_MODULATE"), false))
2494     Обновляет Flags операцией |= с EDecalBlendFlags::Modulate
2496   Иначе
2496     Если (Input.Environment.GetCompileArgument(TEXT("MATERIALBLENDING_TRANSLUCENT"), false))
2498       Обновляет Flags операцией |= с EDecalBlendFlags::Translucent
2501 Возвращает Flags
```

<a id="sym-962884"></a>

## GetDecalBlendFunctionString

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2518 · function

```
void GetDecalBlendFunctionString(const EDecalBlendFunction BlendFunction,const std::string & AttachmentString,const std::string & TempOutputName,std::string & OutputString)
```

AST · строки 2518–2548

```
2520 Выбор ветви — switch (BlendFunction)
2522   Ветка EDecalBlendFunction::SrcAlpha_One
2524     Записывает в OutputString значение AttachmentString + ".rgb = " + TempOutputName + ".a * " + TempOutputName + ".rgb + " + AttachmentString + ".rgb"
2525     Выходит из ближайшего цикла или switch — break;
2527   Ветка EDecalBlendFunction::SrcAlpha_InvSrcAlpha
2529     Записывает в OutputString значение AttachmentString + ".rgb = " + TempOutputName + ".a * " + TempOutputName + ".rgb + (1.0 - " + TempOutputName + ".a) * " + AttachmentString + ".rgb"
2530     Выходит из ближайшего цикла или switch — break;
2532   Ветка EDecalBlendFunction::DstColor_InvSrcAlpha
2534     Записывает в OutputString значение AttachmentString + ".rgb = " + TempOutputName + ".rgb * " + AttachmentString + ".rgb + (1.0 - " + TempOutputName + ".a) * " + AttachmentString + ".rgb"
2535     Выходит из ближайшего цикла или switch — break;
2537   Ветка EDecalBlendFunction::One_InvSrcAlpha
2539     Записывает в OutputString значение AttachmentString + ".rgb = " + TempOutputName + ".rgb + (1.0 - " + TempOutputName + ".a) * " + AttachmentString + ".rgb"
2540     Выходит из ближайшего цикла или switch — break;
2542   Ветка EDecalBlendFunction::None
2544     Записывает в OutputString значение ""
2545     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-962885"></a>

## ModifyDecalBlending

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2550 · function

```
void ModifyDecalBlending(std::string & SourceString,const uint32_t BlendFlags)
```

AST · строки 2550–2592

```
2552 Цикл — for (uint32_t i = 0; i < 4; ++i)
2554   Объявляет — std::string OutIndex = std::to_string(i);
2555   Объявляет — std::string AttachmentString = "GENERATED_SubpassFetchAttachment" + OutIndex;
2556   Объявляет — std::string AttachmentAssignmentString = AttachmentString + " =";
2558   Объявляет — size_t AssignmentPos = SourceString.find(AttachmentAssignmentString);
2559   Если (AssignmentPos != std::string::npos)
2561     Объявляет — size_t AssignmentEndPos = AssignmentPos + AttachmentAssignmentString.size();
2562     Объявляет — size_t StringEndPos = SourceString.find(";", AssignmentEndPos);
2564     Объявляет — std::string TempOutputName = "TempMulOut" + OutIndex;
2565     Объявляет — std::string TempOut = "highp vec4 " + TempOutputName + " = " + SourceString.substr(AssignmentEndPos, StringEndPos - AssignmentEndPos) + "; \n";
2567     Вызывает SourceString.erase(AssignmentPos, StringEndPos - AssignmentPos)
2569     Если (1 << i & BlendFlags)
2571       Объявляет — std::string BlendFnString;
2573       Если (BlendFlags & EDecalBlendFlags::Translucent)
2575         Вызывает GetDecalBlendFunctionString(TranslucentBlendFunctions[i], AttachmentString, TempOutputName, BlendFnString)
2577       Если (BlendFlags & EDecalBlendFlags::AlphaComposite)
2579         Вызывает GetDecalBlendFunctionString(AlphaCompositeBlendFunctions[i], AttachmentString, TempOutputName, BlendFnString)
2581       Если (BlendFlags & EDecalBlendFlags::Modulate)
2583         Вызывает GetDecalBlendFunctionString(ModulateBlendFunctions[i], AttachmentString, TempOutputName, BlendFnString)
2586       Обновляет TempOut операцией += с BlendFnString
2588       Вызывает SourceString.insert(AssignmentPos, TempOut)
```

<a id="sym-962886"></a>

## GenerateDeferredMobileShaders

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2594 · function

```
bool GenerateDeferredMobileShaders(std::string & GlslSource,GLSLCompileParameters & GLSLCompileParams,const std::string & HlslString,ReflectionData & ReflectData,bool bWriteToCCHeader,bool bIsDeferred,bool bEmulatedUBs,uint32_t DecalBlendFlags)
```

AST · строки 2594–2757

```
2597 Объявляет — bool bHasGbufferTextures[4];
2598 Записывает в bHasGbufferTextures[0] значение HlslString.find("GENERATED_SubpassFetchAttachment0") != std::string::npos
2599 Записывает в bHasGbufferTextures[1] значение HlslString.find("GENERATED_SubpassFetchAttachment1") != std::string::npos
2600 Записывает в bHasGbufferTextures[2] значение HlslString.find("GENERATED_SubpassFetchAttachment2") != std::string::npos
2601 Записывает в bHasGbufferTextures[3] значение HlslString.find("GENERATED_SubpassFetchAttachment3") != std::string::npos
2603 Объявляет — bool bHasGBufferOutputs[4];
2604 Записывает в bHasGBufferOutputs[0] значение HlslString.find("OutProxy") != std::string::npos
2605 Записывает в bHasGBufferOutputs[1] значение HlslString.find("OutGBufferA") != std::string::npos
2606 Записывает в bHasGBufferOutputs[2] значение HlslString.find("OutGBufferB") != std::string::npos
2607 Записывает в bHasGBufferOutputs[3] значение HlslString.find("OutGBufferC") != std::string::npos
2609 Объявляет — bool bHasInputs = false;
2610 Объявляет — bool bHasOutputs = false;
2612 Цикл — for (uint32_t i = 0; i < 4; ++i)
2614   Обновляет bHasInputs операцией |= с bHasGbufferTextures[i]
2615   Обновляет bHasOutputs операцией |= с bHasGBufferOutputs[i]
2618 Объявляет — bool bHasInOut = (bHasInputs && bHasOutputs) || HlslString.find("OutTarget0") != std::string::npos;
2620 Если (bHasInputs || bHasOutputs)
2622   Объявляет — std::string OutString;
2623   Объявляет — std::string ESVersionString = "#version 320 es";
2624   Обновляет OutString операцией += с ESVersionString + "\n"
2625   Обновляет OutString операцией += с "#ifdef UE_MRT_FRAMEBUFFER_FETCH\n"
2627   Объявляет — FShaderCompilerDefinitions CompileFlagsCopy = *GLSLCompileParams.TargetDesc->CompileFlags;
2630   Цикл — for (uint32_t i = 1; i < 4; ++i)
2632     Если (bHasGbufferTextures[i])
2634       Объявляет — FString DefineKey = FString::Printf(TEXT("remap_ext_framebuffer_fetch%d"), i);
2635       Объявляет — FString DefineValue = FString::Printf(TEXT("%d %d"), i + 1, i);
2636       Вызывает GLSLCompileParams.TargetDesc->CompileFlags->SetDefine(*DefineKey, *DefineValue)
2640   Объявляет — std::string FBFSourceString;
2641   Если (!GenerateGlslShader(FBFSourceString, GLSLCompileParams, ReflectData, true, true, bEmulatedUBs))
2643     Возвращает false
2646   Объявляет — size_t VersionStringPos = FBFSourceString.find(ESVersionString);
2647   Если (VersionStringPos != std::string::npos)
2649     Вызывает FBFSourceString.replace(VersionStringPos, ESVersionString.length(), "")
2652   Записывает в *GLSLCompileParams.TargetDesc->CompileFlags значение CompileFlagsCopy
2654   Обновляет OutString операцией += с FBFSourceString
2657   Обновляет OutString операцией += с "#else\n"
2660   Объявляет — static const FString GBufferOutputNames[] = { TEXT("rgb10_a2 out.var.SV_Target0"), TEXT("rgb10_a2 out.var.SV_Target1"), TEXT("rgba8 out.var.SV_Target2"), TEXT("rgba8 out.var.SV_Target3"), };
2668   Объявляет — static const FString GBufferInputNames[] = { TEXT("rgb10_a2 GENERATED_SubpassFetchAttachment0"), TEXT("rgb10_a2 GENERATED_SubpassFetchAttachment1"), TEXT("rgba8 GENERATED_SubpassFetchAttachment2"), TEXT("rgba8 GENERATED_SubpassFetchAttachment3"), };
2676   Объявляет — static const FString GBufferInOutNames[] = { TEXT("rgb10_a2 GENERATED_SubpassFetchAttachment0 out.var.SV_Target0"), TEXT("rgb10_a2 GENERATED_SubpassFetchAttachment1 out.var.SV_Target1"), TEXT("rgba8 GENERATED_SubpassFetchAttachment2 out.var.SV_Target2"), TEXT("rgba8 GENERATED_SubpassFetchAttachment3 out.var.SV_Target3"), };
2686   Объявляет — FString DefineKey = "";
2687   Объявляет — FString DefineValue = "";
2689   Цикл — for (uint32_t i = 0; i < 4; ++i)
2691     Если (bHasInOut)
2693       Записывает в DefineKey значение FString::Printf(TEXT("pls_io%d"), i)
2694       Записывает в DefineValue значение GBufferInOutNames[i]
2696     Иначе
2696       Если (bHasInputs)
2698         Записывает в DefineKey значение FString::Printf(TEXT("pls_in%d"), i)
2699         Записывает в DefineValue значение GBufferInputNames[i]
2701       Иначе
2703         Записывает в DefineKey значение FString::Printf(TEXT("pls_out%d"), i)
2704         Записывает в DefineValue значение GBufferOutputNames[i]
2707     Вызывает GLSLCompileParams.TargetDesc->CompileFlags->SetDefine(*DefineKey, *DefineValue)
2711   Объявляет — std::string PLSSourceString;
2712   Если (!GenerateGlslShader(PLSSourceString, GLSLCompileParams, ReflectData, false, true, bEmulatedUBs))
2714     Возвращает false
2718   Если (HlslString.find("OutProxyAdditive") != std::string::npos)
2720     Объявляет — std::string OutProxyString = "GENERATED_SubpassFetchAttachment0 =";
2721     Объявляет — std::string OutProxyModifiedString = "GENERATED_SubpassFetchAttachment0 +=";
2723     Объявляет — size_t OutProxyStringPos = PLSSourceString.find(OutProxyString);
2724     Цикл с условием — while (OutProxyStringPos != std::string::npos)
2726       Вызывает PLSSourceString.replace(OutProxyStringPos, OutProxyString.size(), OutProxyModifiedString)
2727       Записывает в OutProxyStringPos значение PLSSourceString.find(OutProxyString)
2731   Если (DecalBlendFlags)
2733     Вызывает ModifyDecalBlending(PLSSourceString, DecalBlendFlags)
2737   Записывает в VersionStringPos значение PLSSourceString.find(ESVersionString)
2738   Если (VersionStringPos != std::string::npos)
2740     Вызывает PLSSourceString.replace(VersionStringPos, ESVersionString.length(), "", 0)
2743   Обновляет OutString операцией += с PLSSourceString
2745   Обновляет OutString операцией += с "#endif\n"
2746   Записывает в GlslSource значение OutString
2748 Иначе
2750   Если (!GenerateGlslShader(GlslSource, GLSLCompileParams, ReflectData, true, false, bEmulatedUBs))
2752     Возвращает false
2756 Возвращает true
```

<a id="sym-962887"></a>

## CompileToGlslWithShaderConductor

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2759 · function

```
bool CompileToGlslWithShaderConductor(const FShaderCompilerInput & Input,FShaderCompilerOutput & Output,GLSLVersion Version,const EShaderFrequency Frequency,const FString & PreprocessedShader,char * & OutGlslShaderSource)
```

AST · строки 2759–2996

```
2767 Объявляет — CrossCompiler::FShaderConductorContext CompilerContext;
2769 Объявляет — const bool bDumpDebugInfo = Input.DumpDebugInfoEnabled();
2772 Объявляет — CrossCompiler::FShaderConductorOptions Options(Input.Environment.CompilerFlags);
2773 Записывает в Options.bDisableScalarBlockLayout значение true
2774 Записывает в Options.bForceStorageImageFormat значение true
2777 Объявляет — std::string SourceData(TCHAR_TO_UTF8(*PreprocessedShader));
2778 Объявляет — std::string FileName(TCHAR_TO_UTF8(*Input.VirtualSourceFilePath));
2779 Объявляет — std::string EntryPointName(TCHAR_TO_UTF8(*Input.EntryPointName));
2781 Объявляет — bool bEmulatedUBs = Input.Environment.CompilerFlags.Contains(CFLAG_UseEmulatedUB);
2784 Объявляет — const ANSICHAR* HlslFrameBufferDeclarations = "float4 gl_FragColor;\n" "float4 gl_LastFragColorARM;\n" "float gl_LastFragDepthARM;\n" "bool ARM_shader_framebuffer_fetch;\n" "bool ARM_shader_framebuffer_fetch_depth_stencil;\n" "float4 FramebufferFetchES2()\n" "{\n" "  if (!ARM_shader_framebuffer_fetch)\n" "  {\n" "    return gl_FragColor;\n" "  }\n" "  else\n" "  {\n" "    return gl_LastFragColorARM;\n" "  }\n" "}\n" "float DepthbufferFetchES2()\n" "{\n" "  return (ARM_shader_framebuffer_fetch_depth_stencil == 0 ? 0.0 : gl_LastFragDepthARM);\n" "}\n" ;
2807 Если (SourceData.find("DepthbufferFetchES2") != std::string::npos || SourceData.find("FramebufferFetchES2") != std::string::npos)
2810   Записывает в SourceData значение HlslFrameBufferDeclarations + SourceData
2814 Объявляет — FShaderCompilerDefinitions AdditionalDefines;
2815 Вызывает AdditionalDefines.SetDefine(TEXT("TextureExternal"), TEXT("Texture2D"))
2817 Объявляет — uint32_t BlendFlags = GetDecalBlendFlags(Input);
2820 Вызывает CompilerContext.LoadSource(SourceData.c_str(), FileName.c_str(), EntryPointName.c_str(), Frequency, &AdditionalDefines)
2822 Объявляет — bool bCompilationFailed = false;
2825 Объявляет — TArray<uint32> SpirvData;
2827 Если (!bCompilationFailed && !CompilerContext.CompileHlslToSpirv(Options, SpirvData))
2830   Вызывает CompilerContext.FlushErrors(Output.Errors)
2831   Записывает в bCompilationFailed значение true
2835 Если (!bCompilationFailed && !Options.bDisableOptimizations && (Version == GLSL_ES3_1_ANDROID || Version == GLSL_150_ES3_1))
2837   Объявляет — const char* OptArgs[] = { "--reduce-const-array-to-struct", "--convert-composite-to-op-access-chain-pass"};
2838   Если (!CompilerContext.OptimizeSpirv(SpirvData, OptArgs, UE_ARRAY_COUNT(OptArgs)))
2840     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Error, "Failed to apply reduce-const-array-to-struct for Android")
2841     Возвращает false
2846 Если (!bCompilationFailed && (Version == GLSL_ES3_1_ANDROID || Version == GLSL_150_ES3_1))
2848   Объявляет — const char* OptArgs[] = {"--adv-interface-variable-scalar-replacement=skip-matrices"};
2849   Если (!CompilerContext.OptimizeSpirv(SpirvData, OptArgs, UE_ARRAY_COUNT(OptArgs)))
2851     Вызывает UE_LOGF(LogOpenGLShaderCompiler, Error, "Failed to apply interface-variable-scalar-replacement for Android")
2852     Возвращает false
2856 Если (!bCompilationFailed)
2858   Объявляет — ReflectionData ReflectData;
2859   Объявляет — CrossCompiler::FHlslccHeaderWriter CCHeaderWriter;
2863   Объявляет — spv_reflect::ShaderModule Reflection(SpirvData.Num() * sizeof(uint32), SpirvData.GetData());
2864   Вызывает check(Reflection.GetResult() == SPV_REFLECT_RESULT_SUCCESS)
2866   Объявляет — const ANSICHAR* SPIRV_DummySamplerName = CrossCompiler::FShaderConductorContext::GetIdentifierTable().DummySampler;
2868   Вызывает ParseReflectionData(Input, CCHeaderWriter, ReflectData, SpirvData, Reflection, SPIRV_DummySamplerName, Frequency, bEmulatedUBs)
2873   Записывает в SpirvData значение TArray<uint32>(Reflection.GetCode(), Reflection.GetCodeSize() / 4)
2875   Если (bDumpDebugInfo)
2878     Вызывает DumpDebugShaderBinary(Input, SpirvData.GetData(), SpirvData.Num() * sizeof(uint32), TEXT("spv"))
2881   Объявляет — CrossCompiler::FShaderConductorTarget TargetDesc;
2883   Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("relax_nan_checks"), 1)
2885   Выбор ветви — switch (Version)
2887     Ветка GLSL_150_ES3_1
2888     Ветка GLSL_ES3_1_ANDROID
2889     Ветка default
2890       Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("force_flattened_io_blocks"), 1)
2891       Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("emit_uniform_buffer_as_plain_uniforms"), 1)
2892       Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("pad_ubo_blocks"), 1)
2897       Объявляет — const bool bMultiView = Input.Environment.GetCompileArgument(TEXT("MOBILE_MULTI_VIEW"), false);
2898       Если (Frequency == SF_Vertex && bMultiView)
2900         Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("ovr_multiview_view_count"), 2)
2903       Если (Version == GLSL_150_ES3_1)
2905         Вызывает TargetDesc.CompileFlags->SetDefine(TEXT("force_glsl_clipspace"), 1)
2907       Записывает в TargetDesc.Language значение CrossCompiler::EShaderConductorLanguage::Essl
2908       Записывает в TargetDesc.Version значение 320
2909       Выходит из ближайшего цикла или switch — break;
2912   Объявляет — TSet<FString> ExternalTextures;
2913   Объявляет — int32 Pos = 0;
2914   Объявляет — static constexpr FStringView TextExternal = TEXTVIEW("TextureExternal");
2916   Тело цикла — do
2918     Записывает в Pos значение PreprocessedShader.Find(TextExternal, ESearchCase::CaseSensitive, ESearchDir::FromStart, Pos + TextExternal.Len())
2919     Если (Pos != INDEX_NONE)
2921       Объявляет — FStringView TextureExternalName;
2923       Записывает в TextureExternalName значение FindNextHLSLDefinitionOfType(FStringView(&PreprocessedShader[Pos]), FStringView(&PreprocessedShader[Pos+TextExternal.Len()]))
2924       Если (!TextureExternalName.IsEmpty())
2926         Вызывает ExternalTextures.Add(FString(TextureExternalName))
2916   Условие продолжения — (Pos != INDEX_NONE)
2933   Записывает в TargetDesc.VariableTypeRenameCallback значение [&ExternalTextures](const FAnsiStringView& VariableName, const FAnsiStringView& TypeName, FString& OutRenamedTypeName) -> bool { auto WideVarName = StringCast<TCHAR>(VariableName.GetData()); for (const FString& ExternalTex : ExternalTextures) { if (FCStringWide::Strstr(WideVarName.Get(), *ExternalTex) && FCStringWide::Strstr(WideVarName.Get(), TEXT("_SamplerP"))) { OutRenamedTypeName = TEXT("samplerExternalOES"); return true; } } return false; }
2948   Объявляет — GLSLCompileParameters GLSLCompileParams;
2950   Записывает в GLSLCompileParams.CompilerContext значение &CompilerContext
2951   Записывает в GLSLCompileParams.CCHeaderWriter значение &CCHeaderWriter
2952   Записывает в GLSLCompileParams.TargetDesc значение &TargetDesc
2953   Записывает в GLSLCompileParams.Options значение &Options
2955   Записывает в GLSLCompileParams.Output значение &Output
2956   Записывает в GLSLCompileParams.SpirvData значение MoveTemp(SpirvData)
2958   Записывает в GLSLCompileParams.Frequency значение Frequency
2959   Записывает в GLSLCompileParams.SPIRV_DummySamplerName значение SPIRV_DummySamplerName
2961   Объявляет — std::string GlslSource;
2964   Если (Version == GLSL_ES3_1_ANDROID && Input.Environment.GetCompileArgument(TEXT("USE_GLES_FBF_DEFERRED"), false))
2967     Записывает в bCompilationFailed значение !GenerateDeferredMobileShaders(GlslSource, GLSLCompileParams, SourceData, ReflectData, true, false, bEmulatedUBs, BlendFlags)
2969   Иначе
2971     Записывает в bCompilationFailed значение !GenerateGlslShader(GlslSource, GLSLCompileParams, ReflectData, true, false, bEmulatedUBs)
2975   Вызывает CCHeaderWriter.WriteSourceInfo(*Input.VirtualSourceFilePath, *Input.EntryPointName)
2976   Вызывает CCHeaderWriter.WriteCompilerInfo()
2978   Если (GlslSource.length() > 0)
2980     Объявляет — const FString MetaData = CCHeaderWriter.ToString();
2983     Объявляет — const int32 GlslShaderSourceLen = MetaData.Len() + static_cast<int32>(GlslSource.size()) + 1;
2984     Записывает в OutGlslShaderSource значение (char*)malloc(GlslShaderSourceLen)
2985     Вызывает FCStringAnsi::Snprintf(OutGlslShaderSource, GlslShaderSourceLen, "%s%s", TCHAR_TO_ANSI(*MetaData), GlslSource.c_str())
2989 Если (bDumpDebugInfo && OutGlslShaderSource != nullptr)
2991   Объявляет — const TCHAR* ShaderFileExt = CrossCompiler::FShaderConductorContext::GetShaderFileExt(CrossCompiler::EShaderConductorLanguage::Essl, Frequency);
2992   Вызывает DumpDebugShaderText(Input, OutGlslShaderSource, FCStringAnsi::Strlen(OutGlslShaderSource), ShaderFileExt)
2995 Возвращает !bCompilationFailed
```

<a id="sym-962888"></a>

## CompileToGlslWithShaderConductor::__anon21a129000502

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2934 · function

```
bool CompileToGlslWithShaderConductor::__anon21a129000502(const FAnsiStringView& VariableName, const FAnsiStringView& TypeName, FString& OutRenamedTypeName)
```

Лямбда AST · строки 2934–2946

```
2933 Захват лямбды — [&ExternalTextures]
2935 Объявляет — auto WideVarName = StringCast<TCHAR>(VariableName.GetData());
2936 Перебор — for (const FString& ExternalTex : ExternalTextures)
2938   Если (FCStringWide::Strstr(WideVarName.Get(), *ExternalTex) && FCStringWide::Strstr(WideVarName.Get(), TEXT("_SamplerP")))
2941     Записывает в OutRenamedTypeName значение TEXT("samplerExternalOES")
2942     Возвращает true
2945 Возвращает false
```

<a id="sym-962889"></a>

## OpenGLSupportsShaderFrequency

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 2998 · function

```
bool OpenGLSupportsShaderFrequency(EShaderFrequency InFrequency)
```

AST · строки 2998–3004

```
3000 Возвращает InFrequency == SF_Vertex || InFrequency == SF_Pixel || InFrequency == SF_Geometry || InFrequency == SF_Compute
```

<a id="sym-962890"></a>

## CompileOpenGLShader

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 3013 · function

```
void CompileOpenGLShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & InPreprocessOutput,FShaderCompilerOutput & Output,GLSLVersion Version)
```

AST · строки 3013–3089

```
3015 Объявляет — FString EntryPointName = Input.EntryPointName;
3016 Объявляет — FString PreprocessedSource(InPreprocessOutput.GetSourceViewWide());
3018 Объявляет — FShaderParameterParser::FPlatformConfiguration PlatformConfiguration;
3019 Объявляет — FShaderParameterParser ShaderParameterParser(PlatformConfiguration);
3020 Если (!ShaderParameterParser.ParseAndModify(Input, Output.Errors, PreprocessedSource))
3023   Завершает вызов без значения
3026 Если (ShaderParameterParser.DidModifyShader())
3028   Записывает в Output.ModifiedShaderSource значение PreprocessedSource
3031 Объявляет — const bool bDumpDebugInfo = Input.DumpDebugInfoEnabled();
3033 Объявляет — char* GlslShaderSource = nullptr;
3034 Объявляет — char* ErrorLog = nullptr;
3036 Объявляет — const EShaderFrequency Frequency = static_cast<EShaderFrequency>(Input.Target.Frequency);
3037 Если (!OpenGLSupportsShaderFrequency(Frequency))
3039   Записывает в Output.bSucceeded значение false
3040   Объявляет — FShaderCompilerError& NewError = Output.Errors.AddDefaulted_GetRef();
3041   Записывает в NewError.StrippedErrorMessage значение FString::Printf( TEXT("%s shaders not supported for use in OpenGL."), CrossCompiler::GetFrequencyName(Frequency) )
3045   Завершает вызов без значения
3048 Объявляет — const bool bCompilationSucceeded = CompileToGlslWithShaderConductor(Input, Output, Version, Frequency, PreprocessedSource, GlslShaderSource);
3050 Если (bCompilationSucceeded)
3053   Если (EnumHasAnyFlags(Input.DebugInfoFlags, EShaderDebugInfoFlags::CompileFromDebugUSF))
3055     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%s\n"), ANSI_TO_TCHAR(GlslShaderSource))
3058   Ветка препроцессора — #if VALIDATE_GLSL_WITH_DRIVER
3059     Вызывает PrecompileShaderInternal(Output, Input, ShaderParameterParser, GlslShaderSource, Version)
3060     Ветка препроцессора — #else // VALIDATE_GLSL_WITH_DRIVER
3061       Объявляет — int32 SourceLen = FCStringAnsi::Strlen(GlslShaderSource);
3062       Записывает в Output.Target значение Input.Target
3063       Вызывает BuildShaderOutputInternal(Output, Input, ShaderParameterParser, GlslShaderSource, SourceLen, Version)
3066   Если (bDumpDebugInfo && GlslShaderSource != nullptr)
3068     Объявляет — const TCHAR* ShaderFileExt = CrossCompiler::FShaderConductorContext::GetShaderFileExt(CrossCompiler::EShaderConductorLanguage::Essl, Frequency);
3069     Объявляет — const FString DumpedGlslFile = FString::Printf(TEXT("%s/Output.%s"), *Input.DumpDebugInfoPath, ShaderFileExt);
3070     Если (const TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*DumpedGlslFile)))
3072       Вызывает FileWriter->Serialize(GlslShaderSource, FCStringAnsi::Strlen(GlslShaderSource))
3073       Вызывает FileWriter->Close()
3078 Если (GlslShaderSource)
3080   Вызывает free(GlslShaderSource)
3082 Если (ErrorLog)
3084   Вызывает free(ErrorLog)
```

<a id="sym-962891"></a>

## FillDeviceCapsOfflineCompilationInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 3091 · function

```
void FillDeviceCapsOfflineCompilationInternal(struct FDeviceCapabilities & Capabilities,const GLSLVersion ShaderVersion)
```

AST · строки 3091–3103

```
3093 Вызывает FMemory::Memzero(Capabilities)
3095 Если (ShaderVersion == GLSL_ES3_1_ANDROID)
3097   Записывает в Capabilities.TargetPlatform значение EPlatformType::Android
3099 Иначе
3101   Записывает в Capabilities.TargetPlatform значение EPlatformType::Desktop
```

<a id="sym-962892"></a>

## MoveHashLines

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 3105 · function

```
bool MoveHashLines(FAnsiString & Destination,FAnsiString & Source)
```

AST · строки 3105–3140

```
3107 Объявляет — int32 Index = 0;
3108 Объявляет — int32 LineStart = 0;
3110 Объявляет — bool bFound = false;
3111 Цикл с условием — while (Index != INDEX_NONE && !bFound)
3113   Записывает в LineStart значение Index
3114   Записывает в Index значение Source.Find("\n", ESearchCase::IgnoreCase, ESearchDir::FromStart, Index)
3116   Цикл — for (int32 i = LineStart; i < Index; ++i)
3118     Объявляет — const auto CharValue = Source[i];
3119     Если (CharValue == '#')
3121       Выходит из ближайшего цикла или switch — break;
3123     Иначе
3123       Если (!FChar::IsWhitespace(CharValue))
3125         Записывает в bFound значение true
3126         Выходит из ближайшего цикла или switch — break;
3130   Операция — ++Index
3133 Если (bFound)
3135   Вызывает Destination.Append(Source.Left(LineStart))
3136   Вызывает Source.RemoveAt(0, LineStart)
3139 Возвращает bFound
```

<a id="sym-962893"></a>

## PrepareCodeForOfflineCompilationInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 3142 · function

```
FAnsiString PrepareCodeForOfflineCompilationInternal(const GLSLVersion ShaderVersion,EShaderFrequency Frequency,const ANSICHAR * InShaderSource)
```

AST · строки 3142–3214

```
3144 Объявляет — FAnsiString OriginalShaderSource(InShaderSource);
3145 Объявляет — FAnsiString StrOutSource;
3147 Объявляет — FDeviceCapabilities Capabilities;
3148 Вызывает FillDeviceCapsOfflineCompilationInternal(Capabilities, ShaderVersion)
3151 Объявляет — const bool bEmitMobileMultiView = OriginalShaderSource.Find("gl_ViewID_OVR") != INDEX_NONE;
3154 Объявляет — const bool bEmitTextureExternal = OriginalShaderSource.Find("samplerExternalOES") != INDEX_NONE;
3156 Если (Capabilities.TargetPlatform == EPlatformType::Android || Capabilities.TargetPlatform == EPlatformType::Web)
3158   Объявляет — const ANSICHAR* ES320Version = "#version 320 es";
3159   Вызывает StrOutSource.Append(ES320Version)
3160   Вызывает StrOutSource.Append("\n")
3161   Вызывает OriginalShaderSource.RemoveFromStart(ES320Version)
3166 Если (bEmitMobileMultiView)
3168   Вызывает MoveHashLines(StrOutSource, OriginalShaderSource)
3170   Вызывает StrOutSource.Append("\n\n")
3171   Вызывает StrOutSource.Append("#extension GL_OVR_multiview2 : enable\n")
3172   Вызывает StrOutSource.Append("\n\n")
3175 Если (bEmitTextureExternal)
3177   Вызывает MoveHashLines(StrOutSource, OriginalShaderSource)
3178   Вызывает StrOutSource.Append("#define samplerExternalOES sampler2D\n")
3182 Вызывает MoveHashLines(StrOutSource, OriginalShaderSource)
3185 Если (Capabilities.TargetPlatform == EPlatformType::Desktop)
3187   Вызывает StrOutSource.Append("#define INTERFACE_BLOCK(Pos, Interp, Modifiers, Semantic, PreType, PostType) layout(location=Pos) Interp Modifiers struct { PreType PostType; }\n")
3189 Иначе
3191   Вызывает StrOutSource.Append("#define INTERFACE_BLOCK(Pos, Interp, Modifiers, Semantic, PreType, PostType) layout(location=Pos) Modifiers Semantic { PreType PostType; }\n")
3194 Если (Capabilities.TargetPlatform == EPlatformType::Desktop)
3197   Если (StrOutSource.Contains("#version 150"))
3199     Вызывает StrOutSource.Append("\n\n")
3200     Вызывает StrOutSource.Append("#extension GL_ARB_gpu_shader5 : enable\n")
3201     Вызывает StrOutSource.Append("\n\n")
3205 Вызывает StrOutSource.Append("#define HLSLCC_DX11ClipSpace 1 \n")
3210 Вызывает StrOutSource.Append("\n\n")
3211 Вызывает StrOutSource.Append(OriginalShaderSource)
3213 Возвращает StrOutSource
```

<a id="sym-962894"></a>

## PlatformSupportsOfflineCompilationInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 3216 · function

```
bool PlatformSupportsOfflineCompilationInternal(const GLSLVersion ShaderVersion)
```

Результат определяет оператор == для левого операнда ShaderVersion и правого операнда GLSL_ES3_1_ANDROID.

AST · строки 3216–3219

```
3218 Возвращает ShaderVersion == GLSL_ES3_1_ANDROID
```

<a id="sym-962895"></a>

## CompileOfflineInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 3221 · function

```
void CompileOfflineInternal(const FShaderCompilerInput & Input,FShaderCompilerOutput & Output,const GLSLVersion ShaderVersion,const ANSICHAR * InShaderSource)
```

AST · строки 3221–3233

```
3223 Объявляет — const bool bSupportsOfflineCompilation = PlatformSupportsOfflineCompilationInternal(ShaderVersion);
3225 Если (!bSupportsOfflineCompilation)
3227   Завершает вызов без значения
3230 Объявляет — FAnsiString ShaderSource = PrepareCodeForOfflineCompilationInternal(ShaderVersion, (EShaderFrequency)Input.Target.Frequency, InShaderSource);
3232 Вызывает PlatformCompileOfflineInternal(Input, Output, *ShaderSource, ShaderVersion)
```

<a id="sym-962896"></a>

## PlatformCompileOfflineInternal

Source/Developer/ShaderFormatOpenGL/Private/OpenGLShaderCompiler.cpp, строка 3235 · function

```
void PlatformCompileOfflineInternal(const FShaderCompilerInput & Input,FShaderCompilerOutput & ShaderOutput,const ANSICHAR * ShaderSource,const GLSLVersion ShaderVersion)
```

AST · строки 3235–3241

```
3237 Если (ShaderVersion == GLSL_ES3_1_ANDROID)
3239   Вызывает CompileShaderOffline(Input, ShaderOutput, ShaderSource, FPlatformString::Strlen(ShaderSource), false)
```

<a id="sym-962897"></a>

## ShouldUseDXC

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 20 · prototype

```
bool ShouldUseDXC(FShaderCompilerFlags Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-962898"></a>

## CompileOpenGLShader

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 22 · prototype

```
void CompileOpenGLShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & InPreprocessOutput,FShaderCompilerOutput & Output,GLSLVersion Version)
```

Реализация для этой записи пока не установлена.

<a id="sym-962899"></a>

## FShaderFormatGLSL::CheckFormat

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 33 · function

```
void FShaderFormatGLSL::CheckFormat(FName Format)
```

Передаёт управление check с аргументами Format == NAME_GLSL_150_ES3_1 || Format == NAME_GLSL_ES3_1_ANDROID. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает check(Format == NAME_GLSL_150_ES3_1 || Format == NAME_GLSL_ES3_1_ANDROID)
```

<a id="sym-962900"></a>

## FShaderFormatGLSL::FShaderFormatGLSL

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 41 · function

```
FShaderFormatGLSL::FShaderFormatGLSL(uint32 InShaderConductorVersionHash)
```

AST · строки 41–44

```
42 Инициализирует — : ShaderConductorVersionHash(InShaderConductorVersionHash)
43 Пустое тело функции.
```

<a id="sym-962901"></a>

## FShaderFormatGLSL::GetVersion

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 46 · function

```
uint32 FShaderFormatGLSL::GetVersion(FName Format) const
```

AST · строки 46–59

```
48 Вызывает CheckFormat(Format)
49 Объявляет — FGuid GLSLVersion{};
50 Если (ensure(Format == NAME_GLSL_150_ES3_1 || Format == NAME_GLSL_ES3_1_ANDROID))
52   Записывает в GLSLVersion значение UE_SHADER_GLSL_VER
55 Объявляет — uint32 Version = GetTypeHash(GLSLVersion);
56 Записывает в Version значение HashCombine(Version, GetTypeHash(ShaderConductorVersionHash))
58 Возвращает Version
```

<a id="sym-962902"></a>

## FShaderFormatGLSL::GetSupportedFormats

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 60 · function

```
void FShaderFormatGLSL::GetSupportedFormats(TArray<FName> & OutFormats) const
```

AST · строки 60–64

```
62 Вызывает OutFormats.Add(NAME_GLSL_150_ES3_1)
63 Вызывает OutFormats.Add(NAME_GLSL_ES3_1_ANDROID)
```

<a id="sym-962903"></a>

## FShaderFormatGLSL::TranslateFormatNameToEnum

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 66 · function

```
GLSLVersion FShaderFormatGLSL::TranslateFormatNameToEnum(FName Format)
```

AST · строки 66–81

```
68 Если (Format == NAME_GLSL_150_ES3_1)
70   Возвращает GLSL_150_ES3_1
72 Иначе
72   Если (Format == NAME_GLSL_ES3_1_ANDROID)
74     Возвращает GLSL_ES3_1_ANDROID
76   Иначе
78     Вызывает check(0)
79     Возвращает GLSL_MAX
```

<a id="sym-962904"></a>

## FShaderFormatGLSL::ModifyShaderCompilerInput

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 83 · function

```
void FShaderFormatGLSL::ModifyShaderCompilerInput(FShaderCompilerInput & Input) const
```

AST · строки 83–113

```
85 Объявляет — GLSLVersion Version = TranslateFormatNameToEnum(Input.ShaderFormat);
86 Выбор ветви — switch (Version)
88   Ветка GLSL_ES3_1_ANDROID
89     Вызывает Input.Environment.SetDefine(TEXT("COMPILER_GLSL_ES3_1"), 1)
90     Вызывает Input.Environment.SetDefine(TEXT("ES3_1_PROFILE"), 1)
91     Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_RELAXED_PRECISION"), 1)
92     Выходит из ближайшего цикла или switch — break;
94   Ветка GLSL_150_ES3_1
95     Вызывает Input.Environment.SetDefine(TEXT("COMPILER_GLSL"), 1)
96     Вызывает Input.Environment.SetDefine(TEXT("ES3_1_PROFILE"), 1)
97     Вызывает Input.Environment.SetDefine(TEXT("row_major"), TEXT(""))
98     Выходит из ближайшего цикла или switch — break;
100   Ветка default
101     Вызывает check(0)
103 Вызывает Input.Environment.SetDefine(TEXT("OPENGL_PROFILE"), 1)
105 Объявляет — constexpr int32 HlslccSubstituteValueForDxc = 2;
106 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_HLSLCC"), HlslccSubstituteValueForDxc)
107 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_SUPPORTS_ATTRIBUTES"), (uint32)1)
109 Если (Input.Environment.FullPrecisionInPS || (IsValidRef(Input.SharedEnvironment) && Input.SharedEnvironment->FullPrecisionInPS))
111   Вызывает Input.Environment.SetDefine(TEXT("FORCE_FLOATS"), (uint32)1)
```

<a id="sym-962905"></a>

## FShaderFormatGLSL::CompilePreprocessedShader

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 115 · function

```
void FShaderFormatGLSL::CompilePreprocessedShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FShaderCompilerOutput & Output) const
```

AST · строки 115–119

```
117 Вызывает CheckFormat(Input.ShaderFormat)
118 Вызывает CompileOpenGLShader(Input, PreprocessOutput, Output, TranslateFormatNameToEnum(Input.ShaderFormat))
```

<a id="sym-962906"></a>

## FShaderFormatGLSL::GetPlatformIncludeDirectory

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 121 · function

```
const TCHAR * FShaderFormatGLSL::GetPlatformIncludeDirectory() const
```

Возвращает результат TEXT с аргументами "GL". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает TEXT("GL")
```

<a id="sym-962907"></a>

## FShaderFormatOpenGLModule::~FShaderFormatOpenGLModule

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 136 · function

```
FShaderFormatOpenGLModule::~FShaderFormatOpenGLModule()
```

AST · строки 136–140

```
138 Операция — delete Singleton
139 Записывает в Singleton значение nullptr
```

<a id="sym-962908"></a>

## FShaderFormatOpenGLModule::GetShaderFormat

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 141 · function

```
IShaderFormat * FShaderFormatOpenGLModule::GetShaderFormat()
```

AST · строки 141–148

```
143 Если (!Singleton)
145   Записывает в Singleton значение new FShaderFormatGLSL(FShaderConductorModuleWrapper::GetModuleVersionHash())
147 Возвращает Singleton
```

<a id="sym-962909"></a>

## IMPLEMENT_MODULE

Source/Developer/ShaderFormatOpenGL/Private/ShaderFormatOpenGL.cpp, строка 151 · prototype

```
IMPLEMENT_MODULE(FShaderFormatOpenGLModule,ShaderFormatOpenGL)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-962910"></a>

## TestCompileVectorVMShader

Source/Developer/ShaderFormatVectorVM/Internal/VectorVMTestCompile.h, строка 7 · prototype

```
bool TestCompileVectorVMShader(const FShaderCompilerInput & Input,FVectorVMCompilationOutput & VMCompilationOutput,bool bSkipBackendOptimizations)
```

[Разбор связанной реализации](symbols-0963.md#sym-962965)

<a id="sym-962911"></a>

## CompileVectorVMShader

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 17 · prototype

```
bool CompileVectorVMShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FShaderCompilerOutput & Output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 157](symbols-0963.md#sym-962965)

<a id="sym-962912"></a>

## FShaderFormatVectorVM::CheckFormat

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 32 · function

```
void FShaderFormatVectorVM::CheckFormat(FName Format) const
```

Передаёт управление check с аргументами Format == NAME_VVM_1_0. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает check(Format == NAME_VVM_1_0)
```

<a id="sym-962913"></a>

## FShaderFormatVectorVM::GetVersion

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 38 · function

```
uint32 FShaderFormatVectorVM::GetVersion(FName Format) const
```

AST · строки 38–58

```
40 Вызывает CheckFormat(Format)
41 Объявляет — uint32 VVMVersion = 0;
42 Если (Format == NAME_VVM_1_0)
44   Записывает в VVMVersion значение (int32)VectorVMFormats::VVM_1_0
46 Иначе
48   Вызывает check(0)
51 Объявляет — const uint16 Version = ((HLSLCC_VersionMinor & 0xff) << 8) | (VVMVersion & 0xff);
53 Объявляет — uint32 Result = GetTypeHash(HLSLCC_VersionMinor);
54 Записывает в Result значение HashCombine(Result, GetTypeHash(VVMVersion))
55 Записывает в Result значение HashCombine(Result, GetTypeHash(UE_SHADER_VECTORVM_VER))
57 Возвращает Result
```

<a id="sym-962914"></a>

## FShaderFormatVectorVM::GetSupportedFormats

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 59 · function

```
void FShaderFormatVectorVM::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Передаёт управление OutFormats.Add с аргументами NAME_VVM_1_0. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает OutFormats.Add(NAME_VVM_1_0)
```

<a id="sym-962915"></a>

## FShaderFormatVectorVM::ModifyShaderCompilerInput

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 64 · function

```
void FShaderFormatVectorVM::ModifyShaderCompilerInput(FShaderCompilerInput & Input) const
```

AST · строки 64–76

```
66 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_HLSLCC"), 1)
67 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_VECTORVM"), 1)
68 Вызывает Input.Environment.SetDefine(TEXT("VECTORVM_PROFILE"), 1)
69 Вызывает Input.Environment.SetDefine(TEXT("FORCE_FLOATS"), (uint32)1)
72 Вызывает Input.Environment.CompilerFlags.Remove(CFLAG_RemoveDeadCode)
75 Вызывает Input.Environment.CompilerFlags.Add(CFLAG_DisableSourceStripping)
```

<a id="sym-962916"></a>

## FShaderFormatVectorVM::CompilePreprocessedShader

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 78 · function

```
void FShaderFormatVectorVM::CompilePreprocessedShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FShaderCompilerOutput & Output) const
```

AST · строки 78–82

```
80 Вызывает CheckFormat(Input.ShaderFormat)
81 Вызывает CompileVectorVMShader(Input, PreprocessOutput, Output)
```

<a id="sym-962917"></a>

## FShaderFormatVectorVM::GetPlatformIncludeDirectory

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 84 · function

```
const TCHAR * FShaderFormatVectorVM::GetPlatformIncludeDirectory() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает TEXT("")
```

<a id="sym-962918"></a>

## FShaderFormatVectorVMModule::~FShaderFormatVectorVMModule

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 99 · function

```
FShaderFormatVectorVMModule::~FShaderFormatVectorVMModule()
```

AST · строки 99–103

```
101 Операция — delete Singleton
102 Записывает в Singleton значение NULL
```

<a id="sym-962919"></a>

## FShaderFormatVectorVMModule::GetShaderFormat

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 104 · function

```
IShaderFormat * FShaderFormatVectorVMModule::GetShaderFormat()
```

AST · строки 104–111

```
106 Если (!Singleton)
108   Записывает в Singleton значение new FShaderFormatVectorVM()
110 Возвращает Singleton
```

<a id="sym-962920"></a>

## IMPLEMENT_MODULE

Source/Developer/ShaderFormatVectorVM/Private/ShaderFormatVectorVM.cpp, строка 114 · prototype

```
IMPLEMENT_MODULE(FShaderFormatVectorVMModule,ShaderFormatVectorVM)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-962921"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY(LogVVMBackend)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-962922"></a>

## FVectorVMCodeBackend::GenerateMain

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 51 · function

```
bool FVectorVMCodeBackend::GenerateMain(EHlslShaderFrequency Frequency,const char * EntryPoint,exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

AST с фрагментами · строки 51–78

```
53 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMGenerateMain)
56 Объявляет — ir_function_signature* MainSig = nullptr;
57 Объявляет — int NumFunctions = 0;
59 Вызывает foreach_iter(exec_list_iterator, iter, *Instructions)
61 Объявляет — ir_instruction *ir = (ir_instruction *)iter.get();
62 Объявляет — ir_function* Function = ir->as_function();
63 Если (Function)
65   Если (strcmp(Function->name, "SimulateMain") == 0)
67     Вызывает foreach_iter(exec_list_iterator, sigiter, *Function)
69     Объявляет — ir_function_signature* Sig = (ir_function_signature *)sigiter.get();
70     Записывает в Sig->is_main значение true
77 Возвращает true
```

<a id="sym-962923"></a>

## ir_make_external_funcs_builtin::ir_make_external_funcs_builtin

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 84 · function

```
ir_make_external_funcs_builtin::ir_make_external_funcs_builtin(_mesa_glsl_parse_state * in_state)
```

AST · строки 84–84

```
84 Инициализирует — : parse_state(in_state)
84 Пустое тело функции.
```

<a id="sym-962924"></a>

## ir_make_external_funcs_builtin::~ir_make_external_funcs_builtin

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 85 · function

```
ir_make_external_funcs_builtin::~ir_make_external_funcs_builtin()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-962925"></a>

## ir_make_external_funcs_builtin::visit_enter

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 87 · function

```
ir_visitor_status ir_make_external_funcs_builtin::visit_enter(ir_function_signature * sig)
```

AST · строки 87–94

```
89 Если (sig->body.get_head() == nullptr)
91   Записывает в sig->is_builtin значение true
93 Возвращает visit_continue
```

<a id="sym-962926"></a>

## ir_make_external_funcs_builtin::run

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 97 · function

```
void ir_make_external_funcs_builtin::run(exec_list * ir,_mesa_glsl_parse_state * state)
```

AST · строки 97–101

```
99 Объявляет — ir_make_external_funcs_builtin visitor(state);
100 Вызывает visit_list_elements(&visitor, ir)
```

<a id="sym-962927"></a>

## ir_remove_empty_stat_scopes::ir_remove_empty_stat_scopes

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 108 · function

```
ir_remove_empty_stat_scopes::ir_remove_empty_stat_scopes(_mesa_glsl_parse_state * in_state)
```

AST · строки 108–112

```
109 Инициализирует — : parse_state(in_state) , progress(false)
111 Пустое тело функции.
```

<a id="sym-962928"></a>

## ir_remove_empty_stat_scopes::~ir_remove_empty_stat_scopes

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 113 · function

```
ir_remove_empty_stat_scopes::~ir_remove_empty_stat_scopes()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-962929"></a>

## ir_remove_empty_stat_scopes::visit_enter

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 120 · function

```
ir_visitor_status ir_remove_empty_stat_scopes::visit_enter(ir_call * call)
```

AST · строки 120–155

```
122 Если (strcmp(call->callee_name(), "EnterStatScope") == 0)
124   Вызывает EnterStatScopeCalls.Push(call)
125   Вызывает StatScopeAssingmentCounts.Push(0)
127 Иначе
127   Если (strcmp(call->callee_name(), "ExitStatScope") == 0)
129     Вызывает check(EnterStatScopeCalls.Num() == StatScopeAssingmentCounts.Num())
130     Если (EnterStatScopeCalls.Num() == 0)
132       Вызывает _mesa_glsl_error(parse_state, "Mismatched EnterStatScope/ExitStatScope calls.")
133       Возвращает visit_stop
136     Объявляет — ir_call* EnterCall = EnterStatScopeCalls.Pop();
137     Объявляет — int32 NumAssignments = StatScopeAssingmentCounts.Pop();
138     Если (NumAssignments == 0)
140       Вызывает EnterCall->remove()
141       Вызывает call->remove()
143     Иначе
143       Если (StatScopeAssingmentCounts.Num() > 0)
147         Обновляет StatScopeAssingmentCounts.Last() операцией += с NumAssignments
150   Иначе
150     Если (StatScopeAssingmentCounts.Num() > 0)
152       Операция — ++StatScopeAssingmentCounts.Last()
154 Возвращает visit_continue_with_parent
```

<a id="sym-962930"></a>

## ir_remove_empty_stat_scopes::visit_enter

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 157 · function

```
ir_visitor_status ir_remove_empty_stat_scopes::visit_enter(ir_assignment * assign)
```

AST · строки 157–164

```
159 Если (StatScopeAssingmentCounts.Num() > 0)
161   Операция — ++StatScopeAssingmentCounts.Last()
163 Возвращает visit_continue_with_parent
```

<a id="sym-962931"></a>

## ir_remove_empty_stat_scopes::run

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 168 · function

```
void ir_remove_empty_stat_scopes::run(exec_list * ir,_mesa_glsl_parse_state * state)
```

AST · строки 168–176

```
170 Объявляет — ir_remove_empty_stat_scopes visitor(state);
171 Тело цикла — do
173   Записывает в visitor.progress значение false
174   Вызывает visit_list_elements(&visitor, ir)
171 Условие продолжения — (visitor.progress)
```

<a id="sym-962932"></a>

## FVectorVMCodeBackend::GenerateCode

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 179 · function

```
char * FVectorVMCodeBackend::GenerateCode(exec_list * ir,_mesa_glsl_parse_state * state,EHlslShaderFrequency Frequency)
```

AST · строки 179–329

```
181 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMGenerateCode)
182 Вызывает vm_debug_print("========VECTOR VM BACKEND: Generate Code==============\n")
183 Вызывает vm_debug_dump(ir, state)
185 Если (state->error)
185   Возвращает nullptr
187 Объявляет — bool progress = false;
189 Вызывает ir_make_external_funcs_builtin::run(ir, state)
191 Вызывает FlattenUniformBufferStructures(ir, state)
195 Записывает в state->maxunrollcount значение 16384
197 Записывает в state->conservative_propagation значение false
199 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMInitMisc)
200 Вызывает vm_debug_print("== Initial misc ==\n")
201 Тело цикла — do
204   Записывает в progress значение do_mat_op_to_vec(ir)
205   Записывает в progress значение do_vec_op_to_scalar(ir, state) || progress
206   Записывает в progress значение do_vec_index_to_swizzle(ir) || progress
209   Записывает в progress значение vm_extract_scalar_ops(ir, state) || progress
211   Записывает в progress значение do_optimization_pass(ir, state, true) || progress
212   Вызывает vm_debug_print("======== Optimization Pass ==============\n")
213   Вызывает vm_debug_dump(ir, state)
201 Условие продолжения — (progress)
216 Если (state->error)
216   Возвращает nullptr
220 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMMatToVec)
223 Вызывает vm_debug_print("== matrices to vectors ==\n")
224 Вызывает vm_matrices_to_vectors(ir, state)
225 Вызывает vm_debug_dump(ir, state)
226 Если (state->error)
226   Возвращает nullptr
230 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMBranchesToSelects)
231 Вызывает vm_debug_print("== Branches to selects ==\n")
232 Вызывает vm_flatten_branches_to_selects(ir, state)
234 Вызывает vm_debug_dump(ir, state)
239 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMToSingleOp)
240 Вызывает vm_debug_print("== To Single Op ==\n")
241 Вызывает vm_to_single_op(ir, state)
243 Вызывает vm_debug_dump(ir, state)
244 Если (state->error)
244   Возвращает nullptr
248 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMScalarize)
249 Вызывает vm_debug_print("== Scalarize ==\n")
250 Вызывает vm_scalarize_ops(ir, state)
252 Вызывает vm_debug_dump(ir, state)
254 Если (state->error)
254   Возвращает nullptr
258 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMScalarize)
259 Вызывает vm_debug_print("== Scalar Optimization ==\n")
260 Записывает в progress значение false
261 Тело цикла — do
263   Записывает в progress значение do_algebraic(state, ir)
261 Условие продолжения — (progress)
265 Вызывает vm_debug_dump(ir, state)
266 Если (state->error)
266   Возвращает nullptr
269 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMMergeOps)
270 Вызывает vm_debug_print("== Merge Ops ==\n")
271 Вызывает vm_merge_ops(ir, state)
273 Вызывает vm_debug_dump(ir, state)
275 Если (state->error)
275   Возвращает nullptr
280 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMPropagateNonExprs)
281 Вызывает vm_debug_print("== Propagate non-expressions ==\n")
282 Вызывает vm_propagate_non_expressions_visitor(ir, state)
284 Вызывает vm_debug_dump(ir, state)
285 Если (state->error)
285   Возвращает nullptr
290 Вызывает vm_debug_print("== Remove self ref assignments ==\n")
291 Вызывает vm_remove_self_ref_assignments(ir, state)
292 Вызывает vm_debug_dump(ir, state)
293 Если (state->error)
293   Возвращает nullptr
297 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMCleanup)
298 Вызывает vm_debug_print("== Cleanup ==\n")
300 Записывает в progress значение false
301 Тело цикла — do
303   Записывает в progress значение do_dead_code(ir, false)
304   Записывает в progress значение do_dead_code_local(ir) || progress
305   Записывает в progress значение do_swizzle_swizzle(ir) || progress
306   Записывает в progress значение do_noop_swizzle(ir) || progress
307   Записывает в progress значение do_copy_propagation(ir) || progress
308   Записывает в progress значение do_copy_propagation_elements(ir) || progress
309   Записывает в progress значение do_constant_propagation(ir) || progress
301 Условие продолжения — (progress)
312 Вызывает ir_remove_empty_stat_scopes::run(ir, state)
313 Вызывает vm_debug_dump(ir, state)
317 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMValidate)
318 Вызывает validate_ir_tree(ir, state)
321 Если (state->error)
321   Возвращает nullptr
324 Вызывает SCOPE_CYCLE_COUNTER(STAT_VVMGenByteCode)
325 Вызывает vm_gen_bytecode(ir, state, CompilationOutput)
328 Возвращает nullptr
```

<a id="sym-962933"></a>

## FVectorVMLanguageSpec::SetupLanguageIntrinsics

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 331 · function

```
void FVectorVMLanguageSpec::SetupLanguageIntrinsics(_mesa_glsl_parse_state * State,exec_list * ir)
```

AST · строки 331–350

```
337 Вызывает make_intrinsic_genType(ir, State, "rand", ir_invalid_opcode, IR_INTRINSIC_FLOAT, 1, 1, 4)
338 Вызывает make_intrinsic_genType(ir, State, "rand", ir_invalid_opcode, IR_INTRINSIC_INT, 1, 1, 4)
339 Вызывает make_intrinsic_genType(ir, State, "Modulo", ir_invalid_opcode, IR_INTRINSIC_FLOAT, 1, 1, 4)
341 Вызывает make_intrinsic_genType(ir, State, "EnterStatScope", ir_invalid_opcode, IR_INTRINSIC_RETURNS_VOID | IR_INTRINSIC_INT, 1, 1, 1)
342 Вызывает make_intrinsic_genType(ir, State, "ExitStatScope", ir_invalid_opcode, IR_INTRINSIC_RETURNS_VOID, 0, 0, 0)
```

<a id="sym-962934"></a>

## DebugDumpIR

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.cpp, строка 360 · function

```
void DebugDumpIR(struct exec_list * ir,struct _mesa_glsl_parse_state * State)
```

AST · строки 360–366

```
362 Если (GbDumpVMIR)
364   Вызывает IRDump(ir, State)
```

<a id="sym-962935"></a>

## FVectorVMLanguageSpec::LowerSubToAddNeg

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 17 · function

```
bool FVectorVMLanguageSpec::LowerSubToAddNeg() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-962936"></a>

## FVectorVMLanguageSpec::SupportsFusedMultiplyAdd

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 18 · function

```
bool FVectorVMLanguageSpec::SupportsFusedMultiplyAdd() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-962937"></a>

## FVectorVMLanguageSpec::SupportsDeterminantIntrinsic

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 19 · function

```
bool FVectorVMLanguageSpec::SupportsDeterminantIntrinsic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-962938"></a>

## FVectorVMLanguageSpec::SupportsTransposeIntrinsic

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 20 · function

```
bool FVectorVMLanguageSpec::SupportsTransposeIntrinsic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-962939"></a>

## FVectorVMLanguageSpec::SupportsIntegerModulo

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 21 · function

```
bool FVectorVMLanguageSpec::SupportsIntegerModulo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-962940"></a>

## FVectorVMLanguageSpec::SupportsMatrixConversions

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 22 · function

```
bool FVectorVMLanguageSpec::SupportsMatrixConversions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-962941"></a>

## FVectorVMLanguageSpec::AllowsSharingSamplers

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 25 · function

```
bool FVectorVMLanguageSpec::AllowsSharingSamplers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-962942"></a>

## FVectorVMLanguageSpec::FVectorVMLanguageSpec

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 27 · function

```
FVectorVMLanguageSpec::FVectorVMLanguageSpec()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-962943"></a>

## FVectorVMLanguageSpec::SetupLanguageIntrinsics

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 31 · prototype

```
void FVectorVMLanguageSpec::SetupLanguageIntrinsics(_mesa_glsl_parse_state * State,exec_list * ir)
```

[Разбор связанной реализации](symbols-0963.md#sym-962933)

<a id="sym-962944"></a>

## FVectorVMCodeBackend::FVectorVMCodeBackend

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 39 · function

```
FVectorVMCodeBackend::FVectorVMCodeBackend(unsigned int InHlslCompileFlags,EHlslCompileTarget InTarget,FVectorVMCompilationOutput & InCompilerOutput)
```

AST · строки 39–42

```
39 Инициализирует — : FCodeBackend(InHlslCompileFlags, InTarget), CompilationOutput(InCompilerOutput)
41 Пустое тело функции.
```

<a id="sym-962945"></a>

## FVectorVMCodeBackend::GenerateMain

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 45 · prototype

```
bool FVectorVMCodeBackend::GenerateMain(EHlslShaderFrequency Frequency,const char * EntryPoint,exec_list * Instructions,_mesa_glsl_parse_state * ParseState)
```

[Разбор связанной реализации](symbols-0963.md#sym-962922)

<a id="sym-962946"></a>

## FVectorVMCodeBackend::GenerateCode

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 47 · prototype

```
char * FVectorVMCodeBackend::GenerateCode(struct exec_list * ir,struct _mesa_glsl_parse_state * ParseState,EHlslShaderFrequency Frequency)
```

[Разбор связанной реализации](symbols-0963.md#sym-962932)

<a id="sym-962947"></a>

## get_scalarize_mode

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 71 · prototype

```
ECallScalarizeMode get_scalarize_mode(ir_function_signature * in_sig)
```

Реализация для этой записи пока не установлена.

<a id="sym-962948"></a>

## get_special_vm_opcode

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 72 · prototype

```
EVectorVMOp get_special_vm_opcode(ir_function_signature * signature)
```

[Разбор связанной реализации](symbols-0963.md#sym-962986)

<a id="sym-962949"></a>

## vm_remove_self_ref_assignments

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 74 · prototype

```
void vm_remove_self_ref_assignments(exec_list * instructions,_mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-0964.md#sym-963151)

<a id="sym-962950"></a>

## vm_matrices_to_vectors

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 75 · prototype

```
void vm_matrices_to_vectors(exec_list * instructions,_mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-0964.md#sym-963142)

<a id="sym-962951"></a>

## do_vec_op_to_scalar

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 76 · prototype

```
bool do_vec_op_to_scalar(exec_list * instructions,_mesa_glsl_parse_state * parse_state)
```

[Разбор связанной реализации](symbols-0964.md#sym-963189)

<a id="sym-962952"></a>

## vm_flatten_branches_to_selects

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 77 · prototype

```
bool vm_flatten_branches_to_selects(exec_list * instructions,_mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-0963.md#sym-962980)

<a id="sym-962953"></a>

## vm_to_single_op

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 78 · prototype

```
void vm_to_single_op(exec_list * ir,_mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-0964.md#sym-963175)

<a id="sym-962954"></a>

## vm_merge_ops

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 79 · prototype

```
void vm_merge_ops(exec_list * ir,_mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-0964.md#sym-963118)

<a id="sym-962955"></a>

## vm_scalarize_ops

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 80 · prototype

```
void vm_scalarize_ops(exec_list * ir,_mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-0964.md#sym-963167)

<a id="sym-962956"></a>

## vm_extract_scalar_ops

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 81 · prototype

```
bool vm_extract_scalar_ops(exec_list * ir,_mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-0963.md#sym-962969)

<a id="sym-962957"></a>

## vm_propagate_non_expressions_visitor

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 82 · prototype

```
void vm_propagate_non_expressions_visitor(exec_list * ir,_mesa_glsl_parse_state * state)
```

[Разбор связанной реализации](symbols-0964.md#sym-963133)

<a id="sym-962958"></a>

## vm_gen_bytecode

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 83 · prototype

```
void vm_gen_bytecode(exec_list * ir,_mesa_glsl_parse_state * state,FVectorVMCompilationOutput & InCompOutput)
```

[Разбор связанной реализации](symbols-0964.md#sym-963105)

<a id="sym-962959"></a>

## DebugDumpIR

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 86 · prototype

```
void DebugDumpIR(struct exec_list * ir,struct _mesa_glsl_parse_state * State)
```

[Разбор связанной реализации](symbols-0963.md#sym-962934)

<a id="sym-962960"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/ShaderFormatVectorVM/Private/VectorVMBackend.h, строка 102 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVVMBackend,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-962961"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/ShaderFormatVectorVM/Private/VectorVMShaderCompiler.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVectorVMShaderCompiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-962962"></a>

## CompileVectorVMShader

Source/Developer/ShaderFormatVectorVM/Private/VectorVMShaderCompiler.cpp, строка 29 · function

```
bool CompileVectorVMShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FVectorVMCompilationOutput & VMCompilationOutput,bool bSkipBackendOptimizations)
```

AST · строки 29–117

```
35 Вызывает SCOPE_CYCLE_COUNTER(STAT_VectorVM_Compiler_CompileShader_VectorVM)
37 Объявляет — EHlslCompileTarget HlslCompilerTarget = HCT_FeatureLevelSM5;
38 Объявляет — ECompilerFlags PlatformFlowControl = CFLAG_AvoidFlowControl;
40 Объявляет — char* ShaderSource = NULL;
41 Объявляет — char* ErrorLog = NULL;
43 Объявляет — const EHlslShaderFrequency Frequency = HSF_VertexShader;
45 Объявляет — uint32 CCFlags = HLSLCC_NoPreprocess;
47 Если (bSkipBackendOptimizations)
49   Обновляет CCFlags операцией |= с HLSLCC_DisableBackendOptimizations
52 Объявляет — FVectorVMCodeBackend VVMBackEnd(CCFlags, HlslCompilerTarget, VMCompilationOutput);
53 Объявляет — FVectorVMLanguageSpec VVMLanguageSpec;
54 Объявляет — FAnsiStringView Source = PreprocessOutput.GetSourceViewAnsi();
56 Объявляет — bool bResult = false;
58 Объявляет — FScopeLock HlslCcLock(CrossCompiler::GetCrossCompilerLock());
59 Объявляет — FHlslCrossCompilerContext CrossCompilerContext(CCFlags, Frequency, HlslCompilerTarget);
60 Если (CrossCompilerContext.Init(TCHAR_TO_ANSI(*Input.VirtualSourceFilePath), &VVMLanguageSpec))
62   Вызывает SCOPE_CYCLE_COUNTER(STAT_VectorVM_Compiler_CompileShader_CrossCompilerContextRun)
64   Записывает в bResult значение CrossCompilerContext.Run( Source.GetData(), TCHAR_TO_ANSI(*Input.EntryPointName), &VVMBackEnd, &ShaderSource, &ErrorLog)
73 Если (ErrorLog)
75   Объявляет — int32 SrcLen = FPlatformString::Strlen(ErrorLog);
76   Объявляет — int32 DestLen = FPlatformString::ConvertedLength<TCHAR, ANSICHAR>(ErrorLog, SrcLen);
77   Объявляет — TArray<TCHAR> Converted;
78   Вызывает Converted.AddUninitialized(DestLen)
80   Вызывает FPlatformString::Convert<ANSICHAR, TCHAR>(Converted.GetData(), DestLen, ErrorLog, SrcLen)
81   Вызывает Converted.Add(0)
83   Записывает в VMCompilationOutput.Errors значение Converted.GetData()
86   Объявляет — FString VectorVMPreprocessedLines;
87   Вызывает PreprocessOutput.ForEachLine( [&VectorVMPreprocessedLines](FAnsiStringView Line, int32 LineIndex) { VectorVMPreprocessedLines.Appendf(TEXT("/*%d*/%.*hs"), LineIndex, Line.Len(), Line.GetData()); } )
93   Объявляет — const FString DebugInfoPath = Input.GetOrCreateShaderDebugInfoPath();
94   Вызывает FFileHelper::SaveStringToFile(VectorVMPreprocessedLines, *FPaths::Combine(DebugInfoPath, TEXT("VectorVMPreprocessOutput.txt")))
96   Если (ShaderSource)
98     Вызывает FFileHelper::SaveStringToFile(ANSI_TO_TCHAR(ShaderSource), *FPaths::Combine(DebugInfoPath, TEXT("VectorVMShaderOutput.usf")))
101   Вызывает UE_LOGF(LogVectorVMShaderCompiler, Warning, "Warnings while processing %ls", *Input.DebugGroupName)
102   Вызывает UE_LOGF(LogVectorVMShaderCompiler, Warning, "%ls", *VMCompilationOutput.Errors)
104   Вызывает free(ErrorLog)
106 Иначе
108   Вызывает VMCompilationOutput.Errors.Empty()
111 Если (ShaderSource)
113   Вызывает free(ShaderSource)
116 Возвращает bResult
```

<a id="sym-962963"></a>

## CompileVectorVMShader::__anon7c74a0420102

Source/Developer/ShaderFormatVectorVM/Private/VectorVMShaderCompiler.cpp, строка 89 · function

```
CompileVectorVMShader::__anon7c74a0420102(FAnsiStringView Line, int32 LineIndex)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&VectorVMPreprocessedLines]
90 Вызывает VectorVMPreprocessedLines.Appendf(TEXT("/*%d*/%.*hs"), LineIndex, Line.Len(), Line.GetData())
```

<a id="sym-962964"></a>

## CompileVectorVMShader

Source/Developer/ShaderFormatVectorVM/Private/VectorVMShaderCompiler.cpp, строка 119 · function

```
bool CompileVectorVMShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FShaderCompilerOutput & Output)
```

AST · строки 119–135

```
121 Объявляет — FVectorVMCompilationOutput CompilationOutput;
122 Объявляет — bool bResult = CompileVectorVMShader(Input, PreprocessOutput, CompilationOutput, Input.Environment.CompilerFlags.Contains(CFLAG_SkipOptimizations));
124 Если (bResult)
126   Объявляет — FMemoryWriter Ar(Output.ShaderCode.GetWriteAccess(), true);
127   Операция — Ar << CompilationOutput
128   Записывает в Output.bSucceeded значение true
130 Иначе
130   Если (CompilationOutput.Errors.Len() > 0)
132     Вызывает Output.Errors.Add(FShaderCompilerError(*CompilationOutput.Errors))
134 Возвращает bResult
```

<a id="sym-962965"></a>

## TestCompileVectorVMShader

Source/Developer/ShaderFormatVectorVM/Private/VectorVMShaderCompiler.cpp, строка 137 · function

```
bool TestCompileVectorVMShader(const FShaderCompilerInput & Input,FVectorVMCompilationOutput & VMCompilationOutput,bool bSkipBackendOptimizations)
```

AST · строки 137–158

```
142 Объявляет — FShaderPreprocessOutput PreprocessOutput;
143 Если (!UE::ShaderCompilerCommon::ExecuteShaderPreprocessingSteps(PreprocessOutput, Input, Input.Environment))
145   Если (PreprocessOutput.GetErrors().Num() != 0)
147     Объявляет — FString Errors;
148     Перебор — for (const FShaderCompilerError& Error : PreprocessOutput.GetErrors())
150       Обновляет Errors операцией += с Error.GetErrorString() + TEXT("\r\n")
152     Записывает в VMCompilationOutput.Errors значение Errors
154   Возвращает false
157 Возвращает CompileVectorVMShader(Input, PreprocessOutput, VMCompilationOutput, bSkipBackendOptimizations)
```

<a id="sym-962966"></a>

## ir_extract_scalar_visitor::ir_extract_scalar_visitor

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_extract_scalar.cpp, строка 29 · function

```
ir_extract_scalar_visitor::ir_extract_scalar_visitor(_mesa_glsl_parse_state * in_state)
```

AST · строки 29–33

```
30 Инициализирует — : parse_state(in_state) , has_changed(false)
32 Пустое тело функции.
```

<a id="sym-962967"></a>

## ir_extract_scalar_visitor::visit_enter

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_extract_scalar.cpp, строка 35 · function

```
ir_visitor_status ir_extract_scalar_visitor::visit_enter(ir_expression * expression)
```

AST · строки 35–53

```
37 Цикл — for (unsigned int op_it = 0; op_it < expression->get_num_operands(); ++op_it)
39   Если (ir_swizzle* swizzle = expression->operands[op_it]->as_swizzle())
41     Если (swizzle->mask.num_components == 1)
43       Если (ir_constant* child_constant = swizzle->val->as_constant())
45         Объявляет — ir_constant* scalar_constant = new(parse_state) ir_constant(child_constant, swizzle->mask.x);
46         Записывает в expression->operands[op_it] значение scalar_constant
52 Возвращает visit_continue
```

<a id="sym-962968"></a>

## ir_extract_scalar_visitor::run

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_extract_scalar.cpp, строка 56 · function

```
bool ir_extract_scalar_visitor::run(exec_list * ir,_mesa_glsl_parse_state * state)
```

AST · строки 56–70

```
58 Объявляет — bool has_changed = false;
59 Объявляет — bool progress = false;
61 Тело цикла — do
63   Объявляет — ir_extract_scalar_visitor extract_scalar(state);
64   Вызывает visit_list_elements(&extract_scalar, ir)
65   Записывает в progress значение extract_scalar.has_changed
66   Записывает в has_changed значение has_changed || progress
61 Условие продолжения — (progress)
69 Возвращает has_changed
```

<a id="sym-962969"></a>

## vm_extract_scalar_ops

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_extract_scalar.cpp, строка 73 · function

```
bool vm_extract_scalar_ops(exec_list * ir,_mesa_glsl_parse_state * state)
```

Возвращает результат ir_extract_scalar_visitor::run с аргументами ir, state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ir_extract_scalar_visitor::run(ir, state)
```

<a id="sym-962970"></a>

## ir_flatten_branch_to_select_visitor::generate_select_signature

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 41 · function

```
void ir_flatten_branch_to_select_visitor::generate_select_signature(ir_function * func,unsigned base_type,unsigned num_components)
```

AST · строки 41–51

```
43 Объявляет — const glsl_type* select_type = glsl_type::get_instance(base_type, num_components, 1);
44 Объявляет — ir_function_signature* new_sig = new(parse_state)ir_function_signature(select_type);
45 Записывает в new_sig->is_builtin значение true
46 Записывает в new_sig->has_output_parameters значение false
47 Вызывает new_sig->parameters.push_tail(new(parse_state)ir_variable(glsl_type::bool_type, "condition", ir_var_in))
48 Вызывает new_sig->parameters.push_tail(new(parse_state)ir_variable(select_type, "a", ir_var_in))
49 Вызывает new_sig->parameters.push_tail(new(parse_state)ir_variable(select_type, "b", ir_var_in))
50 Вызывает func->add_signature(new_sig)
```

<a id="sym-962971"></a>

## ir_flatten_branch_to_select_visitor::ir_flatten_branch_to_select_visitor

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 53 · function

```
ir_flatten_branch_to_select_visitor::ir_flatten_branch_to_select_visitor(_mesa_glsl_parse_state * in_parse_state,exec_list * ir)
```

AST с фрагментами · строки 53–82

```
54 Инициализирует — : parse_state(in_parse_state)
56 Записывает в curr_if значение nullptr
57 Записывает в curr_assignments значение nullptr
58 Записывает в curr_branch_flattened_rvalues значение nullptr
60 Объявляет — ir_function* select_func = new(parse_state)ir_function("select");
61 Вызывает generate_select_signature(select_func, GLSL_TYPE_BOOL, 1)
62 Цикл — for (unsigned i = 1; i <= 4; ++i)
64   Вызывает generate_select_signature(select_func, GLSL_TYPE_FLOAT, i)
65   Вызывает generate_select_signature(select_func, GLSL_TYPE_INT, i)
67 Вызывает ir->push_tail(select_func)
69 Вызывает foreach_iter(exec_list_iterator, Iter, *ir)
71 Объявляет — ir_instruction *inst = (ir_instruction *)Iter.get();
72 Объявляет — ir_function *Function = inst->as_function();
73 Если (Function && strcmp(Function->name, "select") == 0)
75   Вызывает foreach_iter(exec_list_iterator, SigIter, *Function)
77   Объявляет — ir_function_signature* sig = (ir_function_signature *)SigIter.get();
78   Вызывает select_functions.Add(sig->return_type, sig)
```

<a id="sym-962972"></a>

## ir_flatten_branch_to_select_visitor::~ir_flatten_branch_to_select_visitor

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 84 · function

```
ir_flatten_branch_to_select_visitor::~ir_flatten_branch_to_select_visitor()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-962973"></a>

## ir_flatten_branch_to_select_visitor::get_select_signature

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 88 · function

```
ir_function_signature * ir_flatten_branch_to_select_visitor::get_select_signature(const glsl_type * type)
```

AST · строки 88–97

```
90 Если (ir_function_signature** found = select_functions.Find(type))
92   Возвращает *found
95 Вызывает _mesa_glsl_error(parse_state, "Invalid select() signature requested! %s.", type->name)
96 Возвращает nullptr
```

<a id="sym-962974"></a>

## ir_flatten_branch_to_select_visitor::visit_leave

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 99 · function

```
ir_visitor_status ir_flatten_branch_to_select_visitor::visit_leave(ir_if * ir)
```

AST · строки 99–223

```
105 Вызывает check(base_ir->next && base_ir->prev)
107 Если (parse_state->error)
108   Возвращает visit_stop
116 Объявляет — ir_if* old_if = curr_if;
117 Записывает в curr_if значение ir
121 Объявляет — ir_variable *condition_var = new(parse_state)ir_variable(glsl_type::bool_type, "branch_flatten_condition", ir_var_temporary);
124 Вызывает base_ir->insert_before(condition_var)
125 Вызывает base_ir->insert_before(new(parse_state)ir_assignment(new(parse_state)ir_dereference_variable(condition_var), curr_if->condition))
126 Записывает в curr_if->condition значение new(parse_state)ir_dereference_variable(condition_var)
128 Вызывает check(a_assignments.Num() == 0)
129 Вызывает check(curr_assignments == nullptr)
130 Вызывает check(curr_branch_flattened_rvalues == nullptr)
131 Вызывает check(if_flattened_rvalues.Num() == 0)
132 Записывает в curr_assignments значение &a_assignments
133 Записывает в curr_branch_flattened_rvalues значение &if_flattened_rvalues
134 Вызывает visit_list_elements(this, &curr_if->then_instructions, true)
135 Вызывает base_ir->insert_before(&curr_if->then_instructions)
136 Вызывает if_flattened_rvalues.Reset()
138 Вызывает check(b_assignments.Num() == 0)
139 Вызывает check(then_flattened_rvalues.Num() == 0)
140 Записывает в curr_assignments значение &b_assignments
141 Записывает в curr_branch_flattened_rvalues значение &then_flattened_rvalues
142 Вызывает visit_list_elements(this, &curr_if->else_instructions, true)
143 Вызывает base_ir->insert_before(&curr_if->else_instructions)
144 Вызывает then_flattened_rvalues.Reset()
146 Записывает в curr_branch_flattened_rvalues значение nullptr
148 Объявляет — TArray<bool> HandledBAssignments;
149 Вызывает HandledBAssignments.SetNumZeroed(b_assignments.Num())
151 Перебор — for(ir_assignment* assign : a_assignments)
153   Объявляет — ir_rvalue* selection_other = nullptr;
154   Объявляет — int32 selection_other_idx = b_assignments.IndexOfByPredicate([&](ir_assignment* other_assign) { return AreEquivalent(assign->lhs, other_assign->lhs); });
155   Если (selection_other_idx == INDEX_NONE)
159     Записывает в selection_other значение assign->lhs
161   Иначе
164     Записывает в selection_other значение b_assignments[selection_other_idx]->rhs
165     Записывает в HandledBAssignments[selection_other_idx] значение true
169   Объявляет — ir_variable *result = new(parse_state)ir_variable(assign->lhs->type, "selction_result", ir_var_temporary);
170   Вызывает base_ir->insert_before(result)
172   Объявляет — exec_list select_params;
173   Вызывает select_params.push_tail(ir->condition->clone(parse_state, nullptr))
174   Вызывает select_params.push_tail(assign->rhs->clone(parse_state, nullptr))
175   Вызывает select_params.push_tail(selection_other->clone(parse_state, nullptr))
177   Объявляет — ir_function_signature* selection_sig = get_select_signature(assign->lhs->type);
178   Если (selection_sig)
180     Объявляет — ir_call* select_call = new(parse_state)ir_call(selection_sig, new(parse_state)ir_dereference_variable(result), &select_params);
181     Вызывает base_ir->insert_before(select_call)
183   Записывает в assign->rhs значение new(parse_state)ir_dereference_variable(result)
184   Вызывает base_ir->insert_before(assign)
188 Цикл — for(int32 i=0; i < b_assignments.Num(); ++i)
191   Если (HandledBAssignments[i])
192     Переходит к следующей итерации — continue;
194   Объявляет — ir_assignment* assign = b_assignments[i];
197   Объявляет — ir_variable *result = new(parse_state)ir_variable(assign->lhs->type, "selction_result", ir_var_temporary);
198   Вызывает base_ir->insert_before(result)
200   Объявляет — exec_list select_params;
201   Вызывает select_params.push_tail(ir->condition->clone(parse_state, nullptr))
202   Вызывает select_params.push_tail(assign->lhs->clone(parse_state, nullptr))
203   Вызывает select_params.push_tail(assign->rhs->clone(parse_state, nullptr))
205   Объявляет — ir_function_signature* selection_sig = get_select_signature(assign->lhs->type);
206   Если (selection_sig)
208     Объявляет — ir_call* select_call = new(parse_state)ir_call(selection_sig, new(parse_state)ir_dereference_variable(result), &select_params);
209     Вызывает base_ir->insert_before(select_call)
211   Записывает в assign->rhs значение new(parse_state)ir_dereference_variable(result)
212   Вызывает base_ir->insert_before(assign)
215 Вызывает a_assignments.Reset()
216 Вызывает b_assignments.Reset()
218 Вызывает base_ir->remove()
219 Записывает в curr_assignments значение nullptr
220 Записывает в curr_if значение old_if
222 Возвращает visit_continue
```

<a id="sym-962975"></a>

## ir_flatten_branch_to_select_visitor::visit_leave::__anone8d1a7cc0102

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 154 · function

```
ir_flatten_branch_to_select_visitor::visit_leave::__anone8d1a7cc0102(ir_assignment* other_assign)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [&]
154 Возвращает AreEquivalent(assign->lhs, other_assign->lhs)
```

<a id="sym-962976"></a>

## ir_flatten_branch_to_select_visitor::replace_assigned_val_with_temp

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 225 · function

```
ir_dereference_variable * ir_flatten_branch_to_select_visitor::replace_assigned_val_with_temp(ir_dereference * val)
```

AST · строки 225–239

```
227 Вызывает check(val)
229 Объявляет — ir_variable *var = new(parse_state)ir_variable(val->type, "branch_flatten_temp", ir_var_temporary);
232 Вызывает base_ir->insert_before(var)
234 Объявляет — ir_dereference_variable* new_deref_var = new(parse_state)ir_dereference_variable(var);
236 Вызывает curr_branch_flattened_rvalues->Add(new_deref_var)
238 Возвращает new_deref_var
```

<a id="sym-962977"></a>

## ir_flatten_branch_to_select_visitor::handle_rvalue

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 250 · function

```
void ir_flatten_branch_to_select_visitor::handle_rvalue(ir_rvalue ** rvalue)
```

AST · строки 250–277

```
252 Если (rvalue && *rvalue && curr_if && curr_assignments && !curr_assignments->IsEmpty())
254   Вызывает check(curr_branch_flattened_rvalues->Num() == curr_assignments->Num())
256   Объявляет — uint32 ComponentIndex = 0;
257   Если (ir_variable* Variable = ir_vm_helper::get_rvalue_variable(*rvalue, ComponentIndex))
259     Объявляет — int32 AssignmentCount = curr_assignments->Num();
261     Цикл — for (int32 AssignIt = 0; AssignIt < AssignmentCount; ++AssignIt)
263       Объявляет — ir_assignment* prev_assign = (*curr_assignments)[AssignIt];
265       Объявляет — uint32 AssignComponentIndex = 0;
266       Если (ir_variable* prev_assign_variable = ir_vm_helper::get_rvalue_variable(prev_assign->lhs, AssignComponentIndex))
268         Если (prev_assign_variable == Variable && AssignComponentIndex == ComponentIndex)
270           Объявляет — ir_rvalue* new_rval = (*curr_branch_flattened_rvalues)[AssignIt]->clone(parse_state, nullptr);
271           Записывает в (*rvalue) значение new_rval
```

<a id="sym-962978"></a>

## ir_flatten_branch_to_select_visitor::visit_leave

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 279 · function

```
ir_visitor_status ir_flatten_branch_to_select_visitor::visit_leave(ir_assignment * assign)
```

AST · строки 279–294

```
281 Если (curr_if)
283   Вызывает check(curr_assignments)
286   Объявляет — ir_dereference_variable* new_deref = replace_assigned_val_with_temp(assign->lhs);
288   Объявляет — ir_assignment* new_assign = new(parse_state)ir_assignment(assign->lhs, new_deref);
289   Вызывает assign->set_lhs(new_deref)
290   Вызывает curr_assignments->Add(new_assign)
293 Возвращает visit_continue
```

<a id="sym-962979"></a>

## ir_flatten_branch_to_select_visitor::visit_leave

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 296 · function

```
ir_visitor_status ir_flatten_branch_to_select_visitor::visit_leave(ir_call * call)
```

AST с фрагментами · строки 296–328

```
298 Если (curr_if)
300   Вызывает check(curr_assignments)
303   Если (call->return_deref)
305     Объявляет — ir_dereference_variable* new_deref = replace_assigned_val_with_temp(call->return_deref);
306     Объявляет — ir_assignment* new_assign = new(parse_state)ir_assignment(call->return_deref, new_deref);
307     Записывает в call->return_deref значение new_deref
308     Вызывает curr_assignments->Add(new_assign)
311   Объявляет — ir_rvalue* actual_param = (ir_rvalue*)call->actual_parameters.get_head();
312   Вызывает foreach_iter(exec_list_iterator, iter, call->callee->parameters)
314   Объявляет — ir_variable *var = (ir_variable *)iter.get();
315   Если (var->mode == ir_var_out || var->mode == ir_var_inout)
317     Объявляет — ir_dereference_variable* new_deref = replace_assigned_val_with_temp(actual_param->as_dereference());
318     Объявляет — ir_assignment* new_assign = new(parse_state)ir_assignment(actual_param, new_deref);
319     Вызывает check(actual_param->next && actual_param->prev)
320     Вызывает actual_param->replace_with(new_deref)
321     Вызывает curr_assignments->Add(new_assign)
323   Записывает в actual_param значение (ir_rvalue*)actual_param->next
327 Возвращает visit_continue
```

<a id="sym-962980"></a>

## vm_flatten_branches_to_selects

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_flatten_branches_to_selects_visitor.cpp, строка 331 · function

```
bool vm_flatten_branches_to_selects(exec_list * ir,_mesa_glsl_parse_state * state)
```

AST · строки 331–345

```
333 Объявляет — ir_flatten_branch_to_select_visitor visitor(state, ir);
334 Вызывает visit_list_elements(&visitor, ir, true)
336 Объявляет — bool progress;
338 Тело цикла — do
340   Записывает в progress значение do_dead_code(ir, false)
341   Записывает в progress значение do_dead_code_local(ir) || progress
338 Условие продолжения — (progress)
344 Возвращает true
```

<a id="sym-962981"></a>

## get_dest_comp

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 27 · function

```
PRAGMA_DISABLE_SHADOW_VARIABLE_WARNINGS PRAGMA_ENABLE_SHADOW_VARIABLE_WARNINGS unsigned get_dest_comp(unsigned write_mask)
```

AST · строки 27–35

```
29 Если (write_mask == (1 << 0))
29   Возвращает 0
30 Если (write_mask == (1 << 1))
30   Возвращает 1
31 Если (write_mask == (1 << 2))
31   Возвращает 2
32 Если (write_mask == (1 << 3))
32   Возвращает 3
33 Вызывает check(0)
34 Возвращает 0
```

<a id="sym-962982"></a>

## is_supported_base_type

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 37 · function

```
bool is_supported_base_type(const glsl_type * in_type)
```

AST · строки 37–41

```
39 Вызывает check(in_type->is_scalar())
40 Возвращает in_type->is_float() || in_type->is_integer() || in_type->is_boolean()
```

<a id="sym-962983"></a>

## FVMExpresssionInfo::FVMExpresssionInfo

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 45 · function

```
FVMExpresssionInfo::FVMExpresssionInfo(EVectorVMOp InOp,const glsl_type * InRet,const glsl_type * InArg0,const glsl_type * InArg1=nullptr,const glsl_type * InArg2=nullptr,const glsl_type * InArg3=nullptr)
```

AST · строки 45–51

```
45 Инициализирует — : Op(InOp), Ret(InRet)
47 Записывает в Operands[0] значение InArg0
48 Записывает в Operands[1] значение InArg1
49 Записывает в Operands[2] значение InArg2
50 Записывает в Operands[3] значение InArg3
```

<a id="sym-962984"></a>

## FVMExpresssionInfo::operator ==

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 53 · function

```
bool FVMExpresssionInfo::operator ==(const ir_expression * expr) const
```

AST · строки 53–67

```
55 Если (expr->type == Ret)
57   Цикл — for (unsigned i = 0; i < expr->get_num_operands(); ++i)
59     Если (expr->operands[i]->type != Operands[i])
61       Возвращает false
64   Возвращает true
66 Возвращает false
```

<a id="sym-962985"></a>

## BuildExpressionMap

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 75 · function

```
void BuildExpressionMap()
```

AST · строки 75–332

```
77 Если (VMExpressionMap.Num() == 0)
79   Объявляет — TArray<FVMExpresssionInfo>* Info;
80   Записывает в Info значение &VMExpressionMap.Add(ir_unop_bit_not)
81   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::bit_not, glsl_type::int_type, glsl_type::int_type))
82   Записывает в Info значение &VMExpressionMap.Add(ir_unop_logic_not)
83   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::logic_not, glsl_type::bool_type, glsl_type::bool_type))
84   Записывает в Info значение &VMExpressionMap.Add(ir_unop_neg)
85   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::neg, glsl_type::float_type, glsl_type::float_type))
86   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::negi, glsl_type::int_type, glsl_type::int_type))
87   Записывает в Info значение &VMExpressionMap.Add(ir_unop_abs)
88   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::abs, glsl_type::float_type, glsl_type::float_type))
89   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::absi, glsl_type::int_type, glsl_type::int_type))
90   Записывает в Info значение &VMExpressionMap.Add(ir_unop_sign)
91   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::sign, glsl_type::float_type, glsl_type::float_type))
92   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::signi, glsl_type::int_type, glsl_type::int_type))
93   Записывает в Info значение &VMExpressionMap.Add(ir_unop_rcp)
94   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::rcp, glsl_type::float_type, glsl_type::float_type))
95   Записывает в Info значение &VMExpressionMap.Add(ir_unop_rsq)
96   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::rsq, glsl_type::float_type, glsl_type::float_type))
97   Записывает в Info значение &VMExpressionMap.Add(ir_unop_sqrt)
98   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::sqrt, glsl_type::float_type, glsl_type::float_type))
99   Записывает в Info значение &VMExpressionMap.Add(ir_unop_exp)
100   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::exp, glsl_type::float_type, glsl_type::float_type))
101   Записывает в Info значение &VMExpressionMap.Add(ir_unop_log)
102   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::log, glsl_type::float_type, glsl_type::float_type))
103   Записывает в Info значение &VMExpressionMap.Add(ir_unop_exp2)
104   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::exp2, glsl_type::float_type, glsl_type::float_type))
105   Записывает в Info значение &VMExpressionMap.Add(ir_unop_log2)
106   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::log2, glsl_type::float_type, glsl_type::float_type))
108   Записывает в Info значение &VMExpressionMap.Add(ir_unop_f2i)
109   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::f2i, glsl_type::int_type, glsl_type::float_type))
110   Записывает в Info значение &VMExpressionMap.Add(ir_unop_i2f)
111   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::i2f, glsl_type::float_type, glsl_type::int_type))
112   Записывает в Info значение &VMExpressionMap.Add(ir_unop_f2b)
113   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::f2b, glsl_type::bool_type, glsl_type::float_type))
114   Записывает в Info значение &VMExpressionMap.Add(ir_unop_b2f)
115   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::b2f, glsl_type::float_type, glsl_type::bool_type))
116   Записывает в Info значение &VMExpressionMap.Add(ir_unop_i2b)
117   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::i2b, glsl_type::bool_type, glsl_type::int_type))
118   Записывает в Info значение &VMExpressionMap.Add(ir_unop_b2i)
119   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::b2i, glsl_type::int_type, glsl_type::bool_type))
144   Записывает в Info значение &VMExpressionMap.Add(ir_unop_trunc)
145   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::trunc, glsl_type::float_type, glsl_type::float_type))
146   Записывает в Info значение &VMExpressionMap.Add(ir_unop_ceil)
147   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::ceil, glsl_type::float_type, glsl_type::float_type))
148   Записывает в Info значение &VMExpressionMap.Add(ir_unop_floor)
149   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::floor, glsl_type::float_type, glsl_type::float_type))
150   Записывает в Info значение &VMExpressionMap.Add(ir_unop_fract)
151   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::frac, glsl_type::float_type, glsl_type::float_type))
152   Записывает в Info значение &VMExpressionMap.Add(ir_unop_round)
153   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::round, glsl_type::float_type, glsl_type::float_type))
160   Записывает в Info значение &VMExpressionMap.Add(ir_unop_sin)
161   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::sin, glsl_type::float_type, glsl_type::float_type))
162   Записывает в Info значение &VMExpressionMap.Add(ir_unop_cos)
163   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cos, glsl_type::float_type, glsl_type::float_type))
164   Записывает в Info значение &VMExpressionMap.Add(ir_unop_tan)
165   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::tan, glsl_type::float_type, glsl_type::float_type))
166   Записывает в Info значение &VMExpressionMap.Add(ir_unop_asin)
167   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::asin, glsl_type::float_type, glsl_type::float_type))
168   Записывает в Info значение &VMExpressionMap.Add(ir_unop_acos)
169   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::acos, glsl_type::float_type, glsl_type::float_type))
170   Записывает в Info значение &VMExpressionMap.Add(ir_unop_atan)
171   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::atan, glsl_type::float_type, glsl_type::float_type))
195   Записывает в Info значение &VMExpressionMap.Add(ir_unop_fasi)
196   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::fasi, glsl_type::int_type, glsl_type::float_type))
197   Записывает в Info значение &VMExpressionMap.Add(ir_unop_iasf)
198   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::iasf, glsl_type::float_type, glsl_type::int_type))
209   Записывает в Info значение &VMExpressionMap.Add(ir_unop_noise)
210   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::noise, glsl_type::float_type, glsl_type::float_type))
215   Записывает в Info значение &VMExpressionMap.Add(ir_binop_add)
216   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::add, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
217   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::addi, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
218   Записывает в Info значение &VMExpressionMap.Add(ir_binop_sub)
219   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::sub, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
220   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::subi, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
221   Записывает в Info значение &VMExpressionMap.Add(ir_binop_mul)
222   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::mul, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
223   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::muli, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
224   Записывает в Info значение &VMExpressionMap.Add(ir_binop_div)
225   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::div, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
226   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::divi, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
240   Записывает в Info значение &VMExpressionMap.Add(ir_binop_step)
241   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::step, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
248   Записывает в Info значение &VMExpressionMap.Add(ir_binop_less)
249   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmplt, glsl_type::bool_type, glsl_type::float_type, glsl_type::float_type))
250   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmplti, glsl_type::bool_type, glsl_type::int_type, glsl_type::int_type))
251   Записывает в Info значение &VMExpressionMap.Add(ir_binop_greater)
252   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpgt, glsl_type::bool_type, glsl_type::float_type, glsl_type::float_type))
253   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpgti, glsl_type::bool_type, glsl_type::int_type, glsl_type::int_type))
254   Записывает в Info значение &VMExpressionMap.Add(ir_binop_lequal)
255   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmple, glsl_type::bool_type, glsl_type::float_type, glsl_type::float_type))
256   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmplei, glsl_type::bool_type, glsl_type::int_type, glsl_type::int_type))
257   Записывает в Info значение &VMExpressionMap.Add(ir_binop_gequal)
258   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpge, glsl_type::bool_type, glsl_type::float_type, glsl_type::float_type))
259   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpgei, glsl_type::bool_type, glsl_type::int_type, glsl_type::int_type))
260   Записывает в Info значение &VMExpressionMap.Add(ir_binop_equal)
261   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpeq, glsl_type::bool_type, glsl_type::float_type, glsl_type::float_type))
262   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpeqi, glsl_type::bool_type, glsl_type::int_type, glsl_type::int_type))
263   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpeqi, glsl_type::bool_type, glsl_type::bool_type, glsl_type::bool_type))
264   Записывает в Info значение &VMExpressionMap.Add(ir_binop_nequal)
265   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpneq, glsl_type::bool_type, glsl_type::float_type, glsl_type::float_type))
266   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpneqi, glsl_type::bool_type, glsl_type::int_type, glsl_type::int_type))
267   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::cmpneqi, glsl_type::bool_type, glsl_type::bool_type, glsl_type::bool_type))
285   Записывает в Info значение &VMExpressionMap.Add(ir_binop_lshift)
286   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::bit_lshift, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
287   Записывает в Info значение &VMExpressionMap.Add(ir_binop_rshift)
288   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::bit_rshift, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
289   Записывает в Info значение &VMExpressionMap.Add(ir_binop_bit_and)
290   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::bit_and, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
291   Записывает в Info значение &VMExpressionMap.Add(ir_binop_bit_xor)
292   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::bit_xor, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
293   Записывает в Info значение &VMExpressionMap.Add(ir_binop_bit_or)
294   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::bit_or, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
297   Записывает в Info значение &VMExpressionMap.Add(ir_binop_logic_and)
298   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::logic_and, glsl_type::bool_type, glsl_type::bool_type, glsl_type::bool_type))
299   Записывает в Info значение &VMExpressionMap.Add(ir_binop_logic_xor)
300   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::logic_xor, glsl_type::bool_type, glsl_type::bool_type, glsl_type::bool_type))
301   Записывает в Info значение &VMExpressionMap.Add(ir_binop_logic_or)
302   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::logic_or, glsl_type::bool_type, glsl_type::bool_type, glsl_type::bool_type))
306   Записывает в Info значение &VMExpressionMap.Add(ir_binop_min)
307   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::min, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
308   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::mini, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
309   Записывает в Info значение &VMExpressionMap.Add(ir_binop_max)
310   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::max, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
311   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::maxi, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
313   Записывает в Info значение &VMExpressionMap.Add(ir_binop_atan2)
314   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::atan2, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
316   Записывает в Info значение &VMExpressionMap.Add(ir_binop_pow)
317   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::pow, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
319   Записывает в Info значение &VMExpressionMap.Add(ir_ternop_lerp)
320   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::lerp, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
322   Записывает в Info значение &VMExpressionMap.Add(ir_ternop_fma)
323   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::mad, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
326   Записывает в Info значение &VMExpressionMap.Add(ir_ternop_clamp)
327   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::clamp, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type, glsl_type::float_type))
328   Вызывает Info->Add(FVMExpresssionInfo(EVectorVMOp::clampi, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type, glsl_type::int_type))
```

<a id="sym-962986"></a>

## get_special_vm_opcode

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 334 · function

```
EVectorVMOp get_special_vm_opcode(ir_function_signature * signature)
```

AST с фрагментами · строки 334–445

```
336 Объявляет — EVectorVMOp VVMOpCode = EVectorVMOp::done;
337 Если (strcmp(signature->function_name(), "rand") == 0)
339   Объявляет — unsigned num_operands = 0;
340   Вызывает foreach_iter(exec_list_iterator, iter, signature->parameters)
342   Объявляет — ir_variable *const param = (ir_variable *)iter.get();
343   Вызывает check(param->type->is_scalar())
344   Выбор ветви — switch (param->type->base_type)
346     Ветка GLSL_TYPE_FLOAT
346       Записывает в VVMOpCode значение EVectorVMOp::random
346       Выходит из ближайшего цикла или switch — break;
347     Ветка GLSL_TYPE_INT
347       Записывает в VVMOpCode значение EVectorVMOp::randomi
347       Выходит из ближайшего цикла или switch — break;
349     Ветка default
349       Вызывает check(0)
351   Операция — ++num_operands
353   Вызывает check(num_operands == 1)
355 Иначе
355   Если (strcmp(signature->function_name(), "Modulo") == 0)
357     Возвращает EVectorVMOp::fmod
359   Иначе
359     Если (strcmp(signature->function_name(), "select") == 0)
361       Возвращает EVectorVMOp::select
363     Иначе
363       Если (strcmp(signature->function_name(), "noise") == 0)
365         Возвращает EVectorVMOp::noise
367       Иначе
367         Если (strncmp(signature->function_name(), "InputDataNoadvanceFloat", strlen("InputDataNoadvanceFloat")) == 0)
369           Возвращает EVectorVMOp::inputdata_noadvance_float
371         Иначе
371           Если (strncmp(signature->function_name(), "InputDataNoadvanceInt", strlen("InputDataNoadvanceInt")) == 0)
373             Возвращает EVectorVMOp::inputdata_noadvance_int32
375           Иначе
375             Если (strncmp(signature->function_name(), "InputDataNoadvanceBool", strlen("InputDataNoadvanceBool")) == 0)
377               Возвращает EVectorVMOp::inputdata_noadvance_int32
379             Иначе
379               Если (strncmp(signature->function_name(), "InputDataNoadvanceHalf", strlen("InputDataNoadvanceHalf")) == 0)
381                 Возвращает EVectorVMOp::inputdata_noadvance_half
383               Иначе
383                 Если (strncmp(signature->function_name(), "InputDataHalf", strlen("InputDataHalf")) == 0)
385                   Возвращает EVectorVMOp::inputdata_half
387                 Иначе
387                   Если (strncmp(signature->function_name(), "OutputDataHalf", strlen("OutputDataHalf")) == 0)
389                     Возвращает EVectorVMOp::outputdata_half
391                   Иначе
391                     Если (strncmp(signature->function_name(), "InputDataInt", strlen("InputDataInt")) == 0)
393                       Возвращает EVectorVMOp::inputdata_int32
395                     Иначе
395                       Если (strncmp(signature->function_name(), "OutputDataInt", strlen("OutputDataInt")) == 0)
397                         Возвращает EVectorVMOp::outputdata_int32
399                       Иначе
399                         Если (strncmp(signature->function_name(), "InputDataBool", strlen("InputDataBool")) == 0)
401                           Возвращает EVectorVMOp::inputdata_int32
403                         Иначе
403                           Если (strncmp(signature->function_name(), "OutputDataBool", strlen("OutputDataBool")) == 0)
405                             Возвращает EVectorVMOp::outputdata_int32
407                           Иначе
407                             Если (strncmp(signature->function_name(), "InputDataFloat", strlen("InputDataFloat")) == 0)
409                               Возвращает EVectorVMOp::inputdata_float
411                             Иначе
411                               Если (strncmp(signature->function_name(), "OutputDataFloat", strlen("OutputDataFloat")) == 0)
413                                 Возвращает EVectorVMOp::outputdata_float
415                               Иначе
415                                 Если (strcmp(signature->function_name(), "AcquireIndex") == 0)
417                                   Возвращает EVectorVMOp::acquireindex
419                                 Иначе
419                                   Если (strcmp(signature->function_name(), "AcquireID") == 0)
421                                     Возвращает EVectorVMOp::acquire_id
423                                   Иначе
423                                     Если (strcmp(signature->function_name(), "UpdateID") == 0)
425                                       Возвращает EVectorVMOp::update_id
427                                     Иначе
427                                       Если (strcmp(signature->function_name(), "ExecIndex") == 0)
429                                         Возвращает EVectorVMOp::exec_index
431                                       Иначе
431                                         Если (strcmp(signature->function_name(), "EnterStatScope") == 0)
433                                           Возвращает EVectorVMOp::enter_stat_scope
435                                         Иначе
435                                           Если (strcmp(signature->function_name(), "ExitStatScope") == 0)
437                                             Возвращает EVectorVMOp::exit_stat_scope
439                                           Иначе
439                                             Если (signature->body.get_head() == nullptr)
441                                               Возвращает EVectorVMOp::external_func_call
443 Вызывает check(VVMOpCode != EVectorVMOp::done)
444 Возвращает VVMOpCode
```

<a id="sym-962987"></a>

## variable_info_node::is_scalar

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 465 · function

```
bool variable_info_node::is_scalar()
```

Возвращает результат type->is_scalar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает type->is_scalar()
```

<a id="sym-962988"></a>

## for_each_component

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 473 · function

```
void for_each_component(variable_info_node * node,node_func func,bool scalars_only,void * user_ptr)
```

AST · строки 473–482

```
475 Если (!scalars_only || node->is_scalar())
476   Вызывает func(node, user_ptr)
478 Цикл — for (unsigned i = 0; i < node->num_children; ++i)
480   Вызывает for_each_component(node->children[i], func, scalars_only, user_ptr)
```

<a id="sym-962989"></a>

## variable_info::Init

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 492 · function

```
void variable_info::Init(void * mem_ctx,ir_instruction * in_ir,EVectorVMOperandLocation in_location)
```

AST с фрагментами · строки 492–582

```
494 Записывает в ir значение in_ir
495 Записывает в location значение in_location
497 Объявляет — const char* irName;
498 Объявляет — const glsl_type* irType;
499 Если (ir_constant* constant = ir->as_constant())
501   Записывает в irName значение "constant"
502   Записывает в irType значение constant->type
504 Иначе
504   Если (ir_variable* var = ir->as_variable())
506     Записывает в irName значение var->name
507     Записывает в irType значение var->type
509   Иначе
511     Вызывает check(0)
512     Завершает вызов без значения
515 Объявляет — variable_info* owner = this;
516 Объявляет — TFunction<void(const char*, const glsl_type*, variable_info_node**)> build_component_info_tree;
518 Записывает в build_component_info_tree значение [&](const char* name, const glsl_type* type, variable_info_node** curr) { variable_info_node* new_node = ralloc(mem_ctx, variable_info_node); new_node->owner = owner; new_node->name = name; new_node->type = type; new_node->num_children = 0; new_node->children = nullptr; new_node->last_read = INDEX_NONE; new_node->offset = INDEX_NONE; *curr = new_node; const glsl_type* base_type = type->get_base_type(); if (type->is_scalar()) { new_node->num_children = 0; } else if (type->is_vector()) { new_node->num_children = type->components(); new_node->children = ralloc_array(mem_ctx, variable_info_node*, new_node->num_children); build_component_info_tree("x", base_type, &new_node->children[0]); build_component_info_tree("y", base_type, &new_node->children[1]); if (type->components() > 2) { build_component_info_tree("z", base_type, &new_node->children[2]); } if (type->components() > 3) { build_component_info_tree("w", base_type, &new_node->children[3]); } } else if (type->is_matrix()) { const char* matrix_names[4] = { "Row0", "Row1", "Row2", "Row3" }; new_node->num_children = type->vector_elements; new_node->children = ralloc_array(mem_ctx, variable_info_node*, new_node->num_children); unsigned rows = type->vector_elements; for (unsigned r = 0; r < rows; ++r) { build_component_info_tree(matrix_names[r], type->row_type(), &new_node->children[r]); } } else if (type->base_type == GLSL_TYPE_STRUCT) { new_node->num_children = type->length; new_node->children = ralloc_array(mem_ctx, variable_info_node*, new_node->num_children); for (unsigned member_idx = 0; member_idx < type->length; ++member_idx) { glsl_struct_field& struct_field = type->fields.structure[member_idx]; build_component_info_tree(struct_field.name, struct_field.type, &new_node->children[member_idx]); } } else { //This type is currently unhandled. check(0); } }
581 Вызывает build_component_info_tree(irName, irType, &root)
```

<a id="sym-962990"></a>

## variable_info::Init::__anon1cfbc42d0102

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 519 · function

```
variable_info::Init::__anon1cfbc42d0102(const char* name, const glsl_type* type, variable_info_node** curr)
```

Лямбда AST с фрагментами · строки 519–580

```
518 Захват лямбды — [&]
520 Объявляет — variable_info_node* new_node = ralloc(mem_ctx, variable_info_node);
521 Записывает в new_node->owner значение owner
522 Записывает в new_node->name значение name
523 Записывает в new_node->type значение type
524 Записывает в new_node->num_children значение 0
525 Записывает в new_node->children значение nullptr
526 Записывает в new_node->last_read значение INDEX_NONE
527 Записывает в new_node->offset значение INDEX_NONE
528 Записывает в *curr значение new_node
530 Объявляет — const glsl_type* base_type = type->get_base_type();
531 Если (type->is_scalar())
533   Записывает в new_node->num_children значение 0
535 Иначе
535   Если (type->is_vector())
537     Записывает в new_node->num_children значение type->components()
538     Записывает в new_node->children значение ralloc_array(mem_ctx, variable_info_node*, new_node->num_children)
540     Вызывает build_component_info_tree("x", base_type, &new_node->children[0])
541     Вызывает build_component_info_tree("y", base_type, &new_node->children[1])
542     Если (type->components() > 2)
544       Вызывает build_component_info_tree("z", base_type, &new_node->children[2])
546     Если (type->components() > 3)
548       Вызывает build_component_info_tree("w", base_type, &new_node->children[3])
551   Иначе
551     Если (type->is_matrix())
553       Объявляет — const char* matrix_names[4] = { "Row0", "Row1", "Row2", "Row3" };
555       Записывает в new_node->num_children значение type->vector_elements
556       Записывает в new_node->children значение ralloc_array(mem_ctx, variable_info_node*, new_node->num_children)
558       Объявляет — unsigned rows = type->vector_elements;
559       Цикл — for (unsigned r = 0; r < rows; ++r)
561         Вызывает build_component_info_tree(matrix_names[r], type->row_type(), &new_node->children[r])
564     Иначе
564       Если (type->base_type == GLSL_TYPE_STRUCT)
566         Записывает в new_node->num_children значение type->length
567         Записывает в new_node->children значение ralloc_array(mem_ctx, variable_info_node*, new_node->num_children)
569         Цикл — for (unsigned member_idx = 0; member_idx < type->length; ++member_idx)
571           Объявляет — glsl_struct_field& struct_field = type->fields.structure[member_idx];
572           Вызывает build_component_info_tree(struct_field.name, struct_field.type, &new_node->children[member_idx])
575       Иначе
578         Вызывает check(0)
```

<a id="sym-962991"></a>

## emit_byte

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 585 · function

```
void emit_byte(unsigned char b,TArray<uint8> & bytecode)
```

Передаёт управление bytecode.Add с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает bytecode.Add(b)
```

<a id="sym-962992"></a>

## emit_short

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 590 · function

```
void emit_short(unsigned short s,TArray<uint8> & bytecode)
```

AST · строки 590–594

```
592 Вызывает bytecode.Add(s & 255)
593 Вызывает bytecode.Add(s >> 8)
```

<a id="sym-962993"></a>

## emit_external_func_input

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 596 · function

```
void emit_external_func_input(variable_info_node * input,TArray<uint8> & bytecode)
```

AST · строки 596–603

```
598 Вызывает check((input->offset & VVM_EXT_FUNC_INPUT_LOC_BIT) == 0)
600 Объявляет — unsigned short offset = input->offset | (input->owner->location == EVectorVMOperandLocation::Constant ? 0 : VVM_EXT_FUNC_INPUT_LOC_BIT);
601 Вызывает bytecode.Add(offset & 255)
602 Вызывает bytecode.Add(offset >> 8)
```

<a id="sym-962994"></a>

## op_base::op_base

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 607 · function

```
op_base::op_base()
```

AST · строки 607–609

```
608 Инициализирует — : op_code(EVectorVMOp::done)
609 Пустое тело функции.
```

<a id="sym-962995"></a>

## op_base::~op_base

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 611 · function

```
op_base::~op_base()
```

AST · строки 611–611

```
611 Пустое тело функции.
```

<a id="sym-962996"></a>

## op_base::to_string

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 615 · prototype

```
FString op_base::to_string()
```

Явное объявление · строки 615–615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-962997"></a>

## op_base::add_to_bytecode

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 616 · prototype

```
void op_base::add_to_bytecode(TArray<uint8> & bytecode)
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-962998"></a>

## op_base::finalize

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 617 · function

```
bool op_base::finalize(_mesa_glsl_parse_state * parse_state,FVectorVMCompilationOutput & CompilationOutput,TArray<uint32> & temp_registers,unsigned op_idx)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 617–617

```
617 Возвращает true
```

<a id="sym-962999"></a>

## op_base::validate

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 618 · prototype

```
void op_base::validate(_mesa_glsl_parse_state * parse_state,unsigned op_idx)
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-963000"></a>

## op_base::as_standard

Source/Developer/ShaderFormatVectorVM/Private/ir_vm_gen_bytecode_visitor.cpp, строка 620 · function

```
struct:op_standard * op_base::as_standard()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 620–620

```
620 Возвращает nullptr
```


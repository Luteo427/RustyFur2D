# Записи 1527001–1528000

[По модулям](README.md) · [Предыдущий том](symbols-1527.md) · [Следующий том](symbols-1529.md)

<a id="sym-1527001"></a>

## FRayTracingShaderBindingsWriter::SetSampler

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 248 · function

```
void FRayTracingShaderBindingsWriter::SetSampler(uint16 BaseIndex,FRHISamplerState * Value)
```

AST · строки 248–252

```
250 Вызывает checkSlow(BaseIndex < UE_ARRAY_COUNT(Samplers))
251 Записывает в Samplers[BaseIndex] значение Value
```

<a id="sym-1527002"></a>

## FRayTracingShaderBindingsWriter::SetUAV

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 254 · function

```
void FRayTracingShaderBindingsWriter::SetUAV(uint16 BaseIndex,FRHIUnorderedAccessView * Value)
```

AST · строки 254–258

```
256 Вызывает checkSlow(BaseIndex < UE_ARRAY_COUNT(UAVs))
257 Записывает в UAVs[BaseIndex] значение Value
```

<a id="sym-1527003"></a>

## FRayTracingShaderBindingsWriter::SetUniformBuffer

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 260 · function

```
void FRayTracingShaderBindingsWriter::SetUniformBuffer(uint16 BaseIndex,FRHIUniformBuffer * Value)
```

AST · строки 260–264

```
262 Вызывает checkSlow(BaseIndex < UE_ARRAY_COUNT(UniformBuffers))
263 Записывает в UniformBuffers[BaseIndex] значение Value
```

<a id="sym-1527004"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(EShaderPermutationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1527005"></a>

## FShaderPermutationParameters::FShaderPermutationParameters

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 40 · function

```
FShaderPermutationParameters::FShaderPermutationParameters(EShaderPlatform InPlatform,int32 InPermutationId=0,EShaderPermutationFlags InFlags=EShaderPermutationFlags::HasEditorOnlyData)
```

AST · строки 40–45

```
41 Инициализирует — : Platform(InPlatform) , PermutationId(InPermutationId) , Flags(InFlags)
44 Пустое тело функции.
```

<a id="sym-1527006"></a>

## FShaderPermutationBool::ToDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 68 · function

```
int32 FShaderPermutationBool::ToDimensionValueId(Type E)
```

Выбирает возвращаемое выражение по условию E. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 68–71

```
70 Возвращает E ? 1 : 0
```

<a id="sym-1527007"></a>

## FShaderPermutationBool::ToDefineValue

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 74 · function

```
bool FShaderPermutationBool::ToDefineValue(Type E)
```

AST · строки 74–77

```
76 Возвращает E
```

<a id="sym-1527008"></a>

## FShaderPermutationBool::FromDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 80 · function

```
Type FShaderPermutationBool::FromDimensionValueId(int32 PermutationId)
```

AST · строки 80–84

```
82 Вызывает checkf(PermutationId == 0 || PermutationId == 1, TEXT("Invalid shader permutation dimension id %i."), PermutationId)
83 Возвращает PermutationId == 1
```

<a id="sym-1527009"></a>

## FShaderPermutationBool::GetPossibleValues

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 87 · function

```
void FShaderPermutationBool::GetPossibleValues(TArray<int32> & OutValues)
```

AST · строки 87–92

```
89 Вызывает checkf(TIsSpecialization, TEXT("Getting possible values should only be called for specializations!"))
90 Вызывает OutValues.Add(0)
91 Вызывает OutValues.Add(1)
```

<a id="sym-1527010"></a>

## TShaderPermutationInt::ToDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 120 · function

```
int32 TShaderPermutationInt::ToDimensionValueId(Type E)
```

AST · строки 120–125

```
122 Объявляет — const int32 PermutationId = static_cast<int32>(E) - TFirstValue;
123 Вызывает checkf(PermutationId < PermutationCount && PermutationId >= 0, TEXT("Unknown shader permutation dimension value id %i."), PermutationId)
124 Возвращает PermutationId
```

<a id="sym-1527011"></a>

## TShaderPermutationInt::ToDefineValue

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 128 · function

```
int32 TShaderPermutationInt::ToDefineValue(Type E)
```

AST · строки 128–131

```
130 Возвращает ToDimensionValueId(E) + TFirstValue
```

<a id="sym-1527012"></a>

## TShaderPermutationInt::FromDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 134 · function

```
Type TShaderPermutationInt::FromDimensionValueId(int32 PermutationId)
```

AST · строки 134–138

```
136 Вызывает checkf(PermutationId < PermutationCount && PermutationId >= 0, TEXT("Invalid shader permutation dimension value id %i."), PermutationId)
137 Возвращает static_cast<Type>(PermutationId + TFirstValue)
```

<a id="sym-1527013"></a>

## TShaderPermutationInt::GetPossibleValues

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 141 · function

```
void TShaderPermutationInt::GetPossibleValues(TArray<int32> & OutValues)
```

AST · строки 141–148

```
143 Вызывает checkf(TIsSpecialization, TEXT("Getting possible values should only be called for specializations!"))
144 Цикл — for (int32 Value = MinValue; Value <= MaxValue; ++Value)
146   Вызывает OutValues.Add(Value)
```

<a id="sym-1527014"></a>

## TShaderPermutationSparseInt::ToDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 171 · function

```
int32 TShaderPermutationSparseInt::ToDimensionValueId(Type E)
```

AST · строки 171–175

```
173 Вызывает checkf(false, TEXT("Unknown shader permutation dimension value %i."), E)
174 Возвращает int32(0)
```

<a id="sym-1527015"></a>

## TShaderPermutationSparseInt::FromDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 178 · function

```
Type TShaderPermutationSparseInt::FromDimensionValueId(int32 PermutationId)
```

AST · строки 178–182

```
180 Вызывает checkf(false, TEXT("Invalid shader permutation dimension id %i."), PermutationId)
181 Возвращает Type(0)
```

<a id="sym-1527016"></a>

## TShaderPermutationSparseInt::GetPossibleValues

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 185 · function

```
void TShaderPermutationSparseInt::GetPossibleValues(TArray<int32> & OutValues)
```

AST · строки 185–187

```
186 Пустое тело функции.
```

<a id="sym-1527017"></a>

## TShaderPermutationSparseInt::ToDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 208 · function

```
int32 TShaderPermutationSparseInt::ToDimensionValueId(Type E)
```

AST · строки 208–215

```
210 Если (E == TUniqueValue)
212   Возвращает PermutationCount - 1
214 Возвращает TShaderPermutationSparseInt<TIsSpecialization, Ts...>::ToDimensionValueId(E)
```

<a id="sym-1527018"></a>

## TShaderPermutationSparseInt::ToDefineValue

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 218 · function

```
int32 TShaderPermutationSparseInt::ToDefineValue(Type E)
```

Возвращает результат int32 с аргументами E. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает int32(E)
```

<a id="sym-1527019"></a>

## TShaderPermutationSparseInt::FromDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 224 · function

```
Type TShaderPermutationSparseInt::FromDimensionValueId(int32 PermutationId)
```

AST · строки 224–231

```
226 Если (PermutationId == PermutationCount - 1)
228   Возвращает TUniqueValue
230 Возвращает TShaderPermutationSparseInt<TIsSpecialization, Ts...>::FromDimensionValueId(PermutationId)
```

<a id="sym-1527020"></a>

## TShaderPermutationSparseInt::GetPossibleValues

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 234 · function

```
void TShaderPermutationSparseInt::GetPossibleValues(TArray<int32> & OutValues)
```

AST · строки 234–239

```
236 Вызывает checkf(TIsSpecialization, TEXT("Getting possible values should only be called for specializations!"))
237 Вызывает OutValues.Add(TUniqueValue)
238 Возвращает TShaderPermutationSparseInt<TIsSpecialization, Ts...>::GetPossibleValues(OutValues)
```

<a id="sym-1527021"></a>

## TShaderPermutationDomain::TShaderPermutationDomain

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 289 · function

```
TShaderPermutationDomain::TShaderPermutationDomain()
```

AST · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-1527022"></a>

## TShaderPermutationDomain::TShaderPermutationDomain

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 290 · function

```
TShaderPermutationDomain::TShaderPermutationDomain(int32 PermutationId)
```

AST · строки 290–293

```
292 Вызывает checkf(PermutationId == 0, TEXT("Invalid shader permutation id %i."), PermutationId)
```

<a id="sym-1527023"></a>

## TShaderPermutationDomain::Set

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 298 · function

```
void TShaderPermutationDomain::Set(typename DimensionToSet::Type)
```

AST · строки 298–304

```
303 Операция — static_assert(sizeof(typename DimensionToSet::Type) == 0, "Unknown shader permutation dimension.");
```

<a id="sym-1527024"></a>

## TShaderPermutationDomain::Get

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 308 · function

```
const typename DimensionToGet::Type TShaderPermutationDomain::Get() const
```

AST · строки 308–315

```
313 Операция — static_assert(sizeof(typename DimensionToGet::Type) == 0, "Unknown shader permutation dimension.");
314 Возвращает DimensionToGet::Type()
```

<a id="sym-1527025"></a>

## TShaderPermutationDomain::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 319 · function

```
void TShaderPermutationDomain::ModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-1527026"></a>

## TShaderPermutationDomain::IsSpecialization

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 322 · function

```
bool TShaderPermutationDomain::IsSpecialization() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 322–322

```
322 Возвращает false
```

<a id="sym-1527027"></a>

## TShaderPermutationDomain::ToSpecializationConstantArray

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 325 · function

```
void TShaderPermutationDomain::ToSpecializationConstantArray(FSpecializationContainerType & OutArray) const
```

AST · строки 325–325

```
325 Пустое тело функции.
```

<a id="sym-1527028"></a>

## TShaderPermutationDomain::ToDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 328 · function

```
int32 TShaderPermutationDomain::ToDimensionValueId(const Type & PermutationVector)
```

AST · строки 328–331

```
330 Возвращает 0
```

<a id="sym-1527029"></a>

## TShaderPermutationDomain::ToDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 333 · function

```
int32 TShaderPermutationDomain::ToDimensionValueId() const
```

Возвращает результат ToDimensionValueId с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает ToDimensionValueId(*this)
```

<a id="sym-1527030"></a>

## TShaderPermutationDomain::ToDimensionUnspecializedId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 338 · function

```
int32 TShaderPermutationDomain::ToDimensionUnspecializedId(const Type & PermutationVector)
```

AST · строки 338–341

```
340 Возвращает 0
```

<a id="sym-1527031"></a>

## TShaderPermutationDomain::ToDimensionUnspecializedId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 343 · function

```
int32 TShaderPermutationDomain::ToDimensionUnspecializedId() const
```

Возвращает результат ToDimensionUnspecializedId с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает ToDimensionUnspecializedId(*this)
```

<a id="sym-1527032"></a>

## TShaderPermutationDomain::FromDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 349 · function

```
Type TShaderPermutationDomain::FromDimensionValueId(const int32 PermutationId)
```

Возвращает результат Type с аргументами PermutationId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает Type(PermutationId)
```

<a id="sym-1527033"></a>

## TShaderPermutationDomain::operator ==

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 356 · function

```
bool TShaderPermutationDomain::operator ==(const Type & Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 356–359

```
358 Возвращает true
```

<a id="sym-1527034"></a>

## TShaderPermutationDomainSpetialization::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 371 · function

```
void TShaderPermutationDomainSpetialization::ModifyCompilationEnvironment(const TPermutationVector & PermutationVector,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 371–391

```
373 Если (bLogPermutations)
375   Вызывает UE_LOGF(LogShaders, Verbose, "		%ls = %d", TDimension::DefineName, TDimension::ToDefineValue(PermutationVector.DimensionValue))
378 Вызывает OutEnvironment.SetDefine(TDimension::DefineName, TDimension::ToDefineValue(PermutationVector.DimensionValue))
380 Если (TDimension::IsSpecialization)
382   Объявляет — const int32 SpecializationConstantIndex = OutEnvironment.SpecializationConstantValues.Num();
383   Вызывает OutEnvironment.SetDefine(TDimension::SpecializationIndexName, SpecializationConstantIndex)
385   Объявляет — TArray<int32>& Values = OutEnvironment.SpecializationConstantValues.AddDefaulted_GetRef();
386   Вызывает Values.Reserve(TDimension::PermutationCount)
387   Вызывает TDimension::GetPossibleValues(Values)
390 Возвращает PermutationVector.Tail.ModifyCompilationEnvironment(OutEnvironment)
```

<a id="sym-1527035"></a>

## TShaderPermutationDomainSpetialization::ToSpecializationConstantArray

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 395 · function

```
void TShaderPermutationDomainSpetialization::ToSpecializationConstantArray(const TPermutationVector & PermutationVector,FSpecializationContainerType & OutArray)
```

AST · строки 395–403

```
397 Если (TDimension::IsSpecialization)
399   Вызывает OutArray.Add(TDimension::ToDefineValue(PermutationVector.DimensionValue))
402 Возвращает PermutationVector.Tail.ToSpecializationConstantArray(OutArray)
```

<a id="sym-1527036"></a>

## TShaderPermutationDomainSpetialization::GetDimension

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 406 · function

```
const typename TDimensionToGet::Type & TShaderPermutationDomainSpetialization::GetDimension(const TPermutationVector & PermutationVector)
```

Границы Ctags · строки 406–409

```
408 Возвращает PermutationVector.Tail.template Get<TDimensionToGet>()
```

<a id="sym-1527037"></a>

## TShaderPermutationDomainSpetialization::SetDimension

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 412 · function

```
void TShaderPermutationDomainSpetialization::SetDimension(TPermutationVector & PermutationVector,const typename TDimensionToSet::Type & Value)
```

AST · строки 412–415

```
414 Возвращает PermutationVector.Tail.template Set<TDimensionToSet>(Value)
```

<a id="sym-1527038"></a>

## TShaderPermutationDomainSpetialization::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 424 · function

```
void TShaderPermutationDomainSpetialization::ModifyCompilationEnvironment(const TPermutationVector & PermutationVector,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 424–428

```
426 Вызывает PermutationVector.DimensionValue.ModifyCompilationEnvironment(OutEnvironment)
427 Возвращает PermutationVector.Tail.ModifyCompilationEnvironment(OutEnvironment)
```

<a id="sym-1527039"></a>

## TShaderPermutationDomainSpetialization::ToSpecializationConstantArray

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 431 · function

```
void TShaderPermutationDomainSpetialization::ToSpecializationConstantArray(const TPermutationVector & PermutationVector,FSpecializationContainerType & OutArray)
```

AST · строки 431–435

```
433 Вызывает PermutationVector.DimensionValue.ToSpecializationConstantArray(OutArray)
434 Возвращает PermutationVector.Tail.ToSpecializationConstantArray(OutArray)
```

<a id="sym-1527040"></a>

## TShaderPermutationDomainSpetialization::GetDimension

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 438 · function

```
const typename TDimensionToGet::Type & TShaderPermutationDomainSpetialization::GetDimension(const TPermutationVector & PermutationVector)
```

Границы Ctags · строки 438–441

```
440 Возвращает PermutationVector.DimensionValue
```

<a id="sym-1527041"></a>

## TShaderPermutationDomainSpetialization::SetDimension

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 444 · function

```
void TShaderPermutationDomainSpetialization::SetDimension(TPermutationVector & PermutationVector,const typename TDimensionToSet::Type & Value)
```

Выполняет присваивание PermutationVector.DimensionValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–447

```
446 Записывает в PermutationVector.DimensionValue значение Value
```

<a id="sym-1527042"></a>

## TShaderPermutationDomain::GetDimensionSpecCount

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 469 · function

```
int32 TShaderPermutationDomain::GetDimensionSpecCount()
```

AST · строки 469–479

```
471 Если (TDimension::IsMultiDimensional)
473   Возвращает TDimension::SpecializationCount
475 Иначе
477   Возвращает TDimension::IsSpecialization ? 1 : 0
```

<a id="sym-1527043"></a>

## TShaderPermutationDomain::TShaderPermutationDomain

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 483 · function

```
TShaderPermutationDomain::TShaderPermutationDomain()
```

AST · строки 483–486

```
484 Инициализирует — : DimensionValue(TDimension::FromDimensionValueId(0))
485 Пустое тело функции.
```

<a id="sym-1527044"></a>

## TShaderPermutationDomain::TShaderPermutationDomain

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 488 · function

```
TShaderPermutationDomain::TShaderPermutationDomain(int32 PermutationId)
```

AST · строки 488–493

```
489 Инициализирует — : DimensionValue(TDimension::FromDimensionValueId(PermutationId % TDimension::PermutationCount)) , Tail(PermutationId / TDimension::PermutationCount)
492 Вызывает checkf(PermutationId >= 0 && PermutationId < PermutationCount, TEXT("Invalid shader permutation id %i."), PermutationId)
```

<a id="sym-1527045"></a>

## TShaderPermutationDomain::Set

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 498 · function

```
void TShaderPermutationDomain::Set(typename DimensionToSet::Type Value)
```

AST · строки 498–501

```
500 Возвращает TShaderPermutationDomainSpetialization<std::is_same_v<TDimension, DimensionToSet>>::template SetDimension<Type, DimensionToSet>(*this, Value)
```

<a id="sym-1527046"></a>

## TShaderPermutationDomain::Get

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 506 · function

```
const typename DimensionToGet::Type & TShaderPermutationDomain::Get() const
```

Границы Ctags · строки 506–509

```
508 Возвращает TShaderPermutationDomainSpetialization<std::is_same_v<TDimension, DimensionToGet>>::template GetDimension<Type, DimensionToGet>(*this)
```

<a id="sym-1527047"></a>

## TShaderPermutationDomain::GetTail

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 513 · function

```
const typename Super::Type & TShaderPermutationDomain::GetTail() const
```

Границы Ctags · строки 513–516

```
515 Возвращает Tail
```

<a id="sym-1527048"></a>

## TShaderPermutationDomain::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 520 · function

```
void TShaderPermutationDomain::ModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 520–523

```
522 Вызывает TShaderPermutationDomainSpetialization<TDimension::IsMultiDimensional>::template ModifyCompilationEnvironment<Type, TDimension>(*this, OutEnvironment)
```

<a id="sym-1527049"></a>

## TShaderPermutationDomain::IsSpecialization

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 529 · function

```
bool TShaderPermutationDomain::IsSpecialization() const
```

AST · строки 529–532

```
531 Возвращает ToDimensionValueId(*this) != ToDimensionUnspecializedId(*this)
```

<a id="sym-1527050"></a>

## TShaderPermutationDomain::ToSpecializationConstantArray

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 535 · function

```
void TShaderPermutationDomain::ToSpecializationConstantArray(FSpecializationContainerType & OutArray) const
```

AST · строки 535–538

```
537 Вызывает TShaderPermutationDomainSpetialization<TDimension::IsMultiDimensional>::template ToSpecializationConstantArray<Type, TDimension>(*this, OutArray)
```

<a id="sym-1527051"></a>

## TShaderPermutationDomain::ToDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 541 · function

```
int32 TShaderPermutationDomain::ToDimensionValueId(const Type & PermutationVector)
```

Возвращает результат PermutationVector.ToDimensionValueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает PermutationVector.ToDimensionValueId()
```

<a id="sym-1527052"></a>

## TShaderPermutationDomain::ToDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 546 · function

```
int32 TShaderPermutationDomain::ToDimensionValueId() const
```

AST · строки 546–549

```
548 Возвращает TDimension::ToDimensionValueId(DimensionValue) + TDimension::PermutationCount * Tail.ToDimensionValueId()
```

<a id="sym-1527053"></a>

## TShaderPermutationDomain::ToDimensionUnspecializedId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 554 · function

```
int32 TShaderPermutationDomain::ToDimensionUnspecializedId(const Type & PermutationVector)
```

Возвращает результат PermutationVector.ToDimensionUnspecializedId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает PermutationVector.ToDimensionUnspecializedId()
```

<a id="sym-1527054"></a>

## TShaderPermutationDomain::ToDimensionUnspecializedId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 559 · function

```
int32 TShaderPermutationDomain::ToDimensionUnspecializedId() const
```

AST · строки 559–576

```
561 Если (TDimension::IsMultiDimensional)
563   Возвращает TDimension::ToDimensionUnspecializedId(DimensionValue) + TDimension::PermutationCount * Tail.ToDimensionUnspecializedId()
565 Иначе
567   Если (TDimension::IsSpecialization)
569     Возвращает TDimension::PermutationCount * Tail.ToDimensionUnspecializedId()
571   Иначе
573     Возвращает TDimension::ToDimensionValueId(DimensionValue) + TDimension::PermutationCount * Tail.ToDimensionUnspecializedId()
```

<a id="sym-1527055"></a>

## TShaderPermutationDomain::FromDimensionValueId

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 579 · function

```
Type TShaderPermutationDomain::FromDimensionValueId(const int32 PermutationId)
```

Возвращает результат Type с аргументами PermutationId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает Type(PermutationId)
```

<a id="sym-1527056"></a>

## TShaderPermutationDomain::operator ==

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 586 · function

```
bool TShaderPermutationDomain::operator ==(const Type & Other) const
```

AST · строки 586–589

```
588 Возвращает DimensionValue == Other.DimensionValue && Tail == Other.Tail
```

<a id="sym-1527057"></a>

## TShaderPermutationDomain::operator !=

Source/Runtime/RenderCore/Public/ShaderPermutation.h, строка 592 · function

```
bool TShaderPermutationDomain::operator !=(const Type & Other) const
```

AST · строки 592–595

```
594 Возвращает !(*this == Other)
```

<a id="sym-1527058"></a>

## UE::ShaderPermutationUtils::ShouldCompileWithWaveSize

Source/Runtime/RenderCore/Public/ShaderPermutationUtils.h, строка 11 · function

```
bool UE::ShaderPermutationUtils::ShouldCompileWithWaveSize(const FShaderPermutationParameters & Parameters,int32 WaveSize)
```

AST · строки 11–28

```
13 Если (WaveSize)
15   Если (!RHISupportsWaveOperations(Parameters.Platform))
17     Возвращает false
20   Если (WaveSize < int32(FDataDrivenShaderPlatformInfo::GetMinimumWaveSize(Parameters.Platform)) || WaveSize > int32(FDataDrivenShaderPlatformInfo::GetMaximumWaveSize(Parameters.Platform)))
23     Возвращает false
27 Возвращает true
```

<a id="sym-1527059"></a>

## UE::ShaderPermutationUtils::ShouldPrecacheWithWaveSize

Source/Runtime/RenderCore/Public/ShaderPermutationUtils.h, строка 30 · function

```
bool UE::ShaderPermutationUtils::ShouldPrecacheWithWaveSize(const FShaderPermutationParameters & Parameters,int32 WaveSize)
```

AST · строки 30–41

```
32 Если (WaveSize)
34   Если (WaveSize < GRHIGlobals.MinimumWaveSize || WaveSize > GRHIGlobals.MaximumWaveSize)
36     Возвращает false
40 Возвращает true
```

<a id="sym-1527060"></a>

## UE::ShaderPermutationUtils::FormatPermutationParameter

Source/Runtime/RenderCore/Public/ShaderPermutationUtils.h, строка 44 · prototype

```
void UE::ShaderPermutationUtils::FormatPermutationParameter(const typename TDimension::Type & E,FString & OutString,bool bFullNames,const TCHAR * Prefix)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527063)

<a id="sym-1527061"></a>

## UE::ShaderPermutationUtils::FormatPermutationDomain

Source/Runtime/RenderCore/Public/ShaderPermutationUtils.h, строка 46 · function

```
void UE::ShaderPermutationUtils::FormatPermutationDomain(const TShaderPermutationDomain<> & InShaderPermutationDomain,FString & OutString,bool bFullNames,const TCHAR * Prefix)
```

AST · строки 46–49

```
47 Пустое тело функции.
```

<a id="sym-1527062"></a>

## UE::ShaderPermutationUtils::FormatPermutationDomain

Source/Runtime/RenderCore/Public/ShaderPermutationUtils.h, строка 52 · function

```
void UE::ShaderPermutationUtils::FormatPermutationDomain(const TShaderPermutationDomain<TDimension,Ts...> & InShaderPermutationDomain,FString & OutString,bool bFullNames,const TCHAR * Prefix)
```

AST · строки 52–92

```
54 Объявляет — const int32 Value = TDimension::ToDimensionValueId(InShaderPermutationDomain.template Get<TDimension>());
55 Если (bFullNames)
57   Если (!OutString.IsEmpty())
59     Вызывает OutString.AppendChar(TEXT('\n'))
62   Если (Prefix != nullptr)
64     Вызывает OutString.Append(Prefix)
67   Если (TDimension::IsMultiDimensional)
69     Вызывает OutString.Appendf(TEXT("TShaderPermutationDomain[%d]"), TDimension::PermutationCount)
72   Если (Prefix != nullptr)
74     Объявляет — const FString ExtendedPrefix = FString::Printf(TEXT("%s -> "), Prefix);
75     Вызывает FormatPermutationParameter<TDimension>(InShaderPermutationDomain.template Get<TDimension>(), OutString, bFullNames, *ExtendedPrefix)
77   Иначе
79     Вызывает FormatPermutationParameter<TDimension>(InShaderPermutationDomain.template Get<TDimension>(), OutString, bFullNames, TEXT(" -> "))
82 Иначе
84   Если (!OutString.IsEmpty())
86     Вызывает OutString.AppendChar(TEXT(','))
88   Вызывает FormatPermutationParameter<TDimension>(InShaderPermutationDomain.template Get<TDimension>(), OutString, bFullNames, TEXT(" -> "))
91 Вызывает FormatPermutationDomain(InShaderPermutationDomain.GetTail(), OutString, bFullNames, Prefix)
```

<a id="sym-1527063"></a>

## UE::ShaderPermutationUtils::FormatPermutationParameter

Source/Runtime/RenderCore/Public/ShaderPermutationUtils.h, строка 95 · function

```
void UE::ShaderPermutationUtils::FormatPermutationParameter(const typename TDimension::Type & E,FString & OutString,bool bFullNames,const TCHAR * Prefix)
```

AST · строки 95–134

```
97 Если (TDimension::IsMultiDimensional)
99   Вызывает FormatPermutationDomain(E, OutString, bFullNames, Prefix)
101 Иначе
101   Если (std::is_base_of_v<FShaderPermutationBool<SHADER_SPECIALIZATION>, TDimension>)
103     Если (bFullNames)
105       Вызывает OutString.Appendf(TEXT("%s (%s) *spec*"), TDimension::DefineName, !FShaderPermutationBool<SHADER_SPECIALIZATION>::ToDefineValue(E) ? TEXT("false") : TEXT("true"))
107     Иначе
109       Вызывает OutString.Appendf(TEXT("%d"), static_cast<int32>(FShaderPermutationBool<SHADER_SPECIALIZATION>::ToDefineValue(E)))
112   Иначе
112     Если (std::is_base_of_v<FShaderPermutationBool<SHADER_PERMUTATION>, TDimension>)
114       Если (bFullNames)
116         Вызывает OutString.Appendf(TEXT("%s (%s)"), TDimension::DefineName, !FShaderPermutationBool<SHADER_PERMUTATION>::ToDefineValue(E) ? TEXT("false") : TEXT("true"))
118       Иначе
120         Вызывает OutString.Appendf(TEXT("%d"), static_cast<int32>(FShaderPermutationBool<SHADER_PERMUTATION>::ToDefineValue(E)))
123     Иначе
125       Если (bFullNames)
127         Вызывает OutString.Appendf(TEXT("%s (%d)%s"), TDimension::DefineName, static_cast<int32>(TDimension::ToDefineValue(E)), TDimension::IsSpecialization ? TEXT(" *spec*") : TEXT(""))
129       Иначе
131         Вызывает OutString.Appendf(TEXT("%d"), static_cast<int32>(TDimension::ToDefineValue(E)))
```

<a id="sym-1527064"></a>

## UE::ShaderPermutationUtils::DoesDimensionContainValue

Source/Runtime/RenderCore/Public/ShaderPermutationUtils.h, строка 137 · function

```
bool UE::ShaderPermutationUtils::DoesDimensionContainValue(const typename DimensionType::Type & Value)
```

AST · строки 137–147

```
139 Цикл — for (int32 PermutationId = 0; PermutationId < DimensionType::PermutationCount; ++PermutationId)
141   Если (Value == DimensionType::FromDimensionValueId(PermutationId))
143     Возвращает true
146 Возвращает false
```

<a id="sym-1527065"></a>

## UE::ShaderPermutationUtils::ConvertToUnspecializedId

Source/Runtime/RenderCore/Public/ShaderPermutationUtils.h, строка 150 · function

```
int32 UE::ShaderPermutationUtils::ConvertToUnspecializedId(const EShaderPlatform Platform,const DomainType & PermutationVector)
```

AST · строки 150–160

```
152 Если (FDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants(Platform))
154   Возвращает DomainType::ToDimensionUnspecializedId(PermutationVector)
156 Иначе
158   Возвращает DomainType::ToDimensionValueId(PermutationVector)
```

<a id="sym-1527066"></a>

## FShaderPipelineCache::Initialize

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 86 · prototype

```
void FShaderPipelineCache::Initialize(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522582)

Комментарий исходника

```
Initializes the shader pipeline cache for the desired platform, called by the engine.
The shader platform is used only to load the initial pipeline cache and can be changed by closing & reopening the cache if necessary.
```

<a id="sym-1527067"></a>

## FShaderPipelineCache::Shutdown

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 88 · prototype

```
void FShaderPipelineCache::Shutdown()
```

Комментарий исходника

```
Terminates the shader pipeline cache, called by the engine.
```

<a id="sym-1527068"></a>

## FShaderPipelineCache::PauseBatching

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 91 · prototype

```
void FShaderPipelineCache::PauseBatching()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522584)

Комментарий исходника

```
Pauses precompilation.
```

<a id="sym-1527069"></a>

## FShaderPipelineCache::SetBatchMode

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 101 · prototype

```
void FShaderPipelineCache::SetBatchMode(BatchMode Mode)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522586)

Комментарий исходника

```
Sets the precompilation batching mode.
```

<a id="sym-1527070"></a>

## FShaderPipelineCache::ResumeBatching

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 104 · prototype

```
void FShaderPipelineCache::ResumeBatching()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522587)

Комментарий исходника

```
Resumes precompilation batching.
```

<a id="sym-1527071"></a>

## FShaderPipelineCache::IsPrecompiling

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 107 · prototype

```
bool FShaderPipelineCache::IsPrecompiling()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522615)

Комментарий исходника

```
true if pipeline cache(s) are precompiling.
```

<a id="sym-1527072"></a>

## FShaderPipelineCache::NumPrecompilesRemaining

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 111 · prototype

```
uint32 FShaderPipelineCache::NumPrecompilesRemaining()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522588)

Комментарий исходника

```
Returns the number of pipelines waiting for precompilation of the current PSOFC task. 
if there are multiple PSOFCs pending this will return a minimum value of 1. It may increase as subsequent caches are processed.
```

<a id="sym-1527073"></a>

## FShaderPipelineCache::OpenPipelineFileCache

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 114 · prototype

```
bool FShaderPipelineCache::OpenPipelineFileCache(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522589)

Комментарий исходника

```
Opens the shader pipeline cache file with either the LastOpened setting if available, or the project name otherwise
```

<a id="sym-1527074"></a>

## FShaderPipelineCache::OpenUserPipelineFileCache

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 117 · prototype

```
bool FShaderPipelineCache::OpenUserPipelineFileCache(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522590)

Комментарий исходника

```
Opens the user pipeline cache file with either the LastOpened setting if available, or the project name otherwise
```

<a id="sym-1527075"></a>

## FShaderPipelineCache::SavePipelineFileCache

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 120 · prototype

```
bool FShaderPipelineCache::SavePipelineFileCache(FPipelineFileCacheManager::SaveMode Mode)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522592)

Комментарий исходника

```
Saves the current shader pipeline cache to disk using one of the defined save modes, Fast uses an incremental approach whereas Slow will consolidate all data into the file.
```

<a id="sym-1527076"></a>

## FShaderPipelineCache::CloseUserPipelineFileCache

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 123 · prototype

```
void FShaderPipelineCache::CloseUserPipelineFileCache()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522593)

Комментарий исходника

```
Closes the existing pipeline cache, allowing it to be reopened with a different file and/or shader platform. Will implicitly invoke a Fast Save.
```

<a id="sym-1527077"></a>

## FShaderPipelineCache::GetGameVersionForPSOFileCache

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 125 · prototype

```
int32 FShaderPipelineCache::GetGameVersionForPSOFileCache()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522579)

<a id="sym-1527078"></a>

## FShaderPipelineCache::SetGameUsageMaskWithComparison

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 131 · prototype

```
bool FShaderPipelineCache::SetGameUsageMaskWithComparison(uint64 Mask,FPSOMaskComparisonFn InComparisonFnPtr)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522580)

Комментарий исходника

```
Set the current PSO Game Usage Mask and comparsion function .  Returns true if this mask is different from the old mask or false if not or the cache system is disabled or if the mask feature is disabled
Any new PSO's found will be logged with this value or existing PSO should have their masks updated.  See FPipelineFileCacheManager for more details.
```

<a id="sym-1527079"></a>

## FShaderPipelineCache::IsBatchingPaused

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 133 · prototype

```
bool FShaderPipelineCache::IsBatchingPaused()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522585)

<a id="sym-1527080"></a>

## FShaderPipelineCache::FShaderPipelineCache

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 135 · prototype

```
FShaderPipelineCache::FShaderPipelineCache(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522608)

<a id="sym-1527081"></a>

## FShaderPipelineCache::~FShaderPipelineCache

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 136 · prototype

```
FShaderPipelineCache::~FShaderPipelineCache()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522610)

<a id="sym-1527082"></a>

## FShaderPipelineCache::IsTickable

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 138 · prototype

```
bool FShaderPipelineCache::IsTickable() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522617)

<a id="sym-1527083"></a>

## FShaderPipelineCache::Tick

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 140 · prototype

```
void FShaderPipelineCache::Tick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522618)

<a id="sym-1527084"></a>

## FShaderPipelineCache::Tick

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 143 · prototype

```
void FShaderPipelineCache::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522619)

<a id="sym-1527085"></a>

## FShaderPipelineCache::NeedsRenderingResumedForRenderingThreadTick

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 145 · prototype

```
bool FShaderPipelineCache::NeedsRenderingResumedForRenderingThreadTick() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522621)

<a id="sym-1527086"></a>

## FShaderPipelineCache::GetStatId

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 147 · prototype

```
TStatId FShaderPipelineCache::GetStatId() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522622)

<a id="sym-1527087"></a>

## FShaderPipelineCache::ShaderLibraryStateChanged

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 157 · prototype

```
void FShaderPipelineCache::ShaderLibraryStateChanged(ELibraryState State,EShaderPlatform Platform,FString const & Name,int32 ComponentID)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522594)

Комментарий исходника

```
Called by FShaderCodeLibrary to notify us that the shader code library state changed and shader availability will need to be re-evaluated
```

<a id="sym-1527088"></a>

## FShaderPipelineCache::FShaderCachePrecompileContext::FShaderCachePrecompileContext

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 165 · prototype

```
FShaderPipelineCache::FShaderCachePrecompileContext::FShaderCachePrecompileContext()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527089"></a>

## FShaderPipelineCache::FShaderCachePrecompileContext::FShaderCachePrecompileContext

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 166 · function

```
FShaderPipelineCache::FShaderCachePrecompileContext::FShaderCachePrecompileContext(const FString & CacheNameIn)
```

AST · строки 166–166

```
166 Инициализирует — : CacheName(CacheNameIn)
166 Пустое тело функции.
```

<a id="sym-1527090"></a>

## FShaderPipelineCache::FShaderCachePrecompileContext::GetCacheName

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 168 · function

```
const FString & FShaderPipelineCache::FShaderCachePrecompileContext::GetCacheName() const
```

Границы Ctags · строки 168–168

```
168 Возвращает CacheName
```

<a id="sym-1527091"></a>

## FShaderPipelineCache::FShaderCachePrecompileContext::SetPrecompilationIsSlowTask

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 169 · function

```
void FShaderPipelineCache::FShaderCachePrecompileContext::SetPrecompilationIsSlowTask()
```

Выполняет присваивание bSlowPrecompileTask из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–169

```
169 Записывает в bSlowPrecompileTask значение true
```

<a id="sym-1527092"></a>

## FShaderPipelineCache::FShaderCachePrecompileContext::IsPrecompilationSlowTask

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 170 · function

```
bool FShaderPipelineCache::FShaderCachePrecompileContext::IsPrecompilationSlowTask() const
```

AST · строки 170–170

```
170 Возвращает bSlowPrecompileTask
```

<a id="sym-1527093"></a>

## FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 176 · prototype

```
FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_ThreeParams(FShaderCachePreOpenDelegate,FString const &,EShaderPlatform,bool &)
```

Явное объявление · строки 176–176

```
Объявляет многоадресный делегат. Аргументы объявления — (FShaderCachePreOpenDelegate,FString const &,EShaderPlatform,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1527094"></a>

## FShaderPipelineCache::GetCachePreOpenDelegate

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 181 · function

```
FShaderCachePreOpenDelegate & FShaderPipelineCache::GetCachePreOpenDelegate()
```

Границы Ctags · строки 181–181

```
181 Возвращает OnCachePreOpen
```

<a id="sym-1527095"></a>

## FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_FiveParams

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 186 · prototype

```
FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_FiveParams(FShaderCacheOpenedDelegate,FString const &,EShaderPlatform,uint32,const FGuid &,FShaderCachePrecompileContext &)
```

Явное объявление · строки 186–186

```
Объявляет многоадресный делегат. Аргументы объявления — (FShaderCacheOpenedDelegate,FString const &,EShaderPlatform,uint32,const FGuid &,FShaderCachePrecompileContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1527096"></a>

## FShaderPipelineCache::GetCacheOpenedDelegate

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 191 · function

```
FShaderCacheOpenedDelegate & FShaderPipelineCache::GetCacheOpenedDelegate()
```

Границы Ctags · строки 191–191

```
191 Возвращает OnCachedOpened
```

<a id="sym-1527097"></a>

## FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 196 · prototype

```
FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_TwoParams(FShaderCacheClosedDelegate,FString const &,EShaderPlatform)
```

Явное объявление · строки 196–196

```
Объявляет многоадресный делегат. Аргументы объявления — (FShaderCacheClosedDelegate,FString const &,EShaderPlatform). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1527098"></a>

## FShaderPipelineCache::GetCacheClosedDelegate

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 201 · function

```
FShaderCacheClosedDelegate & FShaderPipelineCache::GetCacheClosedDelegate()
```

Границы Ctags · строки 201–201

```
201 Возвращает OnCachedClosed
```

<a id="sym-1527099"></a>

## FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 206 · prototype

```
FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_TwoParams(FShaderPrecompilationBeginDelegate,uint32,const FShaderCachePrecompileContext &)
```

Явное объявление · строки 206–206

```
Объявляет многоадресный делегат. Аргументы объявления — (FShaderPrecompilationBeginDelegate,uint32,const FShaderCachePrecompileContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1527100"></a>

## FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 211 · prototype

```
FShaderPipelineCache::DECLARE_MULTICAST_DELEGATE_ThreeParams(FShaderPrecompilationCompleteDelegate,uint32,double,const FShaderCachePrecompileContext &)
```

Явное объявление · строки 211–211

```
Объявляет многоадресный делегат. Аргументы объявления — (FShaderPrecompilationCompleteDelegate,uint32,double,const FShaderCachePrecompileContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1527101"></a>

## FShaderPipelineCache::GetPrecompilationBeginDelegate

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 216 · function

```
FShaderPrecompilationBeginDelegate & FShaderPipelineCache::GetPrecompilationBeginDelegate()
```

Границы Ctags · строки 216–216

```
216 Возвращает OnPrecompilationBegin
```

<a id="sym-1527102"></a>

## FShaderPipelineCache::GetPrecompilationCompleteDelegate

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 221 · function

```
FShaderPrecompilationCompleteDelegate & FShaderPipelineCache::GetPrecompilationCompleteDelegate()
```

Границы Ctags · строки 221–221

```
221 Возвращает OnPrecompilationComplete
```

<a id="sym-1527103"></a>

## FShaderPipelineCache::Get

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 224 · function

```
FShaderPipelineCache * FShaderPipelineCache::Get()
```

AST · строки 224–224

```
224 Возвращает ShaderPipelineCache
```

<a id="sym-1527104"></a>

## FShaderPipelineCache::OpenPipelineFileCacheInternal

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 226 · prototype

```
bool FShaderPipelineCache::OpenPipelineFileCacheInternal(bool bUserCache,const FString & PSOCacheKey,const FString & CacheName,EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522591)

<a id="sym-1527105"></a>

## FShaderPipelineCache::BeginNextPrecompileCacheTask

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 228 · prototype

```
void FShaderPipelineCache::BeginNextPrecompileCacheTask()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522611)

<a id="sym-1527106"></a>

## FShaderPipelineCache::BeginNextPrecompileCacheTaskInternal

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 229 · prototype

```
void FShaderPipelineCache::BeginNextPrecompileCacheTaskInternal()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522616)

<a id="sym-1527107"></a>

## FShaderPipelineCache::ReadyForAutoSave

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 230 · prototype

```
bool FShaderPipelineCache::ReadyForAutoSave() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522609)

<a id="sym-1527108"></a>

## FShaderPipelineCache::ClearPendingPrecompileTaskQueue

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 232 · prototype

```
void FShaderPipelineCache::ClearPendingPrecompileTaskQueue()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522613)

<a id="sym-1527109"></a>

## FShaderPipelineCache::EnqueuePendingPrecompileTask

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 233 · prototype

```
void FShaderPipelineCache::EnqueuePendingPrecompileTask(const FString & PSOCacheKey)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522614)

<a id="sym-1527110"></a>

## FShaderPipelineCache::ApplyNewUsageMaskToAllTasks

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 234 · prototype

```
int FShaderPipelineCache::ApplyNewUsageMaskToAllTasks(uint64 Mask)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522581)

<a id="sym-1527111"></a>

## FShaderPipelineCache::GetOrCreateBlendState

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 236 · prototype

```
FRHIBlendState * FShaderPipelineCache::GetOrCreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522629)

<a id="sym-1527112"></a>

## FShaderPipelineCache::GetOrCreateRasterizerState

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 237 · prototype

```
FRHIRasterizerState * FShaderPipelineCache::GetOrCreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522630)

<a id="sym-1527113"></a>

## FShaderPipelineCache::GetOrCreateDepthStencilState

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 238 · prototype

```
FRHIDepthStencilState * FShaderPipelineCache::GetOrCreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522631)

<a id="sym-1527114"></a>

## FShaderPipelineCache::GetTask

Source/Runtime/RenderCore/Public/ShaderPipelineCache.h, строка 266 · function

```
class:FShaderPipelineCacheTask * FShaderPipelineCache::GetTask(const FString & Name)
```

AST · строки 266–269

```
267 Объявляет — TUniquePtr<class FShaderPipelineCacheTask>* CacheTask = FShaderPipelineCache::Get()->ShaderCacheTasks.Find(Name);
268 Возвращает CacheTask ? CacheTask->Get() : nullptr
```

<a id="sym-1527115"></a>

## GetEditorShaderPlatform

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 10 · prototype

```
EShaderPlatform GetEditorShaderPlatform(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521060)

<a id="sym-1527116"></a>

## FShaderPlatformCachedIniValue::FShaderPlatformCachedIniValue

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 15 · function

```
FShaderPlatformCachedIniValue::FShaderPlatformCachedIniValue(const TCHAR * InCVarName)
```

AST · строки 15–19

```
16 Инициализирует — : CVarName(InCVarName) , CVar(nullptr)
18 Пустое тело функции.
```

<a id="sym-1527117"></a>

## FShaderPlatformCachedIniValue::FShaderPlatformCachedIniValue

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 21 · function

```
FShaderPlatformCachedIniValue::FShaderPlatformCachedIniValue(IConsoleVariable * InCVar)
```

AST · строки 21–24

```
22 Инициализирует — : CVar(InCVar)
23 Пустое тело функции.
```

<a id="sym-1527118"></a>

## FShaderPlatformCachedIniValue::Get

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 26 · function

```
Type FShaderPlatformCachedIniValue::Get(EShaderPlatform ShaderPlatform)
```

AST · строки 26–74

```
28 Объявляет — Type Value{};
30 Объявляет — const EShaderPlatform ActualShaderPlatform = GetEditorShaderPlatform(ShaderPlatform);
32 Объявляет — FName IniPlatformName = ShaderPlatformToPlatformName(ActualShaderPlatform);
34 Если (CVar == nullptr)
36   Записывает в CVar значение IConsoleManager::Get().FindConsoleVariable(*CVarName)
42 Если (IniPlatformName == FPlatformProperties::IniPlatformName() || ActualShaderPlatform == GMaxRHIShaderPlatform)
44   Вызывает checkf(CVar != nullptr, TEXT("Failed to find CVar %s when getting current value for FShaderPlatformCachedIniValue"), *CVarName)
46   Вызывает CVar->GetValue(Value)
47   Возвращает Value
50 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
52   Если (CVar == nullptr)
55     Записывает в CVar значение IConsoleManager::Get().RegisterConsoleVariable(*CVarName, Type(), TEXT(""), ECVF_ReadOnly)
59   Объявляет — TSharedPtr<IConsoleVariable> OtherPlatformVar = CVar->GetPlatformValueVariable(IniPlatformName);
60   Вызывает ensureMsgf(OtherPlatformVar.IsValid(), TEXT("Failed to get another platform's version of a cvar (possible name: '%s'). It is probably an esoteric subclass that needs to implement GetPlatformValueVariable."), *CVarName)
61   Если (OtherPlatformVar.IsValid())
63     Вызывает OtherPlatformVar->GetValue(Value)
65   Иначе
68     Вызывает CVar->GetValue(Value)
70   Ветка препроцессора — #else
71     Вызывает checkf(IniPlatformName == FName(FPlatformProperties::IniPlatformName()), TEXT("FShaderPlatformCachedIniValue can only look up the current platform when ALLOW_OTHER_PLATFORM_CONFIG is false"))
73 Возвращает Value
```

<a id="sym-1527119"></a>

## FTargetPlatformCachedIniValue::FTargetPlatformCachedIniValue

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 97 · function

```
FTargetPlatformCachedIniValue::FTargetPlatformCachedIniValue(TCHAR const * InCVarName)
```

AST · строки 97–101

```
98 Инициализирует — : CVarName(InCVarName) , CVar(nullptr)
100 Пустое тело функции.
```

<a id="sym-1527120"></a>

## FTargetPlatformCachedIniValue::FTargetPlatformCachedIniValue

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 103 · function

```
FTargetPlatformCachedIniValue::FTargetPlatformCachedIniValue(IConsoleVariable * InCVar)
```

AST · строки 103–106

```
104 Инициализирует — : CVar(InCVar)
105 Пустое тело функции.
```

<a id="sym-1527121"></a>

## FTargetPlatformCachedIniValue::Get

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 109 · function

```
Type FTargetPlatformCachedIniValue::Get(EShaderPlatform ShaderPlatform)
```

AST · строки 109–116

```
111 Объявляет — const EShaderPlatform EditorShaderPlatform = GetEditorShaderPlatform(ShaderPlatform);
112 Объявляет — const FName IniPlatformName = ShaderPlatformToPlatformName(EditorShaderPlatform);
114 Объявляет — const bool bIsCurrentPlatform = IniPlatformName == FName(FPlatformProperties::IniPlatformName()) || EditorShaderPlatform == GMaxRHIShaderPlatform;
115 Возвращает GetByIniPlatformName(IniPlatformName, bIsCurrentPlatform)
```

<a id="sym-1527122"></a>

## FTargetPlatformCachedIniValue::Get

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 119 · function

```
Type FTargetPlatformCachedIniValue::Get(FName IniPlatformName)
```

AST · строки 119–123

```
121 Объявляет — const bool bIsCurrentPlatform = IniPlatformName == FName(FPlatformProperties::IniPlatformName());
122 Возвращает GetByIniPlatformName(IniPlatformName, bIsCurrentPlatform)
```

<a id="sym-1527123"></a>

## FTargetPlatformCachedIniValue::GetByIniPlatformName

Source/Runtime/RenderCore/Public/ShaderPlatformCachedIniValue.h, строка 126 · function

```
Type FTargetPlatformCachedIniValue::GetByIniPlatformName(FName IniPlatformName,bool bIsCurrentPlatform)
```

AST · строки 126–163

```
128 Объявляет — Type Value{};
130 Если (CVar == nullptr)
132   Записывает в CVar значение IConsoleManager::Get().FindConsoleVariable(*CVarName)
135 Если (bIsCurrentPlatform)
137   Вызывает checkf(CVar != nullptr, TEXT("Failed to find CVar %s when getting current value for FTargetPlatformCachedIniValue"), *CVarName)
138   Вызывает CVar->GetValue(Value)
139   Возвращает Value
142 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
143   Если (CVar == nullptr)
146     Записывает в CVar значение IConsoleManager::Get().RegisterConsoleVariable(*CVarName, Type(), TEXT(""), ECVF_ReadOnly)
149   Объявляет — TSharedPtr<IConsoleVariable> OtherPlatformVar = CVar->GetPlatformValueVariable(IniPlatformName);
150   Вызывает ensureMsgf(OtherPlatformVar.IsValid(), TEXT("Failed to get another platform's version of CVar '%s' for platform '%s'. The CVar subclass may need to implement GetPlatformValueVariable."), *CVarName, *IniPlatformName.ToString())
151   Если (OtherPlatformVar.IsValid())
153     Вызывает OtherPlatformVar->GetValue(Value)
155   Иначе
157     Вызывает CVar->GetValue(Value)
159   Ветка препроцессора — #else
160     Вызывает checkf(IniPlatformName == FName(FPlatformProperties::IniPlatformName()), TEXT("FTargetPlatformCachedIniValue can only look up the current platform when ALLOW_OTHER_PLATFORM_CONFIG is false"))
162 Возвращает Value
```

<a id="sym-1527124"></a>

## FShaderPlatformConfig::FPlatformConfig::GetSubstrateMaxClosuresPerPixel

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 37 · function

```
uint32 FShaderPlatformConfig::FPlatformConfig::GetSubstrateMaxClosuresPerPixel() const
```

AST · строки 37–40

```
39 Возвращает SubstrateMaxClosuresPerPixel
```

<a id="sym-1527125"></a>

## FShaderPlatformConfig::FPlatformConfig::GetBindlessConfiguration

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 42 · function

```
ERHIBindlessConfiguration FShaderPlatformConfig::FPlatformConfig::GetBindlessConfiguration() const
```

AST · строки 42–45

```
44 Возвращает BindlessConfiguration
```

<a id="sym-1527126"></a>

## FShaderPlatformConfig::FPlatformConfig::GetEnableNaniteBindlessShading

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 48 · function

```
bool FShaderPlatformConfig::FPlatformConfig::GetEnableNaniteBindlessShading() const
```

AST · строки 48–51

```
50 Возвращает bEnableNaniteBindlessShading
```

<a id="sym-1527127"></a>

## FShaderPlatformConfig::FPlatformConfig::GetEnableNaniteBindlessRasterization

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 54 · function

```
bool FShaderPlatformConfig::FPlatformConfig::GetEnableNaniteBindlessRasterization() const
```

AST · строки 54–57

```
56 Возвращает bEnableNaniteBindlessRasterization
```

<a id="sym-1527128"></a>

## FShaderPlatformConfig::FPlatformConfig::GetEnableNaniteBindlessPixelProgrammable

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 60 · function

```
bool FShaderPlatformConfig::FPlatformConfig::GetEnableNaniteBindlessPixelProgrammable() const
```

AST · строки 60–63

```
62 Возвращает bEnableNaniteBindlessPixelProgrammable
```

<a id="sym-1527129"></a>

## FShaderPlatformConfig::FPlatformConfig::IsValid

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 65 · function

```
bool FShaderPlatformConfig::FPlatformConfig::IsValid() const
```

AST · строки 65–68

```
67 Возвращает bValidShaderPlatform
```

<a id="sym-1527130"></a>

## FShaderPlatformConfig::FPlatformConfig::FPlatformConfig

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 85 · prototype

```
FShaderPlatformConfig::FPlatformConfig::FPlatformConfig()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522632)

<a id="sym-1527131"></a>

## FShaderPlatformConfig::FPlatformConfig::FPlatformConfig

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 86 · prototype

```
FShaderPlatformConfig::FPlatformConfig::FPlatformConfig(const FPlatformConfig &)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527132"></a>

## FShaderPlatformConfig::FPlatformConfig::SetDefaultValues

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 88 · prototype

```
void FShaderPlatformConfig::FPlatformConfig::SetDefaultValues()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522633)

<a id="sym-1527133"></a>

## FShaderPlatformConfig::FPlatformConfig::Initialize

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 90 · prototype

```
void FShaderPlatformConfig::FPlatformConfig::Initialize(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522637)

<a id="sym-1527134"></a>

## FShaderPlatformConfig::FPlatformConfig::InitializeProperties

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 91 · prototype

```
void FShaderPlatformConfig::FPlatformConfig::InitializeProperties(const FConfigSection & InConfigSection)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522635)

<a id="sym-1527135"></a>

## FShaderPlatformConfig::FPlatformConfig::InitializeForPreview

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 94 · prototype

```
void FShaderPlatformConfig::FPlatformConfig::InitializeForPreview(EShaderPlatform ShaderPlatform,const FPlatformConfig & RuntimeConfig)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522638)

<a id="sym-1527136"></a>

## FShaderPlatformConfig::FPlatformConfig::InitializePropertiesForPreview

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 95 · prototype

```
void FShaderPlatformConfig::FPlatformConfig::InitializePropertiesForPreview(const FPlatformConfig & RuntimeConfig)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522636)

<a id="sym-1527137"></a>

## FShaderPlatformConfig::GetSubstrateMaxClosuresPerPixel

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 102 · function

```
const uint32 FShaderPlatformConfig::GetSubstrateMaxClosuresPerPixel(const FStaticShaderPlatform Platform)
```

AST · строки 102–106

```
104 Вызывает check(IsValid(Platform))
105 Возвращает PlatformConfigs[Platform].GetSubstrateMaxClosuresPerPixel()
```

<a id="sym-1527138"></a>

## FShaderPlatformConfig::GetBindlessConfiguration

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 108 · function

```
const ERHIBindlessConfiguration FShaderPlatformConfig::GetBindlessConfiguration(const FStaticShaderPlatform Platform)
```

AST · строки 108–112

```
110 Вызывает check(IsValid(Platform))
111 Возвращает PlatformConfigs[Platform].GetBindlessConfiguration()
```

<a id="sym-1527139"></a>

## FShaderPlatformConfig::GetEnableNaniteBindlessShading

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 115 · function

```
const bool FShaderPlatformConfig::GetEnableNaniteBindlessShading(const FStaticShaderPlatform Platform)
```

AST · строки 115–119

```
117 Вызывает check(IsValid(Platform))
118 Возвращает PlatformConfigs[Platform].GetEnableNaniteBindlessShading()
```

<a id="sym-1527140"></a>

## FShaderPlatformConfig::GetEnableNaniteBindlessRasterization

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 122 · function

```
const bool FShaderPlatformConfig::GetEnableNaniteBindlessRasterization(const FStaticShaderPlatform Platform)
```

AST · строки 122–126

```
124 Вызывает check(IsValid(Platform))
125 Возвращает PlatformConfigs[Platform].GetEnableNaniteBindlessRasterization()
```

<a id="sym-1527141"></a>

## FShaderPlatformConfig::GetEnableNaniteBindlessPixelProgrammable

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 129 · function

```
const bool FShaderPlatformConfig::GetEnableNaniteBindlessPixelProgrammable(const FStaticShaderPlatform Platform)
```

AST · строки 129–133

```
131 Вызывает check(IsValid(Platform))
132 Возвращает PlatformConfigs[Platform].GetEnableNaniteBindlessPixelProgrammable()
```

<a id="sym-1527142"></a>

## FShaderPlatformConfig::IsValid

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 135 · function

```
const bool FShaderPlatformConfig::IsValid(const FStaticShaderPlatform Platform)
```

AST · строки 135–138

```
137 Возвращает PlatformConfigs[Platform].IsValid()
```

<a id="sym-1527143"></a>

## FShaderPlatformConfig::Initialize

Source/Runtime/RenderCore/Public/ShaderPlatformConfig.h, строка 140 · prototype

```
void FShaderPlatformConfig::Initialize()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522639)

<a id="sym-1527144"></a>

## GetShaderSourceDebugHashPrefix

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 16 · prototype

```
FShaderSource::FViewType GetShaderSourceDebugHashPrefix()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522642)

<a id="sym-1527145"></a>

## GetShaderSourceDebugHashPrefixWide

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 17 · prototype

```
FStringView GetShaderSourceDebugHashPrefixWide()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522643)

<a id="sym-1527146"></a>

## FShaderDiagnosticRemapper::Remap

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 26 · prototype

```
void FShaderDiagnosticRemapper::Remap(FShaderCompilerError & Diagnostic) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522644)

<a id="sym-1527147"></a>

## FShaderDiagnosticRemapper::AddSourceBlock

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 29 · function

```
void FShaderDiagnosticRemapper::AddSourceBlock(int32 OriginalLineNum,int32 StrippedLineNum)
```

AST · строки 29–32

```
31 Вызывает AddSourceBlock(OriginalLineNum, StrippedLineNum, FString())
```

<a id="sym-1527148"></a>

## FShaderDiagnosticRemapper::AddSourceBlock

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 33 · prototype

```
void FShaderDiagnosticRemapper::AddSourceBlock(int32 OriginalLineNum,int32 StrippedLineNum,FString && OriginalPath)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522645)

<a id="sym-1527149"></a>

## FShaderDiagnosticRemapper::AddStrippedLine

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 34 · prototype

```
void FShaderDiagnosticRemapper::AddStrippedLine(int32 StrippedLineNum,int32 Offset)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522646)

<a id="sym-1527150"></a>

## FShaderDiagnosticRemapper::Shrink

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 35 · prototype

```
void FShaderDiagnosticRemapper::Shrink()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522647)

<a id="sym-1527151"></a>

## FShaderDiagnosticRemapper::FRemapData::IsValid

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 42 · function

```
bool FShaderDiagnosticRemapper::FRemapData::IsValid()
```

Результат определяет оператор != для левого операнда LineNumber и правого операнда INDEX_NONE.

AST · строки 42–42

```
42 Возвращает LineNumber != INDEX_NONE
```

<a id="sym-1527152"></a>

## FShaderDiagnosticRemapper::GetRemapData

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 44 · prototype

```
FRemapData FShaderDiagnosticRemapper::GetRemapData(int32 StrippedLineNum) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522648)

<a id="sym-1527153"></a>

## FShaderPreprocessOutput::FShaderPreprocessOutput

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 66 · function

```
FShaderPreprocessOutput::FShaderPreprocessOutput()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-1527154"></a>

## FShaderPreprocessOutput::GetSourceView

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 70 · function

```
FShaderSource::FViewType FShaderPreprocessOutput::GetSourceView() const
```

Возвращает результат PreprocessedSource.GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает PreprocessedSource.GetView()
```

<a id="sym-1527155"></a>

## FShaderPreprocessOutput::GetSourceViewAnsi

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 75 · function

```
FAnsiStringView FShaderPreprocessOutput::GetSourceViewAnsi() const
```

Возвращает результат PreprocessedSource.GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает PreprocessedSource.GetView()
```

<a id="sym-1527156"></a>

## FShaderPreprocessOutput::GetSourceViewWide

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 80 · function

```
FStringView FShaderPreprocessOutput::GetSourceViewWide() const
```

AST · строки 80–87

```
82 Если (WideSource.IsEmpty())
84   Записывает в WideSource значение FString(PreprocessedSource.GetView())
86 Возвращает FStringView(WideSource)
```

<a id="sym-1527157"></a>

## FShaderPreprocessOutput::GetUnstrippedSourceView

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 89 · function

```
FStringView FShaderPreprocessOutput::GetUnstrippedSourceView() const
```

AST · строки 89–113

```
97 Если (OriginalPreprocessedSource.IsEmpty())
99   Если (WideSource.IsEmpty())
101     Записывает в WideSource значение FString(PreprocessedSource.GetView())
103   Возвращает FStringView(WideSource)
105 Иначе
107   Если (WideSourceUnstripped.IsEmpty())
109     Записывает в WideSourceUnstripped значение FString(OriginalPreprocessedSource.GetView())
111   Возвращает FStringView(WideSourceUnstripped)
```

<a id="sym-1527158"></a>

## FShaderPreprocessOutput::EditSource

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 115 · function

```
FShaderSource & FShaderPreprocessOutput::EditSource()
```

Границы Ctags · строки 115–118

```
117 Возвращает PreprocessedSource
```

<a id="sym-1527159"></a>

## FShaderPreprocessOutput::ForEachLine

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 120 · function

```
void FShaderPreprocessOutput::ForEachLine(TFunction<void (FAnsiStringView Line,int32 LineIndex)> Callback) const
```

AST · строки 120–135

```
122 Объявляет — FAnsiStringView Source = GetSourceViewAnsi();
123 Объявляет — int32 EndIndex = 0, LineIndex = 0, StartIndex = 0;
124 Цикл с условием — while (StartIndex < Source.Len())
126   Записывает в EndIndex значение Source.Find(ANSITEXTVIEW("\n"), StartIndex)
127   Если (EndIndex == INDEX_NONE)
129     Записывает в EndIndex значение Source.Len()
131   Объявляет — FAnsiStringView Line(Source.GetData() + StartIndex, EndIndex - StartIndex);
132   Записывает в StartIndex значение EndIndex + 1
133   Вызывает Callback(Line, LineIndex++)
```

<a id="sym-1527160"></a>

## FShaderPreprocessOutput::HasDirective

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 137 · function

```
bool FShaderPreprocessOutput::HasDirective(const FString & Directive) const
```

AST · строки 137–149

```
139 Объявляет — const int32 NumberOfDirectives = PragmaDirectives.Num();
140 Цикл — for (int32 i = 0; i < NumberOfDirectives; i++)
142   Объявляет — const FString& CurrentDirective = PragmaDirectives[i];
143   Если (CurrentDirective.Equals(Directive))
145     Возвращает true
148 Возвращает false
```

<a id="sym-1527161"></a>

## FShaderPreprocessOutput::VisitDirectives

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 151 · function

```
void FShaderPreprocessOutput::VisitDirectives(TFunction<void (const FString *)> Action) const
```

AST · строки 151–159

```
153 Объявляет — const int32 NumberOfDirectives = PragmaDirectives.Num();
154 Цикл — for (int32 i = 0; i < NumberOfDirectives; i++)
156   Объявляет — const FString& CurrentDirective = PragmaDirectives[i];
157   Вызывает Action(&CurrentDirective)
```

<a id="sym-1527162"></a>

## FShaderPreprocessOutput::VisitDirectivesWithPrefix

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 161 · function

```
void FShaderPreprocessOutput::VisitDirectivesWithPrefix(const TCHAR * Prefix,TFunction<void (const FString *)> Action) const
```

AST · строки 161–172

```
163 Объявляет — const int32 NumberOfDirectives = PragmaDirectives.Num();
164 Цикл — for (int32 i = 0; i < NumberOfDirectives; i++)
166   Объявляет — const FString& CurrentDirective = PragmaDirectives[i];
167   Если (CurrentDirective.StartsWith(Prefix))
169     Вызывает Action(&CurrentDirective)
```

<a id="sym-1527163"></a>

## FShaderPreprocessOutput::AddDirective

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 174 · function

```
void FShaderPreprocessOutput::AddDirective(FString && Directive)
```

Передаёт управление PragmaDirectives.Add с аргументами Directive. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает PragmaDirectives.Add(Directive)
```

<a id="sym-1527164"></a>

## FShaderPreprocessOutput::MoveDirectives

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 181 · function

```
void FShaderPreprocessOutput::MoveDirectives(TArray<FString> & OutDirectives)
```

AST · строки 181–187

```
183 Перебор — for (FString& Directive : PragmaDirectives)
185   Вызывает OutDirectives.Add(MoveTemp(Directive))
```

<a id="sym-1527165"></a>

## FShaderPreprocessOutput::IsSecondary

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 189 · function

```
bool FShaderPreprocessOutput::IsSecondary() const
```

AST · строки 189–192

```
191 Возвращает bIsSecondary
```

<a id="sym-1527166"></a>

## FShaderPreprocessOutput::GetSucceeded

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 194 · function

```
bool FShaderPreprocessOutput::GetSucceeded() const
```

AST · строки 194–197

```
196 Возвращает bSucceeded
```

<a id="sym-1527167"></a>

## FShaderPreprocessOutput::LogError

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 199 · function

```
void FShaderPreprocessOutput::LogError(FString && Message)
```

AST · строки 199–203

```
201 Объявляет — FShaderCompilerError& CompilerError = Errors.AddDefaulted_GetRef();
201 Операция — ;
202 Записывает в CompilerError.StrippedErrorMessage значение Message
```

<a id="sym-1527168"></a>

## FShaderPreprocessOutput::LogError

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 205 · function

```
void FShaderPreprocessOutput::LogError(FString && FilePath,FString && Message,FString && LineNumberStr)
```

AST · строки 205–211

```
207 Объявляет — FShaderCompilerError& CompilerError = Errors.AddDefaulted_GetRef();
208 Записывает в CompilerError.ErrorVirtualFilePath значение FilePath
209 Записывает в CompilerError.ErrorLineString значение LineNumberStr
210 Записывает в CompilerError.StrippedErrorMessage значение Message
```

<a id="sym-1527169"></a>

## FShaderPreprocessOutput::LogError

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 213 · function

```
void FShaderPreprocessOutput::LogError(FString && FilePath,FString && Message,int32 LineNumber)
```

AST · строки 213–217

```
215 Объявляет — FString LineNumberStr = LexToString(LineNumber);
216 Вызывает LogError(MoveTemp(FilePath), MoveTemp(Message), MoveTemp(LineNumberStr))
```

<a id="sym-1527170"></a>

## FShaderPreprocessOutput::EditErrors

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 219 · function

```
TArray<FShaderCompilerError> & FShaderPreprocessOutput::EditErrors()
```

Границы Ctags · строки 219–222

```
221 Возвращает Errors
```

<a id="sym-1527171"></a>

## FShaderPreprocessOutput::GetErrors

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 224 · function

```
TConstArrayView<FShaderCompilerError> FShaderPreprocessOutput::GetErrors() const
```

Возвращает результат MakeArrayView с аргументами Errors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает MakeArrayView(Errors)
```

<a id="sym-1527172"></a>

## FShaderPreprocessOutput::GetPreprocessTime

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 229 · function

```
double FShaderPreprocessOutput::GetPreprocessTime() const
```

AST · строки 229–232

```
231 Возвращает PreprocessTime
```

<a id="sym-1527173"></a>

## FShaderPreprocessOutput::EditDiagnosticDatas

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 234 · function

```
TArray<FShaderDiagnosticData> & FShaderPreprocessOutput::EditDiagnosticDatas()
```

Границы Ctags · строки 234–237

```
236 Возвращает ShaderDiagnosticDatas
```

<a id="sym-1527174"></a>

## FShaderPreprocessOutput::GetDiagnosticDatas

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 239 · function

```
const TArray<FShaderDiagnosticData> & FShaderPreprocessOutput::GetDiagnosticDatas() const
```

Границы Ctags · строки 239–242

```
241 Возвращает ShaderDiagnosticDatas
```

<a id="sym-1527175"></a>

## FShaderPreprocessOutput::GetCompressedSource

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 244 · function

```
FMemoryView FShaderPreprocessOutput::GetCompressedSource() const
```

Возвращает результат PreprocessedSource.GetCompressed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает PreprocessedSource.GetCompressed()
```

<a id="sym-1527176"></a>

## FShaderPreprocessOutput::StripCode

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 258 · prototype

```
void FShaderPreprocessOutput::StripCode(bool bCopyOriginalPreprocessdSource)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522653)

Комментарий исходника

```
Strips comments/whitespace/line directives from the preprocessed source, replacing the contents of PreprocessedSource
and saving the original source in the OriginalPreprocessedSource member
```

<a id="sym-1527177"></a>

## FShaderPreprocessOutput::CompressCode

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 260 · function

```
void FShaderPreprocessOutput::CompressCode()
```

AST · строки 260–264

```
262 Вызывает PreprocessedSource.Compress()
263 Вызывает OriginalPreprocessedSource.Compress()
```

<a id="sym-1527178"></a>

## FShaderPreprocessOutput::DecompressCode

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 266 · function

```
void FShaderPreprocessOutput::DecompressCode()
```

AST · строки 266–270

```
268 Вызывает PreprocessedSource.Decompress()
269 Вызывает OriginalPreprocessedSource.Decompress()
```

<a id="sym-1527179"></a>

## FShaderPreprocessOutput::RemapErrors

Source/Runtime/RenderCore/Public/ShaderPreprocessTypes.h, строка 272 · prototype

```
void FShaderPreprocessOutput::RemapErrors(FShaderCompilerOutput & Output) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522654)

<a id="sym-1527180"></a>

## FShaderSource::SetLen

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 22 · function

```
void FShaderSource::SetLen(int32 Num,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 22–29

```
24 Вызывает Source.SetNumUninitialized(Num + ShaderSourceSimdPadding, AllowShrinking)
25 Вызывает FMemory::Memzero(Source.GetData() + Num, sizeof(CharType) * ShaderSourceSimdPadding)
27 Вызывает SourceCompressed.Empty()
28 Записывает в DecompressedCharCount значение 0
```

<a id="sym-1527181"></a>

## FShaderSource::FShaderSource

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 41 · function

```
FShaderSource::FShaderSource()
```

Передаёт управление SetLen с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает SetLen(0)
```

<a id="sym-1527182"></a>

## FShaderSource::FShaderSource

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 48 · prototype

```
FShaderSource::FShaderSource(FViewType InSrc,int32 AdditionalSlack=0)
```

Комментарий исходника

```
Given a string view construct a shader source object containing the contents of that string.
Note that this will incur a memcpy of the string contents.
@param InSrc The source string to be copied
@param AdditionalSlack optional additional space to allocate; this is on top of the automatic padding.
```

<a id="sym-1527183"></a>

## FShaderSource::Set

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 56 · prototype

```
void FShaderSource::Set(FViewType InSrc,int32 AdditionalSlack=0)
```

Комментарий исходника

```
Set the given string as the contents of this shader source object. The inner allocation will grow to fit
the string contents as needed.
Note that this will incur a memcpy of the string contents.
@param InSrc The source string to be copied
@param AdditionalSlack optional additional space to allocate; this is on top of the automatic padding.
```

<a id="sym-1527184"></a>

## FShaderSource::EditCompressed

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 62 · function

```
TArray<uint8> & FShaderSource::EditCompressed()
```

Границы Ctags · строки 62–62

```
62 Возвращает SourceCompressed
```

<a id="sym-1527185"></a>

## FShaderSource::operator =

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 68 · prototype

```
FShaderSource & FShaderSource::operator =(FStringType && InSrc)
```

Комментарий исходника

```
Move assignment operator accepting a string object. This will append padding bytes to the existing string, as such it's
best if there's sufficient extra capacity in the string storage to avoid incurring a realloc-and-copy here.
@param InSrc The source string whose data this object will take ownership of.
```

<a id="sym-1527186"></a>

## FShaderSource::ShrinkToLen

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 74 · function

```
void FShaderSource::ShrinkToLen(int32 Num,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 74–78

```
76 Вызывает checkf(Num <= Len(), TEXT("Trying to shrink to %d characters but existing allocation is smaller (%d characters)"), Num, Len())
77 Вызывает SetLen(Num, AllowShrinking)
```

<a id="sym-1527187"></a>

## FShaderSource::GetView

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 83 · function

```
FViewType FShaderSource::GetView() const
```

AST · строки 83–87

```
85 Вызывает checkf(!IsCompressed(), TEXT("FShaderSource is compressed; must decompress prior to calling GetView"))
86 Возвращает { Source.GetData(), Len() }
```

<a id="sym-1527188"></a>

## FShaderSource::GetData

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 92 · function

```
CharType * FShaderSource::GetData()
```

AST · строки 92–96

```
94 Вызывает checkf(!IsCompressed(), TEXT("FShaderSource is compressed; must decompress prior to calling GetData"))
95 Возвращает Source.GetData()
```

<a id="sym-1527189"></a>

## FShaderSource::IsEmpty

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 101 · function

```
bool FShaderSource::IsEmpty() const
```

AST · строки 101–101

```
101 Возвращает Len() == 0
```

<a id="sym-1527190"></a>

## FShaderSource::Len

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 106 · function

```
int32 FShaderSource::Len() const
```

AST с фрагментами · строки 106–110

```
108 Вызывает checkf(!IsCompressed(), TEXT("Len should not be called on compressed FShaderSource."))
109 Возвращает Source.Num() - ShaderSourceSimdPadding
```

<a id="sym-1527191"></a>

## FShaderSource::IsCompressed

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 112 · function

```
bool FShaderSource::IsCompressed() const
```

Результат определяет оператор != для левого операнда DecompressedCharCount и правого операнда 0.

AST · строки 112–115

```
114 Возвращает DecompressedCharCount != 0
```

<a id="sym-1527192"></a>

## FShaderSource::GetDecompressedSize

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 117 · function

```
int32 FShaderSource::GetDecompressedSize() const
```

AST · строки 117–120

```
119 Возвращает DecompressedCharCount * sizeof(FShaderSource::CharType)
```

<a id="sym-1527193"></a>

## FShaderSource::Compress

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 128 · prototype

```
void FShaderSource::Compress()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522709)

<a id="sym-1527194"></a>

## FShaderSource::Decompress

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 129 · prototype

```
void FShaderSource::Decompress()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522710)

<a id="sym-1527195"></a>

## FShaderSource::GetCompressed

Source/Runtime/RenderCore/Public/ShaderSource.h, строка 131 · function

```
FMemoryView FShaderSource::GetCompressed() const
```

AST · строки 131–135

```
133 Вызывает checkf(IsCompressed(), TEXT("Requesting compressed shader source but source has not been compressed"))
134 Возвращает FMemoryView(SourceCompressed.GetData(), (uint64)SourceCompressed.Num())
```

<a id="sym-1527196"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::IsInitialized

Source/Runtime/RenderCore/Public/ShaderStableKeyDebugInfoReader.h, строка 26 · function

```
bool UE::ShaderUtils::FShaderStableKeyDebugInfoReader::IsInitialized() const
```

AST · строки 26–26

```
26 Возвращает !ShaderHashesToSource.IsEmpty()
```

<a id="sym-1527197"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::Initialize

Source/Runtime/RenderCore/Public/ShaderStableKeyDebugInfoReader.h, строка 29 · prototype

```
bool UE::ShaderUtils::FShaderStableKeyDebugInfoReader::Initialize(const FString & ShaderStableKeyFile)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522712)

Комментарий исходника

```
Initializes the class with a pointer to directory holding SHK files
```

<a id="sym-1527198"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::GetShaderStableNameOptions

Source/Runtime/RenderCore/Public/ShaderStableKeyDebugInfoReader.h, строка 32 · prototype

```
FString UE::ShaderUtils::FShaderStableKeyDebugInfoReader::GetShaderStableNameOptions(const FShaderHash & ShaderHash,int32 MaxOptionsToInclude=16)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522713)

Комментарий исходника

```
Returns a string describing a shader. Because of shader deduplication there can be several multiple (thousands) possible options
```

<a id="sym-1527199"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::GetPSOStableNameOptions

Source/Runtime/RenderCore/Public/ShaderStableKeyDebugInfoReader.h, строка 35 · prototype

```
FString UE::ShaderUtils::FShaderStableKeyDebugInfoReader::GetPSOStableNameOptions(const FGraphicsPipelineStateInitializer & Initializer,int32 MaxOptionsToInclude=16)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522714)

Комментарий исходника

```
Returns a string describing a PSO (shaders only). Because of shader deduplication there can be several multiple (thousands) possible options.
```

<a id="sym-1527200"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::DumpPSOToLogIfConfigured

Source/Runtime/RenderCore/Public/ShaderStableKeyDebugInfoReader.h, строка 38 · prototype

```
void UE::ShaderUtils::FShaderStableKeyDebugInfoReader::DumpPSOToLogIfConfigured(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522715)

Комментарий исходника

```
Prints a pipeline info to log if configured to do so.
```

<a id="sym-1527201"></a>

## FGlobalBoundShaderStateResource::GetGlobalBoundShaderStateList

Source/Runtime/RenderCore/Public/StaticBoundShaderState.h, строка 28 · prototype

```
TLinkedList<FGlobalBoundShaderStateResource * > * & FGlobalBoundShaderStateResource::GetGlobalBoundShaderStateList()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522716)

Комментарий исходника

```
@return The list of global bound shader states.
```

<a id="sym-1527202"></a>

## FGlobalBoundShaderStateResource::FGlobalBoundShaderStateResource

Source/Runtime/RenderCore/Public/StaticBoundShaderState.h, строка 31 · prototype

```
FGlobalBoundShaderStateResource::FGlobalBoundShaderStateResource()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522717)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1527203"></a>

## FGlobalBoundShaderStateResource::~FGlobalBoundShaderStateResource

Source/Runtime/RenderCore/Public/StaticBoundShaderState.h, строка 34 · prototype

```
FGlobalBoundShaderStateResource::~FGlobalBoundShaderStateResource()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522719)

Комментарий исходника

```
Destructor.
```

<a id="sym-1527204"></a>

## FGlobalBoundShaderStateResource::ReleaseRHI

Source/Runtime/RenderCore/Public/StaticBoundShaderState.h, строка 45 · prototype

```
void FGlobalBoundShaderStateResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522720)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1527205"></a>

## FGlobalBoundShaderStateWorkArea::FGlobalBoundShaderStateWorkArea

Source/Runtime/RenderCore/Public/StaticBoundShaderState.h, строка 71 · function

```
FGlobalBoundShaderStateWorkArea::FGlobalBoundShaderStateWorkArea()
```

AST · строки 71–74

```
72 Инициализирует — : BSS(nullptr)
73 Пустое тело функции.
```

<a id="sym-1527206"></a>

## FGlobalBoundShaderState::Get

Source/Runtime/RenderCore/Public/StaticBoundShaderState.h, строка 81 · function

```
FGlobalBoundShaderStateWorkArea * FGlobalBoundShaderState::Get(ERHIFeatureLevel::Type InFeatureLevel)
```

Возвращает результат индексирования WorkAreas значением InFeatureLevel. Проверка допустимости индекса внутри оператора [] зависит от типа WorkAreas.

AST · строки 81–81

```
81 Возвращает WorkAreas[InFeatureLevel]
```

<a id="sym-1527207"></a>

## FGlobalBoundShaderState::GetPtr

Source/Runtime/RenderCore/Public/StaticBoundShaderState.h, строка 82 · function

```
FGlobalBoundShaderStateWorkArea ** FGlobalBoundShaderState::GetPtr(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 82–82

```
82 Возвращает &WorkAreas[InFeatureLevel]
```

<a id="sym-1527208"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects

Source/Runtime/RenderCore/Public/StereoRenderUtils.h, строка 24 · prototype

```
UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522721)

Комментарий исходника

```
Determines the stereo aspects of the shader pipeline based on the input shader platform
@param Platform	Target shader platform used to determine stereo shader variant
```

<a id="sym-1527209"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects

Source/Runtime/RenderCore/Public/StereoRenderUtils.h, строка 29 · prototype

```
UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522722)

Комментарий исходника

```
Default empty constructor for object in FSceneView. Do not use!
```

<a id="sym-1527210"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects

Source/Runtime/RenderCore/Public/StereoRenderUtils.h, строка 34 · prototype

```
UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects(const FStereoShaderAspects & Copy)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522723)

Комментарий исходника

```
Default copy constructor. Do not use!
```

<a id="sym-1527211"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::IsSinglePassStereoEnabled

Source/Runtime/RenderCore/Public/StereoRenderUtils.h, строка 39 · function

```
bool UE::StereoRenderUtils::FStereoShaderAspects::IsSinglePassStereoEnabled() const
```

AST · строки 39–39

```
39 Возвращает bInstancedStereoEnabled || bMobileMultiViewEnabled
```

<a id="sym-1527212"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::IsInstancedStereoEnabled

Source/Runtime/RenderCore/Public/StereoRenderUtils.h, строка 45 · function

```
bool UE::StereoRenderUtils::FStereoShaderAspects::IsInstancedStereoEnabled() const
```

AST · строки 45–45

```
45 Возвращает bInstancedStereoEnabled
```

<a id="sym-1527213"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::IsMobileMultiViewEnabled

Source/Runtime/RenderCore/Public/StereoRenderUtils.h, строка 52 · function

```
bool UE::StereoRenderUtils::FStereoShaderAspects::IsMobileMultiViewEnabled() const
```

AST · строки 52–52

```
52 Возвращает bMobileMultiViewEnabled
```

<a id="sym-1527214"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::IsInstancedMultiViewportEnabled

Source/Runtime/RenderCore/Public/StereoRenderUtils.h, строка 59 · prototype

```
bool UE::StereoRenderUtils::FStereoShaderAspects::IsInstancedMultiViewportEnabled() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522724)

Комментарий исходника

```
Whether multiviewport rendering is enabled - i.e. using ViewportIndex to index into viewport.
Relies on instanced stereo rendering being enabled.
```

<a id="sym-1527215"></a>

## UE::StereoRenderUtils::LogISRInit

Source/Runtime/RenderCore/Public/StereoRenderUtils.h, строка 75 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::StereoRenderUtils::LogISRInit(const UE::StereoRenderUtils::FStereoShaderAspects & Aspects)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522725)

<a id="sym-1527216"></a>

## FTickableObjectRenderThread::FRenderingThreadTickableObjectsArray::~FRenderingThreadTickableObjectsArray

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 21 · function

```
FTickableObjectRenderThread::FRenderingThreadTickableObjectsArray::~FRenderingThreadTickableObjectsArray()
```

AST · строки 21–33

```
24 Объявляет — int32 MaxIterations = Num();
25 Цикл с условием — while(Num() > 0 && MaxIterations-- > 0)
27   Объявляет — FTickableObjectRenderThread* Object = Top();
28   Вызывает check(Object)
29   Вызывает Object->Unregister()
32 Вызывает check(Num() == 0)
```

<a id="sym-1527217"></a>

## FTickableObjectRenderThread::FTickableObjectRenderThread

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 44 · function

```
FTickableObjectRenderThread::FTickableObjectRenderThread(bool bRegisterImmediately=true,bool bInHighFrequency=false)
```

AST · строки 44–51

```
45 Инициализирует — : bHighFrequency(bInHighFrequency)
47 Если (bRegisterImmediately)
49   Вызывает Register()
```

<a id="sym-1527218"></a>

## FTickableObjectRenderThread::~FTickableObjectRenderThread

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 56 · function

```
FTickableObjectRenderThread::~FTickableObjectRenderThread()
```

Передаёт управление Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Unregister()
```

<a id="sym-1527219"></a>

## FTickableObjectRenderThread::Unregister

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 61 · function

```
void FTickableObjectRenderThread::Unregister()
```

AST · строки 61–74

```
63 Если (bRegistered)
66   Вызывает checkf(IsInRenderingThread(), TEXT("Game thread attempted to unregister an object in the RenderingThreadTickableObjects array."))
68   Объявляет — FRenderingThreadTickableObjectsArray& TickableObjectArray = bHighFrequency ? RenderingThreadHighFrequencyTickableObjects : RenderingThreadTickableObjects;
69   Объявляет — const int32 Pos = TickableObjectArray.Find(this);
70   Вызывает check(Pos!=INDEX_NONE)
71   Вызывает TickableObjectArray.RemoveAt(Pos)
72   Записывает в bRegistered значение false
```

<a id="sym-1527220"></a>

## FTickableObjectRenderThread::Register

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 79 · function

```
void FTickableObjectRenderThread::Register()
```

AST · строки 79–95

```
82 Вызывает checkf(IsInRenderingThread(), TEXT("Game thread attempted to register an object in the RenderingThreadTickableObjects array."))
83 Вызывает check(!RenderingThreadTickableObjects.Contains(this))
84 Вызывает check(!RenderingThreadHighFrequencyTickableObjects.Contains(this))
85 Вызывает check(!bRegistered)
86 Если (bHighFrequency)
88   Вызывает RenderingThreadHighFrequencyTickableObjects.Add(this)
90 Иначе
92   Вызывает RenderingThreadTickableObjects.Add(this)
94 Записывает в bRegistered значение true
```

<a id="sym-1527221"></a>

## FTickableObjectRenderThread::Register

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 98 · function

```
void FTickableObjectRenderThread::Register(bool bIsRenderingThreadObject)
```

Передаёт управление Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Register()
```

<a id="sym-1527222"></a>

## FTickableObjectRenderThread::Tick

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 109 · prototype

```
void FTickableObjectRenderThread::Tick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527223"></a>

## FTickableObjectRenderThread::GetStatId

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 112 · prototype

```
TStatId FTickableObjectRenderThread::GetStatId() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527224"></a>

## FTickableObjectRenderThread::IsTickable

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 122 · prototype

```
bool FTickableObjectRenderThread::IsTickable() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527225"></a>

## FTickableObjectRenderThread::NeedsRenderingResumedForRenderingThreadTick

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 130 · function

```
bool FTickableObjectRenderThread::NeedsRenderingResumedForRenderingThreadTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-1527226"></a>

## TickRenderingTickables

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 140 · prototype

```
void TickRenderingTickables(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522727)

<a id="sym-1527227"></a>

## TickRenderingTickables

Source/Runtime/RenderCore/Public/TickableObjectRenderThread.h, строка 143 · prototype

```
void TickRenderingTickables()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522728)

<a id="sym-1527228"></a>

## MemsetResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 50 · prototype

```
void MemsetResource(FRHICommandList & RHICmdList,const ResourceType & DstBuffer,const FMemsetResourceParams & Params)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522794)

<a id="sym-1527229"></a>

## MemcpyResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 53 · prototype

```
void MemcpyResource(FRHICommandList & RHICmdList,const ResourceType & DstBuffer,const ResourceType & SrcBuffer,const FMemcpyResourceParams & Params,bool bAlreadyInUAVOverlap=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522795)

<a id="sym-1527230"></a>

## ResizeResourceSOAIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 55 · prototype

```
bool ResizeResourceSOAIfNeeded(FRHICommandList & RHICmdList,FRWBufferStructured & Texture,const FResizeResourceSOAParams & Params,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522799)

<a id="sym-1527231"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 58 · prototype

```
bool ResizeResourceIfNeeded(FRHICommandList & RHICmdList,ResourceType & Buffer,uint32 NumBytes,const TCHAR * DebugName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1527232"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 60 · prototype

```
bool ResizeResourceIfNeeded(FRHICommandList & RHICmdList,FRWBuffer & Buffer,EPixelFormat Format,uint32 NumElements,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522798)

<a id="sym-1527233"></a>

## ResizeResourceSOAIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 65 · prototype

```
bool ResizeResourceSOAIfNeeded(FRDGBuilder & GraphBuilder,FRWBufferStructured & Buffer,const FResizeResourceSOAParams & Params,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522800)

Комментарий исходника

```
This version will resize/allocate the buffer at once and add a RDG pass to perform the copy on the RDG time-line if there was previous data).
```

<a id="sym-1527234"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 66 · prototype

```
bool ResizeResourceIfNeeded(FRDGBuilder & GraphBuilder,FRWBufferStructured & Buffer,uint32 NumBytes,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522804)

<a id="sym-1527235"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 67 · prototype

```
bool ResizeResourceIfNeeded(FRDGBuilder & GraphBuilder,FRWByteAddressBuffer & Buffer,uint32 NumBytes,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522805)

<a id="sym-1527236"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 68 · prototype

```
bool ResizeResourceIfNeeded(FRDGBuilder & GraphBuilder,FRWBuffer & Buffer,EPixelFormat Format,uint32 NumElements,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522806)

<a id="sym-1527237"></a>

## FScatterUploadBuffer::~FScatterUploadBuffer

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 88 · function

```
FScatterUploadBuffer::~FScatterUploadBuffer()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Release()
```

<a id="sym-1527238"></a>

## FScatterUploadBuffer::Init

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 93 · prototype

```
void FScatterUploadBuffer::Init(uint32 NumElements,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522807)

<a id="sym-1527239"></a>

## FScatterUploadBuffer::ResourceUploadTo

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 96 · prototype

```
void FScatterUploadBuffer::ResourceUploadTo(FRHICommandList & RHICmdList,const ResourceType & DstBuffer)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522810)

<a id="sym-1527240"></a>

## FScatterUploadBuffer::ResourceUploadTo

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 100 · function

```
void FScatterUploadBuffer::ResourceUploadTo(FRHICommandList & RHICmdList,const ResourceType & DstBuffer,bool)
```

Передаёт управление ResourceUploadTo с аргументами RHICmdList, DstBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает ResourceUploadTo(RHICmdList, DstBuffer)
```

<a id="sym-1527241"></a>

## FScatterUploadBuffer::Add

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 105 · function

```
void FScatterUploadBuffer::Add(uint32 Index,const void * Data,uint32 Num=1)
```

AST · строки 105–109

```
107 Объявляет — void* Dst = Add_GetRef( Index, Num );
108 Вызывает FMemory::ParallelMemcpy(Dst, Data, Num * NumBytesPerElement, EMemcpyCachePolicy::StoreUncached)
```

<a id="sym-1527242"></a>

## FScatterUploadBuffer::Add_GetRef

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 111 · function

```
void * FScatterUploadBuffer::Add_GetRef(uint32 Index,uint32 Num=1)
```

AST · строки 111–127

```
113 Вызывает checkSlow( NumScatters + Num <= MaxScatters )
114 Вызывает checkSlow( ScatterData != nullptr )
115 Вызывает checkSlow( UploadData != nullptr )
117 Объявляет — uint32* ScatterWriteData = ScatterData + NumScatters;
119 Цикл — for( uint32 i = 0; i < Num; i++ )
121   Записывает в ScatterWriteData[ i ] значение Index + i
124 Объявляет — void* Result = UploadData + NumScatters * NumBytesPerElement;
125 Обновляет NumScatters операцией += с Num
126 Возвращает Result
```

<a id="sym-1527243"></a>

## FScatterUploadBuffer::Set_GetRef

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 129 · function

```
void * FScatterUploadBuffer::Set_GetRef(uint32 ElementIndex,uint32 ElementScatterOffset,uint32 Num=1)
```

AST · строки 129–139

```
131 Вызывает checkSlow(ElementIndex + Num <= MaxScatters )
132 Вызывает checkSlow( ScatterData != nullptr )
133 Вызывает checkSlow( UploadData != nullptr )
134 Цикл — for (uint32 i = 0; i < Num; i++)
136   Записывает в ScatterData[ElementIndex + i] значение ElementScatterOffset + i
138 Возвращает UploadData + ElementIndex * NumBytesPerElement
```

<a id="sym-1527244"></a>

## FScatterUploadBuffer::Release

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 141 · function

```
void FScatterUploadBuffer::Release()
```

AST · строки 141–161

```
143 Вызывает ScatterBuffer.Release()
144 Вызывает UploadBuffer.Release()
146 Если (bUploadViaCreate)
148   Если (ScatterData)
150     Вызывает FMemory::Free(ScatterData)
151     Записывает в ScatterData значение nullptr
153   Если (UploadData)
155     Вызывает FMemory::Free(UploadData)
156     Записывает в UploadData значение nullptr
158   Записывает в ScatterDataSize значение 0
159   Записывает в UploadDataSize значение 0
```

<a id="sym-1527245"></a>

## FScatterUploadBuffer::GetNumBytes

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 163 · function

```
uint32 FScatterUploadBuffer::GetNumBytes() const
```

AST · строки 163–166

```
165 Возвращает ScatterBuffer.NumBytes + UploadBuffer.NumBytes
```

<a id="sym-1527246"></a>

## FScatterUploadBuffer::InitPreSized

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 171 · prototype

```
void FScatterUploadBuffer::InitPreSized(uint32 NumElements,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522809)

Комментарий исходника

```
Init with presized num scatters, expecting each to be set at a later point. Requires the user to keep track of the offsets to use.
```

<a id="sym-1527247"></a>

## FScatterUploadBuffer::Init

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 176 · prototype

```
void FScatterUploadBuffer::Init(TArrayView<const uint32> ElementScatterOffsets,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522808)

Комментарий исходника

```
Init with pre-existing destination index data, performs a bulk-copy.
```

<a id="sym-1527248"></a>

## FScatterUploadBuffer::GetRef

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 180 · function

```
void * FScatterUploadBuffer::GetRef(uint32 ElementIndex)
```

AST · строки 180–186

```
182 Вызывает checkSlow(ScatterData != nullptr)
183 Вызывает checkSlow(UploadData != nullptr)
185 Возвращает UploadData + ElementIndex * NumBytesPerElement
```

<a id="sym-1527249"></a>

## FScatterUploadBuffer::SetUploadViaCreate

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 188 · function

```
void FScatterUploadBuffer::SetUploadViaCreate(bool bInUploadViaCreate)
```

AST · строки 188–197

```
190 Если (bInUploadViaCreate != bUploadViaCreate)
193   Вызывает Release()
195   Записывает в bUploadViaCreate значение bInUploadViaCreate
```

<a id="sym-1527250"></a>

## MemsetResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 200 · prototype

```
void MemsetResource(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource,const FMemsetResourceParams & Params)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522756)

<a id="sym-1527251"></a>

## MemcpyResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 201 · prototype

```
void MemcpyResource(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource,FRDGBuffer * SrcResource,const FMemcpyResourceParams & Params)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522757)

<a id="sym-1527252"></a>

## MemsetResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 203 · prototype

```
void MemsetResource(FRDGBuilder & GraphBuilder,FRDGBufferUAV * DstResource,const FMemsetResourceParams & Params)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522760)

<a id="sym-1527253"></a>

## MemcpyResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 204 · prototype

```
void MemcpyResource(FRDGBuilder & GraphBuilder,FRDGBufferUAV * DstResource,FRDGBufferSRV * SrcResource,const FMemcpyResourceParams & Params)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522762)

<a id="sym-1527254"></a>

## ScatterCopyResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 213 · prototype

```
void ScatterCopyResource(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource,FRDGBufferSRV * ScatterBufferSRV,FRDGBufferSRV * UploadBufferSRV,const FScatterCopyParams & Params)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522779)

<a id="sym-1527255"></a>

## ScatterCopyResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 222 · prototype

```
void ScatterCopyResource(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource,FRDGBufferSRV * ScatterBufferSRV,FRDGBufferSRV * UploadBufferSRV,const FAsyncScatterCopyParams & Params)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522777)

<a id="sym-1527256"></a>

## ResizeBufferIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 224 · prototype

```
FRDGBuffer * ResizeBufferIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,const FRDGBufferDesc & BufferDesc,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522763)

<a id="sym-1527257"></a>

## ResizeBufferIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 225 · prototype

```
FRDGBuffer * ResizeBufferIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,EPixelFormat Format,uint32 NumElements,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522764)

<a id="sym-1527258"></a>

## ResizeStructuredBufferIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 226 · prototype

```
FRDGBuffer * ResizeStructuredBufferIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,uint32 NumBytes,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522765)

<a id="sym-1527259"></a>

## ResizeStructuredBufferSOAIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 227 · prototype

```
FRDGBuffer * ResizeStructuredBufferSOAIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,const FResizeResourceSOAParams & Params,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522766)

<a id="sym-1527260"></a>

## ResizeByteAddressBufferIfNeeded

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 228 · prototype

```
FRDGBuffer * ResizeByteAddressBufferIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,uint32 NumBytes,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522767)

<a id="sym-1527261"></a>

## ResizeByteAddressBufferIfNeededWithCurrentLLMTag

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 231 · prototype

```
FRDGBuffer * ResizeByteAddressBufferIfNeededWithCurrentLLMTag(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,uint32 NumBytes,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527262)

<a id="sym-1527262"></a>

## ResizeByteAddressBufferIfNeededWithCurrentLLMTag

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 233 · function

```
FRDGBuffer * ResizeByteAddressBufferIfNeededWithCurrentLLMTag(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,uint32 NumBytes,const TCHAR * Name)
```

Возвращает результат ResizeByteAddressBufferIfNeeded с аргументами GraphBuilder, ExternalBuffer, NumBytes, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает ResizeByteAddressBufferIfNeeded(GraphBuilder, ExternalBuffer, NumBytes, Name)
```

<a id="sym-1527263"></a>

## FRDGScatterUploadBase::Add

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 243 · function

```
void FRDGScatterUploadBase::Add(TArrayView<const uint32> ElementScatterOffsets)
```

AST · строки 243–252

```
245 Вызывает check(NumScatters + ElementScatterOffsets.Num() <= MaxScatters)
246 Вызывает check(ScatterData != nullptr)
247 Вызывает check(UploadData != nullptr)
249 Объявляет — uint32* ScatterWriteData = ScatterData + NumScatters;
250 Вызывает FMemory::ParallelMemcpy(ScatterWriteData, ElementScatterOffsets.GetData(), ElementScatterOffsets.Num() * ElementScatterOffsets.GetTypeSize(), EMemcpyCachePolicy::StoreUncached)
251 Обновляет NumScatters операцией += с ElementScatterOffsets.Num()
```

<a id="sym-1527264"></a>

## FRDGScatterUploadBase::Add

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 254 · function

```
void FRDGScatterUploadBase::Add(uint32 Index,const void * Data,uint32 Num=1)
```

AST · строки 254–258

```
256 Объявляет — void* Dst = Add_GetRef(Index, Num);
257 Вызывает FMemory::ParallelMemcpy(Dst, Data, Num * NumBytesPerElement, EMemcpyCachePolicy::StoreUncached)
```

<a id="sym-1527265"></a>

## FRDGScatterUploadBase::Add_GetRef

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 260 · function

```
void * FRDGScatterUploadBase::Add_GetRef(uint32 Index,uint32 Num=1)
```

AST · строки 260–276

```
262 Вызывает check(NumScatters + Num <= MaxScatters)
263 Вызывает check(ScatterData != nullptr)
264 Вызывает check(UploadData != nullptr)
266 Объявляет — uint32* ScatterWriteData = ScatterData + NumScatters;
268 Цикл — for (uint32 i = 0; i < Num; i++)
270   Записывает в ScatterWriteData[i] значение Index + i
273 Объявляет — void* Result = UploadData + NumScatters * NumBytesPerElement;
274 Обновляет NumScatters операцией += с Num
275 Возвращает Result
```

<a id="sym-1527266"></a>

## FRDGScatterUploadBase::Add_GetRef

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 279 · function

```
TArrayView<T> FRDGScatterUploadBase::Add_GetRef(uint32 Index,uint32 Num=1)
```

AST · строки 279–282

```
281 Возвращает MakeArrayView(reinterpret_cast<T*>(Add_GetRef(Index, Num)), Num)
```

<a id="sym-1527267"></a>

## FRDGScatterUploadBase::Set_GetRef

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 284 · function

```
void * FRDGScatterUploadBase::Set_GetRef(uint32 ElementIndex,uint32 ElementScatterOffset,uint32 Num=1)
```

AST · строки 284–295

```
286 Вызывает check(ElementIndex + Num <= MaxScatters)
287 Вызывает check(ScatterData != nullptr)
288 Вызывает check(UploadData != nullptr)
290 Цикл — for (uint32 i = 0; i < Num; i++)
292   Записывает в ScatterData[ElementIndex + i] значение ElementScatterOffset + i
294 Возвращает UploadData + ElementIndex * NumBytesPerElement
```

<a id="sym-1527268"></a>

## FRDGScatterUploadBase::Set_GetRef

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 298 · function

```
TArrayView<T> FRDGScatterUploadBase::Set_GetRef(uint32 Index,uint32 ElementScatterOffset,uint32 Num=1)
```

AST · строки 298–301

```
300 Возвращает MakeArrayView(reinterpret_cast<T*>(Set_GetRef(Index, ElementScatterOffset, Num)), Num)
```

<a id="sym-1527269"></a>

## FRDGScatterUploadBase::GetRef

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 306 · function

```
void * FRDGScatterUploadBase::GetRef(uint32 ElementIndex)
```

AST · строки 306–312

```
308 Вызывает check(ScatterData != nullptr)
309 Вызывает check(UploadData != nullptr)
311 Возвращает UploadData + ElementIndex * NumBytesPerElement
```

<a id="sym-1527270"></a>

## FRDGScatterUploader::Lock

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 328 · prototype

```
void FRDGScatterUploader::Lock(FRHICommandListBase & RHICmdList,uint32 ActualMaxScatters)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522783)

<a id="sym-1527271"></a>

## FRDGScatterUploader::Lock

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 330 · function

```
void FRDGScatterUploader::Lock(FRHICommandListBase & RHICmdList)
```

Передаёт управление Lock с аргументами RHICmdList, MaxScatters. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает Lock(RHICmdList, MaxScatters)
```

<a id="sym-1527272"></a>

## FRDGScatterUploader::Unlock

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 335 · prototype

```
void FRDGScatterUploader::Unlock(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522784)

<a id="sym-1527273"></a>

## FRDGScatterUploader::GetDstResource

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 337 · function

```
FRDGViewableResource * FRDGScatterUploader::GetDstResource() const
```

AST · строки 337–340

```
339 Возвращает DstResource
```

<a id="sym-1527274"></a>

## FRDGScatterUploader::GetMaxScatters

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 342 · function

```
uint32 FRDGScatterUploader::GetMaxScatters() const
```

AST · строки 342–345

```
344 Возвращает MaxScatters
```

<a id="sym-1527275"></a>

## FRDGScatterUploader::GetFinalNumScatters

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 348 · function

```
uint32 FRDGScatterUploader::GetFinalNumScatters() const
```

AST · строки 348–352

```
350 Вызывает check(bNumScattersPreSized || State == EState::Unlocked)
351 Возвращает NumScatters
```

<a id="sym-1527276"></a>

## LockIfValid

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 373 · function

```
void LockIfValid(FRHICommandListBase & RHICmdList,FRDGScatterUploader * Uploader)
```

AST · строки 373–379

```
375 Если (Uploader)
377   Вызывает Uploader->Lock(RHICmdList)
```

<a id="sym-1527277"></a>

## UnlockIfValid

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 381 · function

```
void UnlockIfValid(FRHICommandListBase & RHICmdList,FRDGScatterUploader * Uploader)
```

AST · строки 381–387

```
383 Если (Uploader)
385   Вызывает Uploader->Unlock(RHICmdList)
```

<a id="sym-1527278"></a>

## FRDGAsyncScatterUploadBuffer::Begin

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 393 · prototype

```
FRDGScatterUploader * FRDGAsyncScatterUploadBuffer::Begin(FRDGBuilder & GraphBuilder,FRDGViewableResource * DstResource,uint32 NumElements,uint32 NumBytesPerElement,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522785)

Комментарий исходника

```
Init with pre-existing destination index data, performs a bulk-copy.
```

<a id="sym-1527279"></a>

## FRDGAsyncScatterUploadBuffer::BeginPreSized

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 396 · prototype

```
FRDGScatterUploader * FRDGAsyncScatterUploadBuffer::BeginPreSized(FRDGBuilder & GraphBuilder,FRDGViewableResource * DstResource,uint32 NumElements,uint32 NumBytesPerElement,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522786)

Комментарий исходника

```
Init with presized num scatters, expecting each to be set at a later point. Requires the user to keep track of the offsets to use.
```

<a id="sym-1527280"></a>

## FRDGAsyncScatterUploadBuffer::End

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 398 · prototype

```
void FRDGAsyncScatterUploadBuffer::End(FRDGBuilder & GraphBuilder,FRDGScatterUploader * Uploader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522787)

<a id="sym-1527281"></a>

## FRDGAsyncScatterUploadBuffer::Release

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 400 · prototype

```
void FRDGAsyncScatterUploadBuffer::Release()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522789)

<a id="sym-1527282"></a>

## FRDGAsyncScatterUploadBuffer::GetNumBytes

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 402 · prototype

```
uint32 FRDGAsyncScatterUploadBuffer::GetNumBytes() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522790)

<a id="sym-1527283"></a>

## FRDGScatterUploadBuilder::Process

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 415 · function

```
UE::Tasks::FTask FRDGScatterUploadBuilder::Process(FRDGBuilder & GraphBuilder,FRDGAsyncScatterUploadBuffer & UploadBuffer,FRDGViewableResource * DstResource,uint32 NumElements,uint32 NumBytesPerElement,const TCHAR * Name,FPassFunction && Function)
```

AST · строки 415–427

```
424 Объявляет — FRDGScatterUploadBuilder* Builder = Create(GraphBuilder);
425 Вызывает Builder->AddPass(GraphBuilder, UploadBuffer, DstResource, NumElements, NumBytesPerElement, Name, MoveTemp(Function))
426 Возвращает Builder->Execute(GraphBuilder)
```

<a id="sym-1527284"></a>

## FRDGScatterUploadBuilder::Process_PreSized

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 429 · function

```
UE::Tasks::FTask FRDGScatterUploadBuilder::Process_PreSized(FRDGBuilder & GraphBuilder,FRDGAsyncScatterUploadBuffer & UploadBuffer,FRDGViewableResource * DstResource,uint32 NumElements,uint32 NumBytesPerElement,const TCHAR * Name,FPassFunction && Function)
```

AST · строки 429–441

```
438 Объявляет — FRDGScatterUploadBuilder* Builder = Create(GraphBuilder);
439 Вызывает Builder->AddPass_PreSized(GraphBuilder, UploadBuffer, DstResource, NumElements, NumBytesPerElement, Name, MoveTemp(Function))
440 Возвращает Builder->Execute(GraphBuilder)
```

<a id="sym-1527285"></a>

## FRDGScatterUploadBuilder::Create

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 443 · prototype

```
FRDGScatterUploadBuilder * FRDGScatterUploadBuilder::Create(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522791)

<a id="sym-1527286"></a>

## FRDGScatterUploadBuilder::AddPass

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 446 · function

```
void FRDGScatterUploadBuilder::AddPass(FRDGBuilder & GraphBuilder,FRDGAsyncScatterUploadBuffer & UploadBuffer,FRDGViewableResource * DstResource,uint32 NumElements,uint32 NumBytesPerElement,const TCHAR * Name,FPassFunction && Function)
```

AST · строки 446–457

```
455 Вызывает Passes.Emplace(UploadBuffer, UploadBuffer.Begin(GraphBuilder, DstResource, NumElements, NumBytesPerElement, Name), MoveTemp(Function))
456 Обновляет MaxBytes операцией += с NumElements * NumBytesPerElement
```

<a id="sym-1527287"></a>

## FRDGScatterUploadBuilder::AddPass_PreSized

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 460 · function

```
void FRDGScatterUploadBuilder::AddPass_PreSized(FRDGBuilder & GraphBuilder,FRDGAsyncScatterUploadBuffer & UploadBuffer,FRDGViewableResource * DstResource,uint32 NumElements,uint32 NumBytesPerElement,const TCHAR * Name,FPassFunction && Function)
```

AST · строки 460–471

```
469 Вызывает Passes.Emplace(UploadBuffer, UploadBuffer.BeginPreSized(GraphBuilder, DstResource, NumElements, NumBytesPerElement, Name), MoveTemp(Function))
470 Обновляет MaxBytes операцией += с NumElements * NumBytesPerElement
```

<a id="sym-1527288"></a>

## FRDGScatterUploadBuilder::AddPass

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 475 · function

```
void FRDGScatterUploadBuilder::AddPass(FRDGBuilder & GraphBuilder,FRDGAsyncScatterUploadBuffer & UploadBuffer,FRDGViewableResource * DstResource,uint32 MaxNumElements,uint32 NumBytesPerElement,const TCHAR * Name,TFunction<uint32 ()> && GetMaxScattersFunction,FPassFunction && Function)
```

AST · строки 475–488

```
485 Вызывает Passes.Emplace(UploadBuffer, UploadBuffer.Begin(GraphBuilder, DstResource, MaxNumElements, NumBytesPerElement, Name), MoveTemp(Function))
486 Записывает в Passes.Last().GetMaxScattersFunction значение MoveTemp(GetMaxScattersFunction)
487 Обновляет MaxBytes операцией += с MaxNumElements * NumBytesPerElement
```

<a id="sym-1527289"></a>

## FRDGScatterUploadBuilder::AddFunction

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 490 · function

```
void FRDGScatterUploadBuilder::AddFunction(FCommandListFunction && InFunction)
```

AST · строки 490–493

```
492 Вызывает CommandListFunctions.Emplace(MoveTemp(InFunction))
```

<a id="sym-1527290"></a>

## FRDGScatterUploadBuilder::AddPrerequisiteTask

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 495 · function

```
void FRDGScatterUploadBuilder::AddPrerequisiteTask(const UE::Tasks::FTask & Task)
```

Передаёт управление PrerequisiteTasks.Emplace с аргументами Task. Сам вызов записан как отдельная инструкция.

AST · строки 495–498

```
497 Вызывает PrerequisiteTasks.Emplace(Task)
```

<a id="sym-1527291"></a>

## FRDGScatterUploadBuilder::Execute

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 500 · prototype

```
UE::Tasks::FTask FRDGScatterUploadBuilder::Execute(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522792)

<a id="sym-1527292"></a>

## FRDGScatterUploadBuilder::FRDGScatterUploadBuilder

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 503 · prototype

```
FRDGScatterUploadBuilder::FRDGScatterUploadBuilder()
```

Явное объявление · строки 503–503

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527293"></a>

## FRDGScatterUploadBuilder::FPass::FPass

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 507 · function

```
FRDGScatterUploadBuilder::FPass::FPass(FRDGAsyncScatterUploadBuffer & InUploadBuffer,FRDGScatterUploader * InUploader,FPassFunction && InFunction)
```

AST · строки 507–511

```
508 Инициализирует — : UploadBuffer(InUploadBuffer) , Uploader(InUploader) , Function(InFunction)
511 Пустое тело функции.
```

<a id="sym-1527294"></a>

## FRDGScatterUploadBuilder::RDG_FRIEND_ALLOCATOR_FRIEND

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 523 · prototype

```
FRDGScatterUploadBuilder::RDG_FRIEND_ALLOCATOR_FRIEND(FRDGScatterUploadBuilder)
```

[Одноимённые определения макроса](macros.md#macro-1713)

<a id="sym-1527295"></a>

## FRDGScatterUploadBuffer::InitPreSized

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 533 · prototype

```
void FRDGScatterUploadBuffer::InitPreSized(FRDGBuilder & GraphBuilder,uint32 NumElements,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522772)

Комментарий исходника

```
Init with presized num scatters, expecting each to be set at a later point. Requires the user to keep track of the offsets to use.
```

<a id="sym-1527296"></a>

## FRDGScatterUploadBuffer::Init

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 538 · prototype

```
void FRDGScatterUploadBuffer::Init(FRDGBuilder & GraphBuilder,TArrayView<const uint32> ElementScatterOffsets,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522771)

Комментарий исходника

```
Init with pre-existing destination index data, performs a bulk-copy.
```

<a id="sym-1527297"></a>

## FRDGScatterUploadBuffer::Init

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 540 · prototype

```
void FRDGScatterUploadBuffer::Init(FRDGBuilder & GraphBuilder,uint32 NumElements,uint32 NumBytesPerElement,bool bInFloat4Buffer,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522780)

<a id="sym-1527298"></a>

## FRDGScatterUploadBuffer::ResourceUploadTo

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 542 · function

```
void FRDGScatterUploadBuffer::ResourceUploadTo(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource)
```

Передаёт управление ResourceUploadToInternal с аргументами GraphBuilder, DstResource. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает ResourceUploadToInternal(GraphBuilder, DstResource)
```

<a id="sym-1527299"></a>

## FRDGScatterUploadBuffer::Release

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 547 · prototype

```
void FRDGScatterUploadBuffer::Release()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522769)

<a id="sym-1527300"></a>

## FRDGScatterUploadBuffer::GetNumBytes

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 549 · prototype

```
uint32 FRDGScatterUploadBuffer::GetNumBytes() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522770)

<a id="sym-1527301"></a>

## FRDGScatterUploadBuffer::ResourceUploadToInternal

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 552 · prototype

```
void FRDGScatterUploadBuffer::ResourceUploadToInternal(FRDGBuilder & GraphBuilder,FRDGViewableResource * DstResource)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522781)

<a id="sym-1527302"></a>

## FRDGScatterUploadBuffer::Reset

Source/Runtime/RenderCore/Public/UnifiedBuffer.h, строка 553 · prototype

```
void FRDGScatterUploadBuffer::Reset()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522782)

<a id="sym-1527303"></a>

## CreateUniformBufferImmediate

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 20 · function

```
TUniformBufferRef<TBufferStruct> CreateUniformBufferImmediate(const TBufferStruct & Value,EUniformBufferUsage Usage,EUniformBufferValidation Validation=EUniformBufferValidation::ValidateResources)
```

AST · строки 20–23

```
22 Возвращает TUniformBufferRef<TBufferStruct>::CreateUniformBufferImmediate(Value, Usage, Validation)
```

<a id="sym-1527304"></a>

## TUniformBuffer::TUniformBuffer

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 34 · function

```
TUniformBuffer::TUniformBuffer()
```

AST · строки 34–38

```
35 Инициализирует — : BufferUsage(UniformBuffer_MultiFrame) , Contents(nullptr)
37 Пустое тело функции.
```

<a id="sym-1527305"></a>

## TUniformBuffer::~TUniformBuffer

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 40 · function

```
TUniformBuffer::~TUniformBuffer()
```

AST · строки 40–46

```
42 Если (Contents)
44   Вызывает FMemory::Free(Contents)
```

<a id="sym-1527306"></a>

## TUniformBuffer::SetContents

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 49 · function

```
void TUniformBuffer::SetContents(FRHICommandListBase & RHICmdList,const TBufferStruct & NewContents)
```

AST · строки 49–53

```
51 Вызывает SetContentsNoUpdate(NewContents)
52 Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1527307"></a>

## TUniformBuffer::SetContentsToZero

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 56 · function

```
void TUniformBuffer::SetContentsToZero(FRHICommandListBase & RHICmdList)
```

AST · строки 56–64

```
58 Если (!Contents)
60   Записывает в Contents значение (uint8*)FMemory::Malloc(sizeof(TBufferStruct), SHADER_PARAMETER_STRUCT_ALIGNMENT)
62 Вызывает FMemory::Memzero(Contents, sizeof(TBufferStruct))
63 Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1527308"></a>

## TUniformBuffer::GetContents

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 66 · function

```
const uint8 * TUniformBuffer::GetContents() const
```

AST · строки 66–69

```
68 Возвращает Contents
```

<a id="sym-1527309"></a>

## TUniformBuffer::InitRHI

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 72 · function

```
void TUniformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 72–79

```
74 Вызывает UniformBufferRHI.SafeRelease()
75 Если (Contents)
77   Записывает в UniformBufferRHI значение CreateUniformBufferImmediate<TBufferStruct>(*((const TBufferStruct*)Contents), BufferUsage)
```

<a id="sym-1527310"></a>

## TUniformBuffer::ReleaseRHI

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 80 · function

```
void TUniformBuffer::ReleaseRHI()
```

Передаёт управление UniformBufferRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает UniformBufferRHI.SafeRelease()
```

<a id="sym-1527311"></a>

## TUniformBuffer::GetUniformBufferRHI

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 86 · function

```
FRHIUniformBuffer * TUniformBuffer::GetUniformBufferRHI() const
```

AST · строки 86–92

```
88 Вызывает checkSlow(IsInParallelRenderingThread() || IsInRenderingThread())
89 Вызывает checkf(UniformBufferRHI.GetReference(), TEXT("Attempted to access UniformBufferRHI on a TUniformBuffer that was never filled in with anything"))
90 Вызывает check(UniformBufferRHI.GetReference())
91 Возвращает UniformBufferRHI
```

<a id="sym-1527312"></a>

## TUniformBuffer::GetUniformBufferRef

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 94 · function

```
const TUniformBufferRef<TBufferStruct> & TUniformBuffer::GetUniformBufferRef() const
```

Границы Ctags · строки 94–98

```
96 Вызывает check(UniformBufferRHI.GetReference())
97 Возвращает UniformBufferRHI
```

<a id="sym-1527313"></a>

## TUniformBuffer::SetContentsNoUpdate

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 105 · function

```
void TUniformBuffer::SetContentsNoUpdate(const TBufferStruct & NewContents)
```

AST · строки 105–112

```
107 Если (!Contents)
109   Записывает в Contents значение (uint8*)FMemory::Malloc(sizeof(TBufferStruct), SHADER_PARAMETER_STRUCT_ALIGNMENT)
111 Вызывает FMemory::Memcpy(Contents,&NewContents,sizeof(TBufferStruct))
```

<a id="sym-1527314"></a>

## BeginSetUniformBufferContents

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 123 · function

```
void BeginSetUniformBufferContents(TUniformBuffer<TBufferStruct> & UniformBuffer,const TBufferStruct & Struct)
```

AST · строки 123–134

```
128 Объявляет — TUniformBuffer<TBufferStruct>* UniformBufferPtr = &UniformBuffer;
129 Вызывает ENQUEUE_RENDER_COMMAND(SetUniformBufferContents)( [UniformBufferPtr, Struct](FRHICommandListImmediate& RHICmdList) { UniformBufferPtr->SetContents(RHICmdList, Struct); })
```

<a id="sym-1527315"></a>

## BeginSetUniformBufferContents::__anon8d11cf4e0102

Source/Runtime/RenderCore/Public/UniformBuffer.h, строка 131 · function

```
BeginSetUniformBufferContents::__anon8d11cf4e0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [UniformBufferPtr, Struct]
132 Вызывает UniformBufferPtr->SetContents(RHICmdList, Struct)
```

<a id="sym-1527316"></a>

## FUpdateDescriptorHandleCS::FUpdateDescriptorHandleCS

Source/Runtime/RenderCore/Public/UpdateDescriptorHandle.h, строка 21 · function

```
FUpdateDescriptorHandleCS::FUpdateDescriptorHandleCS()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1527317"></a>

## FUpdateDescriptorHandleCS::FUpdateDescriptorHandleCS

Source/Runtime/RenderCore/Public/UpdateDescriptorHandle.h, строка 22 · function

```
FUpdateDescriptorHandleCS::FUpdateDescriptorHandleCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 22–29

```
23 Инициализирует — : FGlobalShader(Initializer)
25 Вызывает NumUpdates.Bind(Initializer.ParameterMap, TEXT("NumUpdates"), SPF_Mandatory)
26 Вызывает DescriptorIndices.Bind(Initializer.ParameterMap, TEXT("DescriptorIndices"), SPF_Mandatory)
27 Вызывает DescriptorEntries.Bind(Initializer.ParameterMap, TEXT("DescriptorEntries"), SPF_Mandatory)
28 Вызывает OutputData.Bind(Initializer.ParameterMap, TEXT("OutputData"), SPF_Mandatory)
```

<a id="sym-1527318"></a>

## FUpdateDescriptorHandleCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/UpdateDescriptorHandle.h, строка 31 · function

```
bool FUpdateDescriptorHandleCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 31–36

```
33 Возвращает IsMetalPlatform(Parameters.Platform) && FDataDrivenShaderPlatformInfo::GetSupportsBindless(Parameters.Platform) && FShaderPlatformConfig::GetBindlessConfiguration(Parameters.Platform) != ERHIBindlessConfiguration::Disabled
```

<a id="sym-1527319"></a>

## FUpdateDescriptorHandleCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/UpdateDescriptorHandle.h, строка 38 · function

```
void FUpdateDescriptorHandleCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1527320"></a>

## FUpdateDescriptorHandleCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/UpdateDescriptorHandle.h, строка 43 · prototype

```
FUpdateDescriptorHandleCS::LAYOUT_FIELD(FShaderParameter,NumUpdates)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527321"></a>

## FUpdateDescriptorHandleCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/UpdateDescriptorHandle.h, строка 44 · prototype

```
FUpdateDescriptorHandleCS::LAYOUT_FIELD(FShaderResourceParameter,DescriptorIndices)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527322"></a>

## FUpdateDescriptorHandleCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/UpdateDescriptorHandle.h, строка 45 · prototype

```
FUpdateDescriptorHandleCS::LAYOUT_FIELD(FShaderResourceParameter,DescriptorEntries)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527323"></a>

## FUpdateDescriptorHandleCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/UpdateDescriptorHandle.h, строка 46 · prototype

```
FUpdateDescriptorHandleCS::LAYOUT_FIELD(FShaderResourceParameter,OutputData)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527324"></a>

## FVertexInputStream::SetOnRHICommandList

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 66 · prototype

```
void FVertexInputStream::SetOnRHICommandList(FRHICommandList & RHICmdList) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522822)

<a id="sym-1527325"></a>

## FVertexInputStream::FVertexInputStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 68 · function

```
FVertexInputStream::FVertexInputStream()
```

AST · строки 68–73

```
68 Инициализирует — : StreamIndex(0), Offset(0), bStreamSourceSlot(0), VertexBuffer(nullptr)
73 Пустое тело функции.
```

<a id="sym-1527326"></a>

## FVertexInputStream::FVertexInputStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 75 · function

```
FVertexInputStream::FVertexInputStream(uint32 InStreamIndex,uint32 InOffset,TYPE_OF_NULLPTR)
```

AST · строки 75–80

```
76 Инициализирует — : StreamIndex(InStreamIndex), Offset(InOffset), bStreamSourceSlot(0), VertexBuffer(nullptr)
79 Вызывает checkSlow(InStreamIndex == StreamIndex && InOffset == Offset)
```

<a id="sym-1527327"></a>

## FVertexInputStream::FVertexInputStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 82 · function

```
FVertexInputStream::FVertexInputStream(uint32 InStreamIndex,uint32 InOffset,FRHIStreamSourceSlot * InStreamSourceSlot)
```

AST · строки 82–87

```
83 Инициализирует — : StreamIndex(InStreamIndex), Offset(InOffset), bStreamSourceSlot(1), StreamSourceSlot(InStreamSourceSlot)
86 Вызывает checkSlow(InStreamIndex == StreamIndex && InOffset == Offset)
```

<a id="sym-1527328"></a>

## FVertexInputStream::FVertexInputStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 89 · function

```
FVertexInputStream::FVertexInputStream(uint32 InStreamIndex,uint32 InOffset,FRHIBuffer * InVertexBuffer)
```

AST · строки 89–94

```
90 Инициализирует — : StreamIndex(InStreamIndex), Offset(InOffset), bStreamSourceSlot(0), VertexBuffer(InVertexBuffer)
93 Вызывает checkSlow(InStreamIndex == StreamIndex && InOffset == Offset)
```

<a id="sym-1527329"></a>

## FVertexInputStream::operator ==

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 96 · function

```
bool FVertexInputStream::operator ==(const FVertexInputStream & rhs) const
```

AST · строки 96–106

```
98 Если (StreamIndex != rhs.StreamIndex || Offset != rhs.Offset || Pointer != rhs.Pointer)
102   Возвращает false
105 Возвращает true
```

<a id="sym-1527330"></a>

## FVertexInputStream::operator !=

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 108 · function

```
bool FVertexInputStream::operator !=(const FVertexInputStream & rhs) const
```

AST · строки 108–111

```
110 Возвращает !(*this == rhs)
```

<a id="sym-1527331"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 125 · prototype

```
ENUM_CLASS_FLAGS(EVertexStreamUsage)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1527332"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 161 · prototype

```
ENUM_CLASS_FLAGS(EVertexFactoryFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1527333"></a>

## FVertexFactoryShaderParameters::Bind

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 176 · function

```
void FVertexFactoryShaderParameters::Bind(const class FShaderParameterMap & ParameterMap)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1527334"></a>

## FVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 182 · function

```
void FVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const class FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const class FVertexFactory * VertexFactory,const struct FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 182–191

```
191 Пустое тело функции.
```

<a id="sym-1527335"></a>

## TVertexFactoryParameterTraits::GetLayout

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 201 · function

```
const FTypeLayoutDesc * TVertexFactoryParameterTraits::GetLayout()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 201–201

```
201 Возвращает nullptr
```

<a id="sym-1527336"></a>

## TVertexFactoryParameterTraits::Create

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 202 · function

```
FVertexFactoryShaderParameters * TVertexFactoryParameterTraits::Create(const class FShaderParameterMap & ParameterMap)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 202–202

```
202 Возвращает nullptr
```

<a id="sym-1527337"></a>

## TVertexFactoryParameterTraits::GetElementShaderBindings

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 204 · function

```
void TVertexFactoryParameterTraits::GetElementShaderBindings(const FVertexFactoryShaderParameters * Parameters,const class FSceneInterface * Scene,const class FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const class FVertexFactory * VertexFactory,const struct FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams)
```

AST · строки 204–214

```
214 Пустое тело функции.
```

<a id="sym-1527338"></a>

## GetVertexFactoryParametersLayout

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 239 · function

```
const FTypeLayoutDesc * GetVertexFactoryParametersLayout(EShaderFrequency ShaderFrequency)
```

AST · строки 239–257

```
241 Выбор ветви — switch (ShaderFrequency)
243   Ветка SF_Vertex
243     Возвращает TVertexFactoryParameterTraits<SF_Vertex, VertexFactoryType>::GetLayout()
244   Ветка SF_Mesh
244     Возвращает TVertexFactoryParameterTraits<SF_Mesh, VertexFactoryType>::GetLayout()
245   Ветка SF_Amplification
245     Возвращает TVertexFactoryParameterTraits<SF_Amplification, VertexFactoryType>::GetLayout()
246   Ветка SF_Pixel
246     Возвращает TVertexFactoryParameterTraits<SF_Pixel, VertexFactoryType>::GetLayout()
247   Ветка SF_Geometry
247     Возвращает TVertexFactoryParameterTraits<SF_Geometry, VertexFactoryType>::GetLayout()
248   Ветка SF_Compute
248     Возвращает TVertexFactoryParameterTraits<SF_Compute, VertexFactoryType>::GetLayout()
249   Ветка SF_RayGen
249     Возвращает TVertexFactoryParameterTraits<SF_RayGen, VertexFactoryType>::GetLayout()
250   Ветка SF_RayMiss
250     Возвращает TVertexFactoryParameterTraits<SF_RayMiss, VertexFactoryType>::GetLayout()
251   Ветка SF_RayHitGroup
251     Возвращает TVertexFactoryParameterTraits<SF_RayHitGroup, VertexFactoryType>::GetLayout()
252   Ветка SF_RayCallable
252     Возвращает TVertexFactoryParameterTraits<SF_RayCallable, VertexFactoryType>::GetLayout()
253   Ветка SF_WorkGraphRoot
253     Возвращает TVertexFactoryParameterTraits<SF_WorkGraphRoot, VertexFactoryType>::GetLayout()
254   Ветка SF_WorkGraphComputeNode
254     Возвращает TVertexFactoryParameterTraits<SF_WorkGraphComputeNode, VertexFactoryType>::GetLayout()
255   Ветка default
255     Вызывает checkNoEntry()
255     Возвращает nullptr
```

<a id="sym-1527339"></a>

## ConstructVertexFactoryParameters

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 260 · function

```
FVertexFactoryShaderParameters * ConstructVertexFactoryParameters(EShaderFrequency ShaderFrequency,const class FShaderParameterMap & ParameterMap)
```

AST · строки 260–278

```
262 Выбор ветви — switch (ShaderFrequency)
264   Ветка SF_Vertex
264     Возвращает TVertexFactoryParameterTraits<SF_Vertex, VertexFactoryType>::Create(ParameterMap)
265   Ветка SF_Mesh
265     Возвращает TVertexFactoryParameterTraits<SF_Mesh, VertexFactoryType>::Create(ParameterMap)
266   Ветка SF_Amplification
266     Возвращает TVertexFactoryParameterTraits<SF_Amplification, VertexFactoryType>::Create(ParameterMap)
267   Ветка SF_Pixel
267     Возвращает TVertexFactoryParameterTraits<SF_Pixel, VertexFactoryType>::Create(ParameterMap)
268   Ветка SF_Geometry
268     Возвращает TVertexFactoryParameterTraits<SF_Geometry, VertexFactoryType>::Create(ParameterMap)
269   Ветка SF_Compute
269     Возвращает TVertexFactoryParameterTraits<SF_Compute, VertexFactoryType>::Create(ParameterMap)
270   Ветка SF_RayGen
270     Возвращает TVertexFactoryParameterTraits<SF_RayGen, VertexFactoryType>::Create(ParameterMap)
271   Ветка SF_RayMiss
271     Возвращает TVertexFactoryParameterTraits<SF_RayMiss, VertexFactoryType>::Create(ParameterMap)
272   Ветка SF_RayHitGroup
272     Возвращает TVertexFactoryParameterTraits<SF_RayHitGroup, VertexFactoryType>::Create(ParameterMap)
273   Ветка SF_RayCallable
273     Возвращает TVertexFactoryParameterTraits<SF_RayCallable, VertexFactoryType>::Create(ParameterMap)
274   Ветка SF_WorkGraphRoot
274     Возвращает TVertexFactoryParameterTraits<SF_WorkGraphRoot, VertexFactoryType>::Create(ParameterMap)
275   Ветка SF_WorkGraphComputeNode
275     Возвращает TVertexFactoryParameterTraits<SF_WorkGraphComputeNode, VertexFactoryType>::Create(ParameterMap)
276   Ветка default
276     Вызывает checkNoEntry()
276     Возвращает nullptr
```

<a id="sym-1527340"></a>

## GetVertexFactoryParametersElementShaderBindings

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 282 · function

```
void GetVertexFactoryParametersElementShaderBindings(EShaderFrequency ShaderFrequency,const FVertexFactoryShaderParameters * Parameters,const class FSceneInterface * Scene,const class FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const class FVertexFactory * VertexFactory,const struct FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams)
```

AST · строки 282–309

```
293 Выбор ветви — switch (ShaderFrequency)
295   Ветка SF_Vertex
295     Вызывает TVertexFactoryParameterTraits<SF_Vertex, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
295     Выходит из ближайшего цикла или switch — break;
296   Ветка SF_Mesh
296     Вызывает TVertexFactoryParameterTraits<SF_Mesh, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
296     Выходит из ближайшего цикла или switch — break;
297   Ветка SF_Amplification
297     Вызывает TVertexFactoryParameterTraits<SF_Amplification, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
297     Выходит из ближайшего цикла или switch — break;
298   Ветка SF_Pixel
298     Вызывает TVertexFactoryParameterTraits<SF_Pixel, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
298     Выходит из ближайшего цикла или switch — break;
299   Ветка SF_Geometry
299     Вызывает TVertexFactoryParameterTraits<SF_Geometry, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
299     Выходит из ближайшего цикла или switch — break;
300   Ветка SF_Compute
300     Вызывает TVertexFactoryParameterTraits<SF_Compute, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
300     Выходит из ближайшего цикла или switch — break;
301   Ветка SF_RayGen
301     Вызывает TVertexFactoryParameterTraits<SF_RayGen, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
301     Выходит из ближайшего цикла или switch — break;
302   Ветка SF_RayMiss
302     Вызывает TVertexFactoryParameterTraits<SF_RayMiss, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
302     Выходит из ближайшего цикла или switch — break;
303   Ветка SF_RayHitGroup
303     Вызывает TVertexFactoryParameterTraits<SF_RayHitGroup, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
303     Выходит из ближайшего цикла или switch — break;
304   Ветка SF_RayCallable
304     Вызывает TVertexFactoryParameterTraits<SF_RayCallable, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
304     Выходит из ближайшего цикла или switch — break;
305   Ветка SF_WorkGraphRoot
305     Вызывает TVertexFactoryParameterTraits<SF_WorkGraphRoot, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
305     Выходит из ближайшего цикла или switch — break;
306   Ветка SF_WorkGraphComputeNode
306     Вызывает TVertexFactoryParameterTraits<SF_WorkGraphComputeNode, VertexFactoryType>::GetElementShaderBindings(Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
306     Выходит из ближайшего цикла или switch — break;
307   Ветка default
307     Вызывает checkNoEntry()
307     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1527341"></a>

## FVertexFactoryType::GetNumVertexFactoryTypes

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 339 · function

```
int32 FVertexFactoryType::GetNumVertexFactoryTypes()
```

AST · строки 339–339

```
339 Возвращает NumVertexFactories
```

<a id="sym-1527342"></a>

## FVertexFactoryType::GetTypeList

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 344 · prototype

```
TLinkedList<FVertexFactoryType * > * & FVertexFactoryType::GetTypeList()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522823)

Комментарий исходника

```
@return The global shader factory list.
```

<a id="sym-1527343"></a>

## FVertexFactoryType::GetSortedMaterialTypes

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 346 · prototype

```
const TArray<FVertexFactoryType * > & FVertexFactoryType::GetSortedMaterialTypes()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522824)

<a id="sym-1527344"></a>

## FVertexFactoryType::GetVFByName

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 351 · prototype

```
FVertexFactoryType * FVertexFactoryType::GetVFByName(const FHashedName & VFName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522825)

Комментарий исходника

```
Finds a FVertexFactoryType by name.
```

<a id="sym-1527345"></a>

## FVertexFactoryType::Initialize

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 354 · prototype

```
void FVertexFactoryType::Initialize(const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522827)

Комментарий исходника

```
Initialize FVertexFactoryType static members, this must be called before any VF types are created.
```

<a id="sym-1527346"></a>

## FVertexFactoryType::FVertexFactoryType

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 356 · prototype

```
FVertexFactoryType::FVertexFactoryType(const TCHAR * InName,const TCHAR * InShaderFilename,EVertexFactoryFlags InFlags,ConstructParametersType InConstructParameters,GetParameterTypeLayoutType InGetParameterTypeLayout,GetParameterTypeElementShaderBindingsType InGetParameterTypeElementShaderBindings,GetPSOPrecacheVertexFetchElementsType InGetPSOPrecacheVertexFetchElements,ShouldCacheType InShouldCache,ModifyCompilationEnvironmentType InModifyCompilationEnvironment,ValidateCompiledResultType InValidateCompiledResult)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522828)

<a id="sym-1527347"></a>

## FVertexFactoryType::~FVertexFactoryType

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 371 · prototype

```
FVertexFactoryType::~FVertexFactoryType()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522830)

<a id="sym-1527348"></a>

## FVertexFactoryType::GetName

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 374 · function

```
const TCHAR * FVertexFactoryType::GetName() const
```

AST · строки 374–374

```
374 Возвращает Name
```

<a id="sym-1527349"></a>

## FVertexFactoryType::GetFName

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 375 · function

```
FName FVertexFactoryType::GetFName() const
```

AST · строки 375–375

```
375 Возвращает TypeName
```

<a id="sym-1527350"></a>

## FVertexFactoryType::GetHashedName

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 376 · function

```
const FHashedName & FVertexFactoryType::GetHashedName() const
```

Границы Ctags · строки 376–376

```
376 Возвращает HashedName
```

<a id="sym-1527351"></a>

## FVertexFactoryType::GetShaderFilename

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 377 · function

```
const TCHAR * FVertexFactoryType::GetShaderFilename() const
```

AST · строки 377–377

```
377 Возвращает ShaderFilename
```

<a id="sym-1527352"></a>

## FVertexFactoryType::GetShaderFwdFilename

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 378 · function

```
const TCHAR * FVertexFactoryType::GetShaderFwdFilename() const
```

AST · строки 378–378

```
378 Возвращает *ShaderFwdFilename
```

<a id="sym-1527353"></a>

## FVertexFactoryType::CreateShaderParameters

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 380 · function

```
FVertexFactoryShaderParameters * FVertexFactoryType::CreateShaderParameters(EShaderFrequency ShaderFrequency,const class FShaderParameterMap & ParameterMap) const
```

AST · строки 380–380

```
380 Возвращает (*ConstructParameters)(ShaderFrequency, ParameterMap)
```

<a id="sym-1527354"></a>

## FVertexFactoryType::GetShaderParameterLayout

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 381 · function

```
const FTypeLayoutDesc * FVertexFactoryType::GetShaderParameterLayout(EShaderFrequency ShaderFrequency) const
```

AST · строки 381–381

```
381 Возвращает (*GetParameterTypeLayout)(ShaderFrequency)
```

<a id="sym-1527355"></a>

## FVertexFactoryType::GetShaderParameterElementShaderBindings

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 382 · function

```
void FVertexFactoryType::GetShaderParameterElementShaderBindings(EShaderFrequency ShaderFrequency,const FVertexFactoryShaderParameters * Parameters,const class FSceneInterface * Scene,const class FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const class FVertexFactory * VertexFactory,const struct FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 382–392

```
392 Вызывает (*GetParameterTypeElementShaderBindings)(ShaderFrequency, Parameters, Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, ShaderBindings, VertexStreams)
```

<a id="sym-1527356"></a>

## FVertexFactoryType::GetShaderPSOPrecacheVertexFetchElements

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 393 · function

```
void FVertexFactoryType::GetShaderPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements) const
```

AST · строки 393–393

```
393 Возвращает (*GetPSOPrecacheVertexFetchElements)(VertexInputStreamType, Elements)
```

<a id="sym-1527357"></a>

## FVertexFactoryType::GetFlags

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 395 · function

```
EVertexFactoryFlags FVertexFactoryType::GetFlags() const
```

AST · строки 395–398

```
397 Возвращает Flags
```

<a id="sym-1527358"></a>

## FVertexFactoryType::HasFlags

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 401 · function

```
bool FVertexFactoryType::HasFlags(EVertexFactoryFlags FlagsToCheck) const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, FlagsToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает EnumHasAllFlags(Flags, FlagsToCheck)
```

<a id="sym-1527359"></a>

## FVertexFactoryType::IsUsedWithMaterials

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 406 · function

```
bool FVertexFactoryType::IsUsedWithMaterials() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::UsedWithMaterials. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает HasFlags(EVertexFactoryFlags::UsedWithMaterials)
```

<a id="sym-1527360"></a>

## FVertexFactoryType::SupportsStaticLighting

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 407 · function

```
bool FVertexFactoryType::SupportsStaticLighting() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsStaticLighting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–407

```
407 Возвращает HasFlags(EVertexFactoryFlags::SupportsStaticLighting)
```

<a id="sym-1527361"></a>

## FVertexFactoryType::SupportsDynamicLighting

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 408 · function

```
bool FVertexFactoryType::SupportsDynamicLighting() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsDynamicLighting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает HasFlags(EVertexFactoryFlags::SupportsDynamicLighting)
```

<a id="sym-1527362"></a>

## FVertexFactoryType::SupportsPrecisePrevWorldPos

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 409 · function

```
bool FVertexFactoryType::SupportsPrecisePrevWorldPos() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsPrecisePrevWorldPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–409

```
409 Возвращает HasFlags(EVertexFactoryFlags::SupportsPrecisePrevWorldPos)
```

<a id="sym-1527363"></a>

## FVertexFactoryType::SupportsPositionOnly

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 410 · function

```
bool FVertexFactoryType::SupportsPositionOnly() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsPositionOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает HasFlags(EVertexFactoryFlags::SupportsPositionOnly)
```

<a id="sym-1527364"></a>

## FVertexFactoryType::SupportsCachingMeshDrawCommands

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 411 · function

```
bool FVertexFactoryType::SupportsCachingMeshDrawCommands() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsCachingMeshDrawCommands. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает HasFlags(EVertexFactoryFlags::SupportsCachingMeshDrawCommands)
```

<a id="sym-1527365"></a>

## FVertexFactoryType::SupportsPrimitiveIdStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 412 · function

```
bool FVertexFactoryType::SupportsPrimitiveIdStream() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsPrimitiveIdStream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает HasFlags(EVertexFactoryFlags::SupportsPrimitiveIdStream)
```

<a id="sym-1527366"></a>

## FVertexFactoryType::SupportsNaniteRendering

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 413 · function

```
bool FVertexFactoryType::SupportsNaniteRendering() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsNaniteRendering. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–413

```
413 Возвращает HasFlags(EVertexFactoryFlags::SupportsNaniteRendering)
```

<a id="sym-1527367"></a>

## FVertexFactoryType::SupportsRayTracing

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 414 · function

```
bool FVertexFactoryType::SupportsRayTracing() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsRayTracing. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает HasFlags(EVertexFactoryFlags::SupportsRayTracing)
```

<a id="sym-1527368"></a>

## FVertexFactoryType::SupportsRayTracingDynamicGeometry

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 415 · function

```
bool FVertexFactoryType::SupportsRayTracingDynamicGeometry() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsRayTracingDynamicGeometry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–415

```
415 Возвращает HasFlags(EVertexFactoryFlags::SupportsRayTracingDynamicGeometry)
```

<a id="sym-1527369"></a>

## FVertexFactoryType::SupportsRayTracingProceduralPrimitive

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 416 · function

```
bool FVertexFactoryType::SupportsRayTracingProceduralPrimitive() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsRayTracingProceduralPrimitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает HasFlags(EVertexFactoryFlags::SupportsRayTracingProceduralPrimitive)
```

<a id="sym-1527370"></a>

## FVertexFactoryType::SupportsLightmapBaking

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 417 · function

```
bool FVertexFactoryType::SupportsLightmapBaking() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsLightmapBaking. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–417

```
417 Возвращает HasFlags(EVertexFactoryFlags::SupportsLightmapBaking)
```

<a id="sym-1527371"></a>

## FVertexFactoryType::SupportsPSOPrecaching

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 418 · function

```
bool FVertexFactoryType::SupportsPSOPrecaching() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsPSOPrecaching. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–418

```
418 Возвращает HasFlags(EVertexFactoryFlags::SupportsPSOPrecaching)
```

<a id="sym-1527372"></a>

## FVertexFactoryType::SupportsNullPixelShader

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 419 · function

```
bool FVertexFactoryType::SupportsNullPixelShader() const
```

AST · строки 419–419

```
419 Возвращает !HasFlags(EVertexFactoryFlags::DoesNotSupportNullPixelShader)
```

<a id="sym-1527373"></a>

## FVertexFactoryType::SupportsGPUSkinPassThrough

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 420 · function

```
bool FVertexFactoryType::SupportsGPUSkinPassThrough() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsGPUSkinPassThrough. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает HasFlags(EVertexFactoryFlags::SupportsGPUSkinPassThrough)
```

<a id="sym-1527374"></a>

## FVertexFactoryType::SupportsComputeShading

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 421 · function

```
bool FVertexFactoryType::SupportsComputeShading() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsComputeShading. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает HasFlags(EVertexFactoryFlags::SupportsComputeShading)
```

<a id="sym-1527375"></a>

## FVertexFactoryType::SupportsMeshShading

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 422 · function

```
bool FVertexFactoryType::SupportsMeshShading() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsMeshShading. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает HasFlags(EVertexFactoryFlags::SupportsMeshShading)
```

<a id="sym-1527376"></a>

## FVertexFactoryType::SupportsLumenMeshCards

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 423 · function

```
bool FVertexFactoryType::SupportsLumenMeshCards() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsLumenMeshCards. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–423

```
423 Возвращает HasFlags(EVertexFactoryFlags::SupportsLumenMeshCards)
```

<a id="sym-1527377"></a>

## FVertexFactoryType::SupportsLandscape

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 424 · function

```
bool FVertexFactoryType::SupportsLandscape() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsLandscape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–424

```
424 Возвращает HasFlags(EVertexFactoryFlags::SupportsLandscape)
```

<a id="sym-1527378"></a>

## FVertexFactoryType::IncludesFwdShaderFile

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 425 · function

```
bool FVertexFactoryType::IncludesFwdShaderFile() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::IncludesFwdShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает HasFlags(EVertexFactoryFlags::IncludesFwdShader)
```

<a id="sym-1527379"></a>

## FVertexFactoryType::SupportsTriangleSorting

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 426 · function

```
bool FVertexFactoryType::SupportsTriangleSorting() const
```

Возвращает результат HasFlags с аргументами EVertexFactoryFlags::SupportsTriangleSorting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает HasFlags(EVertexFactoryFlags::SupportsTriangleSorting)
```

<a id="sym-1527380"></a>

## FVertexFactoryType::SupportsManualVertexFetch

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 428 · function

```
bool FVertexFactoryType::SupportsManualVertexFetch(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 428–431

```
430 Возвращает HasFlags(EVertexFactoryFlags::SupportsManualVertexFetch) && CheckManualVertexFetchSupport(InFeatureLevel)
```

<a id="sym-1527381"></a>

## FVertexFactoryType::CheckManualVertexFetchSupport

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 433 · prototype

```
bool FVertexFactoryType::CheckManualVertexFetchSupport(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522832)

<a id="sym-1527382"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 436 · function

```
uint32 GetTypeHash(const FVertexFactoryType * Type)
```

AST · строки 436–439

```
438 Возвращает Type ? GetTypeHash(Type->HashedName) : 0u
```

<a id="sym-1527383"></a>

## FVertexFactoryType::GetSourceHash

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 442 · prototype

```
const FSHAHash & FVertexFactoryType::GetSourceHash(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522833)

Комментарий исходника

```
Calculates a Hash based on this vertex factory type's source code and includes
```

<a id="sym-1527384"></a>

## FVertexFactoryType::ShouldCache

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 447 · function

```
bool FVertexFactoryType::ShouldCache(const FVertexFactoryShaderPermutationParameters & Parameters) const
```

AST · строки 447–450

```
449 Возвращает (*ShouldCacheRef)(Parameters)
```

<a id="sym-1527385"></a>

## FVertexFactoryType::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 457 · function

```
void FVertexFactoryType::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 457–477

```
460 Объявляет — FString VertexFactoryIncludeString = FString::Printf( TEXT("#include \"%s\""), GetShaderFilename() );
461 Вызывает OutEnvironment.IncludeVirtualPathToContentsMap.Add(TEXT("/Engine/Generated/VertexFactory.ush"), VertexFactoryIncludeString)
463 Если (IncludesFwdShaderFile())
465   Объявляет — FString VertexFactoryFwdIncludeString = FString::Printf(TEXT("#include \"%s\""), GetShaderFwdFilename());
466   Вызывает OutEnvironment.IncludeVirtualPathToContentsMap.Add(TEXT("/Engine/Generated/VertexFactoryFwd.ush"), VertexFactoryFwdIncludeString)
467   Вызывает OutEnvironment.SetDefine(TEXT("USE_VERTEX_FACTORY_FWD"), 1)
469 Иначе
471   Вызывает OutEnvironment.IncludeVirtualPathToContentsMap.Add(TEXT("/Engine/Generated/VertexFactoryFwd.ush"), TEXT("#include \"/Engine/Private/VertexFactoryDefaultFwd.ush\""))
474 Вызывает OutEnvironment.SetDefine(TEXT("HAS_PRIMITIVE_UNIFORM_BUFFER"), 1)
476 Вызывает (*ModifyCompilationEnvironmentRef)(Parameters, OutEnvironment)
```

<a id="sym-1527386"></a>

## FVertexFactoryType::ValidateCompiledResult

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 479 · function

```
void FVertexFactoryType::ValidateCompiledResult(EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors) const
```

AST · строки 479–482

```
481 Вызывает (*ValidateCompiledResultRef)(this, Platform, ParameterMap, OutErrors)
```

<a id="sym-1527387"></a>

## FVertexFactoryType::AddUniformBufferIncludesToEnvironment

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 485 · prototype

```
void FVertexFactoryType::AddUniformBufferIncludesToEnvironment(FShaderCompilerEnvironment & OutEnvironment,EShaderPlatform Platform) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522539)

Комментарий исходника

```
Adds include statements for uniform buffers that this shader type references, and builds a prefix for the shader file with the include statements.
```

<a id="sym-1527388"></a>

## FVertexFactoryType::GetReferencedUniformBuffers

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 487 · function

```
const TSet<const FShaderParametersMetadata * > & FVertexFactoryType::GetReferencedUniformBuffers() const
```

Границы Ctags · строки 487–490

```
489 Возвращает ReferencedUniformBuffers
```

<a id="sym-1527389"></a>

## FVertexFactoryType::UpdateReferencedUniformBufferNames

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 492 · prototype

```
void FVertexFactoryType::UpdateReferencedUniformBufferNames(const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522826)

<a id="sym-1527390"></a>

## operator <<

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 532 · prototype

```
FArchive & operator <<(FArchive & Ar,FVertexFactoryType * & TypeRef)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522834)

Комментарий исходника

```
Serializes a reference to a vertex factory type.
```

<a id="sym-1527391"></a>

## FindVertexFactoryType

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 538 · prototype

```
FVertexFactoryType * FindVertexFactoryType(const FHashedName & TypeName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522835)

Комментарий исходника

```
Find the vertex factory type with the given name.
@return NULL if no vertex factory type matched, otherwise a vertex factory type with a matching name.
```

<a id="sym-1527392"></a>

## FVertexFactoryTypeDependency::FVertexFactoryTypeDependency

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 596 · function

```
FVertexFactoryTypeDependency::FVertexFactoryTypeDependency()
```

AST · строки 596–596

```
596 Пустое тело функции.
```

<a id="sym-1527393"></a>

## operator <<

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 603 · function

```
FArchive & operator <<(FArchive & Ar,class FVertexFactoryTypeDependency & Ref)
```

Границы Ctags · строки 603–607

```
605 Операция — Ar << Ref.VertexFactoryTypeName << Ref.VFSourceHash
606 Возвращает Ar
```

<a id="sym-1527394"></a>

## FVertexFactoryTypeDependency::operator ==

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 609 · function

```
bool FVertexFactoryTypeDependency::operator ==(const FVertexFactoryTypeDependency & Reference) const
```

AST · строки 609–612

```
611 Возвращает VertexFactoryTypeName == Reference.VertexFactoryTypeName && VFSourceHash == Reference.VFSourceHash
```

<a id="sym-1527395"></a>

## FVertexFactoryTypeDependency::operator !=

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 614 · function

```
bool FVertexFactoryTypeDependency::operator !=(const FVertexFactoryTypeDependency & Reference) const
```

AST · строки 614–617

```
616 Возвращает !(*this == Reference)
```

<a id="sym-1527396"></a>

## FVertexFactoryTypeDependency::RefreshCachedSourceHash

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 620 · prototype

```
void FVertexFactoryTypeDependency::RefreshCachedSourceHash(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522836)

Комментарий исходника

```
Call GetShaderFileHash to get the cached value for the filename's hash in the current process.
```

<a id="sym-1527397"></a>

## FVertexFactoryTypeDependency::Save

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 625 · prototype

```
void FVertexFactoryTypeDependency::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522837)

Комментарий исходника

```
Compact binary API with hidden friend operator<<
```

<a id="sym-1527398"></a>

## FVertexFactoryTypeDependency::TryLoad

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 626 · prototype

```
bool FVertexFactoryTypeDependency::TryLoad(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522838)

<a id="sym-1527399"></a>

## operator <<

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 627 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FVertexFactoryTypeDependency & Value)
```

Границы Ctags · строки 627–631

```
629 Вызывает Value.Save(Writer)
630 Возвращает Writer
```

<a id="sym-1527400"></a>

## FCompareVertexFactoryTypes::operator ()

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 640 · function

```
bool FCompareVertexFactoryTypes::operator ()(const FVertexFactoryType & A,const FVertexFactoryType & B) const
```

AST · строки 640–649

```
642 Объявляет — int32 AL = FCString::Strlen(A.GetName());
643 Объявляет — int32 BL = FCString::Strlen(B.GetName());
644 Если ( AL == BL )
646   Возвращает FCString::Strncmp(A.GetName(), B.GetName(), AL) > 0
648 Возвращает AL > BL
```

<a id="sym-1527401"></a>

## FVertexFactory::FVertexFactory

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 658 · function

```
FVertexFactory::FVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 658–665

```
659 Инициализирует — : FRenderResource(InFeatureLevel)
661 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(PrimitiveIdStreamIndex); ++i)
663   Записывает в PrimitiveIdStreamIndex[i] значение INDEX_NONE
```

<a id="sym-1527402"></a>

## FVertexFactory::~FVertexFactory

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 667 · prototype

```
FVertexFactory::~FVertexFactory()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522840)

<a id="sym-1527403"></a>

## FVertexFactory::GetType

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 669 · function

```
FVertexFactoryType * FVertexFactory::GetType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 669–669

```
669 Возвращает nullptr
```

<a id="sym-1527404"></a>

## FVertexFactory::GetStreams

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 671 · prototype

```
void FVertexFactory::GetStreams(ERHIFeatureLevel::Type InFeatureLevel,EVertexInputStreamType VertexStreamType,FVertexInputStreamArray & OutVertexStreams) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522841)

<a id="sym-1527405"></a>

## FVertexFactory::OffsetInstanceStreams

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 673 · prototype

```
void FVertexFactory::OffsetInstanceStreams(uint32 InstanceOffset,EVertexInputStreamType VertexStreamType,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522842)

<a id="sym-1527406"></a>

## FVertexFactory::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 678 · function

```
void FVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 678–678

```
678 Пустое тело функции.
```

<a id="sym-1527407"></a>

## FVertexFactory::ValidateCompiledResult

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 683 · function

```
void FVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

AST · строки 683–683

```
683 Пустое тело функции.
```

<a id="sym-1527408"></a>

## FVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 688 · function

```
void FVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 688–688

```
688 Вызывает checkNoEntry()
```

<a id="sym-1527409"></a>

## FVertexFactory::ReleaseRHI

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 691 · prototype

```
void FVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522843)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1527410"></a>

## FVertexFactory::GetDeclaration

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 694 · function

```
FVertexDeclarationRHIRef & FVertexFactory::GetDeclaration()
```

Границы Ctags · строки 694–694

```
694 Возвращает Declaration
```

<a id="sym-1527411"></a>

## FVertexFactory::SetDeclaration

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 695 · function

```
void FVertexFactory::SetDeclaration(FVertexDeclarationRHIRef & NewDeclaration)
```

Выполняет присваивание Declaration из NewDeclaration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 695–695

```
695 Записывает в Declaration значение NewDeclaration
```

<a id="sym-1527412"></a>

## FVertexFactory::GetDeclaration

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 697 · function

```
const FVertexDeclarationRHIRef & FVertexFactory::GetDeclaration(EVertexInputStreamType InputStreamType) const
```

Границы Ctags · строки 697–707

```
699 Выбор ветви — switch (InputStreamType)
701   Ветка EVertexInputStreamType::Default
701     Возвращает Declaration
702   Ветка EVertexInputStreamType::PositionOnly
702     Возвращает PositionDeclaration
703   Ветка EVertexInputStreamType::PositionAndNormalOnly
703     Возвращает PositionAndNormalDeclaration
706 Возвращает Declaration
```

<a id="sym-1527413"></a>

## FVertexFactory::SupportsPositionOnlyStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 710 · function

```
bool FVertexFactory::SupportsPositionOnlyStream() const
```

AST · строки 710–710

```
710 Возвращает !!PositionStream.Num()
```

<a id="sym-1527414"></a>

## FVertexFactory::SupportsPositionAndNormalOnlyStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 713 · function

```
bool FVertexFactory::SupportsPositionAndNormalOnlyStream() const
```

AST · строки 713–713

```
713 Возвращает !!PositionAndNormalStream.Num()
```

<a id="sym-1527415"></a>

## FVertexFactory::SupportsNullPixelShader

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 716 · function

```
bool FVertexFactory::SupportsNullPixelShader() const
```

AST · строки 716–719

```
718 Возвращает GetType()->SupportsNullPixelShader()
```

<a id="sym-1527416"></a>

## FVertexFactory::SupportsTriangleSorting

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 721 · function

```
bool FVertexFactory::SupportsTriangleSorting() const
```

AST · строки 721–724

```
723 Возвращает GetType()->SupportsTriangleSorting()
```

<a id="sym-1527417"></a>

## FVertexFactory::GetTriangleSortingPositionSRV

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 726 · function

```
FShaderResourceViewRHIRef FVertexFactory::GetTriangleSortingPositionSRV() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 726–729

```
728 Возвращает nullptr
```

<a id="sym-1527418"></a>

## FVertexFactory::IsCoarseProxyMesh

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 732 · function

```
bool FVertexFactory::IsCoarseProxyMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 732–732

```
732 Возвращает false
```

<a id="sym-1527419"></a>

## FVertexFactory::RendersPrimitivesAsCameraFacingSprites

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 735 · function

```
bool FVertexFactory::RendersPrimitivesAsCameraFacingSprites() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 735–735

```
735 Возвращает false
```

<a id="sym-1527420"></a>

## FVertexFactory::NeedsDeclaration

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 737 · function

```
bool FVertexFactory::NeedsDeclaration() const
```

AST · строки 737–737

```
737 Возвращает bNeedsDeclaration
```

<a id="sym-1527421"></a>

## FVertexFactory::SupportsManualVertexFetch

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 739 · function

```
bool FVertexFactory::SupportsManualVertexFetch(const FStaticFeatureLevel InFeatureLevel) const
```

AST · строки 739–742

```
741 Возвращает GetType()->SupportsManualVertexFetch(InFeatureLevel)
```

<a id="sym-1527422"></a>

## FVertexFactory::GetPrimitiveIdStreamIndex

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 744 · function

```
int32 FVertexFactory::GetPrimitiveIdStreamIndex(const FStaticFeatureLevel InFeatureLevel,EVertexInputStreamType InputStreamType) const
```

AST · строки 744–747

```
746 Возвращает PrimitiveIdStreamIndex[TranslatePrimitiveIdStreamIndex(InFeatureLevel, InputStreamType)]
```

<a id="sym-1527423"></a>

## FVertexFactory::SupportsGPUScene

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 749 · function

```
bool FVertexFactory::SupportsGPUScene(const FStaticFeatureLevel InFeatureLevel) const
```

AST · строки 749–752

```
751 Возвращает GetType()->SupportsPrimitiveIdStream() && GetPrimitiveIdStreamIndex(InFeatureLevel, EVertexInputStreamType::Default) != INDEX_NONE
```

<a id="sym-1527424"></a>

## FVertexFactory::SetPrimitiveIdStreamIndex

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 755 · function

```
void FVertexFactory::SetPrimitiveIdStreamIndex(const FStaticFeatureLevel InFeatureLevel,EVertexInputStreamType InputStreamType,int32 StreamIndex)
```

AST · строки 755–759

```
757 Вызывает check(StreamIndex >= TNumericLimits<int8>::Min() && StreamIndex <= TNumericLimits<int8>::Max())
758 Записывает в PrimitiveIdStreamIndex[TranslatePrimitiveIdStreamIndex(InFeatureLevel, InputStreamType)] значение static_cast<int8>(StreamIndex)
```

<a id="sym-1527425"></a>

## FVertexFactory::AddPrimitiveIdStreamElement

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 761 · prototype

```
bool FVertexFactory::AddPrimitiveIdStreamElement(EVertexInputStreamType InputStreamType,FVertexDeclarationElementList & Elements,uint8 AttributeIndex,uint8 AttributeIndex_Mobile)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522844)

<a id="sym-1527426"></a>

## FVertexFactory::AccessStreamComponent

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 769 · function

```
FVertexElement FVertexFactory::AccessStreamComponent(const FVertexStreamComponent & Component,uint8 AttributeIndex)
```

Возвращает результат AccessStreamComponent с аргументами Component, AttributeIndex, Streams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает AccessStreamComponent(Component, AttributeIndex, Streams)
```

<a id="sym-1527427"></a>

## FVertexFactory::AccessStreamComponent

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 781 · prototype

```
FVertexElement FVertexFactory::AccessStreamComponent(const FVertexStreamComponent & Component,uint8 AttributeIndex,EVertexInputStreamType InputStreamType)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522845)

Комментарий исходника

```
Creates a vertex element for a vertex stream component.  Adds a unique position stream index for the vertex buffer used by the component.
@param Component - The vertex stream component.
@param Usage - The vertex element usage semantics.
@param AttributeIndex - The attribute index to which the stream component is bound.
@return The vertex element which corresponds to Component.
```

<a id="sym-1527428"></a>

## FVertexFactory::InitDeclaration

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 787 · prototype

```
void FVertexFactory::InitDeclaration(const FVertexDeclarationElementList & Elements,EVertexInputStreamType StreamType=EVertexInputStreamType::Default)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522846)

Комментарий исходника

```
Initializes the vertex declaration.
@param Elements - The elements of the vertex declaration.
```

<a id="sym-1527429"></a>

## FVertexFactory::AccessStreamComponent

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 799 · function

```
FVertexElement FVertexFactory::AccessStreamComponent(const FVertexStreamComponent & Component,uint8 AttributeIndex,VertexStreamListType & InOutStreams)
```

AST · строки 799–803

```
801 Объявляет — uint8 StreamIndex = AddVertexStream(Component, InOutStreams);
802 Возвращает FVertexElement(StreamIndex, Component.Offset, Component.Type, AttributeIndex, Component.Stride, EnumHasAnyFlags(EVertexStreamUsage::Instancing, Component.VertexStreamUsage))
```

<a id="sym-1527430"></a>

## FVertexFactory::AddVertexStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 806 · function

```
uint8 FVertexFactory::AddVertexStream(const FVertexStreamComponent & Component,VertexStreamListType & InOutStreams)
```

AST · строки 806–814

```
808 Объявляет — FVertexStream VertexStream;
809 Записывает в VertexStream.VertexBuffer значение Component.VertexBuffer
810 Записывает в VertexStream.Stride значение Component.Stride
811 Записывает в VertexStream.Offset значение Component.StreamOffset
812 Записывает в VertexStream.VertexStreamUsage значение Component.VertexStreamUsage
813 Возвращает (uint8)InOutStreams.AddUnique(VertexStream)
```

<a id="sym-1527431"></a>

## FVertexFactory::operator ==

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 827 · function

```
bool FVertexFactory::operator ==(const FVertexStream & A,const FVertexStream & B)
```

AST · строки 827–830

```
829 Возвращает A.VertexBuffer == B.VertexBuffer && A.Stride == B.Stride && A.Offset == B.Offset && A.VertexStreamUsage == B.VertexStreamUsage
```

<a id="sym-1527432"></a>

## FVertexFactory::FVertexStream::FVertexStream

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 832 · function

```
FVertexFactory::FVertexStream::FVertexStream()
```

AST · строки 832–834

```
833 Пустое тело функции.
```

<a id="sym-1527433"></a>

## FVertexFactory::TranslatePrimitiveIdStreamIndex

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 869 · function

```
int32 FVertexFactory::TranslatePrimitiveIdStreamIndex(const FStaticFeatureLevel InFeatureLevel,EVertexInputStreamType InputStreamType)
```

AST · строки 869–876

```
871 Ветка препроцессора — #if WITH_EDITOR
872   Возвращает static_cast<int32>(InputStreamType) + (InFeatureLevel <= ERHIFeatureLevel::ES3_1 ? static_cast<int32>(EVertexInputStreamType::Count) : 0)
873   Ветка препроцессора — #else
874     Возвращает static_cast<int32>(InputStreamType)
```

<a id="sym-1527434"></a>

## FPrimitiveIdDummyBuffer::InitRHI

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 887 · prototype

```
void FPrimitiveIdDummyBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522847)

<a id="sym-1527435"></a>

## FPrimitiveIdDummyBuffer::ReleaseRHI

Source/Runtime/RenderCore/Public/VertexFactory.h, строка 889 · function

```
void FPrimitiveIdDummyBuffer::ReleaseRHI()
```

AST · строки 889–893

```
891 Вызывает VertexBufferSRV.SafeRelease()
892 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1527436"></a>

## FVertexStreamComponent::FVertexStreamComponent

Source/Runtime/RenderCore/Public/VertexStreamComponent.h, строка 43 · function

```
FVertexStreamComponent::FVertexStreamComponent()
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-1527437"></a>

## FVertexStreamComponent::FVertexStreamComponent

Source/Runtime/RenderCore/Public/VertexStreamComponent.h, строка 49 · function

```
FVertexStreamComponent::FVertexStreamComponent(const FVertexBuffer * InVertexBuffer,uint32 InOffset,uint32 InStride,EVertexElementType InType,EVertexStreamUsage Usage=EVertexStreamUsage::Default)
```

AST · строки 49–59

```
49 Инициализирует — : VertexBuffer(InVertexBuffer), StreamOffset(0), Offset((uint8)InOffset), Stride((uint8)InStride), Type(InType), VertexStreamUsage(Usage)
57 Вызывает check(InStride <= 0xFF)
58 Вызывает check(InOffset <= 0xFF)
```

<a id="sym-1527438"></a>

## FVertexStreamComponent::FVertexStreamComponent

Source/Runtime/RenderCore/Public/VertexStreamComponent.h, строка 61 · function

```
FVertexStreamComponent::FVertexStreamComponent(const FVertexBuffer * InVertexBuffer,uint32 InStreamOffset,uint32 InOffset,uint32 InStride,EVertexElementType InType,EVertexStreamUsage Usage=EVertexStreamUsage::Default)
```

AST · строки 61–71

```
61 Инициализирует — : VertexBuffer(InVertexBuffer), StreamOffset(InStreamOffset), Offset((uint8)InOffset), Stride((uint8)InStride), Type(InType), VertexStreamUsage(Usage)
69 Вызывает check(InStride <= 0xFF)
70 Вызывает check(InOffset <= 0xFF)
```

<a id="sym-1527439"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/RenderCore/Public/VirtualTextureEnum.h, строка 23 · prototype

```
ENUM_RANGE_BY_COUNT(EVTProducerPriority,EVTProducerPriority::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1527440"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/RenderCore/Public/VirtualTextureEnum.h, строка 35 · prototype

```
ENUM_RANGE_BY_COUNT(EVTInvalidatePriority,EVTInvalidatePriority::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1527441"></a>

## FVirtualTextureProducerHandle::FVirtualTextureProducerHandle

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 35 · function

```
FVirtualTextureProducerHandle::FVirtualTextureProducerHandle()
```

AST · строки 35–35

```
35 Инициализирует — : PackedValue(0u)
35 Пустое тело функции.
```

<a id="sym-1527442"></a>

## FVirtualTextureProducerHandle::FVirtualTextureProducerHandle

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 36 · function

```
FVirtualTextureProducerHandle::FVirtualTextureProducerHandle(uint32 InPackedValue)
```

AST · строки 36–36

```
36 Инициализирует — : PackedValue(InPackedValue)
36 Пустое тело функции.
```

<a id="sym-1527443"></a>

## FVirtualTextureProducerHandle::FVirtualTextureProducerHandle

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 37 · function

```
FVirtualTextureProducerHandle::FVirtualTextureProducerHandle(uint32 InIndex,uint32 InMagic)
```

AST · строки 37–37

```
37 Инициализирует — : Index(InIndex), Magic(InMagic)
37 Пустое тело функции.
```

<a id="sym-1527444"></a>

## FVirtualTextureProducerHandle::IsValid

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 39 · function

```
bool FVirtualTextureProducerHandle::IsValid() const
```

Результат определяет оператор != для левого операнда PackedValue и правого операнда 0u.

AST · строки 39–39

```
39 Возвращает PackedValue != 0u
```

<a id="sym-1527445"></a>

## FVirtualTextureProducerHandle::IsNull

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 40 · function

```
bool FVirtualTextureProducerHandle::IsNull() const
```

Результат определяет оператор == для левого операнда PackedValue и правого операнда 0u.

AST · строки 40–40

```
40 Возвращает PackedValue == 0u
```

<a id="sym-1527446"></a>

## operator ==

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 49 · function

```
bool operator ==(const FVirtualTextureProducerHandle & Lhs,const FVirtualTextureProducerHandle & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.PackedValue и правого операнда Rhs.PackedValue.

AST · строки 49–49

```
49 Возвращает Lhs.PackedValue == Rhs.PackedValue
```

<a id="sym-1527447"></a>

## operator !=

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 50 · function

```
bool operator !=(const FVirtualTextureProducerHandle & Lhs,const FVirtualTextureProducerHandle & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.PackedValue и правого операнда Rhs.PackedValue.

AST · строки 50–50

```
50 Возвращает Lhs.PackedValue != Rhs.PackedValue
```

<a id="sym-1527448"></a>

## operator ==

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 99 · function

```
bool operator ==(const FAllocatedVTDescription & Lhs,const FAllocatedVTDescription & Rhs)
```

AST · строки 99–119

```
101 Если (Lhs.TileSize != Rhs.TileSize || Lhs.TileBorderSize != Rhs.TileBorderSize || Lhs.Dimensions != Rhs.Dimensions || Lhs.NumTextureLayers != Rhs.NumTextureLayers || Lhs.AllocatedAdaptiveBias != Rhs.AllocatedAdaptiveBias || Lhs.PackedFlags != Rhs.PackedFlags)
108   Возвращает false
110 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < Lhs.NumTextureLayers; ++LayerIndex)
112   Если (Lhs.ProducerHandle[LayerIndex] != Rhs.ProducerHandle[LayerIndex] || Lhs.ProducerLayerIndex[LayerIndex] != Rhs.ProducerLayerIndex[LayerIndex])
115     Возвращает false
118 Возвращает true
```

<a id="sym-1527449"></a>

## operator !=

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 120 · function

```
bool operator !=(const FAllocatedVTDescription & Lhs,const FAllocatedVTDescription & Rhs)
```

AST · строки 120–123

```
122 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1527450"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 125 · function

```
uint32 GetTypeHash(const FAllocatedVTDescription & Description)
```

AST · строки 125–139

```
127 Объявляет — uint32 Hash = GetTypeHash(Description.TileSize);
128 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.TileBorderSize))
129 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.Dimensions))
130 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.AllocatedAdaptiveBias))
131 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.NumTextureLayers))
132 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.PackedFlags))
133 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < Description.NumTextureLayers; ++LayerIndex)
135   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.ProducerHandle[LayerIndex].PackedValue))
136   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Description.ProducerLayerIndex[LayerIndex]))
138 Возвращает Hash
```

<a id="sym-1527451"></a>

## FVTProducerDescription::FVTProducerDescription

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 146 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVTProducerDescription::FVTProducerDescription()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522849)

<a id="sym-1527452"></a>

## FVTProducerDescription::FVTProducerDescription

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 147 · prototype

```
FVTProducerDescription::FVTProducerDescription(const FVTProducerDescription &)
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527453"></a>

## FVTProducerDescription::operator =

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 148 · prototype

```
FVTProducerDescription & FVTProducerDescription::operator =(const FVTProducerDescription &)
```

Явное объявление · строки 148–148

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1527454"></a>

## IVirtualTextureFinalizer::RenderFinalize

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 213 · function

```
void IVirtualTextureFinalizer::RenderFinalize(FRDGBuilder & GraphBuilder,ISceneRenderer * SceneRenderingContext)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1527455"></a>

## IVirtualTextureFinalizer::Finalize

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 215 · prototype

```
void IVirtualTextureFinalizer::Finalize(FRDGBuilder & GraphBuilder)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527456"></a>

## VTRequestPageStatus_HasData

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 240 · function

```
bool VTRequestPageStatus_HasData(EVTRequestPageStatus InStatus)
```

AST · строки 240–240

```
240 Возвращает InStatus == EVTRequestPageStatus::Pending || InStatus == EVTRequestPageStatus::Available
```

<a id="sym-1527457"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 254 · prototype

```
ENUM_CLASS_FLAGS(EVTProducePageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1527458"></a>

## FVTRequestPageResult::FVTRequestPageResult

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 258 · function

```
FVTRequestPageResult::FVTRequestPageResult(EVTRequestPageStatus InStatus=EVTRequestPageStatus::Invalid,uint64 InHandle=0u)
```

AST · строки 258–258

```
258 Инициализирует — : Handle(InHandle), Status(InStatus)
258 Пустое тело функции.
```

<a id="sym-1527459"></a>

## FVTProduceTargetLayer::FVTProduceTargetLayer

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 280 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVTProduceTargetLayer::FVTProduceTargetLayer()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527460"></a>

## FVTProduceTargetLayer::FVTProduceTargetLayer

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 281 · prototype

```
FVTProduceTargetLayer::FVTProduceTargetLayer(const FVTProduceTargetLayer &)
```

Явное объявление · строки 281–281

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527461"></a>

## FVTProduceTargetLayer::operator =

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 282 · prototype

```
FVTProduceTargetLayer & FVTProduceTargetLayer::operator =(const FVTProduceTargetLayer &)
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1527462"></a>

## IVirtualTexture::IVirtualTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 294 · function

```
IVirtualTexture::IVirtualTexture()
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-1527463"></a>

## IVirtualTexture::~IVirtualTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 295 · prototype

```
IVirtualTexture::~IVirtualTexture()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527464"></a>

## IVirtualTexture::GetLocalMipBias

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 305 · function

```
uint32 IVirtualTexture::GetLocalMipBias(uint8 vLevel,uint32 vAddress) const
```

AST · строки 305–305

```
305 Возвращает 0u
```

<a id="sym-1527465"></a>

## IVirtualTexture::IsPageStreamed

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 310 · prototype

```
bool IVirtualTexture::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527466"></a>

## IVirtualTexture::RequestPageData

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 323 · prototype

```
FVTRequestPageResult IVirtualTexture::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527467"></a>

## IVirtualTexture::ProducePageData

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 341 · prototype

```
IVirtualTextureFinalizer * IVirtualTexture::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527468"></a>

## IVirtualTexture::GatherProducePageDataTasks

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 350 · function

```
void IVirtualTexture::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

AST · строки 350–350

```
350 Пустое тело функции.
```

<a id="sym-1527469"></a>

## IVirtualTexture::GatherProducePageDataTasks

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 353 · function

```
void IVirtualTexture::GatherProducePageDataTasks(uint64 RequestHandle,FGraphEventArray & InOutTasks) const
```

Границы Ctags · строки 353–353

```
353 Пустое тело функции.
```

<a id="sym-1527470"></a>

## IVirtualTexture::DumpToConsole

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 356 · function

```
void IVirtualTexture::DumpToConsole(bool verbose)
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-1527471"></a>

## IVirtualTexture::OnRequestsCompleted

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 360 · function

```
void IVirtualTexture::OnRequestsCompleted()
```

AST · строки 360–360

```
360 Пустое тело функции.
```

<a id="sym-1527472"></a>

## IAllocatedVirtualTexture::IAllocatedVirtualTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 382 · function

```
IAllocatedVirtualTexture::IAllocatedVirtualTexture(const FAllocatedVTDescription & InDesc,uint32 InBlockWidthInTiles,uint32 InBlockHeightInTiles,uint32 InWidthInBlocks,uint32 InHeightInBlocks,uint32 InDepthInTiles)
```

AST · строки 382–403

```
388 Инициализирует — : Description(InDesc) , BlockWidthInTiles(InBlockWidthInTiles) , BlockHeightInTiles(InBlockHeightInTiles) , WidthInBlocks(InWidthInBlocks) , HeightInBlocks(InHeightInBlocks) , DepthInTiles(InDepthInTiles) , FrameDeleted(0u) , NumRefs(0) , bIsWaitingToMap(false) , PageTableFormat(EVTPageTableFormat::UInt32) , SpaceID(~0u) , MaxLevel(0u) , VirtualAddress(~0u) , VirtualPageX(~0u) , VirtualPageY(~0u)
403 Пустое тело функции.
```

<a id="sym-1527473"></a>

## IAllocatedVirtualTexture::GetPersistentHash

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 405 · prototype

```
uint32 IAllocatedVirtualTexture::GetPersistentHash() const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527474"></a>

## IAllocatedVirtualTexture::GetNumPageTableTextures

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 406 · prototype

```
uint32 IAllocatedVirtualTexture::GetNumPageTableTextures() const
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527475"></a>

## IAllocatedVirtualTexture::GetPageTableTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 407 · prototype

```
FRHITexture * IAllocatedVirtualTexture::GetPageTableTexture(uint32 InPageTableIndex) const
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527476"></a>

## IAllocatedVirtualTexture::GetPageTableIndirectionTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 408 · prototype

```
FRHITexture * IAllocatedVirtualTexture::GetPageTableIndirectionTexture() const
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527477"></a>

## IAllocatedVirtualTexture::GetPhysicalTextureSize

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 409 · prototype

```
uint32 IAllocatedVirtualTexture::GetPhysicalTextureSize(uint32 InLayerIndex) const
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527478"></a>

## IAllocatedVirtualTexture::GetPhysicalTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 410 · prototype

```
FRHITexture * IAllocatedVirtualTexture::GetPhysicalTexture(uint32 InLayerIndex) const
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527479"></a>

## IAllocatedVirtualTexture::GetPhysicalTextureSRV

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 411 · prototype

```
FRHIShaderResourceView * IAllocatedVirtualTexture::GetPhysicalTextureSRV(uint32 InLayerIndex,bool bSRGB) const
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527480"></a>

## IAllocatedVirtualTexture::GetPackedPageTableUniform

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 414 · prototype

```
void IAllocatedVirtualTexture::GetPackedPageTableUniform(FUintVector4 * OutUniform) const
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527481"></a>

## IAllocatedVirtualTexture::GetPackedUniform

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 416 · prototype

```
void IAllocatedVirtualTexture::GetPackedUniform(FUintVector4 * OutUniform,uint32 LayerIndex) const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527482"></a>

## IAllocatedVirtualTexture::DumpToConsole

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 418 · function

```
void IAllocatedVirtualTexture::DumpToConsole(bool bVerbose) const
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-1527483"></a>

## IAllocatedVirtualTexture::GetDescription

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 420 · function

```
const FAllocatedVTDescription & IAllocatedVirtualTexture::GetDescription() const
```

Границы Ctags · строки 420–420

```
420 Возвращает Description
```

<a id="sym-1527484"></a>

## IAllocatedVirtualTexture::GetProducerHandle

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 421 · function

```
const FVirtualTextureProducerHandle & IAllocatedVirtualTexture::GetProducerHandle(uint32 InLayerIndex) const
```

Границы Ctags · строки 421–421

```
421 Вызывает check(InLayerIndex < Description.NumTextureLayers)
421 Возвращает Description.ProducerHandle[InLayerIndex]
```

<a id="sym-1527485"></a>

## IAllocatedVirtualTexture::GetVirtualTileSize

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 423 · function

```
uint32 IAllocatedVirtualTexture::GetVirtualTileSize() const
```

AST · строки 423–423

```
423 Возвращает Description.TileSize
```

<a id="sym-1527486"></a>

## IAllocatedVirtualTexture::GetTileBorderSize

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 424 · function

```
uint32 IAllocatedVirtualTexture::GetTileBorderSize() const
```

AST · строки 424–424

```
424 Возвращает Description.TileBorderSize
```

<a id="sym-1527487"></a>

## IAllocatedVirtualTexture::GetPhysicalTileSize

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 425 · function

```
uint32 IAllocatedVirtualTexture::GetPhysicalTileSize() const
```

AST · строки 425–425

```
425 Возвращает Description.TileSize + Description.TileBorderSize * 2u
```

<a id="sym-1527488"></a>

## IAllocatedVirtualTexture::GetNumTextureLayers

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 426 · function

```
uint32 IAllocatedVirtualTexture::GetNumTextureLayers() const
```

AST · строки 426–426

```
426 Возвращает Description.NumTextureLayers
```

<a id="sym-1527489"></a>

## IAllocatedVirtualTexture::GetDimensions

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 427 · function

```
uint8 IAllocatedVirtualTexture::GetDimensions() const
```

AST · строки 427–427

```
427 Возвращает Description.Dimensions
```

<a id="sym-1527490"></a>

## IAllocatedVirtualTexture::GetWidthInBlocks

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 428 · function

```
uint32 IAllocatedVirtualTexture::GetWidthInBlocks() const
```

AST · строки 428–428

```
428 Возвращает WidthInBlocks
```

<a id="sym-1527491"></a>

## IAllocatedVirtualTexture::GetHeightInBlocks

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 429 · function

```
uint32 IAllocatedVirtualTexture::GetHeightInBlocks() const
```

AST · строки 429–429

```
429 Возвращает HeightInBlocks
```

<a id="sym-1527492"></a>

## IAllocatedVirtualTexture::GetBlockWidthInTiles

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 430 · function

```
uint32 IAllocatedVirtualTexture::GetBlockWidthInTiles() const
```

AST · строки 430–430

```
430 Возвращает BlockWidthInTiles
```

<a id="sym-1527493"></a>

## IAllocatedVirtualTexture::GetBlockHeightInTiles

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 431 · function

```
uint32 IAllocatedVirtualTexture::GetBlockHeightInTiles() const
```

AST · строки 431–431

```
431 Возвращает BlockHeightInTiles
```

<a id="sym-1527494"></a>

## IAllocatedVirtualTexture::GetWidthInTiles

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 432 · function

```
uint32 IAllocatedVirtualTexture::GetWidthInTiles() const
```

AST · строки 432–432

```
432 Возвращает BlockWidthInTiles * WidthInBlocks
```

<a id="sym-1527495"></a>

## IAllocatedVirtualTexture::GetHeightInTiles

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 433 · function

```
uint32 IAllocatedVirtualTexture::GetHeightInTiles() const
```

AST · строки 433–433

```
433 Возвращает BlockHeightInTiles * HeightInBlocks
```

<a id="sym-1527496"></a>

## IAllocatedVirtualTexture::GetDepthInTiles

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 434 · function

```
uint32 IAllocatedVirtualTexture::GetDepthInTiles() const
```

AST · строки 434–434

```
434 Возвращает DepthInTiles
```

<a id="sym-1527497"></a>

## IAllocatedVirtualTexture::GetWidthInPixels

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 435 · function

```
uint32 IAllocatedVirtualTexture::GetWidthInPixels() const
```

AST · строки 435–435

```
435 Возвращает GetWidthInTiles() * Description.TileSize
```

<a id="sym-1527498"></a>

## IAllocatedVirtualTexture::GetHeightInPixels

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 436 · function

```
uint32 IAllocatedVirtualTexture::GetHeightInPixels() const
```

AST · строки 436–436

```
436 Возвращает GetHeightInTiles() * Description.TileSize
```

<a id="sym-1527499"></a>

## IAllocatedVirtualTexture::GetDepthInPixels

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 437 · function

```
uint32 IAllocatedVirtualTexture::GetDepthInPixels() const
```

AST · строки 437–437

```
437 Возвращает DepthInTiles * Description.TileSize
```

<a id="sym-1527500"></a>

## IAllocatedVirtualTexture::GetSpaceID

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 438 · function

```
uint32 IAllocatedVirtualTexture::GetSpaceID() const
```

AST · строки 438–438

```
438 Возвращает SpaceID
```

<a id="sym-1527501"></a>

## IAllocatedVirtualTexture::GetVirtualAddress

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 439 · function

```
uint32 IAllocatedVirtualTexture::GetVirtualAddress() const
```

AST · строки 439–439

```
439 Возвращает VirtualAddress
```

<a id="sym-1527502"></a>

## IAllocatedVirtualTexture::GetVirtualPageX

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 440 · function

```
uint32 IAllocatedVirtualTexture::GetVirtualPageX() const
```

AST · строки 440–440

```
440 Возвращает VirtualPageX
```

<a id="sym-1527503"></a>

## IAllocatedVirtualTexture::GetVirtualPageY

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 441 · function

```
uint32 IAllocatedVirtualTexture::GetVirtualPageY() const
```

AST · строки 441–441

```
441 Возвращает VirtualPageY
```

<a id="sym-1527504"></a>

## IAllocatedVirtualTexture::GetMaxLevel

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 442 · function

```
uint32 IAllocatedVirtualTexture::GetMaxLevel() const
```

AST · строки 442–442

```
442 Возвращает MaxLevel
```

<a id="sym-1527505"></a>

## IAllocatedVirtualTexture::GetAllocatedAdaptiveBias

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 443 · function

```
uint32 IAllocatedVirtualTexture::GetAllocatedAdaptiveBias() const
```

AST · строки 443–443

```
443 Возвращает Description.AllocatedAdaptiveBias
```

<a id="sym-1527506"></a>

## IAllocatedVirtualTexture::GetPageTableFormat

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 444 · function

```
EVTPageTableFormat IAllocatedVirtualTexture::GetPageTableFormat() const
```

AST · строки 444–444

```
444 Возвращает PageTableFormat
```

<a id="sym-1527507"></a>

## IAllocatedVirtualTexture::Destroy

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 448 · prototype

```
void IAllocatedVirtualTexture::Destroy(class FVirtualTextureSystem * InSystem)
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527508"></a>

## IAllocatedVirtualTexture::TryMapLockedTiles

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 449 · prototype

```
bool IAllocatedVirtualTexture::TryMapLockedTiles(class FVirtualTextureSystem * InSystem) const
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527509"></a>

## IAllocatedVirtualTexture::~IAllocatedVirtualTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 450 · prototype

```
IAllocatedVirtualTexture::~IAllocatedVirtualTexture()
```

Явное объявление · строки 450–450

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527510"></a>

## IAdaptiveVirtualTexture::GetAllocatedVirtualTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 479 · prototype

```
IAllocatedVirtualTexture * IAdaptiveVirtualTexture::GetAllocatedVirtualTexture()
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527511"></a>

## IAdaptiveVirtualTexture::~IAdaptiveVirtualTexture

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 483 · prototype

```
IAdaptiveVirtualTexture::~IAdaptiveVirtualTexture()
```

Явное объявление · строки 483–483

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527512"></a>

## IAdaptiveVirtualTexture::GetSpaceID

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 484 · prototype

```
int32 IAdaptiveVirtualTexture::GetSpaceID() const
```

Явное объявление · строки 484–484

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527513"></a>

## IAdaptiveVirtualTexture::Destroy

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 485 · prototype

```
void IAdaptiveVirtualTexture::Destroy(class FVirtualTextureSystem * InSystem)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527514"></a>

## FVirtualTextureLocalTile::FVirtualTextureLocalTile

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 501 · function

```
FVirtualTextureLocalTile::FVirtualTextureLocalTile()
```

AST · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-1527515"></a>

## FVirtualTextureLocalTile::FVirtualTextureLocalTile

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 502 · function

```
FVirtualTextureLocalTile::FVirtualTextureLocalTile(const FVirtualTextureProducerHandle & InProducerHandle,uint32 InLocal_vAddress,uint8 InLocal_vLevel)
```

AST · строки 502–508

```
503 Инициализирует — : PackedProducerHandle(InProducerHandle.PackedValue) , Local_vAddress(InLocal_vAddress) , Local_vLevel(InLocal_vLevel) , Pad(0)
507 Пустое тело функции.
```

<a id="sym-1527516"></a>

## FVirtualTextureLocalTile::FVirtualTextureLocalTile

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 509 · function

```
FVirtualTextureLocalTile::FVirtualTextureLocalTile(uint64 InPackedValue)
```

AST · строки 509–513

```
510 Инициализирует — : PackedValue(InPackedValue)
512 Записывает в Pad значение 0
```

<a id="sym-1527517"></a>

## FVirtualTextureLocalTile::GetProducerHandle

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 515 · function

```
FVirtualTextureProducerHandle FVirtualTextureLocalTile::GetProducerHandle() const
```

Возвращает результат FVirtualTextureProducerHandle с аргументами PackedProducerHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–515

```
515 Возвращает FVirtualTextureProducerHandle(PackedProducerHandle)
```

<a id="sym-1527518"></a>

## operator ==

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 527 · function

```
bool operator ==(const FVirtualTextureLocalTile & Lhs,const FVirtualTextureLocalTile & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.PackedValue и правого операнда Rhs.PackedValue.

AST · строки 527–527

```
527 Возвращает Lhs.PackedValue == Rhs.PackedValue
```

<a id="sym-1527519"></a>

## operator !=

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 528 · function

```
bool operator !=(const FVirtualTextureLocalTile & Lhs,const FVirtualTextureLocalTile & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.PackedValue и правого операнда Rhs.PackedValue.

AST · строки 528–528

```
528 Возвращает Lhs.PackedValue != Rhs.PackedValue
```

<a id="sym-1527520"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 529 · function

```
uint32 GetTypeHash(const FVirtualTextureLocalTile & T)
```

Возвращает результат GetTypeHash с аргументами T.PackedValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–529

```
529 Возвращает GetTypeHash(T.PackedValue)
```

<a id="sym-1527521"></a>

## FVirtualTextureLocalTile::GetMurmurHash

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 530 · function

```
uint16 FVirtualTextureLocalTile::GetMurmurHash() const
```

AST · строки 530–530

```
530 Возвращает static_cast<uint16>(MurmurFinalize64(PackedValue))
```

<a id="sym-1527522"></a>

## FVirtualTextureLocalTileRequest::FVirtualTextureLocalTileRequest

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 539 · function

```
FVirtualTextureLocalTileRequest::FVirtualTextureLocalTileRequest()
```

AST · строки 539–539

```
539 Пустое тело функции.
```

<a id="sym-1527523"></a>

## FVirtualTextureLocalTileRequest::FVirtualTextureLocalTileRequest

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 540 · function

```
FVirtualTextureLocalTileRequest::FVirtualTextureLocalTileRequest(const FVirtualTextureLocalTile & InTile,EVTProducerPriority InProducerPriority,EVTInvalidatePriority InInvalidatePriority)
```

AST · строки 540–547

```
541 Инициализирует — : TilePackedValue(InTile.PackedValue) , ProducerPriority(static_cast<uint64>(InProducerPriority)) , InvalidatePriority(static_cast<uint64>(InInvalidatePriority))
545 Вызывает checkSlow(InTile == GetTile())
546 Вызывает ValidatePriorities()
```

<a id="sym-1527524"></a>

## FVirtualTextureLocalTileRequest::GetTile

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 549 · function

```
FVirtualTextureLocalTile FVirtualTextureLocalTileRequest::GetTile() const
```

Возвращает результат FVirtualTextureLocalTile с аргументами TilePackedValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает FVirtualTextureLocalTile(TilePackedValue)
```

<a id="sym-1527525"></a>

## FVirtualTextureLocalTileRequest::GetProducerPriority

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 550 · function

```
EVTProducerPriority FVirtualTextureLocalTileRequest::GetProducerPriority() const
```

AST · строки 550–550

```
550 Возвращает static_cast<EVTProducerPriority>(ProducerPriority)
```

<a id="sym-1527526"></a>

## FVirtualTextureLocalTileRequest::GetInvalidatePriority

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 551 · function

```
EVTInvalidatePriority FVirtualTextureLocalTileRequest::GetInvalidatePriority() const
```

AST · строки 551–551

```
551 Возвращает static_cast<EVTInvalidatePriority>(InvalidatePriority)
```

<a id="sym-1527527"></a>

## FVirtualTextureLocalTileRequest::MergeWith

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 553 · function

```
FVirtualTextureLocalTileRequest & FVirtualTextureLocalTileRequest::MergeWith(const FVirtualTextureLocalTileRequest & InOther)
```

Границы Ctags · строки 553–563

```
556 Записывает в ProducerPriority значение FMath::Max(ProducerPriority, InOther.ProducerPriority)
557 Записывает в InvalidatePriority значение FMath::Max(InvalidatePriority, InOther.InvalidatePriority)
559 Вызывает checkSlow(*this == InOther)
560 Вызывает checkSlow(GetTile() == InOther.GetTile())
561 Вызывает ValidatePriorities()
562 Возвращает *this
```

<a id="sym-1527528"></a>

## operator ==

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 575 · function

```
bool operator ==(const FVirtualTextureLocalTileRequest & Lhs,const FVirtualTextureLocalTileRequest & Rhs)
```

AST · строки 575–575

```
575 Возвращает Lhs.GetIdentity() == Rhs.GetIdentity()
```

<a id="sym-1527529"></a>

## operator !=

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 576 · function

```
bool operator !=(const FVirtualTextureLocalTileRequest & Lhs,const FVirtualTextureLocalTileRequest & Rhs)
```

AST · строки 576–576

```
576 Возвращает Lhs.GetIdentity() != Rhs.GetIdentity()
```

<a id="sym-1527530"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 577 · function

```
uint32 GetTypeHash(const FVirtualTextureLocalTileRequest & T)
```

AST · строки 577–577

```
577 Возвращает GetTypeHash(T.GetIdentity())
```

<a id="sym-1527531"></a>

## FVirtualTextureLocalTileRequest::GetIdentity

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 578 · function

```
uint64 FVirtualTextureLocalTileRequest::GetIdentity() const
```

AST · строки 578–578

```
578 Возвращает TilePackedValue
```

<a id="sym-1527532"></a>

## FVirtualTextureLocalTileRequest::GetMurmurHash

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 579 · function

```
uint16 FVirtualTextureLocalTileRequest::GetMurmurHash() const
```

AST · строки 579–579

```
579 Возвращает static_cast<uint16>(MurmurFinalize64(GetIdentity()))
```

<a id="sym-1527533"></a>

## FVirtualTextureLocalTileRequest::ValidatePriorities

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 582 · prototype

```
void FVirtualTextureLocalTileRequest::ValidatePriorities() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522850)

<a id="sym-1527534"></a>

## AddOrMergeTileRequest

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 589 · function

```
FVirtualTextureLocalTileRequest & AddOrMergeTileRequest(const FVirtualTextureLocalTileRequest & InTileRequest,TSet<FVirtualTextureLocalTileRequest> & TileRequests)
```

Границы Ctags · строки 589–599

```
591 Объявляет — bool bAlreadyInSet = false;
592 Объявляет — FVirtualTextureLocalTileRequest& Result = TileRequests.FindOrAdd(InTileRequest, &bAlreadyInSet);
593 Если (bAlreadyInSet)
596   Вызывает Result.MergeWith(InTileRequest)
598 Возвращает Result
```

<a id="sym-1527535"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/RenderCore/Public/VirtualTexturing.h, строка 601 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVirtualTexturing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1527536"></a>

## FVisualizeTexture::FVisualizeTexture

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 27 · prototype

```
FVisualizeTexture::FVisualizeTexture()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527537"></a>

## FVisualizeTexture::ParseCommands

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 29 · prototype

```
void FVisualizeTexture::ParseCommands(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522851)

<a id="sym-1527538"></a>

## FVisualizeTexture::DebugLogOnCrash

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 31 · prototype

```
void FVisualizeTexture::DebugLogOnCrash()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522852)

<a id="sym-1527539"></a>

## FVisualizeTexture::GetTextureInfos_GameThread

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 33 · prototype

```
void FVisualizeTexture::GetTextureInfos_GameThread(TArray<FString> & Infos) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522853)

<a id="sym-1527540"></a>

## FVisualizeTexture::BeginFrameRenderThread

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 36 · prototype

```
void FVisualizeTexture::BeginFrameRenderThread()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522868)

<a id="sym-1527541"></a>

## FVisualizeTexture::BeginViewRenderThread

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 37 · prototype

```
void FVisualizeTexture::BeginViewRenderThread(ERHIFeatureLevel::Type InFeatureLevel,int32 UniqueId,const TCHAR * Description,bool bIsSceneCapture,bool bIsReflectionCapture=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522870)

<a id="sym-1527542"></a>

## FVisualizeTexture::SetSceneTextures

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 38 · prototype

```
void FVisualizeTexture::SetSceneTextures(const TArray<FRDGTextureRef> & InSceneTextures,FIntPoint InFamilySize,const TArray<FIntRect> & InFamilyViewRects)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522871)

<a id="sym-1527543"></a>

## FVisualizeTexture::EndViewRenderThread

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 39 · prototype

```
void FVisualizeTexture::EndViewRenderThread()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522873)

<a id="sym-1527544"></a>

## FVisualizeTexture::EndFrameRenderThread

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 40 · prototype

```
void FVisualizeTexture::EndFrameRenderThread()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522874)

<a id="sym-1527545"></a>

## FVisualizeTexture::SetCheckPoint

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 43 · prototype

```
void FVisualizeTexture::SetCheckPoint(FRDGBuilder & GraphBuilder,IPooledRenderTarget * PooledRenderTarget)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522876)

Комментарий исходника

```
Creates a new checkpoint (e.g. "SceneDepth@N") for the pooled render target. A null parameter is a no-op.
```

<a id="sym-1527546"></a>

## FVisualizeTexture::SetCheckPoint

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 44 · prototype

```
void FVisualizeTexture::SetCheckPoint(FRHICommandListImmediate & RHICmdList,IPooledRenderTarget * PooledRenderTarget)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522877)

<a id="sym-1527547"></a>

## FVisualizeTexture::BeginFrameRenderThread

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 46 · function

```
void FVisualizeTexture::BeginFrameRenderThread()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1527548"></a>

## FVisualizeTexture::EndFrameRenderThread

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 47 · function

```
void FVisualizeTexture::EndFrameRenderThread()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1527549"></a>

## FVisualizeTexture::SetCheckPoint

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 49 · function

```
void FVisualizeTexture::SetCheckPoint(FRDGBuilder & GraphBuilder,IPooledRenderTarget * PooledRenderTarget)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1527550"></a>

## FVisualizeTexture::SetCheckPoint

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 50 · function

```
void FVisualizeTexture::SetCheckPoint(FRHICommandListImmediate & RHICmdList,IPooledRenderTarget * PooledRenderTarget)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1527551"></a>

## FVisualizeTexture::IsActive

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 53 · function

```
bool FVisualizeTexture::IsActive() const
```

AST · строки 53–60

```
55 Ветка препроцессора — #if SUPPORTS_VISUALIZE_TEXTURE
56   Возвращает State != EState::Inactive
57   Ветка препроцессора — #else
58     Возвращает false
```

<a id="sym-1527552"></a>

## FVisualizeTexture::IsRequestedView

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 62 · function

```
bool FVisualizeTexture::IsRequestedView() const
```

AST · строки 62–69

```
64 Ветка препроцессора — #if SUPPORTS_VISUALIZE_TEXTURE
65   Возвращает bIsRequestedView
66   Ветка препроцессора — #else
67     Возвращает false
```

<a id="sym-1527553"></a>

## FVisualizeTexture::IsNamedView

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 72 · prototype

```
bool FVisualizeTexture::IsNamedView(const TCHAR * Name) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522879)

Комментарий исходника

```
Returns whether the given actor Name (from GetActorNameOrLabel()) is currently being visualized.
```

<a id="sym-1527554"></a>

## FVisualizeTexture::AddVisualizeTexturePass

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 76 · prototype

```
FRDGTextureRef FVisualizeTexture::AddVisualizeTexturePass(FRDGBuilder & GraphBuilder,class FGlobalShaderMap * ShaderMap,const FRDGTextureRef InputTexture,bool bUseConfig=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522880)

Комментарий исходника

```
bUseConfig specifies that the active configuration settings should be used to visualize the texture.  This includes checking to
make sure the texture is active in the config, and pulling settings (such as mip level) from the config.
```

<a id="sym-1527555"></a>

## FVisualizeTexture::AddVisualizeTextureAlphaPass

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 82 · prototype

```
FRDGTextureRef FVisualizeTexture::AddVisualizeTextureAlphaPass(FRDGBuilder & GraphBuilder,class FGlobalShaderMap * ShaderMap,const FRDGTextureRef InputTexture)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522881)

<a id="sym-1527556"></a>

## FVisualizeTexture::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 94 · prototype

```
FVisualizeTexture::FRIEND_ENUM_CLASS_FLAGS(EFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1527557"></a>

## FVisualizeTexture::DisplayHelp

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 151 · prototype

```
void FVisualizeTexture::DisplayHelp(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522854)

<a id="sym-1527558"></a>

## FVisualizeTexture::DisplayPoolResourceListToLog

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 152 · prototype

```
void FVisualizeTexture::DisplayPoolResourceListToLog(ESortBy SortBy)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 249](symbols-1523.md#sym-1522851) · [строка 297](symbols-1523.md#sym-1522852)

<a id="sym-1527559"></a>

## FVisualizeTexture::DisplayResourceListToLog

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 153 · prototype

```
void FVisualizeTexture::DisplayResourceListToLog(const TOptional<FWildcardString> & Wildcard)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522857)

<a id="sym-1527560"></a>

## FVisualizeTexture::DisplayViewListToLog

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 154 · prototype

```
void FVisualizeTexture::DisplayViewListToLog()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522858)

<a id="sym-1527561"></a>

## FVisualizeTexture::ShouldCapture

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 157 · prototype

```
TOptional<uint32> FVisualizeTexture::ShouldCapture(const TCHAR * DebugName,uint32 MipIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522872)

Комментарий исходника

```
Determine whether a texture should be captured for debugging purposes and return the capture id if needed.
```

<a id="sym-1527562"></a>

## FVisualizeTexture::AddVisualizeTexturePass

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 176 · prototype

```
FRDGTextureRef FVisualizeTexture::AddVisualizeTexturePass(FRDGBuilder & GraphBuilder,class FGlobalShaderMap * ShaderMap,const FRDGTextureRef InputTexture,const FConfig & Config,EInputValueMapping InputValueMapping,uint32 CaptureId)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522865)

Комментарий исходника

```
Adds a pass to visualize a texture.
```

<a id="sym-1527563"></a>

## FVisualizeTexture::CreateContentCapturePass

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 185 · prototype

```
void FVisualizeTexture::CreateContentCapturePass(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,uint32 CaptureId)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522866)

Комментарий исходника

```
Create a pass capturing a texture.
```

<a id="sym-1527564"></a>

## FVisualizeTexture::ReleaseRHI

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 187 · prototype

```
void FVisualizeTexture::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522864)

<a id="sym-1527565"></a>

## FVisualizeTexture::Visualize

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 189 · prototype

```
void FVisualizeTexture::Visualize(const FString & InName,TOptional<uint32> InVersion={})
```

[Разбор связанной реализации](symbols-1523.md#sym-1522878)

<a id="sym-1527566"></a>

## FVisualizeTexture::GetVersionCount

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 191 · prototype

```
uint32 FVisualizeTexture::GetVersionCount(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522875)

<a id="sym-1527567"></a>

## FVisualizeTexture::FCaptured::FCaptured

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 215 · function

```
FVisualizeTexture::FCaptured::FCaptured()
```

AST · строки 215–218

```
217 Записывает в Desc.DebugName значение TEXT("VisualizeTexture")
```

<a id="sym-1527568"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/VisualizeTexture.h, строка 242 · prototype

```
ENUM_CLASS_FLAGS(FVisualizeTexture::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1527569"></a>

## GetCustomDepthPassLocation

Source/Runtime/Renderer/Internal/CustomDepthRendering.h, строка 20 · prototype

```
ECustomDepthPassLocation GetCustomDepthPassLocation(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528279)

Комментарий исходника

```
Returns the location in the frame where custom depth is rendered.
```

<a id="sym-1527570"></a>

## FCustomDepthTextures::Create

Source/Runtime/Renderer/Internal/CustomDepthRendering.h, строка 24 · prototype

```
FCustomDepthTextures FCustomDepthTextures::Create(FRDGBuilder & GraphBuilder,FIntPoint CustomDepthExtent,EShaderPlatform ShaderPlatform,bool bRequireMultiView,uint16 MobileMultiViewRenderTargetNumLayers)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528281)

<a id="sym-1527571"></a>

## FCustomDepthTextures::IsValid

Source/Runtime/Renderer/Internal/CustomDepthRendering.h, строка 25 · function

```
bool FCustomDepthTextures::IsValid() const
```

Результат определяет оператор != для левого операнда Depth и правого операнда nullptr.

AST · строки 25–28

```
27 Возвращает Depth != nullptr
```

<a id="sym-1527572"></a>

## FMaterialCacheMeshProcessor::FMaterialCacheMeshProcessor

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 28 · prototype

```
FMaterialCacheMeshProcessor::FMaterialCacheMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FGuid & TagGuid,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InPassDrawRenderState,FMeshPassDrawListContext * InDrawListContext,const FMaterialRenderProxy * OverrideLayerMaterialProxy)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534791)

<a id="sym-1527573"></a>

## FMaterialCacheMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 31 · prototype

```
void FMaterialCacheMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534787)

Комментарий исходника

```
FMeshPassProcessor
```

<a id="sym-1527574"></a>

## FMaterialCacheMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 32 · prototype

```
void FMaterialCacheMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534788)

<a id="sym-1527575"></a>

## FMaterialCacheMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 35 · prototype

```
bool FMaterialCacheMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534784)

<a id="sym-1527576"></a>

## FMaterialCacheMeshPassContext::AddCommand

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 50 · prototype

```
FMeshDrawCommand & FMaterialCacheMeshPassContext::AddCommand(FMeshDrawCommand & Initializer,uint32 NumElements)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534789)

Комментарий исходника

```
FMeshPassDrawListContext
```

<a id="sym-1527577"></a>

## FMaterialCacheMeshPassContext::FinalizeCommand

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 51 · prototype

```
void FMaterialCacheMeshPassContext::FinalizeCommand(const FMeshBatch & MeshBatch,int32 BatchElementIndex,const FMeshDrawCommandPrimitiveIdInfo & IdInfo,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,FMeshDrawCommandSortKey SortKey,EFVisibleMeshDrawCommandFlags Flags,const FGraphicsMinimalPipelineStateInitializer & PipelineState,const FMeshProcessorShaders * ShadersForDebugging,FMeshDrawCommand & MeshDrawCommand)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534790)

<a id="sym-1527578"></a>

## IsMaterialCacheMaterialReady

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 63 · prototype

```
bool IsMaterialCacheMaterialReady(EShaderPlatform InShaderPlatform,const FPrimitiveSceneProxy * Proxy)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534786)

Комментарий исходника

```
Check if all materials needed for caching are ready, only relevant for editor
```

<a id="sym-1527579"></a>

## CreateMaterialCacheStaticLayerDrawCommand

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 67 · prototype

```
bool CreateMaterialCacheStaticLayerDrawCommand(FScene & Scene,const FPrimitiveSceneProxy * Proxy,const FMaterialRenderProxy * MaterialRenderProxy,const FStaticMeshBatch & MeshBatch,const FGuid & TagGuid,FMaterialCacheMeshDrawCommand & OutMeshCommand)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534792)

Комментарий исходника

```
Create a static mesh command with a layer material
```

<a id="sym-1527580"></a>

## CreateMaterialCacheComputeLayerShadingCommand

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheMeshProcessor.h, строка 78 · prototype

```
bool CreateMaterialCacheComputeLayerShadingCommand(const FScene & Scene,const FPrimitiveSceneProxy * SceneProxy,const FMaterialRenderProxy * Material,bool bAllowDefaultFallback,const FGuid & TagGuid,FRHICommandListBase & RHICmdList,FMaterialCacheLayerShadingCSCommand & OutShadingCommand)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534782)

Комментарий исходника

```
Create a compute shading command with a layer material
```

<a id="sym-1527581"></a>

## FMaterialCachePrimitiveCachedLayerCommands::FMaterialCachePrimitiveCachedLayerCommands

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCachePrimitiveData.h, строка 12 · prototype

```
FMaterialCachePrimitiveCachedLayerCommands::FMaterialCachePrimitiveCachedLayerCommands()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527582"></a>

## FMaterialCachePrimitiveCachedLayerCommands::UE_NONCOPYABLE

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCachePrimitiveData.h, строка 15 · prototype

```
FMaterialCachePrimitiveCachedLayerCommands::UE_NONCOPYABLE(FMaterialCachePrimitiveCachedLayerCommands)
```

[Одноимённые определения макроса](macros.md#macro-1969)

Комментарий исходника

```
No copy or move construction
```

<a id="sym-1527583"></a>

## MaterialCacheEnqueuePages

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheRenderer.h, строка 38 · prototype

```
void MaterialCacheEnqueuePages(FRDGBuilder & GraphBuilder,const FMaterialCacheTagLayout & TagLayout,const FMaterialCacheSetup & Setup,const TArrayView<FMaterialCachePageEntry> & Pages)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534842)

Комментарий исходника

```
Enqueue a set of pages for rendering
```

<a id="sym-1527584"></a>

## MaterialCacheRenderPages

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheRenderer.h, строка 46 · prototype

```
void MaterialCacheRenderPages(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534843)

Комментарий исходника

```
Process all enqueued pages
```

<a id="sym-1527585"></a>

## FMaterialCacheSceneExtension::FMaterialCacheSceneExtension

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 23 · prototype

```
FMaterialCacheSceneExtension::FMaterialCacheSceneExtension(FScene & InScene)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534850)

<a id="sym-1527586"></a>

## FMaterialCacheSceneExtension::GetPrimitiveData

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 26 · prototype

```
FMaterialCachePrimitiveData * FMaterialCacheSceneExtension::GetPrimitiveData(FPrimitiveComponentId PrimitiveComponentId) const
```

[Разбор связанной реализации](symbols-1535.md#sym-1534853)

Комментарий исходника

```
Get the primitive data associated with a primitive id, nullptr if not found
```

<a id="sym-1527587"></a>

## FMaterialCacheSceneExtension::GetAllocationSceneData

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 29 · prototype

```
FMaterialCacheAllocationSceneData * FMaterialCacheSceneExtension::GetAllocationSceneData(FMaterialCacheVirtualTextureAllocation * Allocation) const
```

[Разбор связанной реализации](symbols-1535.md#sym-1534854)

Комментарий исходника

```
Get the allocation scene data, nullptr if not found
```

<a id="sym-1527588"></a>

## FMaterialCacheSceneExtension::UpdateTagUniforms

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 32 · prototype

```
void FMaterialCacheSceneExtension::UpdateTagUniforms(FPrimitiveComponentId PrimitiveComponentId)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534855)

Комментарий исходника

```
Update the uniform data of a specific primitive
```

<a id="sym-1527589"></a>

## FMaterialCacheSceneExtension::UpdateTagUniforms

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 35 · prototype

```
void FMaterialCacheSceneExtension::UpdateTagUniforms(FMaterialCacheVirtualTextureAllocation * Allocation)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534856)

Комментарий исходника

```
Update the uniform data of a specific primitive
```

<a id="sym-1527590"></a>

## FMaterialCacheSceneExtension::Register

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 38 · prototype

```
void FMaterialCacheSceneExtension::Register(FMaterialCacheVirtualTextureAllocation * Allocation)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534857)

Комментарий исходника

```
Register a new allocation
```

<a id="sym-1527591"></a>

## FMaterialCacheSceneExtension::Unregister

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 41 · prototype

```
void FMaterialCacheSceneExtension::Unregister(FMaterialCacheVirtualTextureAllocation * Allocation)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534858)

Комментарий исходника

```
Unregister an allocation, removing primitive associations
```

<a id="sym-1527592"></a>

## FMaterialCacheSceneExtension::ClearCachedPrimitiveData

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 44 · prototype

```
void FMaterialCacheSceneExtension::ClearCachedPrimitiveData()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534859)

Комментарий исходника

```
Clear all cached primitive command data
```

<a id="sym-1527593"></a>

## FMaterialCacheSceneExtension::ShouldCreateExtension

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 51 · prototype

```
bool FMaterialCacheSceneExtension::ShouldCreateExtension(FScene & Scene)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534851)

<a id="sym-1527594"></a>

## FMaterialCacheSceneExtension::CreateUpdater

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheSceneExtension.h, строка 52 · prototype

```
ISceneExtensionUpdater * FMaterialCacheSceneExtension::CreateUpdater()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534852)

<a id="sym-1527595"></a>

## FMaterialCacheUnwrapVSBase::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 12 · prototype

```
FMaterialCacheUnwrapVSBase::DECLARE_INLINE_TYPE_LAYOUT(FMaterialCacheUnwrapVSBase,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1527596"></a>

## FMaterialCacheUnwrapVSBase::FMaterialCacheUnwrapVSBase

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 18 · function

```
FMaterialCacheUnwrapVSBase::FMaterialCacheUnwrapVSBase(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 18–21

```
18 Инициализирует — : FMeshMaterialShader(Initializer)
19 Пустое тело функции.
```

<a id="sym-1527597"></a>

## FMaterialCacheUnwrapVSBase::FMaterialCacheUnwrapVSBase

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 23 · prototype

```
FMaterialCacheUnwrapVSBase::FMaterialCacheUnwrapVSBase()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527598"></a>

## FMaterialCacheUnwrapVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 29 · prototype

```
FMaterialCacheUnwrapVS::DECLARE_SHADER_TYPE(FMaterialCacheUnwrapVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527599"></a>

## FMaterialCacheUnwrapVS::FMaterialCacheUnwrapVS

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 32 · function

```
FMaterialCacheUnwrapVS::FMaterialCacheUnwrapVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 32–35

```
32 Инициализирует — : FMaterialCacheUnwrapVSBase(Initializer)
33 Пустое тело функции.
```

<a id="sym-1527600"></a>

## FMaterialCacheUnwrapVS::FMaterialCacheUnwrapVS

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 37 · prototype

```
FMaterialCacheUnwrapVS::FMaterialCacheUnwrapVS()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527601"></a>

## FMaterialCacheUnwrapVS::ShouldCompilePermutation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 39 · prototype

```
bool FMaterialCacheUnwrapVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534860)

<a id="sym-1527602"></a>

## FMaterialCacheUnwrapVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 40 · prototype

```
void FMaterialCacheUnwrapVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534861)

<a id="sym-1527603"></a>

## FMaterialCacheUnwrapPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 45 · prototype

```
FMaterialCacheUnwrapPS::DECLARE_SHADER_TYPE(FMaterialCacheUnwrapPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527604"></a>

## FMaterialCacheUnwrapPS::FMaterialCacheUnwrapPS

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 51 · function

```
FMaterialCacheUnwrapPS::FMaterialCacheUnwrapPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 51–54

```
51 Инициализирует — : FMeshMaterialShader(Initializer)
52 Пустое тело функции.
```

<a id="sym-1527605"></a>

## FMaterialCacheUnwrapPS::FMaterialCacheUnwrapPS

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 56 · prototype

```
FMaterialCacheUnwrapPS::FMaterialCacheUnwrapPS()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527606"></a>

## FMaterialCacheUnwrapPS::ShouldCompilePermutation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 58 · prototype

```
bool FMaterialCacheUnwrapPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534862)

<a id="sym-1527607"></a>

## FMaterialCacheUnwrapPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 59 · prototype

```
void FMaterialCacheUnwrapPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534863)

<a id="sym-1527608"></a>

## FMaterialCacheNaniteShadeCS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 64 · prototype

```
FMaterialCacheNaniteShadeCS::DECLARE_SHADER_TYPE(FMaterialCacheNaniteShadeCS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527609"></a>

## FMaterialCacheNaniteShadeCS::FMaterialCacheNaniteShadeCS

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 70 · prototype

```
FMaterialCacheNaniteShadeCS::FMaterialCacheNaniteShadeCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534865)

<a id="sym-1527610"></a>

## FMaterialCacheNaniteShadeCS::FMaterialCacheNaniteShadeCS

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 71 · prototype

```
FMaterialCacheNaniteShadeCS::FMaterialCacheNaniteShadeCS()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527611"></a>

## FMaterialCacheNaniteShadeCS::ShouldCompilePermutation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 73 · prototype

```
bool FMaterialCacheNaniteShadeCS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534864)

<a id="sym-1527612"></a>

## FMaterialCacheNaniteShadeCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 74 · prototype

```
void FMaterialCacheNaniteShadeCS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534866)

<a id="sym-1527613"></a>

## FMaterialCacheNaniteShadeCS::SetPassParameters

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 76 · prototype

```
void FMaterialCacheNaniteShadeCS::SetPassParameters(FRHIBatchedShaderParameters & BatchedParameters,const FUintVector4 & PassData,FRHIShaderResourceView * PageIndirections)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534867)

<a id="sym-1527614"></a>

## FMaterialCacheNaniteShadeCS::LAYOUT_FIELD

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 79 · prototype

```
FMaterialCacheNaniteShadeCS::LAYOUT_FIELD(FShaderResourceParameter,PageIndirectionsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527615"></a>

## FMaterialCacheNaniteShadeCS::LAYOUT_FIELD

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 80 · prototype

```
FMaterialCacheNaniteShadeCS::LAYOUT_FIELD(FShaderParameter,PassDataParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527616"></a>

## FMaterialCacheShadeCS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 85 · prototype

```
FMaterialCacheShadeCS::DECLARE_SHADER_TYPE(FMaterialCacheShadeCS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527617"></a>

## FMaterialCacheShadeCS::FMaterialCacheShadeCS

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 88 · prototype

```
FMaterialCacheShadeCS::FMaterialCacheShadeCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534869)

<a id="sym-1527618"></a>

## FMaterialCacheShadeCS::FMaterialCacheShadeCS

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 89 · prototype

```
FMaterialCacheShadeCS::FMaterialCacheShadeCS()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527619"></a>

## FMaterialCacheShadeCS::ShouldCompilePermutation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 91 · prototype

```
bool FMaterialCacheShadeCS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534868)

<a id="sym-1527620"></a>

## FMaterialCacheShadeCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 92 · prototype

```
void FMaterialCacheShadeCS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534870)

<a id="sym-1527621"></a>

## FMaterialCacheShadeCS::SetPassParameters

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 94 · prototype

```
void FMaterialCacheShadeCS::SetPassParameters(FRHIBatchedShaderParameters & BatchedParameters,const FUintVector4 & PassData,FRHIShaderResourceView * PageIndirections)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534871)

<a id="sym-1527622"></a>

## FMaterialCacheShadeCS::LAYOUT_FIELD

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 97 · prototype

```
FMaterialCacheShadeCS::LAYOUT_FIELD(FShaderResourceParameter,PageIndirectionsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527623"></a>

## FMaterialCacheShadeCS::LAYOUT_FIELD

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 98 · prototype

```
FMaterialCacheShadeCS::LAYOUT_FIELD(FShaderParameter,PassDataParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527624"></a>

## FMaterialCacheABufferFillBorderHardwarePagesCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 103 · prototype

```
FMaterialCacheABufferFillBorderHardwarePagesCS::DECLARE_GLOBAL_SHADER(FMaterialCacheABufferFillBorderHardwarePagesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1527625"></a>

## FMaterialCacheABufferFillBorderHardwarePagesCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 104 · prototype

```
FMaterialCacheABufferFillBorderHardwarePagesCS::SHADER_USE_PARAMETER_STRUCT(FMaterialCacheABufferFillBorderHardwarePagesCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1527626"></a>

## FMaterialCacheABufferFillBorderHardwarePagesCS::SHADER_PARAMETER_RDG_BUFFER_SRV

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 108 · prototype

```
FParameters, FMaterialCacheABufferFillBorderHardwarePagesCS::SHADER_PARAMETER_RDG_BUFFER_SRV(StructuredBuffer<FMaterialCacheBinData>,PageWriteData)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-1527627"></a>

## FMaterialCacheABufferFillBorderHardwarePagesCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 117 · prototype

```
void FMaterialCacheABufferFillBorderHardwarePagesCS::ModifyCompilationEnvironment(const FShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534873)

<a id="sym-1527628"></a>

## FMaterialCacheABufferWritePagesCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 122 · prototype

```
FMaterialCacheABufferWritePagesCS::DECLARE_GLOBAL_SHADER(FMaterialCacheABufferWritePagesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1527629"></a>

## FMaterialCacheABufferWritePagesCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 123 · prototype

```
FMaterialCacheABufferWritePagesCS::SHADER_USE_PARAMETER_STRUCT(FMaterialCacheABufferWritePagesCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1527630"></a>

## FMaterialCacheABufferWritePagesCS::GetCompressMode

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 142 · prototype

```
int32 FMaterialCacheABufferWritePagesCS::GetCompressMode(EPixelFormat Format)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534874)

<a id="sym-1527631"></a>

## FMaterialCacheABufferWritePagesCS::ShouldCompilePermutation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 144 · prototype

```
bool FMaterialCacheABufferWritePagesCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534875)

<a id="sym-1527632"></a>

## FMaterialCacheABufferWritePagesCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheShaders.h, строка 145 · prototype

```
void FMaterialCacheABufferWritePagesCS::ModifyCompilationEnvironment(const FShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534876)

<a id="sym-1527633"></a>

## FMaterialCacheTagProvider::AllocatePrimitiveTagOffset

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 15 · prototype

```
uint32 FMaterialCacheTagProvider::AllocatePrimitiveTagOffset()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534886)

Комментарий исходника

```
Allocate a new primitive tag offset, each tag may serve a number of tags (backing virtual textures)
```

<a id="sym-1527634"></a>

## FMaterialCacheTagProvider::FreePrimitiveTagOffset

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 18 · prototype

```
void FMaterialCacheTagProvider::FreePrimitiveTagOffset(uint32 TagOffset)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534888)

Комментарий исходника

```
Free a primitive tag offset
```

<a id="sym-1527635"></a>

## FMaterialCacheTagProvider::SetTagEntry

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 21 · prototype

```
void FMaterialCacheTagProvider::SetTagEntry(uint32 TagOffset,const FGuid & TagGuid,const UE::HLSL::FMaterialCacheTagEntry & Entry)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534887)

Комментарий исходника

```
Set the tag entry
```

<a id="sym-1527636"></a>

## FMaterialCacheTagProvider::Update

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 24 · prototype

```
void FMaterialCacheTagProvider::Update(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534883)

Комментарий исходника

```
Update the GPU state
```

<a id="sym-1527637"></a>

## FMaterialCacheTagProvider::CallPendingCallbacks

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 27 · prototype

```
void FMaterialCacheTagProvider::CallPendingCallbacks()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534884)

Комментарий исходника

```
Call all pending invalidation callbacks
```

<a id="sym-1527638"></a>

## FMaterialCacheTagProvider::GetBindingData

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 30 · prototype

```
FMaterialCacheTagBindingData FMaterialCacheTagProvider::GetBindingData(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534890)

<a id="sym-1527639"></a>

## FMaterialCacheTagProvider::GetUniformData

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 31 · prototype

```
FMaterialCacheTagUniformData FMaterialCacheTagProvider::GetUniformData(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534891)

<a id="sym-1527640"></a>

## FMaterialCacheTagProvider::Register

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 32 · prototype

```
void FMaterialCacheTagProvider::Register(FSceneInterface * Scene,FPrimitiveComponentId PrimitiveComponentId,FMaterialCacheVirtualTextureAllocation * VirtualTexture)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534892)

<a id="sym-1527641"></a>

## FMaterialCacheTagProvider::Unregister

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 33 · prototype

```
void FMaterialCacheTagProvider::Unregister(FSceneInterface * Scene,FPrimitiveComponentId PrimitiveComponentId,FMaterialCacheVirtualTextureAllocation * VirtualTexture)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534893)

<a id="sym-1527642"></a>

## FMaterialCacheTagProvider::Register

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 34 · prototype

```
void FMaterialCacheTagProvider::Register(FMaterialCacheVirtualTextureAllocation * VirtualTexture)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534894)

<a id="sym-1527643"></a>

## FMaterialCacheTagProvider::Unregister

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 35 · prototype

```
void FMaterialCacheTagProvider::Unregister(FMaterialCacheVirtualTextureAllocation * VirtualTexture)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534895)

<a id="sym-1527644"></a>

## FMaterialCacheTagProvider::Flush

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 36 · prototype

```
void FMaterialCacheTagProvider::Flush(FSceneInterface * Scene,FPrimitiveComponentId PrimitiveComponentId,const FGuid & TagGuid)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534896)

<a id="sym-1527645"></a>

## FMaterialCacheTagProvider::AddTagSceneInvalidationCallback

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 37 · prototype

```
void FMaterialCacheTagProvider::AddTagSceneInvalidationCallback(const FGuid & TagGuid,FMaterialCacheTagProviderSceneInvalidationDelegate Delegate,void * Baton)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534897)

<a id="sym-1527646"></a>

## FMaterialCacheTagProvider::RemoveTagSceneInvalidationCallbacks

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 38 · prototype

```
void FMaterialCacheTagProvider::RemoveTagSceneInvalidationCallbacks(void * Baton)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534898)

<a id="sym-1527647"></a>

## FMaterialCacheTagProvider::NotifyAllTagSceneInvalidation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 39 · prototype

```
void FMaterialCacheTagProvider::NotifyAllTagSceneInvalidation()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534885)

<a id="sym-1527648"></a>

## FMaterialCacheTagProvider::Initialize

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 43 · prototype

```
void FMaterialCacheTagProvider::Initialize()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534878)

Комментарий исходника

```
Initialize the global tag provider
```

<a id="sym-1527649"></a>

## FMaterialCacheTagProvider::Shutdown

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 46 · prototype

```
void FMaterialCacheTagProvider::Shutdown()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534879)

Комментарий исходника

```
Shutdown the global tag provider
```

<a id="sym-1527650"></a>

## FMaterialCacheTagProvider::Get

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 49 · prototype

```
FMaterialCacheTagProvider & FMaterialCacheTagProvider::Get()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534880)

Комментарий исходника

```
Get the tag provider
```

<a id="sym-1527651"></a>

## FMaterialCacheTagProvider::CreateDeviceBuffersOrResize

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 53 · prototype

```
void FMaterialCacheTagProvider::CreateDeviceBuffersOrResize(struct FMaterialCacheTagBucket & Bucket)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534881)

Комментарий исходника

```
Create the backing buffers or resize them
```

<a id="sym-1527652"></a>

## FMaterialCacheTagProvider::NotifyTagSceneInvalidation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheTagProvider.h, строка 56 · prototype

```
void FMaterialCacheTagProvider::NotifyTagSceneInvalidation(const FGuid & TagGuid)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534882)

Комментарий исходника

```
Notify a tag invalidation
```

<a id="sym-1527653"></a>

## FMaterialCacheVirtualFinalizer::FMaterialCacheVirtualFinalizer

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualFinalizer.h, строка 28 · prototype

```
FMaterialCacheVirtualFinalizer::FMaterialCacheVirtualFinalizer(FScene * InScene,FMaterialCacheVirtualTextureAllocation * Allocation,const FMaterialCacheTagLayout & TagLayout,const FVTProducerDescription & InProducerDesc)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534899)

<a id="sym-1527654"></a>

## FMaterialCacheVirtualFinalizer::~FMaterialCacheVirtualFinalizer

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualFinalizer.h, строка 29 · prototype

```
FMaterialCacheVirtualFinalizer::~FMaterialCacheVirtualFinalizer()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527655"></a>

## FMaterialCacheVirtualFinalizer::AddTile

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualFinalizer.h, строка 32 · prototype

```
void FMaterialCacheVirtualFinalizer::AddTile(const FMaterialCacheTileEntry & InEntry)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534900)

Комментарий исходника

```
Add a new tile for processing
```

<a id="sym-1527656"></a>

## FMaterialCacheVirtualFinalizer::RenderFinalize

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualFinalizer.h, строка 35 · prototype

```
void FMaterialCacheVirtualFinalizer::RenderFinalize(FRDGBuilder & GraphBuilder,ISceneRenderer * SceneRenderingContext)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534901)

<a id="sym-1527657"></a>

## FMaterialCacheVirtualFinalizer::Finalize

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualFinalizer.h, строка 36 · prototype

```
void FMaterialCacheVirtualFinalizer::Finalize(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534902)

<a id="sym-1527658"></a>

## FMaterialCacheVirtualProducer::FMaterialCacheVirtualProducer

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualProducer.h, строка 16 · prototype

```
FMaterialCacheVirtualProducer::FMaterialCacheVirtualProducer(FScene * Scene,const FMaterialCacheTagLayout & TagLayout,const FVTProducerDescription & InProducerDesc,FMaterialCacheVirtualTextureAllocation * Allocation)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534903)

<a id="sym-1527659"></a>

## FMaterialCacheVirtualProducer::~FMaterialCacheVirtualProducer

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualProducer.h, строка 24 · prototype

```
FMaterialCacheVirtualProducer::~FMaterialCacheVirtualProducer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527660"></a>

## FMaterialCacheVirtualProducer::IsPageStreamed

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualProducer.h, строка 26 · prototype

```
bool FMaterialCacheVirtualProducer::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1535.md#sym-1534904)

<a id="sym-1527661"></a>

## FMaterialCacheVirtualProducer::RequestPageData

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualProducer.h, строка 28 · prototype

```
FVTRequestPageResult FMaterialCacheVirtualProducer::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534905)

<a id="sym-1527662"></a>

## FMaterialCacheVirtualProducer::ProducePageData

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualProducer.h, строка 37 · prototype

```
IVirtualTextureFinalizer * FMaterialCacheVirtualProducer::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534906)

<a id="sym-1527663"></a>

## FMaterialCacheVirtualTextureAllocator::~FMaterialCacheVirtualTextureAllocator

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 16 · prototype

```
FMaterialCacheVirtualTextureAllocator::~FMaterialCacheVirtualTextureAllocator()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527664"></a>

## FMaterialCacheVirtualTextureAllocator::UpdateAllocations

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 19 · prototype

```
void FMaterialCacheVirtualTextureAllocator::UpdateAllocations(FRHICommandListBase & RHICmdList,uint32 Frame)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534914)

Комментарий исходника

```
Update all allocations
```

<a id="sym-1527665"></a>

## FMaterialCacheVirtualTextureAllocator::DebugRecreateCoarse

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 22 · prototype

```
void FMaterialCacheVirtualTextureAllocator::DebugRecreateCoarse(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534918)

Комментарий исходника

```
Debug only, recreate all allocations from their most coarse representations
```

<a id="sym-1527666"></a>

## FMaterialCacheVirtualTextureAllocator::Allocate

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 25 · prototype

```
FMaterialCacheVirtualTextureAllocation * FMaterialCacheVirtualTextureAllocator::Allocate(FRHICommandListBase & RHICmdList,FSceneInterface * Scene,const FMaterialCacheVirtualTextureDescription & Desc)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534919)

<a id="sym-1527667"></a>

## FMaterialCacheVirtualTextureAllocator::Reallocate

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 26 · prototype

```
void FMaterialCacheVirtualTextureAllocator::Reallocate(FRHICommandListBase & RHICmdList,FMaterialCacheVirtualTextureAllocation * Allocation)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534920)

<a id="sym-1527668"></a>

## FMaterialCacheVirtualTextureAllocator::Deallocate

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 27 · prototype

```
void FMaterialCacheVirtualTextureAllocator::Deallocate(FMaterialCacheVirtualTextureAllocation * Texture)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534921)

<a id="sym-1527669"></a>

## FMaterialCacheVirtualTextureAllocator::Flush

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 28 · prototype

```
void FMaterialCacheVirtualTextureAllocator::Flush(FMaterialCacheVirtualTextureAllocation * Allocation,const FVector2f & MinUV,const FVector2f & MaxUV)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534922)

<a id="sym-1527670"></a>

## FMaterialCacheVirtualTextureAllocator::Initialize

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 32 · prototype

```
void FMaterialCacheVirtualTextureAllocator::Initialize()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534911)

Комментарий исходника

```
Initialize the global allocator
```

<a id="sym-1527671"></a>

## FMaterialCacheVirtualTextureAllocator::Shutdown

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 35 · prototype

```
void FMaterialCacheVirtualTextureAllocator::Shutdown()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534912)

Комментарий исходника

```
Shutdown the global allocator
```

<a id="sym-1527672"></a>

## FMaterialCacheVirtualTextureAllocator::Get

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 38 · prototype

```
FMaterialCacheVirtualTextureAllocator & FMaterialCacheVirtualTextureAllocator::Get()
```

[Разбор связанной реализации](symbols-1535.md#sym-1534913)

Комментарий исходника

```
Get the allocator
```

<a id="sym-1527673"></a>

## FMaterialCacheVirtualTextureAllocator::ProcessFeedback

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 55 · prototype

```
void FMaterialCacheVirtualTextureAllocator::ProcessFeedback(FRHICommandListBase & RHICmdList,uint32 Frame)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534915)

<a id="sym-1527674"></a>

## FMaterialCacheVirtualTextureAllocator::ProcessPassiveLRUEvictions

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 56 · prototype

```
void FMaterialCacheVirtualTextureAllocator::ProcessPassiveLRUEvictions(FRHICommandListBase & RHICmdList,uint32 Frame)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534916)

<a id="sym-1527675"></a>

## FMaterialCacheVirtualTextureAllocator::ProcessPendingAllocations

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 57 · prototype

```
void FMaterialCacheVirtualTextureAllocator::ProcessPendingAllocations(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534917)

<a id="sym-1527676"></a>

## FMaterialCacheVirtualTextureAllocator::UpdateAllocation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 59 · prototype

```
bool FMaterialCacheVirtualTextureAllocator::UpdateAllocation(FRHICommandListBase & RHICmdList,FAllocationEntry & Entry,uint32 Frame)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534923)

<a id="sym-1527677"></a>

## FMaterialCacheVirtualTextureAllocator::ReallocateBackingAllocation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 60 · prototype

```
void FMaterialCacheVirtualTextureAllocator::ReallocateBackingAllocation(FRHICommandListBase & RHICmdList,FAllocationEntry & Entry,uint32 Frame,bool bRemap)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534924)

<a id="sym-1527678"></a>

## FMaterialCacheVirtualTextureAllocator::AllocateBackingAllocation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 61 · prototype

```
bool FMaterialCacheVirtualTextureAllocator::AllocateBackingAllocation(FRHICommandListBase & RHICmdList,FAllocationEntry & Entry)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534925)

<a id="sym-1527679"></a>

## FMaterialCacheVirtualTextureAllocator::TryAllocateBackingAllocation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 62 · prototype

```
bool FMaterialCacheVirtualTextureAllocator::TryAllocateBackingAllocation(FRHICommandListBase & RHICmdList,FAllocationEntry & Entry)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534926)

<a id="sym-1527680"></a>

## FMaterialCacheVirtualTextureAllocator::DeallocateBackingAllocation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 63 · prototype

```
void FMaterialCacheVirtualTextureAllocator::DeallocateBackingAllocation(FMaterialCacheVirtualTextureAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534931)

<a id="sym-1527681"></a>

## FMaterialCacheVirtualTextureAllocator::RemapBackingAllocation

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 64 · prototype

```
void FMaterialCacheVirtualTextureAllocator::RemapBackingAllocation(const FMaterialCacheVirtualTextureAllocation & OldAllocation,const FMaterialCacheVirtualTextureAllocation & NewAllocation,uint32 Frame)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534927)

<a id="sym-1527682"></a>

## FMaterialCacheVirtualTextureAllocator::FreeLRU

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 70 · prototype

```
void FMaterialCacheVirtualTextureAllocator::FreeLRU(FRHICommandListBase & RHICmdList,uint32 Frame)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534930)

<a id="sym-1527683"></a>

## FMaterialCacheVirtualTextureAllocator::GetRequiredTileCount

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 72 · prototype

```
uint32 FMaterialCacheVirtualTextureAllocator::GetRequiredTileCount(FAllocationEntry & Entry)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534928)

<a id="sym-1527684"></a>

## FMaterialCacheVirtualTextureAllocator::CanAllocate

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 73 · prototype

```
bool FMaterialCacheVirtualTextureAllocator::CanAllocate(uint32 TileCount)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534929)

<a id="sym-1527685"></a>

## FMaterialCacheVirtualTextureAllocator::DrawDebugDisplay

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocator.h, строка 79 · prototype

```
void FMaterialCacheVirtualTextureAllocator::DrawDebugDisplay(class UCanvas *,class APlayerController *)
```

[Разбор связанной реализации](symbols-1535.md#sym-1534933)

<a id="sym-1527686"></a>

## FMaterialCacheVirtualTextureAllocatorStats::CycleStats

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocatorStats.h, строка 23 · function

```
void FMaterialCacheVirtualTextureAllocatorStats::CycleStats()
```

AST · строки 23–33

```
25 Ветка препроцессора — #if !UE_BUILD_SHIPPING
26   Записывает в RingIndex значение (RingIndex + 1) % HistorySize
28   Цикл — for (uint32 i = 0; i < Count; i++)
30     Записывает в History[i][RingIndex] значение 0
```

<a id="sym-1527687"></a>

## FMaterialCacheVirtualTextureAllocatorStats::AddStat

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocatorStats.h, строка 35 · function

```
void FMaterialCacheVirtualTextureAllocatorStats::AddStat(EStatID ID,float Value=1)
```

AST · строки 35–40

```
37 Ветка препроцессора — #if !UE_BUILD_SHIPPING
38   Обновляет History[ID][RingIndex] операцией += с Value
```

<a id="sym-1527688"></a>

## FMaterialCacheVirtualTextureAllocatorStats::SetStat

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocatorStats.h, строка 42 · function

```
void FMaterialCacheVirtualTextureAllocatorStats::SetStat(EStatID ID,float Value)
```

AST · строки 42–47

```
44 Ветка препроцессора — #if !UE_BUILD_SHIPPING
45   Записывает в History[ID][RingIndex] значение Value
```

<a id="sym-1527689"></a>

## FMaterialCacheVirtualTextureAllocatorStats::GetHistoryBuffer

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocatorStats.h, строка 49 · function

```
float * FMaterialCacheVirtualTextureAllocatorStats::GetHistoryBuffer(EStatID ID)
```

AST · строки 49–56

```
51 Ветка препроцессора — #if !UE_BUILD_SHIPPING
52   Возвращает History[ID]
53   Ветка препроцессора — #else // !UE_BUILD_SHIPPING
54     Возвращает nullptr
```

<a id="sym-1527690"></a>

## FMaterialCacheVirtualTextureAllocatorStats::GetRingIndex

Source/Runtime/Renderer/Internal/MaterialCache/MaterialCacheVirtualTextureAllocatorStats.h, строка 58 · function

```
uint32 FMaterialCacheVirtualTextureAllocatorStats::GetRingIndex()
```

AST · строки 58–65

```
60 Ветка препроцессора — #if !UE_BUILD_SHIPPING
61   Возвращает RingIndex
62   Ветка препроцессора — #else // !UE_BUILD_SHIPPING
63     Возвращает 0
```

<a id="sym-1527691"></a>

## UE::Renderer::Private::IMegaFilters::IHistory::~IHistory

Source/Runtime/Renderer/Internal/MegaFiltersInterface.h, строка 30 · function

```
UE::Renderer::Private::IMegaFilters::IHistory::~IHistory()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1527692"></a>

## UE::Renderer::Private::IMegaFilters::IHistory::GetDebugName

Source/Runtime/Renderer/Internal/MegaFiltersInterface.h, строка 35 · prototype

```
const TCHAR * UE::Renderer::Private::IMegaFilters::IHistory::GetDebugName() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527693"></a>

## UE::Renderer::Private::IMegaFilters::IHistory::GetGPUSizeBytes

Source/Runtime/Renderer/Internal/MegaFiltersInterface.h, строка 38 · prototype

```
uint64 UE::Renderer::Private::IMegaFilters::IHistory::GetGPUSizeBytes() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527694"></a>

## UE::Renderer::Private::IMegaFilters::~IMegaFilters

Source/Runtime/Renderer/Internal/MegaFiltersInterface.h, строка 79 · function

```
UE::Renderer::Private::IMegaFilters::~IMegaFilters()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1527695"></a>

## UE::Renderer::Private::IMegaFilters::GetDebugName

Source/Runtime/Renderer/Internal/MegaFiltersInterface.h, строка 82 · prototype

```
const TCHAR * UE::Renderer::Private::IMegaFilters::GetDebugName() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527696"></a>

## UE::Renderer::Private::IMegaFilters::AddPasses

Source/Runtime/Renderer/Internal/MegaFiltersInterface.h, строка 85 · prototype

```
FOutputs UE::Renderer::Private::IMegaFilters::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527697"></a>

## UE::Renderer::Private::IMegaFilters::Fork_GameThread

Source/Runtime/Renderer/Internal/MegaFiltersInterface.h, строка 90 · prototype

```
IMegaFilters * UE::Renderer::Private::IMegaFilters::Fork_GameThread(const class FSceneViewFamily & ViewFamily) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527698"></a>

## TOverridePassSequence::TOverridePassSequence

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 25 · function

```
TOverridePassSequence::TOverridePassSequence(const FScreenPassRenderTarget & InOverrideOutput)
```

AST · строки 25–27

```
26 Инициализирует — : OverrideOutput(InOverrideOutput)
27 Пустое тело функции.
```

<a id="sym-1527699"></a>

## TOverridePassSequence::~TOverridePassSequence

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 29 · function

```
TOverridePassSequence::~TOverridePassSequence()
```

AST · строки 29–43

```
31 Ветка препроцессора — #if RDG_ENABLE_DEBUG
32   Если (bFinalized)
34     Цикл — for (int32 PassIndex = 0; PassIndex < PassCountMax; ++PassIndex)
36       Если (Passes[PassIndex].bEnabled)
38         Вызывает checkf(Passes[PassIndex].bAccepted, TEXT("Pass was enabled but not accepted: %s."), Passes[PassIndex].Name)
```

<a id="sym-1527700"></a>

## TOverridePassSequence::SetName

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 45 · function

```
void TOverridePassSequence::SetName(EPass Pass,const TCHAR * Name)
```

AST · строки 45–50

```
47 Ветка препроцессора — #if RDG_ENABLE_DEBUG
48   Записывает в Passes[(int32)Pass].Name значение Name
```

<a id="sym-1527701"></a>

## TOverridePassSequence::SetNames

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 52 · function

```
void TOverridePassSequence::SetNames(const TCHAR * const * Names,uint32 NameCount)
```

AST · строки 52–61

```
54 Ветка препроцессора — #if RDG_ENABLE_DEBUG
55   Вызывает check(NameCount == PassCountMax)
56   Цикл — for (int32 PassIndex = 0; PassIndex < PassCountMax; ++PassIndex)
58     Записывает в Passes[PassIndex].Name значение Names[PassIndex]
```

<a id="sym-1527702"></a>

## TOverridePassSequence::SetEnabled

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 63 · function

```
void TOverridePassSequence::SetEnabled(EPass Pass,bool bEnabled)
```

AST · строки 63–74

```
65 Объявляет — const int32 PassIndex = (int32)Pass;
67 Ветка препроцессора — #if RDG_ENABLE_DEBUG
68   Вызывает check(!bFinalized)
69   Вызывает checkf(!Passes[PassIndex].bAssigned, TEXT("Pass cannot be assigned multiple times: %s."), Passes[PassIndex].Name)
70   Записывает в Passes[PassIndex].bAssigned значение true
73 Записывает в Passes[PassIndex].bEnabled значение bEnabled
```

<a id="sym-1527703"></a>

## TOverridePassSequence::IsEnabled

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 76 · function

```
bool TOverridePassSequence::IsEnabled(EPass Pass) const
```

AST · строки 76–83

```
78 Объявляет — const int32 PassIndex = (int32)Pass;
79 Ветка препроцессора — #if RDG_ENABLE_DEBUG
80   Вызывает check(Passes[PassIndex].bAssigned)
82 Возвращает Passes[PassIndex].bEnabled
```

<a id="sym-1527704"></a>

## TOverridePassSequence::IsLastPass

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 85 · function

```
bool TOverridePassSequence::IsLastPass(EPass Pass) const
```

AST · строки 85–91

```
87 Ветка препроцессора — #if RDG_ENABLE_DEBUG
88   Вызывает check(bFinalized)
90 Возвращает Pass == LastPass
```

<a id="sym-1527705"></a>

## TOverridePassSequence::AcceptPass

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 93 · function

```
void TOverridePassSequence::AcceptPass(EPass Pass)
```

AST · строки 93–114

```
95 Ветка препроцессора — #if RDG_ENABLE_DEBUG
96   Объявляет — const int32 PassIndex = (int32)Pass;
98   Вызывает check(bFinalized)
99   Вызывает checkf(NextPass == Pass, TEXT("Pass was accepted out of order: %s. Expected %s."), Passes[PassIndex].Name, Passes[(int32)NextPass].Name)
100   Вызывает checkf(Passes[PassIndex].bEnabled, TEXT("Only accepted passes can be enabled: %s."), Passes[PassIndex].Name)
102   Записывает в Passes[PassIndex].bAccepted значение true
105   Цикл — for (int32 NextPassIndex = int32(NextPass) + 1; NextPassIndex < PassCountMax; ++NextPassIndex)
107     Если (Passes[NextPassIndex].bEnabled)
109       Записывает в NextPass значение EPass(NextPassIndex)
110       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1527706"></a>

## TOverridePassSequence::AcceptOverrideIfLastPass

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 116 · function

```
bool TOverridePassSequence::AcceptOverrideIfLastPass(EPass Pass,FScreenPassRenderTarget & OutTargetToOverride,const TOptional<int32> & AfterPassCallbackIndex=TOptional<int32> ())
```

AST · строки 116–141

```
118 Объявляет — const int32 PassIndex = (int32)Pass;
119 Объявляет — bool bHasMoreAfterPassCallbacks;
121 Если (AfterPassCallbackIndex)
123   Записывает в bHasMoreAfterPassCallbacks значение AfterPassCallbackIndex.GetValue() < AfterPass[PassIndex].Num() - 1
125 Иначе
127   Записывает в bHasMoreAfterPassCallbacks значение AfterPass[PassIndex].Num() > 0
130   Вызывает AcceptPass(Pass)
134 Если (AcceptOverrideInPassIndex == PassIndex && !bHasMoreAfterPassCallbacks)
136   Записывает в OutTargetToOverride значение OverrideOutput
137   Возвращает true
140 Возвращает false
```

<a id="sym-1527707"></a>

## TOverridePassSequence::Finalize

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 143 · function

```
void TOverridePassSequence::Finalize()
```

AST · строки 143–179

```
145 Ветка препроцессора — #if RDG_ENABLE_DEBUG
146   Вызывает check(!bFinalized)
147   Записывает в bFinalized значение true
149   Цикл — for (int32 PassIndex = 0; PassIndex < PassCountMax; ++PassIndex)
151     Вызывает checkf(Passes[PassIndex].bAssigned, TEXT("Pass was not assigned to enabled or disabled: %s."), Passes[PassIndex].Name)
155 Объявляет — bool bFirstPass = true;
157 Цикл — for (int32 PassIndex = 0; PassIndex < PassCountMax; ++PassIndex)
159   Если (Passes[PassIndex].bEnabled)
161     Если (bFirstPass)
163       Ветка препроцессора — #if RDG_ENABLE_DEBUG
164         Записывает в NextPass значение (EPass)PassIndex
166       Записывает в bFirstPass значение false
168     Записывает в LastPass значение (EPass)PassIndex
169     Записывает в AcceptOverrideInPassIndex значение PassIndex
174   Если (AfterPass[PassIndex].Num() > 0)
176     Записывает в AcceptOverrideInPassIndex значение PassIndex
```

<a id="sym-1527708"></a>

## TOverridePassSequence::GetAfterPassCallbacks

Source/Runtime/Renderer/Internal/OverridePassSequence.h, строка 181 · function

```
FAfterPassCallbackDelegateArray & TOverridePassSequence::GetAfterPassCallbacks(EPass Pass)
```

Границы Ctags · строки 181–185

```
183 Объявляет — const int32 PassIndex = (int32)Pass;
184 Возвращает AfterPass[PassIndex]
```

<a id="sym-1527709"></a>

## UE::ColorParade::IsPlatformSupported

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 33 · prototype

```
bool UE::ColorParade::IsPlatformSupported(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539022)

<a id="sym-1527710"></a>

## UE::ColorParade::Draw

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 35 · prototype

```
void UE::ColorParade::Draw(FRDGBuilder & GraphBuilder,FRDGTextureSRV * InputSRV,FIntRect InputViewRect,FRDGTexture * Output,FIntRect OutputViewRect,const FDrawParameters & Parameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 614](symbols-1540.md#sym-1539052)

<a id="sym-1527711"></a>

## UE::ColorParade::Draw

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 41 · function

```
void UE::ColorParade::Draw(FRDGBuilder & GraphBuilder,FRDGTextureSRV * InputSRV,FIntRect InputViewRect,FRDGTexture * Output,FIntRect OutputViewRect)
```

AST · строки 41–48

```
46 Объявляет — FDrawParameters DrawParameters{};
47 Вызывает Draw(GraphBuilder, InputSRV, InputViewRect, Output, OutputViewRect, DrawParameters)
```

<a id="sym-1527712"></a>

## UE::VectorScope::IsPlatformSupported

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 71 · prototype

```
bool UE::VectorScope::IsPlatformSupported(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539032)

<a id="sym-1527713"></a>

## UE::VectorScope::Draw

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 73 · prototype

```
void UE::VectorScope::Draw(FRDGBuilder & GraphBuilder,FRDGTextureSRV * InputSRV,FIntRect InputViewRect,FRDGTexture * Output,FIntRect OutputViewRect,const FDrawParameters & Parameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 648](symbols-1540.md#sym-1539052)

<a id="sym-1527714"></a>

## UE::VectorScope::Draw

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 79 · function

```
void UE::VectorScope::Draw(FRDGBuilder & GraphBuilder,FRDGTextureSRV * InputSRV,FIntRect InputViewRect,FRDGTexture * Output,FIntRect OutputViewRect)
```

AST · строки 79–86

```
84 Объявляет — FDrawParameters DrawParameters{};
85 Вызывает Draw(GraphBuilder, InputSRV, InputViewRect, Output, OutputViewRect, DrawParameters)
```

<a id="sym-1527715"></a>

## UE::ColorHistogram::IsPlatformSupported

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 103 · prototype

```
bool UE::ColorHistogram::IsPlatformSupported(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539042)

<a id="sym-1527716"></a>

## UE::ColorHistogram::Draw

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 105 · prototype

```
void UE::ColorHistogram::Draw(FRDGBuilder & GraphBuilder,FRDGTextureSRV * InputSRV,FIntRect InputViewRect,FRDGTexture * Output,FIntRect OutputViewRect,const FDrawParameters & Parameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 679](symbols-1540.md#sym-1539052)

<a id="sym-1527717"></a>

## UE::ColorHistogram::Draw

Source/Runtime/Renderer/Internal/PostProcess/ColorGradingScopes.h, строка 111 · function

```
void UE::ColorHistogram::Draw(FRDGBuilder & GraphBuilder,FRDGTextureSRV * InputSRV,FIntRect InputViewRect,FRDGTexture * Output,FIntRect OutputViewRect)
```

AST · строки 111–118

```
116 Объявляет — FDrawParameters DrawParameters{};
117 Вызывает Draw(GraphBuilder, InputSRV, InputViewRect, Output, OutputViewRect, DrawParameters)
```

<a id="sym-1527718"></a>

## FLensDistortionLUT::IsEnabled

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 28 · function

```
bool FLensDistortionLUT::IsEnabled() const
```

AST · строки 28–31

```
30 Возвращает DistortingDisplacementTexture && UndistortingDisplacementTexture
```

<a id="sym-1527719"></a>

## FPaniniProjectionConfig::FPaniniProjectionConfig

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 36 · prototype

```
FPaniniProjectionConfig::FPaniniProjectionConfig()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527720"></a>

## FPaniniProjectionConfig::IsEnabledByCVars

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 39 · prototype

```
bool FPaniniProjectionConfig::IsEnabledByCVars()
```

[Разбор связанной реализации](symbols-1538.md#sym-1537767)

Комментарий исходника

```
Returns whether the panini is enabled by cvar.
```

<a id="sym-1527721"></a>

## FPaniniProjectionConfig::ReadCVars

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 42 · prototype

```
FPaniniProjectionConfig FPaniniProjectionConfig::ReadCVars()
```

[Разбор связанной реализации](symbols-1538.md#sym-1537768)

Комментарий исходника

```
Returns teh cvars' configuration.
```

<a id="sym-1527722"></a>

## FPaniniProjectionConfig::IsEnabled

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 44 · function

```
bool FPaniniProjectionConfig::IsEnabled() const
```

Результат определяет оператор > для левого операнда D и правого операнда 0.01f.

AST · строки 44–47

```
46 Возвращает D > 0.01f
```

<a id="sym-1527723"></a>

## FPaniniProjectionConfig::Sanitize

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 49 · function

```
void FPaniniProjectionConfig::Sanitize()
```

AST · строки 49–52

```
51 Записывает в D значение FMath::Max(D, 0.0f)
```

<a id="sym-1527724"></a>

## FPaniniProjectionConfig::GenerateLUTPasses

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 62 · prototype

```
FLensDistortionLUT FPaniniProjectionConfig::GenerateLUTPasses(FRDGBuilder & GraphBuilder,const FViewInfo & View) const
```

[Разбор связанной реализации](symbols-1538.md#sym-1537771)

Комментарий исходника

```
Add a RDG pass to generate the lens distortion LUT from the settings.
```

<a id="sym-1527725"></a>

## FPaniniProjectionConfig::GenerateLUTPassesUnsafe

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 68 · prototype

```
FLensDistortionLUT FPaniniProjectionConfig::GenerateLUTPassesUnsafe(FRDGBuilder & GraphBuilder,const FSceneView & InView) const
```

[Разбор связанной реализации](symbols-1538.md#sym-1537772)

Комментарий исходника

```
Add a RDG pass to generate the lens distortion LUT from the settings.
Unsafe to due internal argument cast from "FSceneView" to "FViewInfo".
```

<a id="sym-1527726"></a>

## LensDistortion::GetPassLocation

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 86 · prototype

```
EPassLocation LensDistortion::GetPassLocation(const FViewInfo & InViewInfo)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537773)

Комментарий исходника

```
Get the pass location of the lens distortion application in post-processing.

@param InViewInfo Active view info.
@return Location enum.
```

<a id="sym-1527727"></a>

## LensDistortion::GetPassLocationUnsafe

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 95 · prototype

```
EPassLocation LensDistortion::GetPassLocationUnsafe(const FSceneView & InView)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537774)

Комментарий исходника

```
Get the pass location of the lens distortion application in post-processing.
Unsafe to due internal argument cast from "FSceneView" to "FViewInfo".

@param InView Active view info.
@return EPassLocation enum.
```

<a id="sym-1527728"></a>

## LensDistortion::GetLUTUnsafe

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 104 · prototype

```
const FLensDistortionLUT & LensDistortion::GetLUTUnsafe(const FSceneView & InView)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537775)

Комментарий исходника

```
Get the view lens distortion LUT.
Unsafe to due internal argument cast from "FSceneView" to "FViewInfo".

@param InView Active view info.
@return FLensDistortionLUT texture struct.
```

<a id="sym-1527729"></a>

## LensDistortion::SetLUTUnsafe

Source/Runtime/Renderer/Internal/PostProcess/LensDistortion.h, строка 113 · prototype

```
void LensDistortion::SetLUTUnsafe(FSceneView & InView,const FLensDistortionLUT & DistortionLUT)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537776)

Комментарий исходника

```
Set the view lens distortion LUT.
Unsafe to due internal argument cast from "FSceneView" to "FViewInfo".

@param InView Active view info.
@param DistortionLUT The LUT object to set on the FViewInfo
```

<a id="sym-1527730"></a>

## INeuralPostProcessInterface::~INeuralPostProcessInterface

Source/Runtime/Renderer/Internal/PostProcess/NeuralPostProcessInterface.h, строка 11 · prototype

```
INeuralPostProcessInterface::~INeuralPostProcessInterface()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527731"></a>

## INeuralPostProcessInterface::Apply

Source/Runtime/Renderer/Internal/PostProcess/NeuralPostProcessInterface.h, строка 13 · prototype

```
void INeuralPostProcessInterface::Apply(FRDGBuilder & GraphBuilder,int32 NeuralProfileId,FRDGTexture * NeuralTexture,FIntRect ViewRect,FRDGBufferRef InputSourceType,FRDGBufferRef & OutputNeuralBuffer,FVector4f & BufferDimension)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527732"></a>

## INeuralPostProcessInterface::AllocateBuffer

Source/Runtime/Renderer/Internal/PostProcess/NeuralPostProcessInterface.h, строка 17 · prototype

```
void INeuralPostProcessInterface::AllocateBuffer(FRDGBuilder & GraphBuilder,const FScreenPassTextureViewport & Viewport,int32 NeuralProfileId,FRDGBufferRef & InputNeuralBuffer,FVector4f & InputBufferDimension)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1527733"></a>

## GetFXAAQuality

Source/Runtime/Renderer/Internal/PostProcess/PostProcessAA.h, строка 21 · prototype

```
EFXAAQuality GetFXAAQuality()
```

[Разбор связанной реализации](symbols-1538.md#sym-1537800)

<a id="sym-1527734"></a>

## AddFXAAPass

Source/Runtime/Renderer/Internal/PostProcess/PostProcessAA.h, строка 35 · prototype

```
FScreenPassTexture AddFXAAPass(FRDGBuilder & GraphBuilder,const FSceneView & View,const FFXAAInputs & Inputs)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537801)

<a id="sym-1527735"></a>

## FPostProcessingInputs::Validate

Source/Runtime/Renderer/Internal/PostProcess/PostProcessInputs.h, строка 21 · function

```
void FPostProcessingInputs::Validate() const
```

AST · строки 21–26

```
23 Вызывает check(SceneTextures)
24 Вызывает check(ViewFamilyTexture)
25 Вызывает check(TranslucencyViewResourcesMap.IsValid())
```

<a id="sym-1527736"></a>

## GetSMAAQuality

Source/Runtime/Renderer/Internal/PostProcess/SubpixelMorphologicalAA.h, строка 19 · prototype

```
ESMAAQuality GetSMAAQuality()
```

[Разбор связанной реализации](symbols-1539.md#sym-1538856)

<a id="sym-1527737"></a>

## AddSMAAPasses

Source/Runtime/Renderer/Internal/PostProcess/SubpixelMorphologicalAA.h, строка 35 · prototype

```
FScreenPassTexture AddSMAAPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FSMAAInputs & Inputs)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538865)

<a id="sym-1527738"></a>

## InitializeSceneTexturesConfig

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 19 · prototype

```
void InitializeSceneTexturesConfig(FSceneTexturesConfig & Config,const FSceneViewFamily & ViewFamily,FIntPoint ExtentOverride=FIntPoint (0,0))
```

[Разбор связанной реализации](symbols-1543.md#sym-1542694)

Комментарий исходника

```
Initializes a scene textures config instance from the view family.
```

<a id="sym-1527739"></a>

## FMinimalSceneTextures::InitializeViewFamily

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 56 · prototype

```
void FMinimalSceneTextures::InitializeViewFamily(FRDGBuilder & GraphBuilder,FViewFamilyInfo & ViewFamily)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542697)

Комментарий исходника

```
Initializes the minimal scene textures structure in the FViewFamilyInfo
```

<a id="sym-1527740"></a>

## FMinimalSceneTextures::GetSceneTextureShaderParameters

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 99 · prototype

```
FSceneTextureShaderParameters FMinimalSceneTextures::GetSceneTextureShaderParameters(ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542698)

<a id="sym-1527741"></a>

## FMinimalSceneTextures::FindOrAddUserSceneTexture

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 101 · prototype

```
FRDGTextureRef FMinimalSceneTextures::FindOrAddUserSceneTexture(FRDGBuilder & GraphBuilder,int32 ViewIndex,FName Name,FIntPoint ResolutionDivisor,bool & bOutFirstRender,const UMaterialInterface * MaterialInterface,const FIntRect & OutputRect) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542700)

<a id="sym-1527742"></a>

## FMinimalSceneTextures::GetUserSceneTexture

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 102 · prototype

```
FScreenPassTextureSlice FMinimalSceneTextures::GetUserSceneTexture(FRDGBuilder & GraphBuilder,const FViewInfo & View,int32 ViewIndex,FName Name,const UMaterialInterface * MaterialInterface) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542701)

<a id="sym-1527743"></a>

## FMinimalSceneTextures::GetUserSceneTextureDivisor

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 103 · prototype

```
FIntPoint FMinimalSceneTextures::GetUserSceneTextureDivisor(FName Name) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542702)

<a id="sym-1527744"></a>

## FMinimalSceneTextures::FindUserSceneTextureByEvent

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 106 · prototype

```
const FTransientUserSceneTexture * FMinimalSceneTextures::FindUserSceneTextureByEvent(const FUserSceneTextureEventData & Event) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542703)

<a id="sym-1527745"></a>

## FSceneTextures::InitializeViewFamily

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 114 · prototype

```
void FSceneTextures::InitializeViewFamily(FRDGBuilder & GraphBuilder,FViewFamilyInfo & ViewFamily,FIntPoint FamilySize)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542704)

Комментарий исходника

```
Initializes the scene textures structure in the FViewFamilyInfo
```

<a id="sym-1527746"></a>

## FSceneTextures::GetGBufferFFormatAndCreateFlags

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 115 · prototype

```
EPixelFormat FSceneTextures::GetGBufferFFormatAndCreateFlags(ETextureCreateFlags & OutCreateFlags)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542681)

<a id="sym-1527747"></a>

## FSceneTextures::GetGBufferRenderTargets

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 118 · prototype

```
uint32 FSceneTextures::GetGBufferRenderTargets(TArrayView<FTextureRenderTargetBinding> RenderTargets,EGBufferLayout Layout=GBL_Default) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542705)

Комментарий исходника

```
Configures an array of render targets for the GBuffer pass.
```

<a id="sym-1527748"></a>

## FSceneTextures::GetGBufferRenderTargets

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 121 · prototype

```
uint32 FSceneTextures::GetGBufferRenderTargets(ERenderTargetLoadAction LoadAction,FRenderTargetBindingSlots & RenderTargets,EGBufferLayout Layout=GBL_Default) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542707)

<a id="sym-1527749"></a>

## FSceneTextures::EnumerateSceneTextures

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 127 · prototype

```
TArray<FRDGTextureRef> FSceneTextures::EnumerateSceneTextures() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542710)

Комментарий исходника

```
Returns list of valid textures in this structure
```

<a id="sym-1527750"></a>

## QueueSceneTextureExtractions

Source/Runtime/Renderer/Internal/SceneTextures.h, строка 179 · prototype

```
void QueueSceneTextureExtractions(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542717)

Комментарий исходника

```
Extracts scene textures into the global extraction instance.
```

<a id="sym-1527751"></a>

## FTranslucencyPassResources::IsValid

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 35 · function

```
bool FTranslucencyPassResources::IsValid() const
```

AST · строки 35–38

```
37 Возвращает ViewRect.Width() > 0 && ViewRect.Height() > 0
```

<a id="sym-1527752"></a>

## FTranslucencyPassResources::GetColorForRead

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 40 · function

```
FRDGTextureRef FTranslucencyPassResources::GetColorForRead(FRDGBuilder & GraphBuilder) const
```

AST · строки 40–47

```
42 Если (!ColorTexture.IsValid())
44   Возвращает GSystemTextures.GetBlackAlphaOneDummy(GraphBuilder)
46 Возвращает ColorTexture.Resolve
```

<a id="sym-1527753"></a>

## FTranslucencyPassResources::GetColorModulateForRead

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 49 · function

```
FRDGTextureRef FTranslucencyPassResources::GetColorModulateForRead(FRDGBuilder & GraphBuilder) const
```

AST · строки 49–56

```
51 Если (!ColorModulateTexture.IsValid())
53   Возвращает GSystemTextures.GetWhiteDummy(GraphBuilder)
55 Возвращает ColorModulateTexture.Resolve
```

<a id="sym-1527754"></a>

## FTranslucencyPassResources::GetDepthForRead

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 58 · function

```
FRDGTextureRef FTranslucencyPassResources::GetDepthForRead(FRDGBuilder & GraphBuilder) const
```

AST · строки 58–65

```
60 Если (!DepthTexture.IsValid())
62   Возвращает GSystemTextures.GetMaxFP16Depth(GraphBuilder)
64 Возвращает DepthTexture.Resolve
```

<a id="sym-1527755"></a>

## FTranslucencyPassResources::GetTextureViewport

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 67 · function

```
FScreenPassTextureViewport FTranslucencyPassResources::GetTextureViewport() const
```

AST · строки 67–71

```
69 Вызывает check(IsValid())
70 Возвращает FScreenPassTextureViewport(ColorTexture.Target->Desc.Extent, ViewRect)
```

<a id="sym-1527756"></a>

## FTranslucencyPassResourcesMap::FTranslucencyPassResourcesMap

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 77 · prototype

```
FTranslucencyPassResourcesMap::FTranslucencyPassResourcesMap(int32 NumViews)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545874)

<a id="sym-1527757"></a>

## FTranslucencyPassResourcesMap::Get

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 79 · function

```
FTranslucencyPassResources & FTranslucencyPassResourcesMap::Get(int32 ViewIndex,ETranslucencyPass::Type Translucency)
```

Границы Ctags · строки 79–82

```
81 Возвращает Array[ViewIndex][int32(Translucency)]
```

<a id="sym-1527758"></a>

## FTranslucencyPassResourcesMap::Get

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 84 · function

```
const FTranslucencyPassResources & FTranslucencyPassResourcesMap::Get(int32 ViewIndex,ETranslucencyPass::Type Translucency) const
```

Границы Ctags · строки 84–88

```
86 Вызывает check(ViewIndex < Array.Num())
87 Возвращает Array[ViewIndex][int32(Translucency)]
```

<a id="sym-1527759"></a>

## FTranslucencyViewResourcesMap::FTranslucencyViewResourcesMap

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 97 · prototype

```
FTranslucencyViewResourcesMap::FTranslucencyViewResourcesMap()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527760"></a>

## FTranslucencyViewResourcesMap::FTranslucencyViewResourcesMap

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 99 · function

```
FTranslucencyViewResourcesMap::FTranslucencyViewResourcesMap(const FTranslucencyPassResourcesMap & InTranslucencyPassResourcesMap,int32 InViewIndex)
```

AST · строки 99–102

```
100 Инициализирует — : TranslucencyPassResourcesMap(&InTranslucencyPassResourcesMap) , ViewIndex(InViewIndex)
102 Пустое тело функции.
```

<a id="sym-1527761"></a>

## FTranslucencyViewResourcesMap::IsValid

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 104 · function

```
bool FTranslucencyViewResourcesMap::IsValid() const
```

Результат определяет оператор != для левого операнда TranslucencyPassResourcesMap и правого операнда nullptr.

AST · строки 104–107

```
106 Возвращает TranslucencyPassResourcesMap != nullptr
```

<a id="sym-1527762"></a>

## FTranslucencyViewResourcesMap::Get

Source/Runtime/Renderer/Internal/TranslucentPassResource.h, строка 109 · function

```
const FTranslucencyPassResources & FTranslucencyViewResourcesMap::Get(ETranslucencyPass::Type Translucency) const
```

Границы Ctags · строки 109–113

```
111 Вызывает check(IsValid())
112 Возвращает TranslucencyPassResourcesMap->Get(ViewIndex, Translucency)
```

<a id="sym-1527763"></a>

## VirtualTexture::BeginFeedback

Source/Runtime/Renderer/Internal/VT/VirtualTextureFeedbackResource.h, строка 31 · prototype

```
void VirtualTexture::BeginFeedback(FRDGBuilder & GraphBuilder,uint32 InBufferSize=0,ERHIFeatureLevel::Type InFeatureLevel=GMaxRHIFeatureLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546534)

Комментарий исходника

```
Begin a virtual texture feedback scope. 
The feedback buffer size will be InBufferSize. If InBufferSize is 0 a default size is used.
Note that there is only one global feedback buffer alive at any time and its buffer size is later used internally by GetFeedbackShaderParams().
```

<a id="sym-1527764"></a>

## VirtualTexture::BeginFeedback

Source/Runtime/Renderer/Internal/VT/VirtualTextureFeedbackResource.h, строка 39 · prototype

```
void VirtualTexture::BeginFeedback(FRDGBuilder & GraphBuilder,FIntPoint InViewportSize,uint32 InVirtualTextureFeedbackTileSize,bool bInExtendFeedbackForDebug,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546535)

Комментарий исходника

```
Begin a virtual texture feedback scope. 
InViewportSize and InVirtualTextureFeedbackTileSize are used to calculate the feedback buffer size. 
If bInExtendFeedbackForDebug is true we will allocate room at the end of the feedback buffer to capture extra debug info.
Note that there is only one global feedback buffer alive at any time and its buffer size is later used internally by GetFeedbackShaderParams().
```

<a id="sym-1527765"></a>

## VirtualTexture::EndFeedback

Source/Runtime/Renderer/Internal/VT/VirtualTextureFeedbackResource.h, строка 42 · prototype

```
void VirtualTexture::EndFeedback(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546536)

Комментарий исходника

```
End a virtual texture feedback scope.
```

<a id="sym-1527766"></a>

## VirtualTexture::GetFeedbackShaderParams

Source/Runtime/Renderer/Internal/VT/VirtualTextureFeedbackResource.h, строка 48 · prototype

```
void VirtualTexture::GetFeedbackShaderParams(int32 InFrameIndex,int32 InVirtualTextureFeedbackTileSize,FFeedbackShaderParams & OutParams)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546531)

Комментарий исходника

```
Get virtual texture feedback parameters to use for binding to any shader that is sampling virtual textures. 
This is only valid within a BeginFeedback()/EndFeedback() scope.
```

<a id="sym-1527767"></a>

## VirtualTexture::GetFeedbackShaderParams

Source/Runtime/Renderer/Internal/VT/VirtualTextureFeedbackResource.h, строка 55 · prototype

```
void VirtualTexture::GetFeedbackShaderParams(FFeedbackShaderParams & OutParams)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546532)

Комментарий исходника

```
Get virtual texture feedback parameters to use for binding to any shader that is sampling virtual textures. 
This version uses an internal scene frame counter, and the project default feedback tile size.
This is only valid within a BeginFeedback()/EndFeedback() scope.
```

<a id="sym-1527768"></a>

## VirtualTexture::UpdateViewUniformShaderParameters

Source/Runtime/Renderer/Internal/VT/VirtualTextureFeedbackResource.h, строка 58 · prototype

```
void VirtualTexture::UpdateViewUniformShaderParameters(FFeedbackShaderParams const & InParams,FViewUniformShaderParameters & ViewUniformShaderParameters)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546533)

Комментарий исходника

```
Helper to copy the virtual texture feedback shader parameters into the view parameters to be bound in the view uniform buffer.
```

<a id="sym-1527769"></a>

## VirtualTexture::ResolveExtendedDebugBuffer

Source/Runtime/Renderer/Internal/VT/VirtualTextureFeedbackResource.h, строка 64 · prototype

```
FRDGBuffer * VirtualTexture::ResolveExtendedDebugBuffer(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546537)

Комментарий исходника

```
This resolves any extended debug information that is currently stored at the end of the feedback buffer and returns a buffer that contains it.
This is only valid within a BeginFeedback()/EndFeedback() scope.
```

<a id="sym-1527770"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Private/AmbientCubemapParameters.h, строка 15 · prototype

```
FAmbientCubemapParameters, SHADER_PARAMETER(FLinearColor,AmbientCubemapColor)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1527771"></a>

## SupportsAnisotropicMaterials

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 21 · function

```
bool SupportsAnisotropicMaterials(ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform)
```

AST · строки 21–26

```
23 Возвращает GAnisotropicMaterials && FeatureLevel >= ERHIFeatureLevel::SM5 && FDataDrivenShaderPlatformInfo::GetSupportsAnisotropicMaterials(ShaderPlatform)
```

<a id="sym-1527772"></a>

## SupportsAnisotropicMaterialPass

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 28 · function

```
bool SupportsAnisotropicMaterialPass(ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform)
```

AST · строки 28–33

```
30 Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
31 Возвращает SupportsAnisotropicMaterials(FeatureLevel, ShaderPlatform) && (!bSubstrateEnabled || (bSubstrateEnabled && Substrate::IsSubstrateBlendableGBufferEnabled(ShaderPlatform)))
```

<a id="sym-1527773"></a>

## IsAnisotropyPassCompatible

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 35 · function

```
bool IsAnisotropyPassCompatible(const EShaderPlatform Platform,FMaterialShaderParameters MaterialParameters)
```

AST · строки 35–44

```
37 Объявляет — const bool bSubstrateEnabled = Substrate::IsSubstrateEnabled();
38 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsAnisotropicMaterials(Platform) && MaterialParameters.bHasAnisotropyConnected && !IsTranslucentBlendMode(MaterialParameters) && MaterialParameters.ShadingModels.HasAnyShadingModel({ MSM_DefaultLit, MSM_ClearCoat, MSM_Strata }) && (!bSubstrateEnabled || (bSubstrateEnabled && Substrate::IsSubstrateBlendableGBufferEnabled(Platform)))
```

<a id="sym-1527774"></a>

## FAnisotropyVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 49 · prototype

```
FAnisotropyVS::DECLARE_SHADER_TYPE(FAnisotropyVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527775"></a>

## FAnisotropyVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 51 · function

```
bool FAnisotropyVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 51–60

```
54 Объявляет — const bool bIsFeatureSupported = IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
56 Возвращает bIsFeatureSupported && IsAnisotropyPassCompatible(Parameters.Platform, Parameters.MaterialParameters) && FMeshMaterialShader::ShouldCompilePermutation(Parameters)
```

<a id="sym-1527776"></a>

## FAnisotropyVS::FAnisotropyVS

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 62 · prototype

```
FAnisotropyVS::FAnisotropyVS()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527777"></a>

## FAnisotropyVS::FAnisotropyVS

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 63 · function

```
FAnisotropyVS::FAnisotropyVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 63–65

```
64 Инициализирует — : FMeshMaterialShader(Initializer)
65 Пустое тело функции.
```

<a id="sym-1527778"></a>

## FAnisotropyPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 71 · prototype

```
FAnisotropyPS::DECLARE_SHADER_TYPE(FAnisotropyPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527779"></a>

## FAnisotropyPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 73 · function

```
bool FAnisotropyPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат FAnisotropyVS::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FAnisotropyVS::ShouldCompilePermutation(Parameters)
```

<a id="sym-1527780"></a>

## FAnisotropyPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 78 · function

```
void FAnisotropyPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FMaterialShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1527781"></a>

## FAnisotropyPS::FAnisotropyPS

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 83 · prototype

```
FAnisotropyPS::FAnisotropyPS()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527782"></a>

## FAnisotropyPS::FAnisotropyPS

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 84 · function

```
FAnisotropyPS::FAnisotropyPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 84–86

```
85 Инициализирует — : FMeshMaterialShader(Initializer)
86 Пустое тело функции.
```

<a id="sym-1527783"></a>

## IMPLEMENT_SHADERPIPELINE_TYPE_VSPS

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 91 · prototype

```
IMPLEMENT_SHADERPIPELINE_TYPE_VSPS(AnisotropyPipeline,FAnisotropyVS,FAnisotropyPS,true)
```

[Одноимённые определения макроса](macros.md#macro-669)

<a id="sym-1527784"></a>

## FAnisotropyMeshProcessor::FAnisotropyMeshProcessor

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 93 · function

```
FAnisotropyMeshProcessor::FAnisotropyMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InPassDrawRenderState,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 93–103

```
100 Инициализирует — : FMeshPassProcessor(EMeshPass::AnisotropyPass, Scene, InFeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext) , PassDrawRenderState(InPassDrawRenderState)
102 Пустое тело функции.
```

<a id="sym-1527785"></a>

## CreateAnisotropyPassProcessor

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 105 · function

```
FMeshPassProcessor * CreateAnisotropyPassProcessor(ERHIFeatureLevel::Type InFeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 105–115

```
107 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = InViewIfDynamicMeshCommand ? InViewIfDynamicMeshCommand->GetFeatureLevel() : InFeatureLevel;
109 Объявляет — FMeshPassProcessorRenderState AnisotropyPassState;
111 Вызывает AnisotropyPassState.SetBlendState(TStaticBlendState<>::GetRHI())
112 Вызывает AnisotropyPassState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Equal>::GetRHI())
114 Возвращает new FAnisotropyMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, AnisotropyPassState, InDrawListContext)
```

<a id="sym-1527786"></a>

## GetAnisotropyPassShaders

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 119 · function

```
bool GetAnisotropyPassShaders(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,ERHIFeatureLevel::Type FeatureLevel,TShaderRef<FAnisotropyVS> & VertexShader,TShaderRef<FAnisotropyPS> & PixelShader)
```

AST · строки 119–143

```
127 Объявляет — FMaterialShaderTypes ShaderTypes;
128 Записывает в ShaderTypes.PipelineType значение &AnisotropyPipeline
129 Вызывает ShaderTypes.AddShaderType<FAnisotropyVS>()
130 Вызывает ShaderTypes.AddShaderType<FAnisotropyPS>()
132 Объявляет — FMaterialShaders Shaders;
133 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
135   Возвращает false
138 Вызывает Shaders.TryGetVertexShader(VertexShader)
139 Вызывает Shaders.TryGetPixelShader(PixelShader)
140 Вызывает check(VertexShader.IsValid() && PixelShader.IsValid())
142 Возвращает true
```

<a id="sym-1527787"></a>

## ShouldDraw

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 145 · function

```
bool ShouldDraw(const FMaterial & Material,bool bMaterialUsesAnisotropy,bool bMaterialIsSubstrateToon)
```

AST · строки 145–149

```
147 Объявляет — const bool bIsNotTranslucent = IsOpaqueOrMaskedBlendMode(Material);
148 Возвращает bMaterialUsesAnisotropy && bIsNotTranslucent && (Material.GetShadingModels().HasAnyShadingModel({ MSM_DefaultLit, MSM_ClearCoat }) || (Material.GetShadingModels().HasAnyShadingModel({ MSM_Strata }) && bMaterialIsSubstrateToon))
```

<a id="sym-1527788"></a>

## FAnisotropyMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 151 · function

```
void FAnisotropyMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 151–175

```
158 Если (SupportsAnisotropicMaterialPass(FeatureLevel, GShaderPlatformForFeatureLevel[FeatureLevel]) && MeshBatch.bUseForMaterial)
160   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
161   Цикл с условием — while (MaterialRenderProxy)
163     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
164     Если (Material)
166       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material))
168         Выходит из ближайшего цикла или switch — break;
172     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1527789"></a>

## FAnisotropyMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 177 · function

```
bool FAnisotropyMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

AST · строки 177–196

```
185 Объявляет — bool bResult = true;
186 Если (ShouldDraw(Material, Material.MaterialUsesAnisotropy_RenderThread(), uint16(Material.MaterialGetSubstrateMaterialBsdfFeatures_RenderThread() & ESubstrateBsdfFeature::Toon) > 0))
188   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
189   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
190   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
192   Записывает в bResult значение Process(MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, MaterialRenderProxy, Material, MeshFillMode, MeshCullMode)
195 Возвращает bResult
```

<a id="sym-1527790"></a>

## FAnisotropyMeshProcessor::Process

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 198 · function

```
bool FAnisotropyMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 198–246

```
209 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
211 Объявляет — TMeshProcessorShaders< FAnisotropyVS, FAnisotropyPS> AnisotropyPassShaders;
215 Если (!GetAnisotropyPassShaders( MaterialResource, VertexFactory->GetType(), FeatureLevel, AnisotropyPassShaders.VertexShader, AnisotropyPassShaders.PixelShader))
222   Возвращает false
225 Объявляет — FMeshMaterialShaderElementData ShaderElementData;
226 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
228 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(AnisotropyPassShaders.VertexShader, AnisotropyPassShaders.PixelShader);
230 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, PassDrawRenderState, AnisotropyPassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData )
245 Возвращает true
```

<a id="sym-1527791"></a>

## FAnisotropyMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 249 · function

```
void FAnisotropyMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 249–294

```
251 Если (ShouldDraw(Material, Material.MaterialUsesAnisotropy_GameThread(), uint16(Material.MaterialGetSubstrateMaterialBsdfFeatures_GameThread() & ESubstrateBsdfFeature::Toon) > 0) && SupportsAnisotropicMaterialPass(FeatureLevel, GShaderPlatformForFeatureLevel[FeatureLevel]))
254   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(PreCacheParams);
255   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
256   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
258   Объявляет — TMeshProcessorShaders< FAnisotropyVS, FAnisotropyPS> AnisotropyPassShaders;
262   Если (!GetAnisotropyPassShaders( Material, VertexFactoryData.VertexFactoryType, FeatureLevel, AnisotropyPassShaders.VertexShader, AnisotropyPassShaders.PixelShader))
269     Завершает вызов без значения
272   Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
273   Записывает в RenderTargetsInfo.NumSamples значение 1
275   Объявляет — ETextureCreateFlags GBufferFCreateFlags;
276   Объявляет — EPixelFormat GBufferFPixelFormat = FSceneTextures::GetGBufferFFormatAndCreateFlags(GBufferFCreateFlags);
277   Вызывает AddRenderTargetInfo(GBufferFPixelFormat, GBufferFCreateFlags, RenderTargetsInfo)
278   Вызывает SetupDepthStencilInfo(PF_DepthStencil, SceneTexturesConfig.DepthCreateFlags, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilNop, RenderTargetsInfo)
281   Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, Material, PassDrawRenderState, RenderTargetsInfo, AnisotropyPassShaders, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
```

<a id="sym-1527792"></a>

## ShouldRenderAnisotropicLighting

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 296 · function

```
bool ShouldRenderAnisotropicLighting(const FViewInfo & View)
```

AST · строки 296–310

```
298 Если (!SupportsAnisotropicMaterials(View.FeatureLevel, View.GetShaderPlatform()))
300   Возвращает false
303 Если (SupportsAnisotropicMaterialPass(View.FeatureLevel, View.GetShaderPlatform()) && View.ShouldRenderView() && !HasAnyDraw(View.ParallelMeshDrawCommandPasses[EMeshPass::AnisotropyPass]))
306   Возвращает false
309 Возвращает true
```

<a id="sym-1527793"></a>

## ShouldRenderAnisotropyPass

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 312 · function

```
bool ShouldRenderAnisotropyPass(const FViewInfo & View)
```

AST · строки 312–336

```
314 Если (!SupportsAnisotropicMaterialPass(View.FeatureLevel, View.GetShaderPlatform()))
316   Возвращает false
319 Если (IsForwardShadingEnabled(GetFeatureLevelShaderPlatform(View.FeatureLevel)))
321   Возвращает false
325 Если (View.CustomRenderPass)
327   Возвращает false
330 Если (View.ShouldRenderView() && HasAnyDraw(View.ParallelMeshDrawCommandPasses[EMeshPass::AnisotropyPass]))
332   Возвращает true
335 Возвращает false
```

<a id="sym-1527794"></a>

## ShouldRenderAnisotropyPass

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 338 · function

```
bool ShouldRenderAnisotropyPass(TArrayView<FViewInfo> Views)
```

AST · строки 338–349

```
340 Перебор — for (const FViewInfo& View : Views)
342   Если (ShouldRenderAnisotropyPass(View))
344     Возвращает true
348 Возвращает false
```

<a id="sym-1527795"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 352 · function

```
FAnisotropyPassParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FViewShaderParameters,View)
```

Границы Ctags · строки 352–430

```
364 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, RenderAnisotropyPass)
365 Вызывает SCOPED_NAMED_EVENT(FDeferredShadingSceneRenderer_RenderAnisotropyPass, FColor::Emerald)
366 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnisotropyPassDrawTime)
368 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, RenderAnisotropyPass, "RenderAnisotropyPass")
370 Цикл — for (int32 ViewIndex = 0; ViewIndex < InViews.Num(); ViewIndex++)
372   Объявляет — FViewInfo& View = InViews[ViewIndex];
374   Если (View.ShouldRenderView())
376     Если (!View.ParallelMeshDrawCommandPasses[EMeshPass::AnisotropyPass])
378       Переходит к следующей итерации — continue;
381     Объявляет — FParallelMeshDrawCommandPass& ParallelMeshPass = *View.ParallelMeshDrawCommandPasses[EMeshPass::AnisotropyPass];
383     Если (!ParallelMeshPass.HasAnyDraw())
385       Переходит к следующей итерации — continue;
388     Вызывает View.BeginRenderView()
390     Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FAnisotropyPassParameters>();
391     Записывает в PassParameters->View значение View.GetShaderParameters()
392     Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneTextures.Depth.Target, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilNop)
394     Вызывает ParallelMeshPass.BuildRenderingCommands(GraphBuilder, Scene->GPUScene, PassParameters->InstanceCullingDrawParams)
395     Если (bDoParallelPass)
397       Если (ViewIndex == 0)
399         Вызывает AddClearRenderTargetPass(GraphBuilder, SceneTextures.GBufferF)
402       Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneTextures.GBufferF, ERenderTargetLoadAction::ELoad)
404       Вызывает GraphBuilder.AddDispatchPass( RDG_EVENT_NAME("AnisotropyPassParallel"), PassParameters, ERDGPassFlags::Raster, [&View, &ParallelMeshPass, PassParameters](FRDGDispatchPassBuilder& DispatchPassBuilder) { ParallelMeshPass.Dispatch(DispatchPassBuilder, &PassParameters->InstanceCullingDrawParams); })
413     Иначе
415       Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneTextures.GBufferF, ViewIndex == 0 ? ERenderTargetLoadAction::EClear : ERenderTargetLoadAction::ELoad)
417       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("AnisotropyPass"), PassParameters, ERDGPassFlags::Raster, [&View, &ParallelMeshPass, PassParameters](FRDGAsyncTask, FRHICommandList& RHICmdList) { SetStereoViewport(RHICmdList, View); ParallelMeshPass.Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams); })
```

<a id="sym-1527796"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anonbdfd758f0102

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 409 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anonbdfd758f0102(FRDGDispatchPassBuilder& DispatchPassBuilder)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [&View, &ParallelMeshPass, PassParameters]
410 Вызывает ParallelMeshPass.Dispatch(DispatchPassBuilder, &PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1527797"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anonbdfd758f0202

Source/Runtime/Renderer/Private/AnisotropyRendering.cpp, строка 422 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anonbdfd758f0202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 422–426

```
421 Захват лямбды — [&View, &ParallelMeshPass, PassParameters]
423 Вызывает SetStereoViewport(RHICmdList, View)
425 Вызывает ParallelMeshPass.Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1527798"></a>

## FAnisotropyMeshProcessor::FAnisotropyMeshProcessor

Source/Runtime/Renderer/Private/AnisotropyRendering.h, строка 15 · prototype

```
FAnisotropyMeshProcessor::FAnisotropyMeshProcessor(const FScene * Scene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InPassDrawRenderState,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527784)

<a id="sym-1527799"></a>

## FAnisotropyMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/AnisotropyRendering.h, строка 25 · prototype

```
void FAnisotropyMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527788)

<a id="sym-1527800"></a>

## FAnisotropyMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/AnisotropyRendering.h, строка 32 · prototype

```
void FAnisotropyMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527791)

<a id="sym-1527801"></a>

## FAnisotropyMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/AnisotropyRendering.h, строка 40 · prototype

```
bool FAnisotropyMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527789)

<a id="sym-1527802"></a>

## FAnisotropyMeshProcessor::Process

Source/Runtime/Renderer/Private/AnisotropyRendering.h, строка 48 · prototype

```
bool FAnisotropyMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527790)

<a id="sym-1527803"></a>

## ShouldRenderAnisotropicLighting

Source/Runtime/Renderer/Private/AnisotropyRendering.h, строка 60 · prototype

```
bool ShouldRenderAnisotropicLighting(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527792)

<a id="sym-1527804"></a>

## ShouldRenderAnisotropyPass

Source/Runtime/Renderer/Private/AnisotropyRendering.h, строка 61 · prototype

```
bool ShouldRenderAnisotropyPass(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527793)

<a id="sym-1527805"></a>

## ShouldRenderAnisotropyPass

Source/Runtime/Renderer/Private/AnisotropyRendering.h, строка 62 · prototype

```
bool ShouldRenderAnisotropyPass(TArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527794)

<a id="sym-1527806"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 213 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(FSelfShadowedTranslucencyPolicy,FSelfShadowedTranslucencyPolicy)
```

[Одноимённые определения макроса](macros.md#macro-629)

Комментарий исходника

```
Implement shader types per lightmap policy
If renaming or refactoring these, remember to update FMaterialResource::GetRepresentativeInstructionCounts and FPreviewMaterial::ShouldCache().
```

<a id="sym-1527807"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 214 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(FSelfShadowedCachedPointIndirectLightingPolicy,FSelfShadowedCachedPointIndirectLightingPolicy)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527808"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 215 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(FSelfShadowedVolumetricLightmapPolicy,FSelfShadowedVolumetricLightmapPolicy)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527809"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 217 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_NO_LIGHTMAP>,FNoLightMapPolicy)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527810"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 218 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING>,FPrecomputedVolumetricLightmapLightingPolicy)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527811"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 219 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_CACHED_VOLUME_INDIRECT_LIGHTING>,FCachedVolumeIndirectLightingPolicy)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527812"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 220 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_CACHED_POINT_INDIRECT_LIGHTING>,FCachedPointIndirectLightingPolicy)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527813"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 221 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_LQ_LIGHTMAP>,TLightMapPolicyLQ)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527814"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 222 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_HQ_LIGHTMAP>,TLightMapPolicyHQ)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527815"></a>

## IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 223 · prototype

```
IMPLEMENT_BASEPASS_LIGHTMAPPED_SHADER_TYPE(TUniformLightMapPolicy<LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP>,TDistanceFieldShadowsAndLightMapPolicyHQ)
```

[Одноимённые определения макроса](macros.md#macro-629)

<a id="sym-1527816"></a>

## F128BitRTBasePassPS::F128BitRTBasePassPS

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 225 · prototype

```
F128BitRTBasePassPS::F128BitRTBasePassPS()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1527817"></a>

## F128BitRTBasePassPS::F128BitRTBasePassPS

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 226 · function

```
F128BitRTBasePassPS::F128BitRTBasePassPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 226–228

```
226 Инициализирует — : TBasePassPS<TUniformLightMapPolicy<LMP_NO_LIGHTMAP>, GBL_Default>(Initializer)
228 Пустое тело функции.
```

<a id="sym-1527818"></a>

## F128BitRTBasePassPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 230 · function

```
bool F128BitRTBasePassPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 230–234

```
232 Возвращает FDataDrivenShaderPlatformInfo::GetRequiresExplicit128bitRT(Parameters.Platform) && Allow128BitBasePassPSCompilation(Parameters.Platform)
```

<a id="sym-1527819"></a>

## F128BitRTBasePassPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 236 · function

```
void F128BitRTBasePassPS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 236–240

```
238 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
239 Вызывает TBasePassPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1527820"></a>

## DEFINE_GPU_DRAWCALL_STAT

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 244 · prototype

```
DEFINE_GPU_DRAWCALL_STAT(Basepass)
```

[Одноимённые определения макроса](macros.md#macro-405)

<a id="sym-1527821"></a>

## DEFINE_GPU_STAT

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 249 · prototype

```
DEFINE_GPU_STAT(NaniteBasePass)
```

[Одноимённые определения макроса](macros.md#macro-406)

<a id="sym-1527822"></a>

## IsPrimitiveAlphaHoldoutEnabled

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 251 · function

```
bool IsPrimitiveAlphaHoldoutEnabled()
```

AST · строки 251–255

```
253 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Deferred.SupportPrimitiveAlphaHoldout"));
254 Возвращает CVar && CVar->GetBool()
```

<a id="sym-1527823"></a>

## SetTranslucentPassDepthStencilState

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 257 · function

```
void SetTranslucentPassDepthStencilState(FMeshPassProcessorRenderState & DrawRenderState,bool bDisableDepthTest)
```

AST · строки 257–261

```
259 Вызывает DrawRenderState.SetDepthStencilState(GetTranslucentPassDepthStencilState<StencilRef>(bDisableDepthTest))
260 Вызывает DrawRenderState.SetStencilRef(StencilRef)
```

<a id="sym-1527824"></a>

## TranslucentRenderStateNeedsStencilMask

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 263 · function

```
bool TranslucentRenderStateNeedsStencilMask(const FMaterial & Material,ETranslucencyPass::Type InTranslucencyPassType)
```

AST · строки 263–270

```
266 Объявляет — const bool bSeparatedStandardTranslucent = (InTranslucencyPassType == ETranslucencyPass::TPT_TranslucencyStandard || InTranslucencyPassType == ETranslucencyPass::TPT_AllTranslucency) && IsStandardTranslucencyPassSeparated();
267 Объявляет — const bool bEnableResponsiveAA = Material.ShouldEnableResponsiveAA() && !Material.IsTranslucencyAfterMotionBlurEnabled();
269 Возвращает bEnableResponsiveAA || bSeparatedStandardTranslucent
```

<a id="sym-1527825"></a>

## SetTranslucentRenderState

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 272 · function

```
void SetTranslucentRenderState(FMeshPassProcessorRenderState & DrawRenderState,const FMaterial & Material,const EShaderPlatform Platform,ETranslucencyPass::Type InTranslucencyPassType)
```

AST · строки 272–307

```
274 Объявляет — FRHIBlendState* BlendState = GetTranslucentBlendState(Material, InTranslucencyPassType);
275 Если (BlendState)
277   Вызывает DrawRenderState.SetBlendState(BlendState)
280 Объявляет — const bool bDisableDepthTest = Material.ShouldDisableDepthTest();
281 Объявляет — const bool bEnableResponsiveAA = Material.ShouldEnableResponsiveAA();
282 Объявляет — const bool bIsPostMotionBlur = Material.IsTranslucencyAfterMotionBlurEnabled();
283 Объявляет — const bool bSeparatedStandardTranslucent = (InTranslucencyPassType == ETranslucencyPass::TPT_TranslucencyStandard || InTranslucencyPassType == ETranslucencyPass::TPT_AllTranslucency) && IsStandardTranslucencyPassSeparated();
285 Если (TranslucentRenderStateNeedsStencilMask(Material, InTranslucencyPassType))
287   Если (bEnableResponsiveAA && !bIsPostMotionBlur)
289     Если (bSeparatedStandardTranslucent)
291       Вызывает SetTranslucentPassDepthStencilState<STENCIL_TEMPORAL_RESPONSIVE_AA_MASK | DISTORTION_STENCIL_MASK_BIT>(DrawRenderState, bDisableDepthTest)
293     Иначе
295       Вызывает SetTranslucentPassDepthStencilState<STENCIL_TEMPORAL_RESPONSIVE_AA_MASK>(DrawRenderState, bDisableDepthTest)
298   Иначе
300     Вызывает SetTranslucentPassDepthStencilState<DISTORTION_STENCIL_MASK_BIT>(DrawRenderState, bDisableDepthTest)
303 Иначе
303   Если (bDisableDepthTest)
305     Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
```

<a id="sym-1527826"></a>

## CalculateTranslucentMeshStaticSortKey

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 309 · function

```
FMeshDrawCommandSortKey CalculateTranslucentMeshStaticSortKey(const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,uint16 MeshIdInPrimitive)
```

AST · строки 309–327

```
311 Объявляет — uint16 SortKeyPriority = 0;
312 Объявляет — float DistanceOffset = 0.0f;
314 Если (PrimitiveSceneProxy)
316   Объявляет — const FPrimitiveSceneInfo* PrimitiveSceneInfo = PrimitiveSceneProxy->GetPrimitiveSceneInfo();
317   Записывает в SortKeyPriority значение (uint16)((int32)PrimitiveSceneInfo->Proxy->GetTranslucencySortPriority() - (int32)SHRT_MIN)
318   Записывает в DistanceOffset значение PrimitiveSceneInfo->Proxy->GetTranslucencySortDistanceOffset()
321 Объявляет — FMeshDrawCommandSortKey SortKey;
322 Записывает в SortKey.Translucent.MeshIdInPrimitive значение MeshIdInPrimitive
323 Записывает в SortKey.Translucent.Priority значение SortKeyPriority
324 Записывает в SortKey.Translucent.Distance значение *(uint32*)(&DistanceOffset)
326 Возвращает SortKey
```

<a id="sym-1527827"></a>

## CalculateBasePassMeshStaticSortKey

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 329 · function

```
FMeshDrawCommandSortKey CalculateBasePassMeshStaticSortKey(EDepthDrawingMode EarlyZPassMode,const bool bIsMasked,const bool bBackground,const FMeshMaterialShader * VertexShader,const FMeshMaterialShader * PixelShader)
```

AST · строки 329–345

```
331 Объявляет — FMeshDrawCommandSortKey SortKey;
332 Записывает в SortKey.BasePass.VertexShaderHash значение (VertexShader ? VertexShader->GetSortKey() : 0) & 0xFFFF
333 Записывает в SortKey.BasePass.PixelShaderHash значение PixelShader ? PixelShader->GetSortKey() : 0
334 Записывает в SortKey.BasePass.Background значение bBackground
335 Если (EarlyZPassMode != DDM_None)
337   Записывает в SortKey.BasePass.Masked значение bIsMasked ? 0 : 1
339 Иначе
341   Записывает в SortKey.BasePass.Masked значение bIsMasked ? 1 : 0
344 Возвращает SortKey
```

<a id="sym-1527828"></a>

## SetDepthStencilStateForBasePass_Internal

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 348 · function

```
void SetDepthStencilStateForBasePass_Internal(FMeshPassProcessorRenderState & InDrawRenderState)
```

AST · строки 348–355

```
350 Вызывает InDrawRenderState.SetDepthStencilState(TStaticDepthStencilState< bDepthTest, CompareFunction, true, CF_Always, SO_Keep, SO_Keep, SO_Replace, false, CF_Always, SO_Keep, SO_Keep, SO_Keep, 0xFF, StencilWriteMask>::GetRHI())
```

<a id="sym-1527829"></a>

## SetDepthStencilStateForBasePass_Internal

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 358 · function

```
void SetDepthStencilStateForBasePass_Internal(FMeshPassProcessorRenderState & InDrawRenderState,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 358–369

```
360 Объявляет — const static bool bSubstrateDufferPassEnabled = Substrate::IsSubstrateEnabled() && Substrate::IsDBufferPassEnabled(GShaderPlatformForFeatureLevel[FeatureLevel]);
361 Если (bSubstrateDufferPassEnabled)
363   Вызывает SetDepthStencilStateForBasePass_Internal<bDepthTest, CompareFunction, GET_STENCIL_BIT_MASK(SUBSTRATE_RECEIVE_DBUFFER_NORMAL, 1) | GET_STENCIL_BIT_MASK(SUBSTRATE_RECEIVE_DBUFFER_DIFFUSE, 1) | GET_STENCIL_BIT_MASK(SUBSTRATE_RECEIVE_DBUFFER_ROUGHNESS, 1) | GET_STENCIL_BIT_MASK(RAY_TRACING_REPRESENTATION, 1) | STENCIL_LIGHTING_CHANNELS_MASK(0x7)>(InDrawRenderState)
365 Иначе
367   Вызывает SetDepthStencilStateForBasePass_Internal<bDepthTest, CompareFunction, GET_STENCIL_BIT_MASK(RECEIVE_DECAL, 1) | GET_STENCIL_BIT_MASK(CAST_SHADOW, 1) | GET_STENCIL_BIT_MASK(RAY_TRACING_REPRESENTATION, 1) | STENCIL_LIGHTING_CHANNELS_MASK(0x7)>(InDrawRenderState)
```

<a id="sym-1527830"></a>

## SetDepthStencilStateForBasePass

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 371 · function

```
void SetDepthStencilStateForBasePass(FMeshPassProcessorRenderState & DrawRenderState,ERHIFeatureLevel::Type FeatureLevel,bool bDitheredLODTransition,const FMaterial & MaterialResource,bool bEnableReceiveDecalOutput,bool bForceEnableStencilDitherState)
```

AST · строки 371–404

```
379 Объявляет — const bool bMaskedInEarlyPass = (IsMaskedBlendMode(MaterialResource) || bDitheredLODTransition) && MaskedInEarlyPass(GShaderPlatformForFeatureLevel[FeatureLevel]);
380 Если (bEnableReceiveDecalOutput)
382   Если (bMaskedInEarlyPass)
384     Вызывает SetDepthStencilStateForBasePass_Internal<false, CF_Equal>(DrawRenderState, FeatureLevel)
386   Иначе
386     Если (DrawRenderState.GetDepthStencilAccess() & FExclusiveDepthStencil::DepthWrite)
388       Вызывает SetDepthStencilStateForBasePass_Internal<true, CF_GreaterEqual>(DrawRenderState, FeatureLevel)
390     Иначе
392       Вызывает SetDepthStencilStateForBasePass_Internal<false, CF_GreaterEqual>(DrawRenderState, FeatureLevel)
395 Иначе
395   Если (bMaskedInEarlyPass)
397     Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Equal>::GetRHI())
400 Если (bForceEnableStencilDitherState)
402   Вызывает SetDepthStencilStateForBasePass_Internal<false, CF_Equal>(DrawRenderState, FeatureLevel)
```

<a id="sym-1527831"></a>

## SetupBasePassState

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 406 · function

```
void SetupBasePassState(FExclusiveDepthStencil::Type BasePassDepthStencilAccess,const bool bShaderComplexity,FMeshPassProcessorRenderState & DrawRenderState)
```

AST · строки 406–439

```
408 Вызывает DrawRenderState.SetDepthStencilAccess(BasePassDepthStencilAccess)
410 Если (bShaderComplexity)
413   Вызывает DrawRenderState.SetBlendState(TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_Zero, BF_One>::GetRHI())
415   Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
417 Иначе
420   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.BasePassOutputsVelocityDebug"));
421   Если (CVar && CVar->GetValueOnRenderThread() == 2)
423     Вызывает DrawRenderState.SetBlendState(TStaticBlendStateWriteMask<CW_RGBA, CW_RGBA, CW_RGBA, CW_RGBA, CW_RGBA, CW_RGBA, CW_NONE>::GetRHI())
425   Иначе
427     Вызывает DrawRenderState.SetBlendState(TStaticBlendStateWriteMask<CW_RGBA, CW_RGBA, CW_RGBA, CW_RGBA>::GetRHI())
430   Если (DrawRenderState.GetDepthStencilAccess() & FExclusiveDepthStencil::DepthWrite)
432     Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
434   Иначе
436     Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
```

<a id="sym-1527832"></a>

## AddUniformBasePassPixelShader

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 442 · function

```
void AddUniformBasePassPixelShader(bool bUse128bitRT,bool bIsDebug,FMaterialShaderTypes & OutShaderTypes,bool bIsForOITPass=false)
```

AST · строки 442–462

```
444 Объявляет — int32 PermutationId = 0;
445 Если (bIsDebug || bIsForOITPass)
447   Операция — using FMyShader = TBasePassPS<TUniformLightMapPolicy<Policy>, GBufferLayout>;
448   Объявляет — typename FMyShader::FPermutationDomain PermutationVector;
449   Вызывает PermutationVector.template Set<typename FMyShader::FVisualizeDim>(bIsDebug)
450   Вызывает PermutationVector.template Set<typename FMyShader::FSupportOITDim>(bIsForOITPass)
451   Записывает в PermutationId значение PermutationVector.ToDimensionValueId()
454 Если (bUse128bitRT && (Policy == LMP_NO_LIGHTMAP) && (GBufferLayout == GBL_Default))
456   Вызывает OutShaderTypes.AddShaderType<F128BitRTBasePassPS>(PermutationId)
458 Иначе
460   Операция — OutShaderTypes.AddShaderType<TBasePassPS<TUniformLightMapPolicy<Policy>, GBufferLayout>>(PermutationId)
```

<a id="sym-1527833"></a>

## GetUniformBasePassShaders

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 469 · function

```
bool GetUniformBasePassShaders(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,ERHIFeatureLevel::Type FeatureLevel,bool bUse128bitRT,bool bIsDebug,EGBufferLayout GBufferLayout,TShaderRef<TBasePassMeshShaderPolicyParamType<FUniformLightMapPolicy>> * MeshShader,TShaderRef<TBasePassVertexShaderPolicyParamType<FUniformLightMapPolicy>> * VertexShader,TShaderRef<TBasePassPixelShaderPolicyParamType<FUniformLightMapPolicy>> * PixelShader,bool bIsForOITPass=false)
```

AST · строки 469–520

```
482 Объявляет — FMaterialShaderTypes ShaderTypes;
484 Если (VertexShader)
486   Вызывает ShaderTypes.AddShaderType<TBasePassVS<TUniformLightMapPolicy<Policy>>>()
489 Если (MeshShader)
491   Вызывает ShaderTypes.AddShaderType<TBasePassMS<TUniformLightMapPolicy<Policy>>>()
494 Если (PixelShader)
496   Выбор ветви — switch (GBufferLayout)
498     Ветка GBL_Default
499       Вызывает AddUniformBasePassPixelShader<Policy, GBL_Default>(bUse128bitRT, bIsDebug, ShaderTypes, bIsForOITPass)
500       Выходит из ближайшего цикла или switch — break;
501     Ветка GBL_ForceVelocity
502       Вызывает AddUniformBasePassPixelShader<Policy, GBL_ForceVelocity>(bUse128bitRT, bIsDebug, ShaderTypes, bIsForOITPass)
503       Выходит из ближайшего цикла или switch — break;
504     Ветка default
505       Вызывает check(false)
506       Выходит из ближайшего цикла или switch — break;
510 Объявляет — FMaterialShaders Shaders;
511 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
513   Возвращает false
516 Вызывает Shaders.TryGetMeshShader(MeshShader)
517 Вызывает Shaders.TryGetVertexShader(VertexShader)
518 Вызывает Shaders.TryGetPixelShader(PixelShader)
519 Возвращает true
```

<a id="sym-1527834"></a>

## GetBasePassShaders

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 523 · function

```
bool GetBasePassShaders(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,FUniformLightMapPolicy LightMapPolicy,ERHIFeatureLevel::Type FeatureLevel,bool bUse128bitRT,bool bIsDebug,EGBufferLayout GBufferLayout,TShaderRef<TBasePassMeshShaderPolicyParamType<FUniformLightMapPolicy>> * MeshShader,TShaderRef<TBasePassVertexShaderPolicyParamType<FUniformLightMapPolicy>> * VertexShader,TShaderRef<TBasePassPixelShaderPolicyParamType<FUniformLightMapPolicy>> * PixelShader,bool bIsForOITPass)
```

AST · строки 523–557

```
537 Выбор ветви — switch (LightMapPolicy.GetIndirectPolicy())
539   Ветка LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING
540     Возвращает GetUniformBasePassShaders<LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING>(Material, VertexFactoryType, FeatureLevel, bUse128bitRT, bIsDebug, GBufferLayout, MeshShader, VertexShader, PixelShader, bIsForOITPass)
541   Ветка LMP_CACHED_VOLUME_INDIRECT_LIGHTING
542     Возвращает GetUniformBasePassShaders<LMP_CACHED_VOLUME_INDIRECT_LIGHTING>(Material, VertexFactoryType, FeatureLevel, bUse128bitRT, bIsDebug, GBufferLayout, MeshShader, VertexShader, PixelShader, bIsForOITPass)
543   Ветка LMP_CACHED_POINT_INDIRECT_LIGHTING
544     Возвращает GetUniformBasePassShaders<LMP_CACHED_POINT_INDIRECT_LIGHTING>(Material, VertexFactoryType, FeatureLevel, bUse128bitRT, bIsDebug, GBufferLayout, MeshShader, VertexShader, PixelShader, bIsForOITPass)
545   Ветка LMP_LQ_LIGHTMAP
546     Возвращает GetUniformBasePassShaders<LMP_LQ_LIGHTMAP>(Material, VertexFactoryType, FeatureLevel, bUse128bitRT, bIsDebug, GBufferLayout, MeshShader, VertexShader, PixelShader, bIsForOITPass)
547   Ветка LMP_HQ_LIGHTMAP
548     Возвращает GetUniformBasePassShaders<LMP_HQ_LIGHTMAP>(Material, VertexFactoryType, FeatureLevel, bUse128bitRT, bIsDebug, GBufferLayout, MeshShader, VertexShader, PixelShader, bIsForOITPass)
549   Ветка LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP
550     Возвращает GetUniformBasePassShaders<LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP>(Material, VertexFactoryType, FeatureLevel, bUse128bitRT, bIsDebug, GBufferLayout, MeshShader, VertexShader, PixelShader, bIsForOITPass)
551   Ветка LMP_NO_LIGHTMAP
552     Возвращает GetUniformBasePassShaders<LMP_NO_LIGHTMAP>(Material, VertexFactoryType, FeatureLevel, bUse128bitRT, bIsDebug, GBufferLayout, MeshShader, VertexShader, PixelShader, bIsForOITPass)
553   Ветка default
554     Вызывает check(false)
555     Возвращает false
```

<a id="sym-1527835"></a>

## AddUniformBasePassComputeShader

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 560 · function

```
void AddUniformBasePassComputeShader(bool bVoxel,bool bCurve,bool bIsDebug,EShaderFrequency ShaderFrequency,FMaterialShaderTypes & OutShaderTypes)
```

AST · строки 560–601

```
562 Объявляет — int32 PermutationId = 0;
563 Если (bIsDebug)
565   Операция — using FMyShader = TBasePassCS<TUniformLightMapPolicy<Policy>, true, true, SF_Compute>;
566   Объявляет — typename FMyShader::FPermutationDomain PermutationVector;
567   Вызывает PermutationVector.template Set<typename FMyShader::FVisualizeDim>(bIsDebug)
568   Записывает в PermutationId значение PermutationVector.ToDimensionValueId()
571 Если (ShaderFrequency == SF_Compute)
573   Если (bCurve)
575     Операция — OutShaderTypes.AddShaderType<TBasePassCS<TUniformLightMapPolicy<Policy>, false, true, SF_Compute>>(PermutationId)
577   Иначе
577     Если (bVoxel)
579       Операция — OutShaderTypes.AddShaderType<TBasePassCS<TUniformLightMapPolicy<Policy>, true, false, SF_Compute>>(PermutationId)
581     Иначе
583       Операция — OutShaderTypes.AddShaderType<TBasePassCS<TUniformLightMapPolicy<Policy>, false, false, SF_Compute>>(PermutationId)
586 Иначе
586   Если (ShaderFrequency == SF_WorkGraphComputeNode)
588     Если (bCurve)
590       Операция — OutShaderTypes.AddShaderType<TBasePassCS<TUniformLightMapPolicy<Policy>, false, true, SF_WorkGraphComputeNode>>(PermutationId)
592     Иначе
592       Если (bVoxel)
594         Операция — OutShaderTypes.AddShaderType<TBasePassCS<TUniformLightMapPolicy<Policy>, true, false, SF_WorkGraphComputeNode>>(PermutationId)
596       Иначе
598         Операция — OutShaderTypes.AddShaderType<TBasePassCS<TUniformLightMapPolicy<Policy>, false, false, SF_WorkGraphComputeNode>>(PermutationId)
```

<a id="sym-1527836"></a>

## GetUniformBasePassShader

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 604 · function

```
bool GetUniformBasePassShader(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,ERHIFeatureLevel::Type FeatureLevel,bool bVoxel,bool bCurve,bool bIsDebug,EShaderFrequency ShaderFrequency,TShaderRef<TBasePassComputeShaderPolicyParamType<FUniformLightMapPolicy>> * ComputeShader)
```

AST · строки 604–630

```
615 Объявляет — FMaterialShaderTypes ShaderTypes;
617 Если (ComputeShader)
619   Вызывает AddUniformBasePassComputeShader<Policy>(bVoxel, bCurve, bIsDebug, ShaderFrequency, ShaderTypes)
622 Объявляет — FMaterialShaders Shaders;
623 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
625   Возвращает false
628 Вызывает Shaders.TryGetShader(ShaderFrequency, ComputeShader)
629 Возвращает true
```

<a id="sym-1527837"></a>

## GetBasePassShader

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 633 · function

```
bool GetBasePassShader(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,FUniformLightMapPolicy LightMapPolicy,ERHIFeatureLevel::Type FeatureLevel,bool bVoxel,bool bCurve,bool bIsDebug,EShaderFrequency ShaderFrequency,TShaderRef<TBasePassComputeShaderPolicyParamType<FUniformLightMapPolicy>> * ComputeShader)
```

AST · строки 633–665

```
645 Выбор ветви — switch (LightMapPolicy.GetIndirectPolicy())
647   Ветка LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING
648     Возвращает GetUniformBasePassShader<LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING>(Material, VertexFactoryType, FeatureLevel, bVoxel, bCurve, bIsDebug, ShaderFrequency, ComputeShader)
649   Ветка LMP_CACHED_VOLUME_INDIRECT_LIGHTING
650     Возвращает GetUniformBasePassShader<LMP_CACHED_VOLUME_INDIRECT_LIGHTING>(Material, VertexFactoryType, FeatureLevel, bVoxel, bCurve, bIsDebug, ShaderFrequency, ComputeShader)
651   Ветка LMP_CACHED_POINT_INDIRECT_LIGHTING
652     Возвращает GetUniformBasePassShader<LMP_CACHED_POINT_INDIRECT_LIGHTING>(Material, VertexFactoryType, FeatureLevel, bVoxel, bCurve, bIsDebug, ShaderFrequency, ComputeShader)
653   Ветка LMP_LQ_LIGHTMAP
654     Возвращает GetUniformBasePassShader<LMP_LQ_LIGHTMAP>(Material, VertexFactoryType, FeatureLevel, bVoxel, bCurve, bIsDebug, ShaderFrequency, ComputeShader)
655   Ветка LMP_HQ_LIGHTMAP
656     Возвращает GetUniformBasePassShader<LMP_HQ_LIGHTMAP>(Material, VertexFactoryType, FeatureLevel, bVoxel, bCurve, bIsDebug, ShaderFrequency, ComputeShader)
657   Ветка LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP
658     Возвращает GetUniformBasePassShader<LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP>(Material, VertexFactoryType, FeatureLevel, bVoxel, bCurve, bIsDebug, ShaderFrequency, ComputeShader)
659   Ветка LMP_NO_LIGHTMAP
660     Возвращает GetUniformBasePassShader<LMP_NO_LIGHTMAP>(Material, VertexFactoryType, FeatureLevel, bVoxel, bCurve, bIsDebug, ShaderFrequency, ComputeShader)
661   Ветка default
662     Вызывает check(false)
663     Возвращает false
```

<a id="sym-1527838"></a>

## SetForwardLightUniformParametersFromView

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 667 · prototype

```
void SetForwardLightUniformParametersFromView(FRDGBuilder & GraphBuilder,const FViewInfo & View,FForwardLightUniformParameters & ForwardLightUniformParameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 677](symbols-1528.md#sym-1527840) · [строка 279](symbols-1536.md#sym-1535684)

<a id="sym-1527839"></a>

## SetForwardDirLightShadowParametersFromView

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 668 · prototype

```
void SetForwardDirLightShadowParametersFromView(FRDGBuilder & GraphBuilder,const FViewInfo & View,FForwardDirectionalLightShadowMapParameters & Parameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 678](symbols-1528.md#sym-1527840)

<a id="sym-1527840"></a>

## SetupSharedBasePassParameters

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 670 · function

```
void SetupSharedBasePassParameters(FRDGBuilder & GraphBuilder,const FViewInfo & View,const int32 ViewIndex,FSharedBasePassUniformParameters & SharedParameters,bool bForRealtimeSkyCapture)
```

AST · строки 670–712

```
677 Вызывает SetForwardLightUniformParametersFromView(GraphBuilder, View, SharedParameters.Forward)
678 Вызывает SetForwardDirLightShadowParametersFromView(GraphBuilder, View, SharedParameters.ForwardDirLightShadow)
680 Вызывает SetupFogUniformParameters(GraphBuilder, View, SharedParameters.Fog, bForRealtimeSkyCapture)
682 Если (View.IsInstancedStereo() && IStereoRendering::IsAPrimaryView(View))
684   Объявляет — const FViewInfo& InstancedView = *View.GetInstancedView();
685   Вызывает SetupFogUniformParameters(GraphBuilder, (FViewInfo&)InstancedView, SharedParameters.FogISR, bForRealtimeSkyCapture)
687 Иначе
689   Записывает в SharedParameters.FogISR значение SharedParameters.Fog
692 Если (bForRealtimeSkyCapture)
698   Вызывает SetDummyLocalFogVolumeUniformParametersStruct(GraphBuilder, SharedParameters.LFV)
700 Иначе
702   Записывает в SharedParameters.LFV значение View.LocalFogVolumeViewData.UniformParametersStruct
705 Записывает в SharedParameters.LightFunctionAtlas значение *LightFunctionAtlas::GetGlobalParametersStruct(GraphBuilder, View)
707 Объявляет — const FScene* Scene = View.Family->Scene ? View.Family->Scene->GetRenderScene() : nullptr;
708 Объявляет — const FPlanarReflectionSceneProxy* ReflectionSceneProxy = Scene ? Scene->GetForwardPassGlobalPlanarReflection() : nullptr;
710 Вызывает SetupReflectionUniformParameters(GraphBuilder, View, SharedParameters.Reflection)
711 Вызывает SetupPlanarReflectionUniformParameters(View, ReflectionSceneProxy, SharedParameters.PlanarReflection)
```

<a id="sym-1527841"></a>

## CreateOpaqueBasePassUniformBuffer

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 714 · function

```
TRDGUniformBufferRef<FOpaqueBasePassUniformParameters> CreateOpaqueBasePassUniformBuffer(FRDGBuilder & GraphBuilder,const FViewInfo & View,const int32 ViewIndex,const FForwardBasePassTextures & ForwardBasePassTextures,const FDBufferTextures & DBufferTextures,bool bEnableSkyLight,bool bForRealtimeSkyCapture)
```

AST · строки 714–768

```
723 Объявляет — FOpaqueBasePassUniformParameters& BasePassParameters = *GraphBuilder.AllocParameters<FOpaqueBasePassUniformParameters>();
724 Вызывает SetupSharedBasePassParameters(GraphBuilder, View, ViewIndex, BasePassParameters.Shared, bForRealtimeSkyCapture)
726 Объявляет — const FRDGSystemTextures& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
730 Записывает в BasePassParameters.UseForwardScreenSpaceShadowMask значение 0
731 Записывает в BasePassParameters.ForwardScreenSpaceShadowMaskTexture значение SystemTextures.White
732 Записывает в BasePassParameters.IndirectOcclusionTexture значение SystemTextures.White
733 Записывает в BasePassParameters.ResolvedSceneDepthTexture значение SystemTextures.White
735 Если (ForwardBasePassTextures.ScreenSpaceShadowMask)
737   Записывает в BasePassParameters.UseForwardScreenSpaceShadowMask значение 1
738   Записывает в BasePassParameters.ForwardScreenSpaceShadowMaskTexture значение ForwardBasePassTextures.ScreenSpaceShadowMask
741 Если (HasBeenProduced(ForwardBasePassTextures.ScreenSpaceAO))
743   Записывает в BasePassParameters.IndirectOcclusionTexture значение ForwardBasePassTextures.ScreenSpaceAO
746 Если (ForwardBasePassTextures.SceneDepthIfResolved)
748   Записывает в BasePassParameters.ResolvedSceneDepthTexture значение ForwardBasePassTextures.SceneDepthIfResolved
750 Записывает в BasePassParameters.Is24BitUnormDepthStencil значение ForwardBasePassTextures.bIs24BitUnormDepthStencil ? 1 : 0
754 Записывает в BasePassParameters.DBuffer значение GetDBufferParameters(GraphBuilder, DBufferTextures, View.GetShaderPlatform())
757 Вызывает Substrate::BindSubstrateBasePassUniformParameters(GraphBuilder, View, BasePassParameters.Substrate)
760 Записывает в BasePassParameters.Shared.UseBasePassSkylight значение bEnableSkyLight
763 Записывает в BasePassParameters.PreIntegratedGFTexture значение GSystemTextures.PreintegratedGF->GetRHI()
764 Записывает в BasePassParameters.PreIntegratedGFSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
765 Записывает в BasePassParameters.EyeAdaptationBuffer значение GraphBuilder.CreateSRV(GetEyeAdaptationBuffer(GraphBuilder, View))
767 Возвращает GraphBuilder.CreateUniformBuffer(&BasePassParameters)
```

<a id="sym-1527842"></a>

## ClearGBufferAtMaxZ

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 770 · function

```
void ClearGBufferAtMaxZ(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,const FRenderTargetBindingSlots & BasePassRenderTargets,FLinearColor ClearColor0)
```

AST · строки 770–844

```
776 Вызывает check(Views.Num() > 0)
778 Вызывает SCOPE_CYCLE_COUNTER(STAT_FDeferredShadingSceneRenderer_ClearGBufferAtMaxZ)
779 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "ClearGBufferAtMaxZ")
781 Объявляет — const uint32 ActiveTargetCount = BasePassRenderTargets.GetActiveCount();
782 Объявляет — FGlobalShaderMap* ShaderMap = Views[0].ShaderMap;
784 Объявляет — TShaderMapRef<TOneColorVS<true> > VertexShader(ShaderMap);
785 Объявляет — TOneColorPixelShaderMRT::FPermutationDomain PermutationVector;
786 Вызывает PermutationVector.Set<TOneColorPixelShaderMRT::TOneColorPixelShaderNumOutputs>(ActiveTargetCount)
787 Объявляет — TShaderMapRef<TOneColorPixelShaderMRT>PixelShader(ShaderMap, PermutationVector);
789 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
790 Записывает в PassParameters->RenderTargets значение BasePassRenderTargets
793 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
795   Объявляет — const FViewInfo& View = Views[ViewIndex];
796   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
797   Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
799   Вызывает GraphBuilder.AddPass( {}, PassParameters, ERDGPassFlags::Raster, [&View, VertexShader, PixelShader, ActiveTargetCount, ClearColor0](FRDGAsyncTask, FRHICommandList& RHICmdList) { const FLinearColor ClearColors[MaxSimultaneousRenderTargets] = { ClearColor0, FLinearColor(0.5f,0.5f,0.5f,0), FLinearColor(0,0,0,1), FLinearColor(0,0,0,0), FLinearColor(0,1,1,1), FLinearColor(1,1,1,1), FLinearColor::Transparent, FLinearColor::Transparent }; FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); // Opaque rendering, depth test but no depth writes GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendStateWriteMask<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector4(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleStrip; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyVS(RHICmdList, VertexShader, 0.f); RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1); TOneColorPixelShaderMRT::FParameters PixelParameters; PixelShader->FillParameters(PixelParameters, ClearColors, ActiveTargetCount); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PixelParameters); RHICmdList.SetStreamSource(0, GClearVertexBuffer.VertexBufferRHI, 0); RHICmdList.DrawPrimitive(0, 2, 1); })
```

<a id="sym-1527843"></a>

## ClearGBufferAtMaxZ::__anon9a9559090102

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 804 · function

```
ClearGBufferAtMaxZ::__anon9a9559090102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 804–842

```
803 Захват лямбды — [&View, VertexShader, PixelShader, ActiveTargetCount, ClearColor0]
805 Объявляет — const FLinearColor ClearColors[MaxSimultaneousRenderTargets] = { ClearColor0, FLinearColor(0.5f,0.5f,0.5f,0), FLinearColor(0,0,0,1), FLinearColor(0,0,0,0), FLinearColor(0,1,1,1), FLinearColor(1,1,1,1), FLinearColor::Transparent, FLinearColor::Transparent };
817 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
818 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
821 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
822 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<>::GetRHI()
823 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
825 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
826 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
827 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
828 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
830 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
832 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, 0.f)
834 Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1)
836 Объявляет — TOneColorPixelShaderMRT::FParameters PixelParameters;
837 Вызывает PixelShader->FillParameters(PixelParameters, ClearColors, ActiveTargetCount)
838 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PixelParameters)
840 Вызывает RHICmdList.SetStreamSource(0, GClearVertexBuffer.VertexBufferRHI, 0)
841 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
```

<a id="sym-1527844"></a>

## IsGBufferLayoutSupportedForMaterial

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 846 · function

```
bool IsGBufferLayoutSupportedForMaterial(EGBufferLayout Layout,const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 846–868

```
848 Выбор ветви — switch (Layout)
850   Ветка GBL_Default
852     Возвращает true
854   Ветка GBL_ForceVelocity
858     Возвращает (!IsUsingBasePassVelocity(Parameters.Platform) && Parameters.VertexFactoryType->SupportsNaniteRendering() && Parameters.MaterialParameters.bIsUsedWithNanite && Parameters.MaterialParameters.bHasVertexPositionOffsetConnected) || Parameters.MaterialParameters.ShadingModels.HasShadingModel(MSM_SingleLayerWater)
864   Ветка default
865     Вызывает checkf(false, TEXT("Unhandled GBuffer Layout!"))
866     Возвращает false
```

<a id="sym-1527845"></a>

## ModifyBasePassCSPSCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 870 · function

```
void ModifyBasePassCSPSCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,EGBufferLayout GBufferLayout,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 870–932

```
872 Вызывает OutEnvironment.SetDefine(TEXT("SCENE_TEXTURES_DISABLED"), Parameters.MaterialParameters.MaterialDomain != MD_Surface)
873 Вызывает OutEnvironment.SetDefine(TEXT("ENABLE_DBUFFER_TEXTURES"), Parameters.MaterialParameters.MaterialDomain == MD_Surface)
874 Вызывает OutEnvironment.SetDefine(TEXT("PLATFORM_FORCE_SIMPLE_SKY_DIFFUSE"), ForceSimpleSkyDiffuse(Parameters.Platform))
875 Вызывает OutEnvironment.SetDefine(TEXT("GBUFFER_LAYOUT"), GBufferLayout)
879 Вызывает OutEnvironment.SetDefine(TEXT("IS_BASE_PASS"), 1)
880 Вызывает OutEnvironment.SetDefine(TEXT("IS_MOBILE_BASE_PASS"), 0)
883 Объявляет — static const auto AllowStaticLightingCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowStaticLighting"));
884 Объявляет — static bool bProjectAllowStaticLighting = AllowStaticLightingCVar && AllowStaticLightingCVar->GetValueOnAnyThread() != 0;
885 Объявляет — static bool bProjectSupportsStationarySkylight = CVarSupportStationarySkylight.GetValueOnAnyThread() != 0;
886 Объявляет — static bool bProjectSupportAllPermutations = CVarSupportAllShaderPermutations.GetValueOnAnyThread() != 0;
887 Объявляет — static bool bProjectEnableSkyLight = (bProjectAllowStaticLighting && bProjectSupportsStationarySkylight) || bProjectSupportAllPermutations;
890 Объявляет — const bool bShaderPlatformUsesForward = IsForwardShadingEnabled(Parameters.Platform);
891 Объявляет — const bool bMaterialIsTranslucent = IsTranslucentBlendMode(Parameters.MaterialParameters);
892 Объявляет — const bool bMaterialIsSingleLayerWater = Parameters.MaterialParameters.ShadingModels.HasShadingModel(MSM_SingleLayerWater);
896 Объявляет — const bool bMaterialIsLit = Parameters.MaterialParameters.ShadingModels.IsLit();
897 Объявляет — const bool bEnableSkyLight = bMaterialIsLit && (bProjectEnableSkyLight || bShaderPlatformUsesForward || bMaterialIsTranslucent || bMaterialIsSingleLayerWater);
898 Вызывает OutEnvironment.SetDefine(TEXT("ENABLE_SKY_LIGHT"), bEnableSkyLight)
900 Объявляет — const bool bSupportVirtualShadowMap = DoesPlatformSupportVirtualShadowMaps(Parameters.Platform);
901 Если (bSupportVirtualShadowMap && (bMaterialIsTranslucent || bMaterialIsSingleLayerWater))
903   Вызывает FVirtualShadowMapArray::SetShaderDefines(OutEnvironment)
904   Вызывает OutEnvironment.SetDefine(TEXT("VIRTUAL_SHADOW_MAP"), 1)
907 Вызывает OutEnvironment.SetDefine(TEXT("SUBSTRATE_INLINE_SHADING"), 1)
908 Вызывает Substrate::SetBasePassRenderTargetOutputFormat(Parameters.Platform, Parameters.MaterialParameters, OutEnvironment, GBufferLayout)
910 Объявляет — const bool bOutputVelocity = (GBufferLayout == GBL_ForceVelocity) || FVelocityRendering::BasePassCanOutputVelocity(Parameters.Platform);
912 Если (bOutputVelocity)
915   Объявляет — const int32 VelocityIndex = (Substrate::IsSubstrateEnabled() && !Substrate::IsSubstrateBlendableGBufferEnabled(Parameters.Platform)) ? 1 : (IsForwardShadingEnabled(Parameters.Platform) ? 1 : 4);
916   Вызывает OutEnvironment.SetRenderTargetOutputFormat(VelocityIndex, FVelocityRendering::GetFormat(Parameters.Platform))
919 Объявляет — const bool bNeedsSeparateMainDirLightTexture = IsWaterDistanceFieldShadowEnabled(Parameters.Platform) || IsWaterVirtualShadowMapFilteringEnabled(Parameters.Platform);
920 Если (bMaterialIsSingleLayerWater && bNeedsSeparateMainDirLightTexture)
922   Объявляет — const FGBufferParams GBufferParams = FShaderCompileUtilities::FetchGBufferParamsRuntime(Parameters.Platform, GBufferLayout);
923   Объявляет — const FGBufferInfo BufferInfo = FetchFullGBufferInfo(GBufferParams);
924   Объявляет — const uint32 TargetSeparatedMainDirLight = BufferInfo.Slots[GBS_SeparatedMainDirLight].Packing[0].TargetIndex;
926   Вызывает OutEnvironment.SetRenderTargetOutputFormat(TargetSeparatedMainDirLight, PF_FloatR11G11B10)
929 Объявляет — const bool bSingleLayerWaterUsesLightFunctionAtlas = bMaterialIsSingleLayerWater && GetSingleLayerWaterUsesLightFunctionAtlas();
930 Объявляет — const bool bTranslucentUsesLightFunctionAtlas = bMaterialIsTranslucent && GetTranslucentUsesLightFunctionAtlas();
931 Вызывает OutEnvironment.SetDefine(TEXT("USE_LIGHT_FUNCTION_ATLAS"), (bSingleLayerWaterUsesLightFunctionAtlas || bTranslucentUsesLightFunctionAtlas) ? TEXT("1") : TEXT("0"))
```

<a id="sym-1527846"></a>

## FDeferredShadingSceneRenderer::RenderBasePass

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 934 · function

```
void FDeferredShadingSceneRenderer::RenderBasePass(FDeferredShadingSceneRenderer & Renderer,FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> InViews,FSceneTextures & SceneTextures,FExclusiveDepthStencil::Type BasePassDepthStencilAccess,FRDGTextureRef ForwardShadowMaskTexture,FInstanceCullingManager & InstanceCullingManager,bool bNaniteEnabled,FNaniteShadingCommands & NaniteBasePassShadingCommands,const TArrayView<Nanite::FRasterResults> & NaniteRasterResults)
```

AST · строки 934–1183

```
946 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDeferredShadingSceneRenderer::RenderBasePass)
950 Объявляет — FViewFamilyInfo& ViewFamily = *(FViewFamilyInfo*)InViews[0].Family;
952 Объявляет — const bool bEnableParallelBasePasses = GRHICommandList.UseParallelAlgorithms() && CVarParallelBasePass.GetValueOnRenderThread();
954 Объявляет — static const auto ClearMethodCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ClearSceneMethod"));
955 Объявляет — bool bRequiresRHIClear = true;
956 Объявляет — bool bRequiresFarZQuadClear = false;
958 Если (ClearMethodCVar)
960   Объявляет — int32 ClearMethod = ClearMethodCVar->GetValueOnRenderThread();
962   Если (ClearMethod == 0 && !ViewFamily.EngineShowFlags.Game)
965     Записывает в ClearMethod значение 1
968   Выбор ветви — switch (ClearMethod)
970     Ветка 0
971       Записывает в bRequiresRHIClear значение false
972       Записывает в bRequiresFarZQuadClear значение false
973       Выходит из ближайшего цикла или switch — break;
975     Ветка 1
976       Записывает в bRequiresRHIClear значение true
977       Записывает в bRequiresFarZQuadClear значение false
978       Выходит из ближайшего цикла или switch — break;
980     Ветка 2
981       Записывает в bRequiresFarZQuadClear значение true
982       Записывает в bRequiresRHIClear значение false
983       Выходит из ближайшего цикла или switch — break;
988 Если (ViewFamily.EngineShowFlags.Wireframe || ViewFamily.EngineShowFlags.ShaderComplexity || ViewFamily.EngineShowFlags.StationaryLightOverlap)
990   Записывает в bRequiresRHIClear значение true
991   Записывает в bRequiresFarZQuadClear значение false
994 Объявляет — const bool bIsWireframeRenderpass = ViewFamily.EngineShowFlags.Wireframe && FSceneRenderer::ShouldCompositeEditorPrimitives(InViews[0]);
995 Объявляет — const bool bDebugViewMode = ViewFamily.UseDebugViewPS();
996 Объявляет — const bool bRenderLightmapDensity = ViewFamily.EngineShowFlags.LightMapDensity && AllowDebugViewmodes();
997 Объявляет — const bool bDoParallelBasePass = bEnableParallelBasePasses && !bDebugViewMode && !bRenderLightmapDensity;
998 Объявляет — const bool bNeedsBeginRender = AllowDebugViewmodes() && (ViewFamily.EngineShowFlags.RequiredTextureResolution || ViewFamily.EngineShowFlags.MaterialTextureScaleAccuracy || ViewFamily.EngineShowFlags.MeshUVDensityAccuracy || ViewFamily.EngineShowFlags.PrimitiveDistanceAccuracy || ViewFamily.EngineShowFlags.ShaderComplexity || ViewFamily.EngineShowFlags.LODColoration || ViewFamily.EngineShowFlags.HLODColoration);
1007 Объявляет — const bool bForwardShadingEnabled = IsForwardShadingEnabled(SceneTextures.Config.ShaderPlatform);
1009 Объявляет — const FExclusiveDepthStencil ExclusiveDepthStencil(BasePassDepthStencilAccess);
1011 Объявляет — TStaticArray<FTextureRenderTargetBinding, MaxSimultaneousRenderTargets> BasePassTextures;
1012 Объявляет — uint32 BasePassTextureCount = SceneTextures.GetGBufferRenderTargets(BasePassTextures);
1013 Вызывает Substrate::AppendSubstrateMRTs(Renderer, BasePassTextureCount, BasePassTextures)
1014 Объявляет — TArrayView<FTextureRenderTargetBinding> BasePassTexturesView = MakeArrayView(BasePassTextures.GetData(), BasePassTextureCount);
1015 Объявляет — FRDGTextureRef BasePassDepthTexture = SceneTextures.Depth.Target;
1016 Объявляет — FLinearColor SceneColorClearValue = FLinearColor::Black;
1018 Если (bRequiresRHIClear)
1020   Вызывает ClearDebugAux(GraphBuilder, ViewFamily, SceneTextures.DebugAux)
1022   Если (ViewFamily.EngineShowFlags.ShaderComplexity || ViewFamily.EngineShowFlags.StationaryLightOverlap)
1024     Записывает в SceneColorClearValue значение FLinearColor(0, 0, 0, kSceneColorClearAlpha)
1026   Иначе
1028     Записывает в SceneColorClearValue значение FLinearColor(InViews[0].BackgroundColor.R, InViews[0].BackgroundColor.G, InViews[0].BackgroundColor.B, kSceneColorClearAlpha)
1031   Объявляет — ERenderTargetLoadAction ColorLoadAction = ERenderTargetLoadAction::ELoad;
1033   Если (SceneTextures.Color.Target->Desc.ClearValue.GetClearColor() == SceneColorClearValue)
1035     Записывает в ColorLoadAction значение ERenderTargetLoadAction::EClear
1037   Иначе
1039     Записывает в ColorLoadAction значение ERenderTargetLoadAction::ENoAction
1042   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
1043   Записывает в PassParameters->RenderTargets значение GetRenderTargetBindings(ColorLoadAction, BasePassTexturesView)
1045   Объявляет — const FGBufferBindings& GBufferBindings = SceneTextures.Config.GBufferBindings[GBL_Default];
1046   Если (!CVarClearGBufferDBeforeBasePass.GetValueOnRenderThread() && GBufferBindings.GBufferD.Index > 0 && GBufferBindings.GBufferD.Index < (int32)BasePassTextureCount)
1048     Вызывает PassParameters->RenderTargets[GBufferBindings.GBufferD.Index].SetLoadAction(ERenderTargetLoadAction::ENoAction)
1051   Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("GBufferClear"), PassParameters, ERDGPassFlags::Raster, [PassParameters, ColorLoadAction, SceneColorClearValue](FRDGAsyncTask, FRHICommandList& RHICmdList) { // If no fast-clear action was used, we need to do an MRT shader clear. if (ColorLoadAction == ERenderTargetLoadAction::ENoAction) { if (Substrate::IsSubstrateEnabled()) { const FRenderTargetBindingSlots& RenderTargets = PassParameters->RenderTargets; FLinearColor ClearColors[MaxSimultaneousRenderTargets]; int32 MRTCount = 0; uint8 NumUintOutputs = 0; // Substrate textures are always integers and we assume they are all at the end of the MRTs. // Clear Only non-UINT targets. RenderTargets.Enumerate([&](const FRenderTargetBinding& RenderTarget) { FRHITexture* TextureRHI = RenderTarget.GetTexture()->GetRHI(); EPixelFormat Format = TextureRHI->GetFormat(); if (!IsInteger(Format)) { ClearColors[MRTCount] = MRTCount == 0 ? SceneColorClearValue : TextureRHI->GetClearColor(); ++MRTCount; // We do not support non integer textures after we have identified integer textures starting point. check(NumUintOutputs == 0); } else { ClearColors[MRTCount] = TextureRHI->GetClearColor(); ++NumUintOutputs; ++MRTCount; } }); // Clear color only; depth-stencil is fast cleared. DrawClearQuadMRTWithUints(RHICmdList, true, MRTCount, ClearColors, false, 0, false, 0, NumUintOutputs); } else { const FRenderTargetBindingSlots& RenderTargets = PassParameters->RenderTargets; FLinearColor ClearColors[MaxSimultaneousRenderTargets]; FRHITexture* Textures[MaxSimultaneousRenderTargets]; int32 TextureIndex = 0; RenderTargets.Enumerate([&](const FRenderTargetBinding& RenderTarget) { FRHITexture* TextureRHI = RenderTarget.GetTexture()->GetRHI(); ClearColors[TextureIndex] = TextureIndex == 0 ? SceneColorClearValue : TextureRHI->GetClearColor(); Textures[TextureIndex] = TextureRHI; ++TextureIndex; }); // Clear color only; depth-stencil is fast cleared. DrawClearQuadMRT(RHICmdList, true, TextureIndex, ClearColors, false, 0, false, 0); } } })
1110   Если (ShouldRenderSkyAtmosphereEditorNotifications(InViews))
1114     Вызывает Renderer.RenderSkyAtmosphereEditorNotifications(GraphBuilder, InViews, SceneTextures.Color.Target)
1118 Ветка препроцессора — #if WITH_EDITOR
1119   Если (ViewFamily.EngineShowFlags.Wireframe)
1121     Вызывает checkf(ExclusiveDepthStencil.IsDepthWrite(), TEXT("Wireframe base pass requires depth-write, but it is set to read-only."))
1123     Записывает в BasePassTextureCount значение 1
1124     Записывает в BasePassTextures[0] значение SceneTextures.EditorPrimitiveColor
1125     Записывает в BasePassTexturesView значение MakeArrayView(BasePassTextures.GetData(), BasePassTextureCount)
1127     Записывает в BasePassDepthTexture значение SceneTextures.EditorPrimitiveDepth
1129     Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
1130     Записывает в PassParameters->RenderTargets значение GetRenderTargetBindings(ERenderTargetLoadAction::EClear, BasePassTexturesView)
1131     Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(BasePassDepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::EClear, ExclusiveDepthStencil)
1133     Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("WireframeClear"), PassParameters, ERDGPassFlags::Raster, [](FRDGAsyncTask, FRHICommandList&) {})
1138 Объявляет — FRenderTargetBindingSlots BasePassRenderTargets = GetRenderTargetBindings(ERenderTargetLoadAction::ELoad, BasePassTexturesView);
1139 Записывает в BasePassRenderTargets.DepthStencil значение FDepthStencilBinding(BasePassDepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, ExclusiveDepthStencil)
1141 Объявляет — FForwardBasePassTextures ForwardBasePassTextures{};
1143 Если (bForwardShadingEnabled)
1145   Записывает в ForwardBasePassTextures.SceneDepthIfResolved значение SceneTextures.Depth.IsSeparate() ? SceneTextures.Depth.Resolve : nullptr
1146   Записывает в ForwardBasePassTextures.ScreenSpaceAO значение SceneTextures.ScreenSpaceAO
1147   Записывает в ForwardBasePassTextures.ScreenSpaceShadowMask значение ForwardShadowMaskTexture
1149 Иначе
1149   Если (!ExclusiveDepthStencil.IsDepthWrite())
1152     Записывает в ForwardBasePassTextures.SceneDepthIfResolved значение SceneTextures.Depth.Resolve
1154 Записывает в ForwardBasePassTextures.bIs24BitUnormDepthStencil значение ForwardBasePassTextures.SceneDepthIfResolved ? GPixelFormats[ForwardBasePassTextures.SceneDepthIfResolved->Desc.Format].bIs24BitUnormDepthStencil : 1
1156 Вызывает RenderBasePassInternal(Renderer, GraphBuilder, InViews, SceneTextures, BasePassRenderTargets, BasePassDepthStencilAccess, ForwardBasePassTextures, bDoParallelBasePass, bRenderLightmapDensity, InstanceCullingManager, bNaniteEnabled, NaniteBasePassShadingCommands, NaniteRasterResults)
1158 Перебор — for (const TSharedRef<ISceneViewExtension>& ViewExtension : ViewFamily.ViewExtensions)
1160   Перебор — for (FViewInfo& View : InViews)
1162     Вызывает ViewExtension->PostRenderBasePassDeferred_RenderThread(GraphBuilder, View, BasePassRenderTargets, SceneTextures.UniformBuffer)
1166 Если (bRequiresFarZQuadClear)
1168   Вызывает ClearGBufferAtMaxZ(GraphBuilder, InViews, BasePassRenderTargets, SceneColorClearValue)
1172 Если (ShouldRenderAnisotropyPass(InViews) && ViewFamily.EngineShowFlags.Lighting)
1174   Вызывает RenderAnisotropyPass(GraphBuilder, InViews, SceneTextures, ViewFamily.Scene->GetRenderScene(), bEnableParallelBasePasses)
1177 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
1178   Если (!bForwardShadingEnabled)
1180     Вызывает StampDeferredDebugProbeMaterialPS(GraphBuilder, InViews, BasePassRenderTargets, SceneTextures)
```

<a id="sym-1527847"></a>

## FDeferredShadingSceneRenderer::RenderBasePass::__anon9a9559090202

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1053 · function

```
FDeferredShadingSceneRenderer::RenderBasePass::__anon9a9559090202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1053–1108

```
1052 Захват лямбды — [PassParameters, ColorLoadAction, SceneColorClearValue]
1055 Если (ColorLoadAction == ERenderTargetLoadAction::ENoAction)
1057   Если (Substrate::IsSubstrateEnabled())
1059     Объявляет — const FRenderTargetBindingSlots& RenderTargets = PassParameters->RenderTargets;
1060     Объявляет — FLinearColor ClearColors[MaxSimultaneousRenderTargets];
1061     Объявляет — int32 MRTCount = 0;
1062     Объявляет — uint8 NumUintOutputs = 0;
1065     Вызывает RenderTargets.Enumerate([&](const FRenderTargetBinding& RenderTarget) { FRHITexture* TextureRHI = RenderTarget.GetTexture()->GetRHI(); EPixelFormat Format = TextureRHI->GetFormat(); if (!IsInteger(Format)) { ClearColors[MRTCount] = MRTCount == 0 ? SceneColorClearValue : TextureRHI->GetClearColor(); ++MRTCount; // We do not support non integer textures after we have identified integer textures starting point. check(NumUintOutputs == 0); } else { ClearColors[MRTCount] = TextureRHI->GetClearColor(); ++NumUintOutputs; ++MRTCount; } })
1087     Вызывает DrawClearQuadMRTWithUints(RHICmdList, true, MRTCount, ClearColors, false, 0, false, 0, NumUintOutputs)
1089   Иначе
1091     Объявляет — const FRenderTargetBindingSlots& RenderTargets = PassParameters->RenderTargets;
1092     Объявляет — FLinearColor ClearColors[MaxSimultaneousRenderTargets];
1093     Объявляет — FRHITexture* Textures[MaxSimultaneousRenderTargets];
1094     Объявляет — int32 TextureIndex = 0;
1096     Вызывает RenderTargets.Enumerate([&](const FRenderTargetBinding& RenderTarget) { FRHITexture* TextureRHI = RenderTarget.GetTexture()->GetRHI(); ClearColors[TextureIndex] = TextureIndex == 0 ? SceneColorClearValue : TextureRHI->GetClearColor(); Textures[TextureIndex] = TextureRHI; ++TextureIndex; })
1105     Вызывает DrawClearQuadMRT(RHICmdList, true, TextureIndex, ClearColors, false, 0, false, 0)
```

<a id="sym-1527848"></a>

## FDeferredShadingSceneRenderer::RenderBasePass::__anon9a9559090202::__anon9a9559090302

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1066 · function

```
FDeferredShadingSceneRenderer::RenderBasePass::__anon9a9559090202::__anon9a9559090302(const FRenderTargetBinding& RenderTarget)
```

Лямбда AST · строки 1066–1084

```
1065 Захват лямбды — [&]
1067 Объявляет — FRHITexture* TextureRHI = RenderTarget.GetTexture()->GetRHI();
1069 Объявляет — EPixelFormat Format = TextureRHI->GetFormat();
1070 Если (!IsInteger(Format))
1072   Записывает в ClearColors[MRTCount] значение MRTCount == 0 ? SceneColorClearValue : TextureRHI->GetClearColor()
1073   Операция — ++MRTCount
1076   Вызывает check(NumUintOutputs == 0)
1078 Иначе
1080   Записывает в ClearColors[MRTCount] значение TextureRHI->GetClearColor()
1081   Операция — ++NumUintOutputs
1082   Операция — ++MRTCount
```

<a id="sym-1527849"></a>

## FDeferredShadingSceneRenderer::RenderBasePass::__anon9a9559090202::__anon9a9559090402

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1097 · function

```
FDeferredShadingSceneRenderer::RenderBasePass::__anon9a9559090202::__anon9a9559090402(const FRenderTargetBinding& RenderTarget)
```

Лямбда AST · строки 1097–1102

```
1096 Захват лямбды — [&]
1098 Объявляет — FRHITexture* TextureRHI = RenderTarget.GetTexture()->GetRHI();
1099 Записывает в ClearColors[TextureIndex] значение TextureIndex == 0 ? SceneColorClearValue : TextureRHI->GetClearColor()
1100 Записывает в Textures[TextureIndex] значение TextureRHI
1101 Операция — ++TextureIndex
```

<a id="sym-1527850"></a>

## FDeferredShadingSceneRenderer::RenderBasePass::__anon9a9559090502

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1133 · function

```
FDeferredShadingSceneRenderer::RenderBasePass::__anon9a9559090502(FRDGAsyncTask, FRHICommandList&)
```

Лямбда AST · строки 1133–1133

```
1133 Захват лямбды — []
1133 Пустое тело функции.
```

<a id="sym-1527851"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1186 · function

```
FOpaqueBasePassParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FViewShaderParameters,View)
```

Границы Ctags · строки 1186–1261

```
1201 Объявляет — const FScene* Scene = View.Family->Scene->GetRenderScene();
1203 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("EditorPrimitives: %s", *UEnum::GetValueAsString(DepthPriorityGroup)), PassParameters, ERDGPassFlags::Raster, [&View, DrawRenderState, DepthPriorityGroup](FRHICommandList& RHICmdList) { FSceneRenderer::SetStereoViewport(RHICmdList, View, 1.0f); View.SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::OpaqueAndMasked, DepthPriorityGroup, View.GetStereoPassInstanceFactor()); if (!View.Family->EngineShowFlags.CompositeEditorPrimitives) { DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FEditorPrimitivesBasePassMeshProcessor PassMeshProcessor( View.Family->Scene->GetRenderScene(), View.GetFeatureLevel(), &View, DrawRenderState, false, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.ViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.ViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } }); const FBatchedElements& BatchedViewElements = DepthPriorityGroup == SDPG_World ? View.BatchedViewElements : View.TopBatchedViewElements; DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FEditorPrimitivesBasePassMeshProcessor PassMeshProcessor( View.Family->Scene->GetRenderScene(), View.GetFeatureLevel(), &View, DrawRenderState, false, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } }); // Draw the view's batched simple elements(lines, sprites, etc). View.TopBatchedViewElements.Draw(RHICmdList, DrawRenderState, View.GetFeatureLevel(), View, false, 1.0f, EBlendModeFilter::All, View.GetStereoPassInstanceFactor()); } })
```

<a id="sym-1527852"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anon9a9559090602

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1208 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anon9a9559090602(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1208–1260

```
1207 Захват лямбды — [&View, DrawRenderState, DepthPriorityGroup]
1209 Вызывает FSceneRenderer::SetStereoViewport(RHICmdList, View, 1.0f)
1211 Вызывает View.SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::OpaqueAndMasked, DepthPriorityGroup, View.GetStereoPassInstanceFactor())
1213 Если (!View.Family->EngineShowFlags.CompositeEditorPrimitives)
1215   Вызывает DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FEditorPrimitivesBasePassMeshProcessor PassMeshProcessor( View.Family->Scene->GetRenderScene(), View.GetFeatureLevel(), &View, DrawRenderState, false, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.ViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.ViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } })
1235   Объявляет — const FBatchedElements& BatchedViewElements = DepthPriorityGroup == SDPG_World ? View.BatchedViewElements : View.TopBatchedViewElements;
1237   Вызывает DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FEditorPrimitivesBasePassMeshProcessor PassMeshProcessor( View.Family->Scene->GetRenderScene(), View.GetFeatureLevel(), &View, DrawRenderState, false, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } })
1258   Вызывает View.TopBatchedViewElements.Draw(RHICmdList, DrawRenderState, View.GetFeatureLevel(), View, false, 1.0f, EBlendModeFilter::All, View.GetStereoPassInstanceFactor())
```

<a id="sym-1527853"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anon9a9559090602::__anon9a9559090702

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1217 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anon9a9559090602::__anon9a9559090702(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 1217–1233

```
1216 Захват лямбды — [&View, &DrawRenderState]
1218 Объявляет — FEditorPrimitivesBasePassMeshProcessor PassMeshProcessor( View.Family->Scene->GetRenderScene(), View.GetFeatureLevel(), &View, DrawRenderState, false, DynamicMeshPassContext);
1226 Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
1228 Цикл — for (int32 MeshIndex = 0; MeshIndex < View.ViewMeshElements.Num(); MeshIndex++)
1230   Объявляет — const FMeshBatch& MeshBatch = View.ViewMeshElements[MeshIndex];
1231   Вызывает PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr)
```

<a id="sym-1527854"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anon9a9559090602::__anon9a9559090802

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1239 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anon9a9559090602::__anon9a9559090802(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 1239–1255

```
1238 Захват лямбды — [&View, &DrawRenderState]
1240 Объявляет — FEditorPrimitivesBasePassMeshProcessor PassMeshProcessor( View.Family->Scene->GetRenderScene(), View.GetFeatureLevel(), &View, DrawRenderState, false, DynamicMeshPassContext);
1248 Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
1250 Цикл — for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++)
1252   Объявляет — const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex];
1253   Вызывает PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr)
```

<a id="sym-1527855"></a>

## HasEditorPrimitivesForDPG

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1263 · function

```
bool HasEditorPrimitivesForDPG(const FViewInfo & View,ESceneDepthPriorityGroup DepthPriorityGroup)
```

AST · строки 1263–1277

```
1265 Объявляет — bool bHasPrimitives = View.SimpleElementCollector.HasPrimitives(DepthPriorityGroup);
1267 Если (!View.Family->EngineShowFlags.CompositeEditorPrimitives)
1269   Объявляет — const TIndirectArray<FMeshBatch, SceneRenderingAllocator>& ViewMeshElementList = (DepthPriorityGroup == SDPG_Foreground ? View.TopViewMeshElements : View.ViewMeshElements);
1270   Обновляет bHasPrimitives операцией |= с ViewMeshElementList.Num() > 0
1272   Объявляет — const FBatchedElements& BatchedViewElements = DepthPriorityGroup == SDPG_World ? View.BatchedViewElements : View.TopBatchedViewElements;
1273   Обновляет bHasPrimitives операцией |= с BatchedViewElements.HasPrimsToDraw()
1276 Возвращает bHasPrimitives
```

<a id="sym-1527856"></a>

## RenderEditorPrimitives

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1279 · function

```
void RenderEditorPrimitives(FRDGBuilder & GraphBuilder,FOpaqueBasePassParameters * PassParameters,const FViewInfo & View,const FMeshPassProcessorRenderState & DrawRenderState,FInstanceCullingManager & InstanceCullingManager)
```

AST · строки 1279–1309

```
1286 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "EditorPrimitives")
1288 Вызывает RenderEditorPrimitivesForDPG(GraphBuilder, View, PassParameters, DrawRenderState, SDPG_World, InstanceCullingManager)
1290 Если (HasEditorPrimitivesForDPG(View, SDPG_Foreground))
1294   Объявляет — auto* DepthWritePassParameters = GraphBuilder.AllocParameters<FOpaqueBasePassParameters>();
1295   Записывает в *DepthWritePassParameters значение *PassParameters
1298   Вызывает DepthWritePassParameters->RenderTargets.DepthStencil.SetDepthStencilAccess(FExclusiveDepthStencil::DepthWrite_StencilWrite)
1300   Объявляет — FMeshPassProcessorRenderState NoDepthTestDrawRenderState(DrawRenderState);
1301   Вызывает NoDepthTestDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_Always>::GetRHI())
1302   Вызывает NoDepthTestDrawRenderState.SetDepthStencilAccess(FExclusiveDepthStencil::DepthWrite_StencilWrite)
1303   Вызывает RenderEditorPrimitivesForDPG(GraphBuilder, View, DepthWritePassParameters, NoDepthTestDrawRenderState, SDPG_Foreground, InstanceCullingManager)
1307   Вызывает RenderEditorPrimitivesForDPG(GraphBuilder, View, PassParameters, DrawRenderState, SDPG_Foreground, InstanceCullingManager)
```

<a id="sym-1527857"></a>

## FDeferredShadingSceneRenderer::RenderBasePassInternal

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1311 · function

```
void FDeferredShadingSceneRenderer::RenderBasePassInternal(FDeferredShadingSceneRenderer & Renderer,FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> InViews,const FSceneTextures & SceneTextures,const FRenderTargetBindingSlots & BasePassRenderTargets,FExclusiveDepthStencil::Type BasePassDepthStencilAccess,const FForwardBasePassTextures & ForwardBasePassTextures,bool bParallelBasePass,bool bRenderLightmapDensity,FInstanceCullingManager & InstanceCullingManager,bool bNaniteEnabled,FNaniteShadingCommands & NaniteBasePassShadingCommands,const TArrayView<Nanite::FRasterResults> & NaniteRasterResults)
```

AST с фрагментами · строки 1311–1625

```
1326 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, RenderBasePass)
1327 Вызывает SCOPED_NAMED_EVENT(FDeferredShadingSceneRenderer_RenderBasePass, FColor::Emerald)
1331 Объявляет — FViewFamilyInfo& ViewFamily = *(FViewFamilyInfo*)InViews[0].Family;
1332 Объявляет — FScene* Scene = ViewFamily.Scene->GetRenderScene();
1334 Ветка препроцессора — #if WITH_DEBUG_VIEW_MODES
1335   Объявляет — Nanite::EDebugViewMode NaniteDebugViewMode = Nanite::EDebugViewMode::None;
1336   Если (ViewFamily.EngineShowFlags.Wireframe)
1338     Записывает в NaniteDebugViewMode значение Nanite::EDebugViewMode::Wireframe
1340   Иначе
1340     Если (bRenderLightmapDensity)
1342       Записывает в NaniteDebugViewMode значение Nanite::EDebugViewMode::LightmapDensity
1344     Иначе
1344       Если (ViewFamily.EngineShowFlags.ActorColoration)
1346         Записывает в NaniteDebugViewMode значение Nanite::EDebugViewMode::PrimitiveColor
1348       Иначе
1348         Если (ViewFamily.UseDebugViewPS())
1350           Выбор ветви — switch (ViewFamily.GetDebugViewShaderMode())
1352             Ветка DVSM_ShaderComplexity
1353             Ветка DVSM_ShaderComplexityContainedQuadOverhead
1354             Ветка DVSM_ShaderComplexityBleedingQuadOverhead
1355             Ветка DVSM_QuadComplexity
1356               Записывает в NaniteDebugViewMode значение Nanite::EDebugViewMode::ShaderComplexity
1357               Выходит из ближайшего цикла или switch — break;
1358             Ветка DVSM_LWCComplexity
1359               Записывает в NaniteDebugViewMode значение Nanite::EDebugViewMode::LWCComplexity
1360               Выходит из ближайшего цикла или switch — break;
1361             Ветка DVSM_StreamingDeficit
1362               Записывает в NaniteDebugViewMode значение Nanite::EDebugViewMode::StreamingDeficit
1363               Выходит из ближайшего цикла или switch — break;
1364             Ветка default
1365               Выходит из ближайшего цикла или switch — break;
1370 Объявляет — FRDGTextureRef NaniteColorTarget = SceneTextures.Color.Target;
1371 Объявляет — FRDGTextureRef NaniteDepthTarget = SceneTextures.Depth.Target;
1372 Ветка препроцессора — #if WITH_EDITOR && WITH_DEBUG_VIEW_MODES
1373   Если (NaniteDebugViewMode == Nanite::EDebugViewMode::Wireframe)
1375     Записывает в NaniteColorTarget значение SceneTextures.EditorPrimitiveColor
1376     Записывает в NaniteDepthTarget значение SceneTextures.EditorPrimitiveDepth
1380 Объявляет — auto RenderNaniteBasePass = [&](FViewInfo& View, int32 ViewIndex) { Nanite::FRasterResults& RasterResults = NaniteRasterResults[ViewIndex]; #if WITH_DEBUG_VIEW_MODES if (NaniteDebugViewMode != Nanite::EDebugViewMode::None) { FRDGTextureRef NaniteDepthTargetCopy = GraphBuilder.CreateTexture(NaniteDepthTarget->Desc, TEXT("NaniteDepthTargetCopy")); AddCopyTexturePass(GraphBuilder, NaniteDepthTarget, NaniteDepthTargetCopy); Nanite::RenderDebugViewMode( GraphBuilder, NaniteDebugViewMode, *Scene, View, ViewFamily, RasterResults, NaniteColorTarget, NaniteDepthTargetCopy, NaniteDepthTarget ); } else #endif { RDG_EVENT_SCOPE_STAT(GraphBuilder, NaniteBasePass, "NaniteBasePass"); Nanite::DispatchBasePass( GraphBuilder, NaniteBasePassShadingCommands, Renderer, SceneTextures, BasePassRenderTargets, *Scene, View, uint32(ViewIndex), RasterResults ); } };
1420 Если (bRenderLightmapDensity || ViewFamily.UseDebugViewPS())
1423   Если (bNaniteEnabled)
1426     Вызывает check(Renderer.ShouldRenderPrePass())
1428     Цикл — for (int32 ViewIndex = 0; ViewIndex < InViews.Num(); ++ViewIndex)
1430       Объявляет — FViewInfo& View = InViews[ViewIndex];
1431       Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
1432       Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, InViews.Num() > 1, "View%d", ViewIndex)
1434       Вызывает RenderNaniteBasePass(View, ViewIndex)
1438   Если (bRenderLightmapDensity)
1441     Вызывает RenderLightMapDensities(GraphBuilder, InViews, BasePassRenderTargets)
1443   Иначе
1443     Если (ViewFamily.UseDebugViewPS())
1446       Вызывает RenderDebugViewMode(GraphBuilder, InViews, SceneTextures.DebugAux, BasePassRenderTargets[0], BasePassRenderTargets.DepthStencil)
1449 Иначе
1451   Вызывает SCOPE_CYCLE_COUNTER(STAT_BasePassDrawTime)
1452   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, Basepass, "BasePass")
1454   Объявляет — const bool bDrawSceneViewsInOneNanitePass = InViews.Num() > 1 && Nanite::ShouldDrawSceneViewsInOneNanitePass(InViews[0]);
1455   Если (bParallelBasePass)
1457     Цикл — for (int32 ViewIndex = 0; ViewIndex < InViews.Num(); ++ViewIndex)
1459       Объявляет — FViewInfo& View = InViews[ViewIndex];
1460       Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
1461       Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, InViews.Num() > 1, "View%d", ViewIndex)
1462       Вызывает View.BeginRenderView()
1465       Объявляет — const bool bShouldRenderSkylightInBasePass = Scene->ShouldRenderSkylightInBasePass(/*bIsTranslucent*/false);
1466       Объявляет — const bool bLumenGIEnabled = Renderer.IsLumenGIEnabled(View);
1467       Объявляет — const bool bEnableSkylight = bShouldRenderSkylightInBasePass && !bLumenGIEnabled;
1469       Объявляет — FMeshPassProcessorRenderState DrawRenderState;
1470       Вызывает SetupBasePassState(BasePassDepthStencilAccess, ViewFamily.EngineShowFlags.ShaderComplexity, DrawRenderState)
1472       Объявляет — FOpaqueBasePassParameters* PassParameters = GraphBuilder.AllocParameters<FOpaqueBasePassParameters>();
1473       Записывает в PassParameters->View значение View.GetShaderParameters()
1474       Записывает в PassParameters->ReflectionCapture значение View.ReflectionCaptureUniformBuffer
1475       Записывает в PassParameters->BasePass значение CreateOpaqueBasePassUniformBuffer(GraphBuilder, View, ViewIndex, ForwardBasePassTextures, *SceneTextures.DBufferTextures, bEnableSkylight)
1476       Записывает в PassParameters->RenderTargets значение BasePassRenderTargets
1477       Записывает в PassParameters->RenderTargets.ShadingRateTexture значение GVRSImageManager.GetVariableRateShadingImage(GraphBuilder, View, FVariableRateShadingImageManager::EVRSPassType::BasePass)
1479       Объявляет — const bool bShouldRenderView = View.ShouldRenderView();
1481       Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::BasePass]; Pass && bShouldRenderView)
1483         Вызывает Pass->BuildRenderingCommands(GraphBuilder, Scene->GPUScene, PassParameters->InstanceCullingDrawParams)
1485         Вызывает GraphBuilder.AddDispatchPass( RDG_EVENT_NAME("BasePassParallel"), PassParameters, ERDGPassFlags::Raster, [Pass, PassParameters](FRDGDispatchPassBuilder& DispatchPassBuilder) { Pass->Dispatch(DispatchPassBuilder, &PassParameters->InstanceCullingDrawParams); })
1494       Иначе
1496         Вызывает InstanceCullingManager.SetDummyCullingParams(GraphBuilder, PassParameters->InstanceCullingDrawParams)
1499       Объявляет — const bool bShouldRenderViewForNanite = bNaniteEnabled && !View.bHasNoVisiblePrimitive && (!bDrawSceneViewsInOneNanitePass || ViewIndex == 0);
1502       Если (bShouldRenderViewForNanite)
1505         Вызывает check(Renderer.ShouldRenderPrePass())
1507         Вызывает RenderNaniteBasePass(View, ViewIndex)
1510       Вызывает RenderEditorPrimitives(GraphBuilder, PassParameters, View, DrawRenderState, InstanceCullingManager)
1512       Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::SkyPass]; Pass && bShouldRenderView && View.Family->EngineShowFlags.Atmosphere)
1514         Объявляет — FOpaqueBasePassParameters* SkyPassPassParameters = GraphBuilder.AllocParameters<FOpaqueBasePassParameters>();
1515         Записывает в SkyPassPassParameters->BasePass значение PassParameters->BasePass
1516         Записывает в SkyPassPassParameters->RenderTargets значение BasePassRenderTargets
1517         Записывает в SkyPassPassParameters->View значение View.GetShaderParameters()
1518         Записывает в SkyPassPassParameters->ReflectionCapture значение View.ReflectionCaptureUniformBuffer
1521         Цикл — for (uint32 i = 1; i < MaxSimultaneousRenderTargets; ++i)
1523           Записывает в SkyPassPassParameters->RenderTargets[i] значение FRenderTargetBinding()
1526         Вызывает Pass->BuildRenderingCommands(GraphBuilder, Scene->GPUScene, SkyPassPassParameters->InstanceCullingDrawParams)
1528         Вызывает GraphBuilder.AddDispatchPass( RDG_EVENT_NAME("SkyPassParallel"), SkyPassPassParameters, ERDGPassFlags::Raster, [Pass, SkyPassPassParameters](FRDGDispatchPassBuilder& DispatchPassBuilder) { Pass->Dispatch(DispatchPassBuilder, &SkyPassPassParameters->InstanceCullingDrawParams); })
1539   Иначе
1541     Цикл — for (int32 ViewIndex = 0; ViewIndex < InViews.Num(); ++ViewIndex)
1543       Объявляет — FViewInfo& View = InViews[ViewIndex];
1544       Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
1545       Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, InViews.Num() > 1, "View%d", ViewIndex)
1546       Вызывает View.BeginRenderView()
1549       Объявляет — const bool bShouldRenderSkylightInBasePass = Scene->ShouldRenderSkylightInBasePass(/*bIsTranslucent*/false);
1550       Объявляет — const bool bLumenGIEnabled = Renderer.IsLumenGIEnabled(View);
1551       Объявляет — const bool bEnableSkylight = bShouldRenderSkylightInBasePass && !bLumenGIEnabled;
1553       Объявляет — FMeshPassProcessorRenderState DrawRenderState;
1554       Вызывает SetupBasePassState(BasePassDepthStencilAccess, ViewFamily.EngineShowFlags.ShaderComplexity, DrawRenderState)
1556       Объявляет — FOpaqueBasePassParameters* PassParameters = GraphBuilder.AllocParameters<FOpaqueBasePassParameters>();
1557       Записывает в PassParameters->View значение View.GetShaderParameters()
1558       Записывает в PassParameters->ReflectionCapture значение View.ReflectionCaptureUniformBuffer
1559       Записывает в PassParameters->BasePass значение CreateOpaqueBasePassUniformBuffer(GraphBuilder, View, ViewIndex, ForwardBasePassTextures, *SceneTextures.DBufferTextures, bEnableSkylight)
1560       Записывает в PassParameters->RenderTargets значение BasePassRenderTargets
1561       Записывает в PassParameters->RenderTargets.ShadingRateTexture значение GVRSImageManager.GetVariableRateShadingImage(GraphBuilder, View, FVariableRateShadingImageManager::EVRSPassType::BasePass)
1563       Объявляет — const bool bShouldRenderView = View.ShouldRenderView();
1565       Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::BasePass]; Pass && bShouldRenderView)
1567         Вызывает Pass->BuildRenderingCommands(GraphBuilder, Scene->GPUScene, PassParameters->InstanceCullingDrawParams)
1569         Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BasePass"), PassParameters, ERDGPassFlags::Raster, [&View, Pass, PassParameters](FRDGAsyncTask, FRHICommandList& RHICmdList) { SetStereoViewport(RHICmdList, View, 1.0f); Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams); })
1579       Иначе
1581         Вызывает InstanceCullingManager.SetDummyCullingParams(GraphBuilder, PassParameters->InstanceCullingDrawParams)
1584       Объявляет — const bool bShouldRenderViewForNanite = bNaniteEnabled && (!bDrawSceneViewsInOneNanitePass || ViewIndex == 0);
1585       Если (bShouldRenderViewForNanite)
1588         Вызывает check(Renderer.ShouldRenderPrePass())
1590         Вызывает RenderNaniteBasePass(View, ViewIndex)
1593       Вызывает RenderEditorPrimitives(GraphBuilder, PassParameters, View, DrawRenderState, InstanceCullingManager)
1595       Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::SkyPass]; Pass && bShouldRenderView && View.Family->EngineShowFlags.Atmosphere)
1597         Объявляет — FOpaqueBasePassParameters* SkyPassParameters = GraphBuilder.AllocParameters<FOpaqueBasePassParameters>();
1598         Записывает в SkyPassParameters->BasePass значение PassParameters->BasePass
1599         Записывает в SkyPassParameters->RenderTargets значение BasePassRenderTargets
1600         Записывает в SkyPassParameters->View значение View.GetShaderParameters()
1601         Записывает в SkyPassParameters->ReflectionCapture значение View.ReflectionCaptureUniformBuffer
1604         Цикл — for (uint32 i = 1; i < MaxSimultaneousRenderTargets; ++i)
1606           Записывает в SkyPassParameters->RenderTargets[i] значение FRenderTargetBinding()
1609         Вызывает Pass->BuildRenderingCommands(GraphBuilder, Scene->GPUScene, SkyPassParameters->InstanceCullingDrawParams)
1611         Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("SkyPass"), SkyPassParameters, ERDGPassFlags::Raster, [&View, Pass, SkyPassParameters](FRDGAsyncTask, FRHICommandList& RHICmdList) { SetStereoViewport(RHICmdList, View, 1.0f); Pass->Draw(RHICmdList, &SkyPassParameters->InstanceCullingDrawParams); } )
```

<a id="sym-1527858"></a>

## FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090902

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1381 · function

```
FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090902(FViewInfo& View, int32 ViewIndex)
```

Лямбда AST с фрагментами · строки 1381–1418

```
1380 Захват лямбды — [&]
1382 Объявляет — Nanite::FRasterResults& RasterResults = NaniteRasterResults[ViewIndex];
1383 Ветка препроцессора — #if WITH_DEBUG_VIEW_MODES
1384   Если (NaniteDebugViewMode != Nanite::EDebugViewMode::None)
1386     Объявляет — FRDGTextureRef NaniteDepthTargetCopy = GraphBuilder.CreateTexture(NaniteDepthTarget->Desc, TEXT("NaniteDepthTargetCopy"));
1387     Вызывает AddCopyTexturePass(GraphBuilder, NaniteDepthTarget, NaniteDepthTargetCopy)
1389     Вызывает Nanite::RenderDebugViewMode( GraphBuilder, NaniteDebugViewMode, *Scene, View, ViewFamily, RasterResults, NaniteColorTarget, NaniteDepthTargetCopy, NaniteDepthTarget )
1401   Фрагмент с неоднозначным синтаксисом — else
1404 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, NaniteBasePass, "NaniteBasePass")
1406 Вызывает Nanite::DispatchBasePass( GraphBuilder, NaniteBasePassShadingCommands, Renderer, SceneTextures, BasePassRenderTargets, *Scene, View, uint32(ViewIndex), RasterResults )
```

<a id="sym-1527859"></a>

## FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090a02

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1490 · function

```
FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090a02(FRDGDispatchPassBuilder& DispatchPassBuilder)
```

Лямбда AST · строки 1490–1492

```
1489 Захват лямбды — [Pass, PassParameters]
1491 Вызывает Pass->Dispatch(DispatchPassBuilder, &PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1527860"></a>

## FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090b02

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1533 · function

```
FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090b02(FRDGDispatchPassBuilder& DispatchPassBuilder)
```

Лямбда AST · строки 1533–1535

```
1532 Захват лямбды — [Pass, SkyPassPassParameters]
1534 Вызывает Pass->Dispatch(DispatchPassBuilder, &SkyPassPassParameters->InstanceCullingDrawParams)
```

<a id="sym-1527861"></a>

## FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090c02

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1574 · function

```
FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090c02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1574–1577

```
1573 Захват лямбды — [&View, Pass, PassParameters]
1575 Вызывает SetStereoViewport(RHICmdList, View, 1.0f)
1576 Вызывает Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1527862"></a>

## FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090d02

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1616 · function

```
FDeferredShadingSceneRenderer::RenderBasePassInternal::__anon9a9559090d02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1616–1619

```
1615 Захват лямбды — [&View, Pass, SkyPassParameters]
1617 Вызывает SetStereoViewport(RHICmdList, View, 1.0f)
1618 Вызывает Pass->Draw(RHICmdList, &SkyPassParameters->InstanceCullingDrawParams)
```

<a id="sym-1527863"></a>

## FBasePassMeshProcessor::CollectPSOInitializersForLMPolicy

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1628 · function

```
void FBasePassMeshProcessor::CollectPSOInitializersForLMPolicy(const FSceneTexturesConfig & SceneTexturesConfig,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,const FMaterial & RESTRICT MaterialResource,FMaterialShadingModelField ShadingModels,const bool bDitheredLODTransition,const LightMapPolicyType & RESTRICT LightMapPolicy,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 1628–1774

```
1642 Объявляет — TMeshProcessorShaders< TBasePassVertexShaderPolicyParamType<LightMapPolicyType>, TBasePassPixelShaderPolicyParamType<LightMapPolicyType>> BasePassShaders;
1645 Если (!GetBasePassShaders<LightMapPolicyType>( MaterialResource, VertexFactoryData.VertexFactoryType, LightMapPolicy, FeatureLevel, Get128BitRequirement(), bIsDebug, GBL_Default, // Currently only Nanite supports non-default layout) nullptr, // Mesh Shader &BasePassShaders.VertexShader, &BasePassShaders.PixelShader, bOITBasePass ))
1659   Завершает вызов без значения
1664 Объявляет — bool bForceEnableStencilDitherState = false;
1667 Объявляет — FMeshPassProcessorRenderState DrawRenderState(PassDrawRenderState);
1668 Вызывает SetDepthStencilStateForBasePass( DrawRenderState, FeatureLevel, bDitheredLODTransition, MaterialResource, bEnableReceiveDecalOutput, bForceEnableStencilDitherState)
1675 Если (bTranslucentBasePass)
1677   Вызывает SetTranslucentRenderState(DrawRenderState, MaterialResource, GShaderPlatformForFeatureLevel[FeatureLevel], TranslucencyPassType)
1681 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
1682 Записывает в RenderTargetsInfo.NumSamples значение 1
1685 Если (bTranslucentBasePass)
1688   Объявляет — FSeparateTranslucencyDimensions SeparateTranslucencyDimensions;
1689   Записывает в SeparateTranslucencyDimensions.NumSamples значение RenderTargetsInfo.NumSamples
1691   Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(FeatureLevel);
1692   Объявляет — const float DownsampleScale = 1.0;
1693   Объявляет — const bool bIsModulate = TranslucencyPassType == ETranslucencyPass::TPT_TranslucencyAfterDOFModulate;
1694   Объявляет — const bool bDepthTest = TranslucencyPassType != ETranslucencyPass::TPT_TranslucencyAfterMotionBlur;
1695   Объявляет — const bool bRenderInSeparateTranslucency = IsSeparateTranslucencyEnabled(TranslucencyPassType, SeparateTranslucencyDimensions.Scale);
1698   Объявляет — EPixelFormat SceneColorFormat = SceneTexturesConfig.ColorFormat;
1699   Объявляет — ETextureCreateFlags SceneColorCreateFlags = SceneTexturesConfig.ColorCreateFlags;
1700   Вызывает AddRenderTargetInfo(SceneColorFormat, SceneColorCreateFlags, RenderTargetsInfo)
1702   Если (bDepthTest)
1704     Объявляет — ETextureCreateFlags DepthStencilCreateFlags = SceneTexturesConfig.DepthCreateFlags;
1705     Вызывает SetupDepthStencilInfo(PF_DepthStencil, DepthStencilCreateFlags, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite, RenderTargetsInfo)
1709   Если (!bRenderInSeparateTranslucency || UPSOPrecacheSettingsManager::GetSettings().bTranslucencyUnderWater)
1711     Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, MaterialResource, DrawRenderState, RenderTargetsInfo, BasePassShaders, MeshFillMode, MeshCullMode, PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
1726   Если (bRenderInSeparateTranslucency)
1728     Объявляет — const FRDGTextureDesc TextureDesc = GetPostDOFTranslucentTextureDesc(TranslucencyPassType, SeparateTranslucencyDimensions, bIsModulate, ShaderPlatform);
1729     Записывает в RenderTargetsInfo.RenderTargetFormats[0] значение TextureDesc.Format
1730     Записывает в RenderTargetsInfo.RenderTargetFlags[0] значение TextureDesc.Flags
1732     Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, MaterialResource, DrawRenderState, RenderTargetsInfo, BasePassShaders, MeshFillMode, MeshCullMode, PrimitiveType, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
1746 Иначе
1748   Если (PreCacheParams.bCanvasMaterial)
1750     Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
1751     Вызывает SetTranslucentRenderState(DrawRenderState, MaterialResource, GShaderPlatformForFeatureLevel[FeatureLevel], ETranslucencyPass::TPT_AllTranslucency)
1752     Вызывает AddRenderTargetInfo(PreCacheParams.GetBassPixelFormat() != PF_Unknown ? PreCacheParams.GetBassPixelFormat() : PF_B8G8R8A8, TexCreate_RenderTargetable | TexCreate_ShaderResource, RenderTargetsInfo)
1754   Иначе
1757     Вызывает SetupGBufferRenderTargetInfo(SceneTexturesConfig, RenderTargetsInfo, true /*bSetupDepthStencil*/)
1760   Вызывает AddBasePassGraphicsPipelineStateInitializer( FeatureLevel, VertexFactoryData, MaterialResource, DrawRenderState, RenderTargetsInfo, BasePassShaders, MeshFillMode, MeshCullMode, PrimitiveType, true /*bPrecacheAlphaColorChannel*/, PSOCollectorIndex, PSOInitializers)
```

<a id="sym-1527864"></a>

## FBasePassMeshProcessor::Process

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1777 · function

```
bool FBasePassMeshProcessor::Process(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,const bool bIsMasked,const bool bIsTranslucent,FMaterialShadingModelField ShadingModels,const LightMapPolicyType & RESTRICT LightMapPolicy,const typename LightMapPolicyType::ElementDataType & RESTRICT LightMapElementData,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 1777–1930

```
1792 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
1794 Объявляет — TMeshProcessorShaders< TBasePassVertexShaderPolicyParamType<LightMapPolicyType>, TBasePassPixelShaderPolicyParamType<LightMapPolicyType>> BasePassShaders;
1798 Если (!GetBasePassShaders<LightMapPolicyType>( MaterialResource, VertexFactory->GetType(), LightMapPolicy, FeatureLevel, Get128BitRequirement(), bIsDebug, GBL_Default, // Currently only Nanite uses non-default layout nullptr, // Mesh Shader &BasePassShaders.VertexShader, &BasePassShaders.PixelShader, bOITBasePass ))
1812   Возвращает false
1815 Объявляет — FMeshPassProcessorRenderState DrawRenderState(PassDrawRenderState);
1817 Объявляет — bool bForceEnableStencilDitherState = false;
1818 Если (ViewIfDynamicMeshCommand && StaticMeshId >= 0 && MeshBatch.bDitheredLODTransition)
1820   Вызывает checkSlow(ViewIfDynamicMeshCommand->bIsViewInfo)
1821   Объявляет — const FViewInfo* ViewInfo = static_cast<const FViewInfo*>(ViewIfDynamicMeshCommand);
1822   Если (ViewInfo->bAllowStencilDither)
1824     Если (ViewInfo->StaticMeshFadeOutDitheredLODMap[StaticMeshId] || ViewInfo->StaticMeshFadeInDitheredLODMap[StaticMeshId])
1826       Записывает в bForceEnableStencilDitherState значение true
1831 Вызывает SetDepthStencilStateForBasePass( DrawRenderState, FeatureLevel, MeshBatch.bDitheredLODTransition, MaterialResource, bEnableReceiveDecalOutput, bForceEnableStencilDitherState)
1839 Если (bEnableReceiveDecalOutput)
1841   Объявляет — static const bool bSubstrateDufferPassEnabled = Substrate::IsSubstrateEnabled() && Substrate::IsDBufferPassEnabled(GShaderPlatformForFeatureLevel[FeatureLevel]);
1843   Объявляет — bool bHasRayTracingRepresentation = false;
1845   Если (PrimitiveSceneProxy != nullptr)
1847     Ветка препроцессора — #if RHI_RAYTRACING
1848       Записывает в bHasRayTracingRepresentation значение IsRayTracingEnabled() ? PrimitiveSceneProxy->HasRayTracingRepresentation() && PrimitiveSceneProxy->IsVisibleInRayTracing() : PrimitiveSceneProxy->HasDistanceFieldRepresentation()
1851       Ветка препроцессора — #else
1852         Записывает в bHasRayTracingRepresentation значение PrimitiveSceneProxy->HasDistanceFieldRepresentation()
1858   Объявляет — uint8 StencilValue = 0;
1859   Если (bSubstrateDufferPassEnabled)
1864     Объявляет — const uint8 SubstrateMaterialType = MaterialResource.MaterialGetSubstrateMaterialType_RenderThread();
1865     Объявляет — const uint32 DecalResponse = MaterialResource.GetMaterialDecalResponse();
1866     Объявляет — const bool bSupportDBufferPass = SubstrateMaterialType == SUBSTRATE_MATERIAL_TYPE_SIMPLE || SubstrateMaterialType == SUBSTRATE_MATERIAL_TYPE_SINGLE;
1867     Объявляет — const bool bRoughnessResponse = bSupportDBufferPass && (DecalResponse == MDR_ColorNormalRoughness || DecalResponse == MDR_ColorRoughness || DecalResponse == MDR_NormalRoughness || DecalResponse == MDR_Roughness);
1868     Объявляет — const bool bColorResponse = bSupportDBufferPass && (DecalResponse == MDR_ColorNormalRoughness || DecalResponse == MDR_ColorNormal || DecalResponse == MDR_ColorRoughness || DecalResponse == MDR_Color);
1869     Объявляет — const bool bNormalResponse = bSupportDBufferPass && (DecalResponse == MDR_ColorNormalRoughness || DecalResponse == MDR_ColorNormal || DecalResponse == MDR_NormalRoughness || DecalResponse == MDR_Normal);
1871     Записывает в StencilValue значение GET_STENCIL_BIT_MASK(SUBSTRATE_RECEIVE_DBUFFER_NORMAL, bNormalResponse ? 0x1 : 0x0) | GET_STENCIL_BIT_MASK(SUBSTRATE_RECEIVE_DBUFFER_DIFFUSE, bColorResponse ? 0x1 : 0x0) | GET_STENCIL_BIT_MASK(SUBSTRATE_RECEIVE_DBUFFER_ROUGHNESS, bRoughnessResponse ? 0x1 : 0x0) | GET_STENCIL_BIT_MASK(RAY_TRACING_REPRESENTATION, bHasRayTracingRepresentation ? 0x1 : 0x0) | STENCIL_LIGHTING_CHANNELS_MASK(PrimitiveSceneProxy ? PrimitiveSceneProxy->GetLightingChannelStencilValue() : 0x00)
1878   Иначе
1880     Объявляет — const bool bCastShadow = PrimitiveSceneProxy ? PrimitiveSceneProxy->CastsDynamicShadow() : true;
1882     Записывает в StencilValue значение GET_STENCIL_BIT_MASK(RECEIVE_DECAL, PrimitiveSceneProxy ? !!PrimitiveSceneProxy->ReceivesDecals() : 0x00) | GET_STENCIL_BIT_MASK(CAST_SHADOW, bCastShadow) | GET_STENCIL_BIT_MASK(RAY_TRACING_REPRESENTATION, bHasRayTracingRepresentation) | STENCIL_LIGHTING_CHANNELS_MASK(PrimitiveSceneProxy ? PrimitiveSceneProxy->GetLightingChannelStencilValue() : 0x00)
1888   Вызывает DrawRenderState.SetStencilRef(StencilValue)
1891 Если (bTranslucentBasePass)
1893   Вызывает SetTranslucentRenderState(DrawRenderState, MaterialResource, GShaderPlatformForFeatureLevel[FeatureLevel], TranslucencyPassType)
1896 Объявляет — TBasePassShaderElementData<LightMapPolicyType> ShaderElementData(LightMapElementData);
1897 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, true)
1899 Объявляет — FMeshDrawCommandSortKey SortKey = FMeshDrawCommandSortKey::Default;
1901 Если (bTranslucentBasePass)
1903   Записывает в SortKey значение CalculateTranslucentMeshStaticSortKey(PrimitiveSceneProxy, MeshBatch.MeshIdInPrimitive)
1905 Иначе
1907   Записывает в SortKey значение CalculateBasePassMeshStaticSortKey( EarlyZPassMode, bIsMasked, PrimitiveSceneProxy && PrimitiveSceneProxy->TreatAsBackgroundForOcclusion(), BasePassShaders.VertexShader.GetShader(), BasePassShaders.PixelShader.GetShader())
1915 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, DrawRenderState, BasePassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
1929 Возвращает true
```

<a id="sym-1527865"></a>

## FBasePassMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1932 · function

```
void FBasePassMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 1932–1952

```
1934 Если (MeshBatch.bUseForMaterial)
1937   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
1938   Цикл с условием — while (MaterialRenderProxy)
1940     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
1941     Если (Material && Material->GetRenderingThreadShaderMap())
1943       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, *MaterialRenderProxy, *Material))
1945         Выходит из ближайшего цикла или switch — break;
1949     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1527866"></a>

## FBasePassMeshProcessor::ShouldDraw

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1954 · function

```
bool FBasePassMeshProcessor::ShouldDraw(const FMaterial & Material)
```

AST · строки 1954–1971

```
1957 Объявляет — const EBlendMode BlendMode = Material.GetBlendMode();
1958 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(BlendMode);
1960 Объявляет — bool bShouldDraw = false;
1961 Если (bTranslucentBasePass)
1963   Записывает в bShouldDraw значение ShouldDrawInTranslucentBasePass(Material, TranslucencyPassType, AutoBeforeDOFTranslucencyBoundary)
1965 Иначе
1967   Записывает в bShouldDraw значение !bIsTranslucent
1970 Возвращает bShouldDraw
```

<a id="sym-1527867"></a>

## FBasePassMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 1973 · function

```
bool FBasePassMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

AST · строки 1973–2162

```
1976 Объявляет — const EBlendMode BlendMode = Material.GetBlendMode();
1977 Объявляет — const FMaterialShadingModelField ShadingModels = Material.GetShadingModels();
1978 Объявляет — const bool bIsMasked = IsMaskedBlendMode(BlendMode);
1979 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(BlendMode);
1980 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
1981 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
1982 Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
1983 Объявляет — const bool bIsValidTranslucentNonDeferredDecal = PrimitiveSceneProxy && bIsTranslucent && !Material.IsDeferredDecal();
1985 Объявляет — bool bShouldDraw = false;
1986 Если (AutoBeforeDOFTranslucencyBoundary > 0.0f && bIsValidTranslucentNonDeferredDecal)
1988   Вызывает check(ViewIfDynamicMeshCommand)
1989   Вызывает check(TranslucencyPassType != ETranslucencyPass::TPT_MAX)
1991   Объявляет — const FVector& BoundsOrigin = PrimitiveSceneProxy->GetBounds().Origin;
1993   Объявляет — const FVector& ViewOrigin = ViewIfDynamicMeshCommand->ViewMatrices.GetViewOrigin();
1994   Объявляет — const FVector ViewForward = ViewIfDynamicMeshCommand->ViewMatrices.GetOverriddenTranslatedViewMatrix().GetColumn(2);
1996   Объявляет — const FVector CameraToObject = BoundsOrigin - ViewOrigin;
1997   Объявляет — float Distance = FVector::DotProduct(CameraToObject, ViewForward);
1998   Объявляет — bool bIsInDOFBackground = Distance > AutoBeforeDOFTranslucencyBoundary;
2000   Объявляет — bool bIsStandardTranslucency = !Material.IsTranslucencyAfterDOFEnabled() && !Material.IsTranslucencyAfterMotionBlurEnabled();
2001   Объявляет — bool bIsAfterDOF = Material.IsTranslucencyAfterDOFEnabled() && !Material.IsTranslucencyAfterMotionBlurEnabled() && BlendMode != BLEND_ColoredTransmittanceOnly;
2002   Объявляет — bool bIsAfterDOFModulate = Material.IsTranslucencyAfterDOFEnabled() && (Material.IsDualBlendingEnabled() || IsModulateBlendMode(BlendMode));
2006   Если (TranslucencyPassType == ETranslucencyPass::TPT_TranslucencyStandard)
2008     Если (bIsStandardTranslucency)
2010       Записывает в bShouldDraw значение true
2012     Иначе
2012       Если (bIsInDOFBackground)
2014         Записывает в bShouldDraw значение bIsAfterDOF || bIsAfterDOFModulate
2017   Иначе
2017     Если (TranslucencyPassType == ETranslucencyPass::TPT_TranslucencyAfterDOF)
2019       Записывает в bShouldDraw значение bIsAfterDOF && !bIsInDOFBackground
2021     Иначе
2021       Если (TranslucencyPassType == ETranslucencyPass::TPT_TranslucencyAfterDOFModulate)
2023         Записывает в bShouldDraw значение bIsAfterDOFModulate && !bIsInDOFBackground
2025       Иначе
2025         Если (TranslucencyPassType == ETranslucencyPass::TPT_TranslucencyHoldout)
2027           Записывает в bShouldDraw значение IsPrimitiveAlphaHoldoutEnabled()
2029         Иначе
2031           Вызывает unimplemented()
2034 Иначе
2036   Записывает в bShouldDraw значение ShouldDraw(Material)
2039   Если (TranslucencyPassType == ETranslucencyPass::TPT_TranslucencyHoldout)
2041     Записывает в bShouldDraw значение bIsValidTranslucentNonDeferredDecal && IsPrimitiveAlphaHoldoutEnabled()
2046 Объявляет — bool bResult = true;
2047 Если (bShouldDraw && (!PrimitiveSceneProxy || PrimitiveSceneProxy->ShouldRenderInMainPass()) && ShouldIncludeDomainInMeshPass(Material.GetMaterialDomain()) && ShouldIncludeMaterialInDefaultOpaquePass(Material))
2053   Объявляет — const bool bIsLitMaterial = ShadingModels.IsLit();
2054   Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
2056   Объявляет — const FLightMapInteraction LightMapInteraction = (bAllowStaticLighting && MeshBatch.LCI && bIsLitMaterial) ? MeshBatch.LCI->GetLightMapInteraction(FeatureLevel) : FLightMapInteraction();
2060   Объявляет — const bool bAllowIndirectLightingCache = Scene && Scene->PrecomputedLightVolumes.Num() > 0;
2061   Объявляет — const bool bUseVolumetricLightmap = Scene && Scene->VolumetricLightmapSceneData.HasData();
2063   Объявляет — FMeshMaterialShaderElementData MeshMaterialShaderElementData;
2064   Вызывает MeshMaterialShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, true)
2067   Если (bIsLitMaterial && bIsTranslucent && PrimitiveSceneProxy && PrimitiveSceneProxy->CastsVolumetricTranslucentShadow())
2072     Вызывает checkSlow(ViewIfDynamicMeshCommand && ViewIfDynamicMeshCommand->bIsViewInfo)
2073     Объявляет — const FViewInfo* ViewInfo = (FViewInfo*)ViewIfDynamicMeshCommand;
2075     Объявляет — const int32 PrimitiveIndex = PrimitiveSceneProxy->GetPrimitiveSceneInfo()->GetIndex();
2077     Объявляет — const FUniformBufferRHIRef* UniformBufferPtr = ViewInfo->TranslucentSelfShadowUniformBufferMap.Find(PrimitiveIndex);
2079     Объявляет — FSelfShadowLightCacheElementData ElementData;
2080     Записывает в ElementData.LCI значение MeshBatch.LCI
2081     Записывает в ElementData.SelfShadowTranslucencyUniformBuffer значение UniformBufferPtr ? (*UniformBufferPtr).GetReference() : GEmptyTranslucentSelfShadowUniformBuffer.GetUniformBufferRHI()
2083     Если (bIsLitMaterial && bAllowStaticLighting && bUseVolumetricLightmap && PrimitiveSceneProxy)
2088       Записывает в bResult значение Process< FSelfShadowedVolumetricLightmapPolicy >( MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, MaterialRenderProxy, Material, bIsMasked, bIsTranslucent, ShadingModels, FSelfShadowedVolumetricLightmapPolicy(), ElementData, MeshFillMode, MeshCullMode)
2103     Иначе
2103       Если (IsIndirectLightingCacheAllowed(FeatureLevel) && bAllowIndirectLightingCache && PrimitiveSceneProxy)
2108         Записывает в bResult значение Process< FSelfShadowedCachedPointIndirectLightingPolicy >( MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, MaterialRenderProxy, Material, bIsMasked, bIsTranslucent, ShadingModels, FSelfShadowedCachedPointIndirectLightingPolicy(), ElementData, MeshFillMode, MeshCullMode)
2123       Иначе
2125         Записывает в bResult значение Process< FSelfShadowedTranslucencyPolicy >( MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, MaterialRenderProxy, Material, bIsMasked, bIsTranslucent, ShadingModels, FSelfShadowedTranslucencyPolicy(), ElementData.SelfShadowTranslucencyUniformBuffer, MeshFillMode, MeshCullMode)
2141   Иначе
2143     Объявляет — ELightMapPolicyType UniformLightMapPolicyType = GetUniformLightMapPolicyType(FeatureLevel, Scene, MeshBatch.LCI, PrimitiveSceneProxy, Material);
2144     Записывает в bResult значение Process< FUniformLightMapPolicy >( MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, MaterialRenderProxy, Material, bIsMasked, bIsTranslucent, ShadingModels, FUniformLightMapPolicy(UniformLightMapPolicyType), MeshBatch.LCI, MeshFillMode, MeshCullMode)
2161 Возвращает bResult
```

<a id="sym-1527868"></a>

## FBasePassMeshProcessor::GetUniformLightMapPolicyType

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2164 · function

```
ELightMapPolicyType FBasePassMeshProcessor::GetUniformLightMapPolicyType(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FLightCacheInterface * LCI,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial & Material)
```

AST · строки 2164–2273

```
2167 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(Material);
2168 Объявляет — const FMaterialShadingModelField ShadingModels = Material.GetShadingModels();
2169 Объявляет — const bool bIsLitMaterial = ShadingModels.IsLit();
2170 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
2172 Объявляет — const FLightMapInteraction LightMapInteraction = (bAllowStaticLighting && LCI && bIsLitMaterial) ? LCI->GetLightMapInteraction(FeatureLevel) : FLightMapInteraction();
2177 Объявляет — const bool bPlatformAllowsHighQualityLightMaps = AllowHighQualityLightmaps(FeatureLevel);
2178 Объявляет — const bool bAllowHighQualityLightMaps = bPlatformAllowsHighQualityLightMaps && LightMapInteraction.AllowsHighQualityLightmaps();
2180 Объявляет — const bool bAllowIndirectLightingCache = Scene && Scene->PrecomputedLightVolumes.Num() > 0;
2181 Объявляет — const bool bUseVolumetricLightmap = Scene && Scene->VolumetricLightmapSceneData.HasData();
2183 Объявляет — static const auto CVarSupportLowQualityLightmap = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportLowQualityLightmaps"));
2184 Объявляет — const bool bAllowLowQualityLightMaps = (!CVarSupportLowQualityLightmap) || (CVarSupportLowQualityLightmap->GetValueOnAnyThread() != 0);
2186 Объявляет — ELightMapPolicyType LightMapPolicyType = LMP_DUMMY;
2187 Выбор ветви — switch (LightMapInteraction.GetType())
2189   Ветка LMIT_Texture
2190     Если (bAllowHighQualityLightMaps)
2192       Объявляет — const FShadowMapInteraction ShadowMapInteraction = (bAllowStaticLighting && LCI && bIsLitMaterial) ? LCI->GetShadowMapInteraction(FeatureLevel) : FShadowMapInteraction();
2196       Если (ShadowMapInteraction.GetType() == SMIT_Texture)
2198         Записывает в LightMapPolicyType значение LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP
2200       Иначе
2202         Записывает в LightMapPolicyType значение LMP_HQ_LIGHTMAP
2205     Иначе
2205       Если (bAllowLowQualityLightMaps)
2207         Записывает в LightMapPolicyType значение LMP_LQ_LIGHTMAP
2209       Иначе
2211         Записывает в LightMapPolicyType значение LMP_NO_LIGHTMAP
2213     Выходит из ближайшего цикла или switch — break;
2214   Ветка default
2215     Если (bIsLitMaterial && bAllowStaticLighting && bUseVolumetricLightmap && PrimitiveSceneProxy && (PrimitiveSceneProxy->IsMovable() || PrimitiveSceneProxy->NeedsUnbuiltPreviewLighting() || PrimitiveSceneProxy->GetLightmapType() == ELightmapType::ForceVolumetric))
2223       Записывает в LightMapPolicyType значение LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING
2225     Иначе
2225       Если (bIsLitMaterial && IsIndirectLightingCacheAllowed(FeatureLevel) && Scene && Scene->PrecomputedLightVolumes.Num() > 0 && PrimitiveSceneProxy)
2231         Объявляет — const FIndirectLightingCacheAllocation* IndirectLightingCacheAllocation = PrimitiveSceneProxy->GetPrimitiveSceneInfo()->IndirectLightingCacheAllocation;
2232         Объявляет — const bool bPrimitiveIsMovable = PrimitiveSceneProxy->IsMovable();
2233         Объявляет — const bool bPrimitiveUsesILC = PrimitiveSceneProxy->GetIndirectLightingCacheQuality() != ILCQ_Off;
2237         Если (bPrimitiveUsesILC && ((IndirectLightingCacheAllocation && IndirectLightingCacheAllocation->IsValid()) // Use the indirect lighting cache shaders if the object is movable, it may not have a cache allocation yet because that is done in InitViews // And movable objects are sometimes rendered in the static draw lists || bPrimitiveIsMovable))
2243           Если (CanIndirectLightingCacheUseVolumeTexture(FeatureLevel) // Translucency forces point sample for pixel performance && !bIsTranslucent && ((IndirectLightingCacheAllocation && !IndirectLightingCacheAllocation->bPointSample) || (bPrimitiveIsMovable && PrimitiveSceneProxy->GetIndirectLightingCacheQuality() == ILCQ_Volume)))
2250             Записывает в LightMapPolicyType значение LMP_CACHED_VOLUME_INDIRECT_LIGHTING
2252           Иначе
2255             Записывает в LightMapPolicyType значение LMP_CACHED_POINT_INDIRECT_LIGHTING
2258         Иначе
2260           Записывает в LightMapPolicyType значение LMP_NO_LIGHTMAP
2263       Иначе
2265         Записывает в LightMapPolicyType значение LMP_NO_LIGHTMAP
2267     Выходит из ближайшего цикла или switch — break;
2268 Операция — ;
2270 Вызывает check(LightMapPolicyType != LMP_DUMMY)
2272 Возвращает LightMapPolicyType
```

<a id="sym-1527869"></a>

## FBasePassMeshProcessor::GetUniformLightMapPolicyTypeForPSOCollection

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2275 · function

```
TArray<ELightMapPolicyType,TInlineAllocator<2>> FBasePassMeshProcessor::GetUniformLightMapPolicyTypeForPSOCollection(ERHIFeatureLevel::Type FeatureLevel,const FMaterial & Material)
```

AST · строки 2275–2343

```
2277 Объявляет — const FMaterialShadingModelField ShadingModels = Material.GetShadingModels();
2279 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(Material);
2280 Объявляет — const bool bIsLitMaterial = ShadingModels.IsLit();
2281 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
2283 Объявляет — const bool bPlatformAllowsHighQualityLightMaps = AllowHighQualityLightmaps(FeatureLevel);
2284 Объявляет — static const auto CVarSupportLowQualityLightmap = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportLowQualityLightmaps"));
2285 Объявляет — const bool bAllowLowQualityLightMaps = (!CVarSupportLowQualityLightmap) || (CVarSupportLowQualityLightmap->GetValueOnAnyThread() != 0);
2288 Объявляет — const bool bAllowIndirectLightingCache = true;
2289 Объявляет — const bool bUseVolumetricLightmap = true;
2291 Объявляет — TArray<ELightMapPolicyType, TInlineAllocator<2>> UniformLightMapPolicyTypes;
2294 Вызывает UniformLightMapPolicyTypes.Add(LMP_NO_LIGHTMAP)
2296 Если (UPSOPrecacheSettingsManager::GetSettings().bBasePassApplyLightMapPolicies)
2302   Если (bPlatformAllowsHighQualityLightMaps)
2305     Если (bAllowStaticLighting && bIsLitMaterial)
2307       Вызывает UniformLightMapPolicyTypes.Add(LMP_DISTANCE_FIELD_SHADOWS_AND_HQ_LIGHTMAP)
2311     Вызывает UniformLightMapPolicyTypes.Add(LMP_HQ_LIGHTMAP)
2314   Если (bAllowLowQualityLightMaps)
2316     Вызывает UniformLightMapPolicyTypes.Add(LMP_LQ_LIGHTMAP)
2321   Если (bIsLitMaterial && bAllowStaticLighting && bUseVolumetricLightmap)
2323     Вызывает UniformLightMapPolicyTypes.Add(LMP_PRECOMPUTED_IRRADIANCE_VOLUME_INDIRECT_LIGHTING)
2326   Если (IsIndirectLightingCacheAllowed(FeatureLevel) && bAllowIndirectLightingCache)
2328     Если (CanIndirectLightingCacheUseVolumeTexture(FeatureLevel) // Translucency forces point sample for pixel performance && !bIsTranslucent)
2332       Вызывает UniformLightMapPolicyTypes.Add(LMP_CACHED_VOLUME_INDIRECT_LIGHTING)
2336     Вызывает UniformLightMapPolicyTypes.Add(LMP_CACHED_POINT_INDIRECT_LIGHTING)
2342 Возвращает UniformLightMapPolicyTypes
```

<a id="sym-1527870"></a>

## FBasePassMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2345 · function

```
void FBasePassMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 2345–2384

```
2348 Объявляет — bool bShouldDraw = ShouldDraw(Material) && ShouldIncludeDomainInMeshPass(Material.GetMaterialDomain()) && ShouldIncludeMaterialInDefaultOpaquePass(Material);
2351 Записывает в bShouldDraw значение bShouldDraw || (PreCacheParams.bCanvasMaterial && MeshPassType == EMeshPass::BasePass)
2352 Если (!bShouldDraw || !PreCacheParams.bRenderInMainPass)
2354   Завершает вызов без значения
2358 Если (Material.IsUIMaterial())
2360   Завершает вызов без значения
2364 Если (MeshPassType == EMeshPass::TranslucencyAll && !UPSOPrecacheSettingsManager::GetSettings().bTranslucencyAll)
2366   Завершает вызов без значения
2370 Если (MeshPassType == EMeshPass::TranslucencyHoldout && !IsPrimitiveAlphaHoldoutEnabled())
2372   Завершает вызов без значения
2376 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(PreCacheParams);
2377 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
2378 Объявляет — ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
2380 Объявляет — bool bMovable = PreCacheParams.Mobility == EComponentMobility::Movable || PreCacheParams.Mobility == EComponentMobility::Stationary;
2381 Объявляет — bool bDitheredLODTransition = !bMovable && Material.IsDitheredLODTransition() && !PreCacheParams.bForceLODModel;
2383 Вызывает CollectPSOInitializers(SceneTexturesConfig, VertexFactoryData, PreCacheParams, Material, bDitheredLODTransition, MeshFillMode, MeshCullMode, (EPrimitiveType)PreCacheParams.PrimitiveType, PSOInitializers)
```

<a id="sym-1527871"></a>

## FBasePassMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2386 · function

```
void FBasePassMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,const FMaterial & RESTRICT Material,const bool bDitheredLODTransition,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 2386–2436

```
2397 Объявляет — const FMaterialShadingModelField ShadingModels = Material.GetShadingModels();
2399 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(Material);
2400 Объявляет — const bool bIsLitMaterial = ShadingModels.IsLit();
2402 Если (UPSOPrecacheSettingsManager::GetSettings().bBasePassApplyLightMapPolicies && bIsLitMaterial && bIsTranslucent)
2404   Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
2407   Объявляет — const bool bAllowIndirectLightingCache = true;
2408   Объявляет — const bool bUseVolumetricLightmap = true;
2410   Если (bAllowStaticLighting && bUseVolumetricLightmap)
2412     Вызывает CollectPSOInitializersForLMPolicy< FSelfShadowedVolumetricLightmapPolicy >( SceneTexturesConfig, VertexFactoryData, PreCacheParams, Material, ShadingModels, bDitheredLODTransition, FSelfShadowedVolumetricLightmapPolicy(), MeshFillMode, MeshCullMode, PrimitiveType, PSOInitializers)
2417   Если (IsIndirectLightingCacheAllowed(FeatureLevel) && bAllowIndirectLightingCache)
2419     Вызывает CollectPSOInitializersForLMPolicy< FSelfShadowedCachedPointIndirectLightingPolicy >( SceneTexturesConfig, VertexFactoryData, PreCacheParams, Material, ShadingModels, bDitheredLODTransition, FSelfShadowedCachedPointIndirectLightingPolicy(), MeshFillMode, MeshCullMode, PrimitiveType, PSOInitializers)
2424   Вызывает CollectPSOInitializersForLMPolicy< FSelfShadowedTranslucencyPolicy >( SceneTexturesConfig, VertexFactoryData, PreCacheParams, Material, ShadingModels, bDitheredLODTransition, FSelfShadowedTranslucencyPolicy(), MeshFillMode, MeshCullMode, PrimitiveType, PSOInitializers)
2429 Объявляет — TArray<ELightMapPolicyType, TInlineAllocator<2>> UniformLightMapPolicyTypes = GetUniformLightMapPolicyTypeForPSOCollection(FeatureLevel, Material);
2430 Перебор — for (ELightMapPolicyType LightMapPolicyType : UniformLightMapPolicyTypes)
2432   Вызывает CollectPSOInitializersForLMPolicy< FUniformLightMapPolicy >( SceneTexturesConfig, VertexFactoryData, PreCacheParams, Material, ShadingModels, bDitheredLODTransition, FUniformLightMapPolicy(LightMapPolicyType), MeshFillMode, MeshCullMode, PrimitiveType, PSOInitializers)
```

<a id="sym-1527872"></a>

## FBasePassMeshProcessor::FBasePassMeshProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2438 · function

```
FBasePassMeshProcessor::FBasePassMeshProcessor(EMeshPass::Type InMeshPassType,const FScene * Scene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InDrawRenderState,FMeshPassDrawListContext * InDrawListContext,EFlags Flags,ETranslucencyPass::Type InTranslucencyPassType)
```

AST · строки 2438–2467

```
2447 Инициализирует — : FMeshPassProcessor(InMeshPassType, Scene, InFeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext) , PassDrawRenderState(InDrawRenderState) , bIsDebug(Scene ? Scene->RequiresDebugMaterials() : false) , TranslucencyPassType(InTranslucencyPassType) , bTranslucentBasePass(InTranslucencyPassType != ETranslucencyPass::TPT_MAX) , bOITBasePass(InTranslucencyPassType != ETranslucencyPass::TPT_MAX && OIT::IsSortedPixelsEnabled(GetFeatureLevelShaderPlatform(InFeatureLevel))) , bEnableReceiveDecalOutput((Flags & EFlags::CanUseDepthStencil) == EFlags::CanUseDepthStencil) , EarlyZPassMode(Scene ? Scene->EarlyZPassMode : DDM_None) , bRequiresExplicit128bitRT((Flags & EFlags::bRequires128bitRT) == EFlags::bRequires128bitRT)
2457 Если (InTranslucencyPassType != ETranslucencyPass::TPT_MAX && InViewIfDynamicMeshCommand && ViewIfDynamicMeshCommand->bIsViewInfo)
2459   Объявляет — const FViewInfo* ViewInfo = (FViewInfo*)ViewIfDynamicMeshCommand;
2460   Если (InTranslucencyPassType == ETranslucencyPass::TPT_TranslucencyStandard || InTranslucencyPassType == ETranslucencyPass::TPT_TranslucencyAfterDOF || InTranslucencyPassType == ETranslucencyPass::TPT_TranslucencyAfterDOFModulate)
2464     Записывает в AutoBeforeDOFTranslucencyBoundary значение ViewInfo->AutoBeforeDOFTranslucencyBoundary
```

<a id="sym-1527873"></a>

## CreateBasePassProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2469 · function

```
FMeshPassProcessor * CreateBasePassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2469–2479

```
2471 Объявляет — const FExclusiveDepthStencil::Type DefaultBasePassDepthStencilAccess = FScene::GetDefaultBasePassDepthStencilAccess(FeatureLevel);
2473 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
2474 Вызывает SetupBasePassState(DefaultBasePassDepthStencilAccess, false, PassDrawRenderState)
2476 Объявляет — const FBasePassMeshProcessor::EFlags Flags = FBasePassMeshProcessor::EFlags::CanUseDepthStencil;
2478 Возвращает new FBasePassMeshProcessor(EMeshPass::BasePass, Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassDrawRenderState, InDrawListContext, Flags)
```

<a id="sym-1527874"></a>

## CreateTranslucencyStandardPassProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2481 · function

```
FMeshPassProcessor * CreateTranslucencyStandardPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2481–2489

```
2483 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
2484 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
2486 Объявляет — const FBasePassMeshProcessor::EFlags Flags = FBasePassMeshProcessor::EFlags::CanUseDepthStencil;
2488 Возвращает new FBasePassMeshProcessor(EMeshPass::TranslucencyStandard, Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassDrawRenderState, InDrawListContext, Flags, ETranslucencyPass::TPT_TranslucencyStandard)
```

<a id="sym-1527875"></a>

## CreateTranslucencyStandardModulatePassProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2491 · function

```
FMeshPassProcessor * CreateTranslucencyStandardModulatePassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2491–2499

```
2493 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
2494 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
2496 Объявляет — const FBasePassMeshProcessor::EFlags Flags = FBasePassMeshProcessor::EFlags::CanUseDepthStencil;
2498 Возвращает new FBasePassMeshProcessor(EMeshPass::TranslucencyStandardModulate, Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassDrawRenderState, InDrawListContext, Flags, ETranslucencyPass::TPT_TranslucencyStandardModulate)
```

<a id="sym-1527876"></a>

## CreateTranslucencyAfterDOFProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2501 · function

```
FMeshPassProcessor * CreateTranslucencyAfterDOFProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2501–2509

```
2503 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
2504 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
2506 Объявляет — const FBasePassMeshProcessor::EFlags Flags = FBasePassMeshProcessor::EFlags::CanUseDepthStencil;
2508 Возвращает new FBasePassMeshProcessor(EMeshPass::TranslucencyAfterDOF, Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassDrawRenderState, InDrawListContext, Flags, ETranslucencyPass::TPT_TranslucencyAfterDOF)
```

<a id="sym-1527877"></a>

## CreateTranslucencyAfterDOFModulateProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2511 · function

```
FMeshPassProcessor * CreateTranslucencyAfterDOFModulateProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2511–2519

```
2513 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
2514 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
2516 Объявляет — const FBasePassMeshProcessor::EFlags Flags = FBasePassMeshProcessor::EFlags::CanUseDepthStencil;
2518 Возвращает new FBasePassMeshProcessor(EMeshPass::TranslucencyAfterDOFModulate, Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassDrawRenderState, InDrawListContext, Flags, ETranslucencyPass::TPT_TranslucencyAfterDOFModulate)
```

<a id="sym-1527878"></a>

## CreateTranslucencyAfterMotionBlurProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2521 · function

```
FMeshPassProcessor * CreateTranslucencyAfterMotionBlurProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2521–2530

```
2523 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
2524 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
2525 Вызывает PassDrawRenderState.SetDepthStencilAccess(FExclusiveDepthStencil::DepthNop_StencilNop)
2527 Объявляет — const FBasePassMeshProcessor::EFlags Flags = FBasePassMeshProcessor::EFlags::None;
2529 Возвращает new FBasePassMeshProcessor(EMeshPass::TranslucencyAfterMotionBlur, Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassDrawRenderState, InDrawListContext, Flags, ETranslucencyPass::TPT_TranslucencyAfterMotionBlur)
```

<a id="sym-1527879"></a>

## CreateTranslucencyHoldoutPassProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2532 · function

```
FMeshPassProcessor * CreateTranslucencyHoldoutPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2532–2540

```
2534 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
2535 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
2537 Объявляет — const FBasePassMeshProcessor::EFlags Flags = FBasePassMeshProcessor::EFlags::CanUseDepthStencil;
2539 Возвращает new FBasePassMeshProcessor(EMeshPass::TranslucencyHoldout, Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassDrawRenderState, InDrawListContext, Flags, ETranslucencyPass::TPT_TranslucencyHoldout)
```

<a id="sym-1527880"></a>

## CreateTranslucencyAllPassProcessor

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2542 · function

```
FMeshPassProcessor * CreateTranslucencyAllPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 2542–2550

```
2544 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
2545 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI())
2547 Объявляет — const FBasePassMeshProcessor::EFlags Flags = FBasePassMeshProcessor::EFlags::CanUseDepthStencil;
2549 Возвращает new FBasePassMeshProcessor(EMeshPass::TranslucencyAll, Scene, FeatureLevel, InViewIfDynamicMeshCommand, PassDrawRenderState, InDrawListContext, Flags, ETranslucencyPass::TPT_AllTranslucency)
```

<a id="sym-1527881"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2553 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(TranslucencyStandardPass,CreateTranslucencyStandardPassProcessor,EShadingPath::Deferred,EMeshPass::TranslucencyStandard,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1527882"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2554 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(TranslucencyStandardModulatePass,CreateTranslucencyStandardModulatePassProcessor,EShadingPath::Deferred,EMeshPass::TranslucencyStandardModulate,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1527883"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2555 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(TranslucencyAfterDOFPass,CreateTranslucencyAfterDOFProcessor,EShadingPath::Deferred,EMeshPass::TranslucencyAfterDOF,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1527884"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2556 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(TranslucencyAfterDOFModulatePass,CreateTranslucencyAfterDOFModulateProcessor,EShadingPath::Deferred,EMeshPass::TranslucencyAfterDOFModulate,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1527885"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2557 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(TranslucencyAfterMotionBlurPass,CreateTranslucencyAfterMotionBlurProcessor,EShadingPath::Deferred,EMeshPass::TranslucencyAfterMotionBlur,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1527886"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2558 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(TranslucencyHoldoutPass,CreateTranslucencyHoldoutPassProcessor,EShadingPath::Deferred,EMeshPass::TranslucencyHoldout,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1527887"></a>

## REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/BasePassRendering.cpp, строка 2559 · prototype

```
REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(TranslucencyAllPass,CreateTranslucencyAllPassProcessor,EShadingPath::Deferred,EMeshPass::TranslucencyAll,EMeshPassFlags::MainView)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1527888"></a>

## OIT::IsSortedPixelsEnabledForProject

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 54 · prototype

```
bool OIT::IsSortedPixelsEnabledForProject(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537217)

<a id="sym-1527889"></a>

## SHADER_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 80 · prototype

```
FSharedBasePassUniformParameters, SHADER_PARAMETER_STRUCT(FForwardLightUniformParameters,Forward)
```

[Одноимённые определения макроса](macros.md#macro-1788)

<a id="sym-1527890"></a>

## SetupSharedBasePassParameters

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 171 · prototype

```
void SetupSharedBasePassParameters(FRDGBuilder & GraphBuilder,const FViewInfo & View,const int32 ViewIndex,FSharedBasePassUniformParameters & BasePassParameters,bool bForRealtimeSkyCapture=false)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527840)

<a id="sym-1527891"></a>

## CreateOpaqueBasePassUniformBuffer

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 178 · prototype

```
TRDGUniformBufferRef<FOpaqueBasePassUniformParameters> CreateOpaqueBasePassUniformBuffer(FRDGBuilder & GraphBuilder,const FViewInfo & View,const int32 ViewIndex=0,const FForwardBasePassTextures & ForwardBasePassTextures={},const FDBufferTextures & DBufferTextures={},bool bEnableSkylight=false,bool bForRealtimeSkyCapture=false)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527841)

<a id="sym-1527892"></a>

## CreateTranslucentBasePassUniformBuffer

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 187 · prototype

```
TRDGUniformBufferRef<FTranslucentBasePassUniformParameters> CreateTranslucentBasePassUniformBuffer(FRDGBuilder & GraphBuilder,const FScene * Scene,const FViewInfo & View,const int32 ViewIndex=0,const FTranslucencyLightingVolumeTextures & TranslucencyLightingVolumeTextures={},FRDGTextureRef SceneColorCopyTexture=nullptr,const ESceneTextureSetupMode SceneTextureSetupMode=ESceneTextureSetupMode::None,bool bLumenGIEnabled=false,const TArrayView<Nanite::FRasterResults> & NaniteRasterResults={},ETranslucencyPass::Type TranslucencyPass=ETranslucencyPass::TPT_MAX)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545908)

<a id="sym-1527893"></a>

## IsGBufferLayoutSupportedForMaterial

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 199 · prototype

```
bool IsGBufferLayoutSupportedForMaterial(EGBufferLayout Layout,const FMeshMaterialShaderPermutationParameters & Params)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527844)

<a id="sym-1527894"></a>

## ModifyBasePassCSPSCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 200 · prototype

```
void ModifyBasePassCSPSCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Params,EGBufferLayout GBufferLayout,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527845)

<a id="sym-1527895"></a>

## FForwardLightingParameters::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 207 · function

```
void FForwardLightingParameters::ModifyCompilationEnvironment(EShaderPlatform Platform,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 207–214

```
209 Вызывает OutEnvironment.SetDefine(TEXT("FORWARD_LIGHT_DATA_STRIDE"), FMath::DivideAndRoundUp<int32>(sizeof(FForwardLightData), sizeof(FVector4f)))
210 Объявляет — extern int32 NumCulledLightsGridStride;
211 Вызывает OutEnvironment.SetDefine(TEXT("NUM_CULLED_LIGHTS_GRID_STRIDE"), NumCulledLightsGridStride)
212 Объявляет — extern int32 NumCulledGridPrimitiveTypes;
213 Вызывает OutEnvironment.SetDefine(TEXT("NUM_CULLED_GRID_PRIMITIVE_TYPES"), NumCulledGridPrimitiveTypes)
```

<a id="sym-1527896"></a>

## TBasePassShaderElementData::TBasePassShaderElementData

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 221 · function

```
TBasePassShaderElementData::TBasePassShaderElementData(const typename LightMapPolicyType::ElementDataType & InLightMapPolicyElementData)
```

AST · строки 221–223

```
221 Инициализирует — : LightMapPolicyElementData(InLightMapPolicyElementData)
223 Пустое тело функции.
```

<a id="sym-1527897"></a>

## TBasePassVertexShaderPolicyParamType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 238 · prototype

```
TBasePassVertexShaderPolicyParamType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(TBasePassVertexShaderPolicyParamType,NonVirtual,FMeshMaterialShader,typename LightMapPolicyType::VertexParametersType)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1527898"></a>

## TBasePassVertexShaderPolicyParamType::TBasePassVertexShaderPolicyParamType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 241 · function

```
TBasePassVertexShaderPolicyParamType::TBasePassVertexShaderPolicyParamType()
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1527899"></a>

## TBasePassVertexShaderPolicyParamType::TBasePassVertexShaderPolicyParamType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 242 · function

```
TBasePassVertexShaderPolicyParamType::TBasePassVertexShaderPolicyParamType(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 242–247

```
242 Инициализирует — : FMeshMaterialShader(Initializer)
245 Вызывает LightMapPolicyType::VertexParametersType::Bind(Initializer.ParameterMap)
246 Вызывает ReflectionCaptureBuffer.Bind(Initializer.ParameterMap, TEXT("ReflectionCapture"))
```

<a id="sym-1527900"></a>

## TBasePassVertexShaderPolicyParamType::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 251 · function

```
void TBasePassVertexShaderPolicyParamType::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 251–255

```
253 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
254 Вызывает FForwardLightingParameters::ModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
```

<a id="sym-1527901"></a>

## TBasePassVertexShaderPolicyParamType::GetShaderBindings

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 257 · prototype

```
void TBasePassVertexShaderPolicyParamType::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TBasePassShaderElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

[Разбор связанной реализации](symbols-1528.md#sym-1527994)

<a id="sym-1527902"></a>

## TBasePassVertexShaderPolicyParamType::GetElementShaderBindings

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 266 · prototype

```
void TBasePassVertexShaderPolicyParamType::GetElementShaderBindings(const FShaderMapPointerTable & PointerTable,const FScene * Scene,const FSceneView * ViewIfDynamicMeshCommand,const FVertexFactory * VertexFactory,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMeshBatch & MeshBatch,const FMeshBatchElement & BatchElement,const TBasePassShaderElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1528.md#sym-1527995)

<a id="sym-1527903"></a>

## TBasePassVertexShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 280 · prototype

```
TBasePassVertexShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferParameter,ReflectionCaptureBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527904"></a>

## TBasePassVertexShaderBaseType::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 292 · prototype

```
TBasePassVertexShaderBaseType::DECLARE_INLINE_TYPE_LAYOUT(TBasePassVertexShaderBaseType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1527905"></a>

## TBasePassVertexShaderBaseType::TBasePassVertexShaderBaseType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 294 · function

```
TBasePassVertexShaderBaseType::TBasePassVertexShaderBaseType(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 294–294

```
294 Инициализирует — : Super(Initializer)
294 Пустое тело функции.
```

<a id="sym-1527906"></a>

## TBasePassVertexShaderBaseType::TBasePassVertexShaderBaseType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 295 · function

```
TBasePassVertexShaderBaseType::TBasePassVertexShaderBaseType()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1527907"></a>

## TBasePassVertexShaderBaseType::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 298 · function

```
bool TBasePassVertexShaderBaseType::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат LightMapPolicyType::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает LightMapPolicyType::ShouldCompilePermutation(Parameters)
```

<a id="sym-1527908"></a>

## TBasePassVertexShaderBaseType::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 303 · function

```
void TBasePassVertexShaderBaseType::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 303–317

```
305 Вызывает LightMapPolicyType::ModifyCompilationEnvironment(Parameters, OutEnvironment)
306 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
308 Если (Parameters.VertexFactoryType && Parameters.VertexFactoryType->SupportsMeshShading())
310   Вызывает OutEnvironment.SetCompileArgument(TEXT("USING_MESH_SHADING"), true)
313 Если (HardwareVariableRateShadingSupportedByPlatform(Parameters.Platform) && Parameters.MaterialParameters.bAllowVariableRateShading)
315   Вызывает OutEnvironment.SetCompileArgument(TEXT("USING_VARIABLE_RATE_SHADING"), true)
```

<a id="sym-1527909"></a>

## TBasePassMS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 323 · prototype

```
TBasePassMS::DECLARE_SHADER_TYPE(TBasePassMS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527910"></a>

## TBasePassMS::TBasePassMS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 328 · function

```
TBasePassMS::TBasePassMS()
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-1527911"></a>

## TBasePassMS::TBasePassMS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 329 · function

```
TBasePassMS::TBasePassMS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 329–332

```
329 Инициализирует — : Super(Initializer)
331 Пустое тело функции.
```

<a id="sym-1527912"></a>

## TBasePassMS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 335 · function

```
bool TBasePassMS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 335–342

```
337 Объявляет — static const auto SupportAllShaderPermutations = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportAllShaderPermutations"));
338 Объявляет — const bool bForceAllPermutations = SupportAllShaderPermutations && SupportAllShaderPermutations->GetValueOnAnyThread() != 0;
339 Объявляет — const bool bShouldCache = Super::ShouldCompilePermutation(Parameters) || bForceAllPermutations;
340 Объявляет — const bool bSupportMeshShading = Parameters.VertexFactoryType->SupportsMeshShading() && FDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier0(Parameters.Platform);
341 Возвращает bShouldCache && bSupportMeshShading && (IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5))
```

<a id="sym-1527913"></a>

## TBasePassMS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 344 · function

```
void TBasePassMS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 344–367

```
346 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
349 Вызывает OutEnvironment.SetDefine(TEXT("BASEPASS_SKYATMOSPHERE_AERIALPERSPECTIVE"), !(IsMetalMobileSM5Platform(Parameters.Platform)) ? 1 : 0)
351 Объявляет — const uint32 MSThreadGroupSize = 32;
352 Вызывает OutEnvironment.SetDefine(TEXT("BASEPASS_MESH_SHADER_TG_SIZE"), MSThreadGroupSize)
354 Вызывает OutEnvironment.SetDefine(TEXT("BASEPASS_MESH_SHADER_BATCHING"), 1)
356 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_Wave32)
361 Объявляет — static const auto SLWForceVelocityCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Water.SingleLayer.ForceVelocity"));
362 Объявляет — const bool bSLWForceVelocity = SLWForceVelocityCVar && SLWForceVelocityCVar->GetValueOnAnyThread() != 0;
363 Если (bSLWForceVelocity && Parameters.MaterialParameters.ShadingModels.HasShadingModel(MSM_SingleLayerWater))
365   Вызывает OutEnvironment.SetDefine(TEXT("GBUFFER_LAYOUT"), GBL_ForceVelocity)
```

<a id="sym-1527914"></a>

## TBasePassVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 373 · prototype

```
TBasePassVS::DECLARE_SHADER_TYPE(TBasePassVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527915"></a>

## TBasePassVS::TBasePassVS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 378 · function

```
TBasePassVS::TBasePassVS()
```

AST · строки 378–378

```
378 Пустое тело функции.
```

<a id="sym-1527916"></a>

## TBasePassVS::TBasePassVS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 379 · function

```
TBasePassVS::TBasePassVS(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 379–382

```
379 Инициализирует — : Super(Initializer)
381 Пустое тело функции.
```

<a id="sym-1527917"></a>

## TBasePassVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 385 · function

```
bool TBasePassVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 385–391

```
387 Объявляет — static const auto SupportAllShaderPermutations = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportAllShaderPermutations"));
388 Объявляет — const bool bForceAllPermutations = SupportAllShaderPermutations && SupportAllShaderPermutations->GetValueOnAnyThread() != 0;
389 Объявляет — bool bShouldCache = Super::ShouldCompilePermutation(Parameters) || bForceAllPermutations;
390 Возвращает bShouldCache && (IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5))
```

<a id="sym-1527918"></a>

## TBasePassVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 393 · function

```
void TBasePassVS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 393–415

```
395 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
398 Вызывает OutEnvironment.SetDefine(TEXT("BASEPASS_SKYATMOSPHERE_AERIALPERSPECTIVE"), !(IsMetalMobileSM5Platform(Parameters.Platform)) ? 1 : 0)
403 Объявляет — static const auto SLWVelocityOutputPass = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Water.SingleLayer.VelocityOutputPass"));
404 Объявляет — const int32 VelocityMode = SLWVelocityOutputPass ? SLWVelocityOutputPass->GetValueOnAnyThread() : 1;
405 Если (Parameters.MaterialParameters.ShadingModels.HasShadingModel(MSM_SingleLayerWater))
410   Объявляет — const bool bDepthPrepass = IsSingleLayerWaterDepthPrepassEnabled(Parameters.Platform, GetMaxSupportedFeatureLevel(Parameters.Platform));
411   Объявляет — const bool bForwardMSAA = IsForwardShadingEnabled(Parameters.Platform);
412   Объявляет — const bool bUseForceVelocity = (VelocityMode == 2) || (VelocityMode == 1 && (!bDepthPrepass || bForwardMSAA));
413   Вызывает OutEnvironment.SetDefine(TEXT("GBUFFER_LAYOUT"), bUseForceVelocity ? GBL_ForceVelocity : GBL_Default)
```

<a id="sym-1527919"></a>

## TBasePassComputeShaderPolicyParamType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 439 · prototype

```
TBasePassComputeShaderPolicyParamType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(TBasePassComputeShaderPolicyParamType,NonVirtual,FMeshMaterialShader,typename LightMapPolicyType::ComputeParametersType)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1527920"></a>

## TBasePassComputeShaderPolicyParamType::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 442 · function

```
void TBasePassComputeShaderPolicyParamType::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 442–446

```
444 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
445 Вызывает FForwardLightingParameters::ModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
```

<a id="sym-1527921"></a>

## TBasePassComputeShaderPolicyParamType::ValidateCompiledResult

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 448 · function

```
bool TBasePassComputeShaderPolicyParamType::ValidateCompiledResult(EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutError)
```

AST · строки 448–457

```
450 Если (ParameterMap.ContainsParameterAllocation(FSceneTextureUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
452   Вызывает OutError.Add(TEXT("Base pass shaders cannot read from the SceneTexturesStruct."))
453   Возвращает false
456 Возвращает true
```

<a id="sym-1527922"></a>

## TBasePassComputeShaderPolicyParamType::TBasePassComputeShaderPolicyParamType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 460 · function

```
TBasePassComputeShaderPolicyParamType::TBasePassComputeShaderPolicyParamType(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 460–486

```
460 Инициализирует — : FMeshMaterialShader(Initializer)
463 Вызывает LightMapPolicyType::ComputeParametersType::Bind(Initializer.ParameterMap)
465 Вызывает ReflectionCaptureBuffer.Bind(Initializer.ParameterMap, TEXT("ReflectionCapture"))
466 Вызывает ShadingOutputsParam.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs"))
468 Вызывает ViewRectParam.Bind(Initializer.ParameterMap, TEXT("ViewRect"))
469 Вызывает PassDataParam.Bind(Initializer.ParameterMap, TEXT("PassData"))
471 Вызывает Target0.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTarget0"))
472 Вызывает Target1.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTarget1"))
473 Вызывает Target2.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTarget2"))
474 Вызывает Target3.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTarget3"))
475 Вызывает Target4.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTarget4"))
476 Вызывает Target5.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTarget5"))
477 Вызывает Target6.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTarget6"))
478 Вызывает Target7.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTarget7"))
480 Вызывает Targets.Bind(Initializer.ParameterMap, TEXT("ComputeShadingOutputs.OutTargets"))
483 Вызывает check(!Initializer.ParameterMap.ContainsParameterAllocation(FFogUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
484 Вызывает check(!Initializer.ParameterMap.ContainsParameterAllocation(FReflectionUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
485 Вызывает check(!Initializer.ParameterMap.ContainsParameterAllocation(FPlanarReflectionUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
```

<a id="sym-1527923"></a>

## TBasePassComputeShaderPolicyParamType::TBasePassComputeShaderPolicyParamType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 487 · function

```
TBasePassComputeShaderPolicyParamType::TBasePassComputeShaderPolicyParamType()
```

AST · строки 487–487

```
487 Пустое тело функции.
```

<a id="sym-1527924"></a>

## TBasePassComputeShaderPolicyParamType::GetShaderBindings

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 489 · prototype

```
void TBasePassComputeShaderPolicyParamType::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TBasePassShaderElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

[Разбор связанной реализации](symbols-1528.md#sym-1527997)

<a id="sym-1527925"></a>

## TBasePassComputeShaderPolicyParamType::SetPassParameters

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 498 · prototype

```
void TBasePassComputeShaderPolicyParamType::SetPassParameters(FRHIBatchedShaderParameters & BatchedParameters,const FUintVector4 & ViewRect,const FUintVector4 & PassData,FRHIUniformBuffer * ShadingOutputs)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527998)

<a id="sym-1527926"></a>

## TBasePassComputeShaderPolicyParamType::GetBoundTargetMask

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 505 · prototype

```
uint32 TBasePassComputeShaderPolicyParamType::GetBoundTargetMask() const
```

[Разбор связанной реализации](symbols-1528.md#sym-1527999)

<a id="sym-1527927"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 508 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferParameter,ReflectionCaptureBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527928"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 509 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferParameter,ShadingOutputsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527929"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 510 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderParameter,ViewRectParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527930"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 511 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderParameter,PassDataParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527931"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 512 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Target0)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527932"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 513 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Target1)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527933"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 514 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Target2)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527934"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 515 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Target3)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527935"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 516 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Target4)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527936"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 517 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Target5)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527937"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 518 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Target6)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527938"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 519 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Target7)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527939"></a>

## TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 520 · prototype

```
TBasePassComputeShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferMemberParameter,Targets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527940"></a>

## TBasePassComputeShaderBaseType::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 531 · prototype

```
TBasePassComputeShaderBaseType::DECLARE_INLINE_TYPE_LAYOUT(TBasePassComputeShaderBaseType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1527941"></a>

## TBasePassComputeShaderBaseType::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 534 · function

```
bool TBasePassComputeShaderBaseType::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат LightMapPolicyType::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает LightMapPolicyType::ShouldCompilePermutation(Parameters)
```

<a id="sym-1527942"></a>

## TBasePassComputeShaderBaseType::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 539 · function

```
void TBasePassComputeShaderBaseType::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 539–543

```
541 Вызывает LightMapPolicyType::ModifyCompilationEnvironment(Parameters, OutEnvironment)
542 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1527943"></a>

## TBasePassComputeShaderBaseType::TBasePassComputeShaderBaseType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 546 · function

```
TBasePassComputeShaderBaseType::TBasePassComputeShaderBaseType(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 546–546

```
546 Инициализирует — : Super(Initializer)
546 Пустое тело функции.
```

<a id="sym-1527944"></a>

## TBasePassComputeShaderBaseType::TBasePassComputeShaderBaseType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 548 · function

```
TBasePassComputeShaderBaseType::TBasePassComputeShaderBaseType()
```

AST · строки 548–548

```
548 Пустое тело функции.
```

<a id="sym-1527945"></a>

## TBasePassCS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 555 · prototype

```
TBasePassCS::DECLARE_SHADER_TYPE(TBasePassCS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527946"></a>

## TBasePassCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 561 · function

```
bool TBasePassCS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 561–580

```
564 Объявляет — FPermutationDomain PermutationVector{ Parameters.PermutationId };
565 Если (PermutationVector.template Get<FVisualizeDim>() && !EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::IsODSCOnly))
567   Возвращает false
570 Объявляет — const bool bVoxelTest = (!bVoxel || (NaniteVoxelsSupported() && Parameters.MaterialParameters.bIsUsedWithVoxels && Parameters.MaterialParameters.bIsUsedWithNanite));
571 Объявляет — const bool bCurveTest = (!bCurve || (NaniteCurvesSupported() && Parameters.MaterialParameters.bIsUsedWithCurves && Parameters.MaterialParameters.bIsUsedWithNanite));
573 Возвращает (IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)) && Parameters.VertexFactoryType->SupportsComputeShading() && bVoxelTest && DoesMaterialQualitySupportNanite(Parameters.Platform, Parameters.MaterialParameters.QualityLevel) && bCurveTest && TBasePassComputeShaderBaseType<LightMapPolicyType>::ShouldCompilePermutation(Parameters)
```

<a id="sym-1527947"></a>

## TBasePassCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 582 · function

```
void TBasePassCS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 582–607

```
584 Вызывает ModifyBasePassCSPSCompilationEnvironment(Parameters, GBL_ForceVelocity, OutEnvironment)
586 Вызывает OutEnvironment.SetDefine(TEXT("COMPUTE_SHADED"), 1)
588 Если (ShaderFrequency == SF_WorkGraphComputeNode)
590   Вызывает OutEnvironment.SetDefine(TEXT("WORKGRAPH_NODE"), 1)
593 Если (bVoxel)
595   Вызывает OutEnvironment.SetDefine(TEXT("NANITE_SHADING_PASS_FORCE_VOXELS"), 1)
597 Иначе
597   Если (bCurve)
599     Вызывает OutEnvironment.SetDefine(TEXT("NANITE_SHADING_PASS_FORCE_CURVES"), 1)
601   Иначе
603     Вызывает OutEnvironment.SetDefine(TEXT("NANITE_SHADING_PASS_FORCE_TRIANGLES"), 1)
606 Вызывает TBasePassComputeShaderBaseType<LightMapPolicyType>::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1527948"></a>

## TBasePassCS::TBasePassCS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 610 · function

```
TBasePassCS::TBasePassCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 610–612

```
610 Инициализирует — : TBasePassComputeShaderBaseType<LightMapPolicyType>(Initializer)
612 Пустое тело функции.
```

<a id="sym-1527949"></a>

## TBasePassCS::TBasePassCS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 615 · function

```
TBasePassCS::TBasePassCS()
```

AST · строки 615–615

```
615 Пустое тело функции.
```

<a id="sym-1527950"></a>

## TBasePassPixelShaderPolicyParamType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 625 · prototype

```
TBasePassPixelShaderPolicyParamType::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(TBasePassPixelShaderPolicyParamType,NonVirtual,FMeshMaterialShader,typename LightMapPolicyType::PixelParametersType)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1527951"></a>

## TBasePassPixelShaderPolicyParamType::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 628 · function

```
void TBasePassPixelShaderPolicyParamType::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 628–642

```
630 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
631 Вызывает FForwardLightingParameters::ModifyCompilationEnvironment(Parameters.Platform, OutEnvironment)
633 Если (Parameters.VertexFactoryType && Parameters.VertexFactoryType->SupportsMeshShading())
635   Вызывает OutEnvironment.SetCompileArgument(TEXT("USING_MESH_SHADING"), true)
638 Если (HardwareVariableRateShadingSupportedByPlatform(Parameters.Platform) && Parameters.MaterialParameters.bAllowVariableRateShading)
640   Вызывает OutEnvironment.SetCompileArgument(TEXT("USING_VARIABLE_RATE_SHADING"), true)
```

<a id="sym-1527952"></a>

## TBasePassPixelShaderPolicyParamType::ValidateCompiledResult

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 644 · function

```
bool TBasePassPixelShaderPolicyParamType::ValidateCompiledResult(EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutError)
```

AST · строки 644–653

```
646 Если (ParameterMap.ContainsParameterAllocation(FSceneTextureUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
648   Вызывает OutError.Add(TEXT("Base pass shaders cannot read from the SceneTexturesStruct."))
649   Возвращает false
652 Возвращает true
```

<a id="sym-1527953"></a>

## TBasePassPixelShaderPolicyParamType::TBasePassPixelShaderPolicyParamType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 656 · function

```
TBasePassPixelShaderPolicyParamType::TBasePassPixelShaderPolicyParamType(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 656–666

```
656 Инициализирует — : FMeshMaterialShader(Initializer)
659 Вызывает LightMapPolicyType::PixelParametersType::Bind(Initializer.ParameterMap)
660 Вызывает ReflectionCaptureBuffer.Bind(Initializer.ParameterMap, TEXT("ReflectionCapture"))
663 Вызывает check(!Initializer.ParameterMap.ContainsParameterAllocation(FFogUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
664 Вызывает check(!Initializer.ParameterMap.ContainsParameterAllocation(FReflectionUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
665 Вызывает check(!Initializer.ParameterMap.ContainsParameterAllocation(FPlanarReflectionUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
```

<a id="sym-1527954"></a>

## TBasePassPixelShaderPolicyParamType::TBasePassPixelShaderPolicyParamType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 667 · function

```
TBasePassPixelShaderPolicyParamType::TBasePassPixelShaderPolicyParamType()
```

AST · строки 667–667

```
667 Пустое тело функции.
```

<a id="sym-1527955"></a>

## TBasePassPixelShaderPolicyParamType::GetShaderBindings

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 669 · prototype

```
void TBasePassPixelShaderPolicyParamType::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TBasePassShaderElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

[Разбор связанной реализации](symbols-1528.md#sym-1527996)

<a id="sym-1527956"></a>

## TBasePassPixelShaderPolicyParamType::LAYOUT_FIELD

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 679 · prototype

```
TBasePassPixelShaderPolicyParamType::LAYOUT_FIELD(FShaderUniformBufferParameter,ReflectionCaptureBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1527957"></a>

## TBasePassPixelShaderBaseType::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 690 · prototype

```
TBasePassPixelShaderBaseType::DECLARE_INLINE_TYPE_LAYOUT(TBasePassPixelShaderBaseType,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1527958"></a>

## TBasePassPixelShaderBaseType::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 692 · function

```
bool TBasePassPixelShaderBaseType::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат LightMapPolicyType::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает LightMapPolicyType::ShouldCompilePermutation(Parameters)
```

<a id="sym-1527959"></a>

## TBasePassPixelShaderBaseType::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 697 · function

```
void TBasePassPixelShaderBaseType::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 697–701

```
699 Вызывает LightMapPolicyType::ModifyCompilationEnvironment(Parameters, OutEnvironment)
700 Вызывает Super::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1527960"></a>

## TBasePassPixelShaderBaseType::TBasePassPixelShaderBaseType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 704 · function

```
TBasePassPixelShaderBaseType::TBasePassPixelShaderBaseType(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 704–704

```
704 Инициализирует — : Super(Initializer)
704 Пустое тело функции.
```

<a id="sym-1527961"></a>

## TBasePassPixelShaderBaseType::TBasePassPixelShaderBaseType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 706 · function

```
TBasePassPixelShaderBaseType::TBasePassPixelShaderBaseType()
```

AST · строки 706–706

```
706 Пустое тело функции.
```

<a id="sym-1527962"></a>

## TBasePassPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 713 · prototype

```
TBasePassPS::DECLARE_SHADER_TYPE(TBasePassPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527963"></a>

## TBasePassPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 720 · function

```
bool TBasePassPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 720–744

```
722 Объявляет — FPermutationDomain PermutationVector{ Parameters.PermutationId };
725 Если (PermutationVector.template Get<FVisualizeDim>() && !EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::IsODSCOnly))
727   Возвращает false
731 Объявляет — const bool bTranslucent = IsTranslucentBlendMode(Parameters.MaterialParameters);
732 Если (PermutationVector.template Get<FSupportOITDim>())
734   Если (!bTranslucent || !OIT::IsSortedPixelsEnabledForProject(Parameters.Platform))
736     Возвращает false
740 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && TBasePassPixelShaderBaseType<LightMapPolicyType>::ShouldCompilePermutation(Parameters) && IsGBufferLayoutSupportedForMaterial(GBufferLayout, Parameters)
```

<a id="sym-1527964"></a>

## TBasePassPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 746 · function

```
void TBasePassPS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 746–767

```
748 Вызывает ModifyBasePassCSPSCompilationEnvironment(Parameters, GBufferLayout, OutEnvironment)
750 Объявляет — const bool bIsSingleLayerWater = Parameters.MaterialParameters.ShadingModels.HasShadingModel(MSM_SingleLayerWater);
751 Если (bIsSingleLayerWater)
753   Объявляет — const bool bHasDepthPrepass = IsSingleLayerWaterDepthPrepassEnabled(Parameters.Platform, GetMaxSupportedFeatureLevel(Parameters.Platform));
754   Если (bHasDepthPrepass)
756     Вызывает OutEnvironment.SetDefine(TEXT("SINGLE_LAYER_WATER_NO_DISCARD"), TEXT("1"))
760 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(Parameters.MaterialParameters);
761 Если (bIsTranslucent && DoesPlatformSupportHeterogeneousVolumes(Parameters.Platform) && ShouldCompositeHeterogeneousVolumesWithTranslucency())
763   Вызывает OutEnvironment.SetDefine(TEXT("ADAPTIVE_VOLUMETRIC_SHADOW_MAP"), TEXT("1"))
766 Вызывает TBasePassPixelShaderBaseType<LightMapPolicyType>::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1527965"></a>

## TBasePassPS::TBasePassPS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 770 · function

```
TBasePassPS::TBasePassPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 770–772

```
770 Инициализирует — : TBasePassPixelShaderBaseType<LightMapPolicyType>(Initializer)
772 Пустое тело функции.
```

<a id="sym-1527966"></a>

## TBasePassPS::TBasePassPS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 775 · function

```
TBasePassPS::TBasePassPS()
```

AST · строки 775–775

```
775 Пустое тело функции.
```

<a id="sym-1527967"></a>

## F128BitRTBasePassPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 781 · prototype

```
F128BitRTBasePassPS::DECLARE_SHADER_TYPE(F128BitRTBasePassPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1527968"></a>

## F128BitRTBasePassPS::F128BitRTBasePassPS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 783 · prototype

```
F128BitRTBasePassPS::F128BitRTBasePassPS()
```

[Разбор связанной реализации](symbols-1528.md#sym-1527816)

<a id="sym-1527969"></a>

## F128BitRTBasePassPS::F128BitRTBasePassPS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 784 · prototype

```
F128BitRTBasePassPS::F128BitRTBasePassPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527817)

<a id="sym-1527970"></a>

## F128BitRTBasePassPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 786 · prototype

```
bool F128BitRTBasePassPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527818)

<a id="sym-1527971"></a>

## F128BitRTBasePassPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 787 · prototype

```
void F128BitRTBasePassPS::ModifyCompilationEnvironment(const FMeshMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527819)

<a id="sym-1527972"></a>

## AddBasePassComputeShader

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 795 · function

```
void AddBasePassComputeShader(bool bVoxel,bool bCurve,bool bIsDebug,EShaderFrequency ShaderFrequency,FMaterialShaderTypes & OutShaderTypes)
```

AST · строки 795–837

```
797 Объявляет — int32 PermutationId = 0;
798 Если (bIsDebug)
800   Операция — using FMyShader = TBasePassCS<LightMapPolicyType, true, false, SF_Compute>;
801   Объявляет — typename FMyShader::FPermutationDomain PermutationVector;
802   Вызывает PermutationVector.template Set<typename FMyShader::FVisualizeDim>(bIsDebug)
803   Записывает в PermutationId значение PermutationVector.ToDimensionValueId()
806 Если (ShaderFrequency == SF_Compute)
808   Если (bCurve)
810     Вызывает OutShaderTypes.AddShaderType<TBasePassCS<LightMapPolicyType, false, true, SF_Compute>>(PermutationId)
812   Иначе
812     Если (bVoxel)
814       Вызывает OutShaderTypes.AddShaderType<TBasePassCS<LightMapPolicyType, true, false, SF_Compute>>(PermutationId)
816     Иначе
818       Вызывает OutShaderTypes.AddShaderType<TBasePassCS<LightMapPolicyType, false, false, SF_Compute>>(PermutationId)
822 Иначе
822   Если (ShaderFrequency == SF_WorkGraphComputeNode)
824     Если (bCurve)
826       Вызывает OutShaderTypes.AddShaderType<TBasePassCS<LightMapPolicyType, false, true, SF_WorkGraphComputeNode>>(PermutationId)
828     Иначе
828       Если (bVoxel)
830         Вызывает OutShaderTypes.AddShaderType<TBasePassCS<LightMapPolicyType, true, false, SF_WorkGraphComputeNode>>(PermutationId)
832       Иначе
834         Вызывает OutShaderTypes.AddShaderType<TBasePassCS<LightMapPolicyType, false, false, SF_WorkGraphComputeNode>>(PermutationId)
```

<a id="sym-1527973"></a>

## GetBasePassShader

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 840 · function

```
bool GetBasePassShader(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,LightMapPolicyType LightMapPolicy,ERHIFeatureLevel::Type FeatureLevel,bool bVoxel,bool bCurve,bool bIsDebug,EShaderFrequency ShaderFrequency,TShaderRef<TBasePassComputeShaderPolicyParamType<LightMapPolicyType>> * ComputeShader)
```

AST · строки 840–867

```
852 Объявляет — FMaterialShaderTypes ShaderTypes;
854 Если (ComputeShader)
856   Вызывает AddBasePassComputeShader<LightMapPolicyType>(bVoxel, bCurve, bIsDebug, ShaderFrequency, ShaderTypes)
859 Объявляет — FMaterialShaders Shaders;
860 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
862   Возвращает false
865 Вызывает Shaders.TryGetShader(ShaderFrequency, ComputeShader)
866 Возвращает true
```

<a id="sym-1527974"></a>

## GetBasePassShader

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 870 · prototype

```
bool GetBasePassShader(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,FUniformLightMapPolicy LightMapPolicy,ERHIFeatureLevel::Type FeatureLevel,bool bVoxel,bool bCurve,bool bIsDebug,EShaderFrequency ShaderFrequency,TShaderRef<TBasePassComputeShaderPolicyParamType<FUniformLightMapPolicy>> * ComputeShader)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527837)

<a id="sym-1527975"></a>

## AddBasePassPixelShader

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 887 · function

```
void AddBasePassPixelShader(bool bIsDebug,FMaterialShaderTypes & OutShaderTypes,bool bIsForOITPass=false)
```

AST · строки 887–900

```
889 Объявляет — int32 PermutationId = 0;
890 Если (bIsDebug || bIsForOITPass)
892   Операция — using FMyShader = TBasePassPS<LightMapPolicyType, GBufferLayout>;
893   Объявляет — typename FMyShader::FPermutationDomain PermutationVector;
894   Вызывает PermutationVector.template Set<typename FMyShader::FVisualizeDim>(bIsDebug)
895   Вызывает PermutationVector.template Set<typename FMyShader::FSupportOITDim>(bIsForOITPass)
896   Записывает в PermutationId значение PermutationVector.ToDimensionValueId()
899 Вызывает OutShaderTypes.AddShaderType<TBasePassPS<LightMapPolicyType, GBufferLayout>>(PermutationId)
```

<a id="sym-1527976"></a>

## GetBasePassShaders

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 903 · function

```
bool GetBasePassShaders(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,LightMapPolicyType LightMapPolicy,ERHIFeatureLevel::Type FeatureLevel,bool bUse128bitRT,bool bIsDebug,EGBufferLayout GBufferLayout,TShaderRef<TBasePassMeshShaderPolicyParamType<LightMapPolicyType>> * MeshShader,TShaderRef<TBasePassVertexShaderPolicyParamType<LightMapPolicyType>> * VertexShader,TShaderRef<TBasePassPixelShaderPolicyParamType<LightMapPolicyType>> * PixelShader,bool bIsForOITPass=false)
```

AST · строки 903–955

```
917 Объявляет — FMaterialShaderTypes ShaderTypes;
919 Если (VertexShader)
921   Вызывает ShaderTypes.AddShaderType<TBasePassVS<LightMapPolicyType>>()
924 Если (MeshShader)
926   Вызывает ShaderTypes.AddShaderType<TBasePassMS<LightMapPolicyType>>()
929 Если (PixelShader)
931   Выбор ветви — switch (GBufferLayout)
933     Ветка GBL_Default
934       Вызывает AddBasePassPixelShader<LightMapPolicyType, GBL_Default>(bIsDebug, ShaderTypes, bIsForOITPass)
935       Выходит из ближайшего цикла или switch — break;
936     Ветка GBL_ForceVelocity
937       Вызывает AddBasePassPixelShader<LightMapPolicyType, GBL_ForceVelocity>(bIsDebug, ShaderTypes, bIsForOITPass)
938       Выходит из ближайшего цикла или switch — break;
939     Ветка default
940       Вызывает check(false)
941       Выходит из ближайшего цикла или switch — break;
945 Объявляет — FMaterialShaders Shaders;
946 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
948   Возвращает false
951 Вызывает Shaders.TryGetMeshShader(MeshShader)
952 Вызывает Shaders.TryGetVertexShader(VertexShader)
953 Вызывает Shaders.TryGetPixelShader(PixelShader)
954 Возвращает true
```

<a id="sym-1527977"></a>

## GetBasePassShaders

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 958 · prototype

```
bool GetBasePassShaders(const FMaterial & Material,const FVertexFactoryType * VertexFactoryType,FUniformLightMapPolicy LightMapPolicy,ERHIFeatureLevel::Type FeatureLevel,bool bUse128bitRT,bool bIsDebug,EGBufferLayout GBufferLayout,TShaderRef<TBasePassMeshShaderPolicyParamType<FUniformLightMapPolicy>> * MeshShader,TShaderRef<TBasePassVertexShaderPolicyParamType<FUniformLightMapPolicy>> * VertexShader,TShaderRef<TBasePassPixelShaderPolicyParamType<FUniformLightMapPolicy>> * PixelShader,bool bIsForOITPass)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527834)

<a id="sym-1527978"></a>

## FBasePassMeshProcessor::FBasePassMeshProcessor

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 984 · prototype

```
FBasePassMeshProcessor::FBasePassMeshProcessor(EMeshPass::Type InMeshPassType,const FScene * InScene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InViewIfDynamicMeshCommand,const FMeshPassProcessorRenderState & InDrawRenderState,FMeshPassDrawListContext * InDrawListContext,EFlags Flags,ETranslucencyPass::Type InTranslucencyPassType=ETranslucencyPass::TPT_MAX)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527872)

<a id="sym-1527979"></a>

## FBasePassMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 994 · prototype

```
void FBasePassMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527865)

<a id="sym-1527980"></a>

## FBasePassMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 996 · prototype

```
void FBasePassMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527870)

<a id="sym-1527981"></a>

## FBasePassMeshProcessor::Set128BitRequirement

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1000 · function

```
void FBasePassMeshProcessor::Set128BitRequirement(const bool Required)
```

Выполняет присваивание bRequiresExplicit128bitRT из Required. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1000–1003

```
1002 Записывает в bRequiresExplicit128bitRT значение Required
```

<a id="sym-1527982"></a>

## FBasePassMeshProcessor::Get128BitRequirement

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1005 · function

```
bool FBasePassMeshProcessor::Get128BitRequirement() const
```

AST · строки 1005–1008

```
1007 Возвращает bRequiresExplicit128bitRT
```

<a id="sym-1527983"></a>

## FBasePassMeshProcessor::GetUniformLightMapPolicyType

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1010 · prototype

```
ELightMapPolicyType FBasePassMeshProcessor::GetUniformLightMapPolicyType(ERHIFeatureLevel::Type FeatureLevelconst,const FScene * Scene,const FLightCacheInterface * LCI,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527868)

<a id="sym-1527984"></a>

## FBasePassMeshProcessor::GetUniformLightMapPolicyTypeForPSOCollection

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1011 · prototype

```
TArray<ELightMapPolicyType,TInlineAllocator<2>> FBasePassMeshProcessor::GetUniformLightMapPolicyTypeForPSOCollection(ERHIFeatureLevel::Type FeatureLevel,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527869)

<a id="sym-1527985"></a>

## FBasePassMeshProcessor::AddBasePassGraphicsPipelineStateInitializer

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1014 · function

```
void FBasePassMeshProcessor::AddBasePassGraphicsPipelineStateInitializer(ERHIFeatureLevel::Type InFeatureLevel,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FMaterial & RESTRICT MaterialResource,const FMeshPassProcessorRenderState & RESTRICT DrawRenderState,const FGraphicsPipelineRenderTargetsInfo & RESTRICT RenderTargetsInfo,const PassShadersType & PassShaders,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,bool bPrecacheAlphaColorChannel,int InPSOCollectorIndex,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 1014–1074

```
1028 Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, MaterialResource, DrawRenderState, RenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, PrimitiveType, EMeshPassFeatures::Default, ESubpassHint::None, 0, true /*bRequired*/, InPSOCollectorIndex, PSOInitializers)
1045 Если (bPrecacheAlphaColorChannel && UPSOPrecacheSettingsManager::GetSettings().bBasePassColorWithAlphaChannel)
1047   Объявляет — FGraphicsPipelineRenderTargetsInfo AlphaColorRenderTargetsInfo = RenderTargetsInfo;
1049   Объявляет — bool bRequiresAlphaChannel = true;
1050   Объявляет — ETextureCreateFlags ExtraSceneColorCreateFlags = ETextureCreateFlags::None;
1051   Объявляет — EPixelFormat SceneColorFormatWithAlpha;
1052   Объявляет — ETextureCreateFlags SceneColorCreateFlagsWithAlpha;
1053   Вызывает GetSceneColorFormatAndCreateFlags(InFeatureLevel, bRequiresAlphaChannel, ExtraSceneColorCreateFlags, RenderTargetsInfo.NumSamples, false, SceneColorFormatWithAlpha, SceneColorCreateFlagsWithAlpha)
1055   Записывает в AlphaColorRenderTargetsInfo.RenderTargetFormats[0] значение SceneColorFormatWithAlpha
1056   Записывает в AlphaColorRenderTargetsInfo.RenderTargetFlags[0] значение SceneColorCreateFlagsWithAlpha
1058   Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, MaterialResource, DrawRenderState, AlphaColorRenderTargetsInfo, PassShaders, MeshFillMode, MeshCullMode, PrimitiveType, EMeshPassFeatures::Default, ESubpassHint::None, 0, true, InPSOCollectorIndex, PSOInitializers)
```

<a id="sym-1527986"></a>

## FBasePassMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1078 · prototype

```
bool FBasePassMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527867)

<a id="sym-1527987"></a>

## FBasePassMeshProcessor::ShouldDraw

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1079 · prototype

```
bool FBasePassMeshProcessor::ShouldDraw(const FMaterial & Material)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527866)

<a id="sym-1527988"></a>

## FBasePassMeshProcessor::Process

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1082 · prototype

```
bool FBasePassMeshProcessor::Process(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,const bool bIsMasked,const bool bIsTranslucent,FMaterialShadingModelField ShadingModels,const LightMapPolicyType & RESTRICT LightMapPolicy,const typename LightMapPolicyType::ElementDataType & RESTRICT LightMapElementData,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527864)

<a id="sym-1527989"></a>

## FBasePassMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1097 · prototype

```
void FBasePassMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,const FMaterial & RESTRICT MaterialResource,const bool bDitheredLODTransition,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527871)

<a id="sym-1527990"></a>

## FBasePassMeshProcessor::CollectPSOInitializersForLMPolicy

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1109 · prototype

```
void FBasePassMeshProcessor::CollectPSOInitializersForLMPolicy(const FSceneTexturesConfig & SceneTexturesConfig,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,const FMaterial & RESTRICT MaterialResource,FMaterialShadingModelField ShadingModels,const bool bDitheredLODTransition,const LightMapPolicyType & RESTRICT LightMapPolicy,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode,EPrimitiveType PrimitiveType,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527863)

<a id="sym-1527991"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1132 · prototype

```
ENUM_CLASS_FLAGS(FBasePassMeshProcessor::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1527992"></a>

## SetupBasePassState

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1134 · prototype

```
void SetupBasePassState(FExclusiveDepthStencil::Type BasePassDepthStencilAccess,const bool bShaderComplexity,FMeshPassProcessorRenderState & DrawRenderState)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527831)

<a id="sym-1527993"></a>

## CalculateTranslucentMeshStaticSortKey

Source/Runtime/Renderer/Private/BasePassRendering.h, строка 1135 · prototype

```
FMeshDrawCommandSortKey CalculateTranslucentMeshStaticSortKey(const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,uint16 MeshIdInPrimitive)
```

[Разбор связанной реализации](symbols-1528.md#sym-1527826)

<a id="sym-1527994"></a>

## TBasePassVertexShaderPolicyParamType::GetShaderBindings

Source/Runtime/Renderer/Private/BasePassRendering.inl, строка 24 · function

```
void TBasePassVertexShaderPolicyParamType::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TBasePassShaderElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 24–40

```
33 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
35 Вызывает LightMapPolicyType::GetVertexShaderBindings( PrimitiveSceneProxy, ShaderElementData.LightMapPolicyElementData, this, ShaderBindings)
```

<a id="sym-1527995"></a>

## TBasePassVertexShaderPolicyParamType::GetElementShaderBindings

Source/Runtime/Renderer/Private/BasePassRendering.inl, строка 43 · function

```
void TBasePassVertexShaderPolicyParamType::GetElementShaderBindings(const FShaderMapPointerTable & PointerTable,const FScene * Scene,const FSceneView * ViewIfDynamicMeshCommand,const FVertexFactory * VertexFactory,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMeshBatch & MeshBatch,const FMeshBatchElement & BatchElement,const TBasePassShaderElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

Передаёт управление FMeshMaterialShader::GetElementShaderBindings с аргументами PointerTable, Scene, ViewIfDynamicMeshCommand, VertexFactory, InputStreamType, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, ShaderBindings, VertexStreams. Сам вызов записан как отдельная инструкция.

AST · строки 43–58

```
57 Вызывает FMeshMaterialShader::GetElementShaderBindings(PointerTable, Scene, ViewIfDynamicMeshCommand, VertexFactory, InputStreamType, FeatureLevel, PrimitiveSceneProxy, MeshBatch, BatchElement, ShaderElementData, ShaderBindings, VertexStreams)
```

<a id="sym-1527996"></a>

## TBasePassPixelShaderPolicyParamType::GetShaderBindings

Source/Runtime/Renderer/Private/BasePassRendering.inl, строка 61 · function

```
void TBasePassPixelShaderPolicyParamType::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TBasePassShaderElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 61–77

```
70 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
72 Вызывает LightMapPolicyType::GetPixelShaderBindings( PrimitiveSceneProxy, ShaderElementData.LightMapPolicyElementData, this, ShaderBindings)
```

<a id="sym-1527997"></a>

## TBasePassComputeShaderPolicyParamType::GetShaderBindings

Source/Runtime/Renderer/Private/BasePassRendering.inl, строка 80 · function

```
void TBasePassComputeShaderPolicyParamType::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const TBasePassShaderElementData<LightMapPolicyType> & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 80–96

```
89 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
91 Вызывает LightMapPolicyType::GetComputeShaderBindings( PrimitiveSceneProxy, ShaderElementData.LightMapPolicyElementData, this, ShaderBindings)
```

<a id="sym-1527998"></a>

## TBasePassComputeShaderPolicyParamType::SetPassParameters

Source/Runtime/Renderer/Private/BasePassRendering.inl, строка 99 · function

```
void TBasePassComputeShaderPolicyParamType::SetPassParameters(FRHIBatchedShaderParameters & BatchedParameters,const FUintVector4 & ViewRect,const FUintVector4 & PassData,FRHIUniformBuffer * ShadingOutputs)
```

AST · строки 99–109

```
106 Вызывает SetUniformBufferParameter(BatchedParameters, ShadingOutputsParam, ShadingOutputs)
107 Вызывает SetShaderValue(BatchedParameters, ViewRectParam, ViewRect)
108 Вызывает SetShaderValue(BatchedParameters, PassDataParam, PassData)
```

<a id="sym-1527999"></a>

## TBasePassComputeShaderPolicyParamType::GetBoundTargetMask

Source/Runtime/Renderer/Private/BasePassRendering.inl, строка 112 · function

```
uint32 TBasePassComputeShaderPolicyParamType::GetBoundTargetMask() const
```

AST · строки 112–125

```
114 Объявляет — uint32 TargetMask = 0u;
115 Обновляет TargetMask операцией |= с Target0.IsBound() ? (1u << 0u) : 0u
116 Обновляет TargetMask операцией |= с Target1.IsBound() ? (1u << 1u) : 0u
117 Обновляет TargetMask операцией |= с Target2.IsBound() ? (1u << 2u) : 0u
118 Обновляет TargetMask операцией |= с Target3.IsBound() ? (1u << 3u) : 0u
119 Обновляет TargetMask операцией |= с Target4.IsBound() ? (1u << 4u) : 0u
120 Обновляет TargetMask операцией |= с Target5.IsBound() ? (1u << 5u) : 0u
121 Обновляет TargetMask операцией |= с Target6.IsBound() ? (1u << 6u) : 0u
122 Обновляет TargetMask операцией |= с Target7.IsBound() ? (1u << 7u) : 0u
123 Обновляет TargetMask операцией |= с Targets.IsBound() ? (1u << 8u) : 0u
124 Возвращает TargetMask
```

<a id="sym-1528000"></a>

## GetBlueNoiseDummyParameters

Source/Runtime/Renderer/Private/BlueNoise.cpp, строка 16 · function

```
FBlueNoiseParameters GetBlueNoiseDummyParameters()
```

AST · строки 16–24

```
18 Объявляет — FBlueNoiseParameters Out;
19 Записывает в Out.Dimensions значение FIntVector(1,1,1)
20 Записывает в Out.ModuloMasks значение FIntVector(1,1,1)
21 Записывает в Out.ScalarTexture значение GSystemTextures.BlackDummy->GetRHI()
22 Записывает в Out.Vec2Texture значение GSystemTextures.BlackDummy->GetRHI()
23 Возвращает Out
```

